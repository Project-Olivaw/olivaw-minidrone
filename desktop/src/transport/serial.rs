//! The real thing: the DevKit's CH340 on a serial port at 115200 baud.
//!
//! Opening the port does not reset the board: DTR and RTS are left low, because on the DevKit
//! those two lines drive EN and GPIO0 through two transistors.

use std::io::{Read, Write};
use std::sync::mpsc::{Receiver, channel};
use std::time::Duration;

use mini_proto::{MAX_FRAME, stream};
use serialport::SerialPort;

use super::{Event, Splitter, Transport};

/// A port the operating system lists.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PortEntry {
    /// The device path to open.
    pub path: String,
    /// What it is, as far as USB says.
    pub label: String,
    /// True for a WCH CH340 (vendor 0x1a86), the chip on the DevKit.
    pub looks_like_devkit: bool,
}

/// USB vendor id of WCH, who make the CH340.
pub const WCH_VENDOR_ID: u16 = 0x1a86;

/// Label and DevKit likelihood from what USB reports.
pub fn describe_usb(vid: u16, pid: u16, product: Option<&str>) -> (String, bool) {
    let name = product.unwrap_or("USB serial");
    (format!("{name} ({vid:04x}:{pid:04x})"), vid == WCH_VENDOR_ID)
}

/// The serial ports present, likely DevKits first. On macOS only the `cu.` devices are listed:
/// the `tty.` twin of each waits for a carrier signal that a CH340 never raises.
pub fn list_ports() -> Vec<PortEntry> {
    let mut ports: Vec<PortEntry> = serialport::available_ports()
        .unwrap_or_default()
        .into_iter()
        .filter(|p| !(cfg!(target_os = "macos") && p.port_name.contains("/tty.")))
        .map(|p| {
            let (label, looks_like_devkit) = match &p.port_type {
                serialport::SerialPortType::UsbPort(usb) => {
                    describe_usb(usb.vid, usb.pid, usb.product.as_deref())
                }
                serialport::SerialPortType::BluetoothPort => ("Bluetooth".to_owned(), false),
                _ => ("serial port".to_owned(), false),
            };
            PortEntry {
                path: p.port_name,
                label,
                looks_like_devkit,
            }
        })
        .collect();
    ports.sort_by_key(|p| (!p.looks_like_devkit, p.path.clone()));
    ports
}

/// An open port with a reader thread behind it.
pub struct SerialTransport {
    path: String,
    port: Box<dyn SerialPort>,
    rx: Receiver<Result<Vec<u8>, String>>,
    splitter: Splitter,
    closed: bool,
}

impl SerialTransport {
    /// Open `path` at the firmware's baud rate.
    pub fn open(path: &str) -> Result<Self, String> {
        let mut port = serialport::new(path, mini_params::SERIAL_BAUD)
            .timeout(Duration::from_millis(50))
            .open()
            .map_err(|e| format!("cannot open {path}: {e}"))?;
        // keep the auto-reset circuit quiet: both lines released
        let _ = port.write_data_terminal_ready(false);
        let _ = port.write_request_to_send(false);
        let mut reader = port
            .try_clone()
            .map_err(|e| format!("cannot clone {path}: {e}"))?;
        let (tx, rx) = channel();
        std::thread::spawn(move || {
            let mut buf = [0u8; 512];
            loop {
                match reader.read(&mut buf) {
                    Ok(0) => {}
                    Ok(n) => {
                        if tx.send(Ok(buf[..n].to_vec())).is_err() {
                            return;
                        }
                    }
                    Err(e) if e.kind() == std::io::ErrorKind::TimedOut => {}
                    Err(e) => {
                        let _ = tx.send(Err(e.to_string()));
                        return;
                    }
                }
            }
        });
        Ok(Self {
            path: path.to_owned(),
            port,
            rx,
            splitter: Splitter::new(),
            closed: false,
        })
    }
}

impl Transport for SerialTransport {
    fn send(&mut self, frame: &[u8]) {
        let mut wire = [0u8; MAX_FRAME + 4];
        let n = stream::encode(frame, &mut wire);
        if n > 0 && self.port.write_all(&wire[..n]).is_err() {
            self.closed = true;
        }
    }

    fn poll(&mut self) -> Vec<Event> {
        let mut out = Vec::new();
        while let Ok(chunk) = self.rx.try_recv() {
            match chunk {
                Ok(bytes) => self.splitter.feed(&bytes, &mut out),
                Err(e) => {
                    self.closed = true;
                    out.push(Event::Closed(e));
                }
            }
        }
        if self.closed && !out.iter().any(|e| matches!(e, Event::Closed(_))) {
            out.push(Event::Closed("write failed".to_owned()));
        }
        out
    }

    fn describe(&self) -> String {
        self.path.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_ch340_is_recognised_by_its_vendor_id() {
        let (label, devkit) = describe_usb(0x1a86, 0x7523, Some("USB Serial"));
        assert!(devkit && label.contains("1a86:7523"));
        assert!(
            !describe_usb(0x10c4, 0xea60, None).1,
            "a CP2102 is not what this kit ships with"
        );
    }

    #[test]
    fn listing_ports_does_not_fail_without_hardware() {
        // whatever this machine has; the call itself must not panic and DevKits sort first
        let ports = list_ports();
        let first_other = ports
            .iter()
            .position(|p| !p.looks_like_devkit)
            .unwrap_or(ports.len());
        assert!(ports[first_other..].iter().all(|p| !p.looks_like_devkit));
    }
}

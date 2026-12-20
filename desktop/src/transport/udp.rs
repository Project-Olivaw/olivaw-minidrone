//! UDP to the drone's Wi-Fi access point: one frame per datagram, no COBS, no log text.
//!
//! The computer has to be joined to the drone's network first (`olivaw-mini-...`). The drone
//! sends telemetry to whoever sent it the last valid frame, so the session's pings are what
//! make it talk to this app. The bench rules do not change over Wi-Fi: propellers off.

use std::io::ErrorKind;
use std::net::UdpSocket;

use mini_proto::MAX_FRAME;

use super::{Event, Transport};

/// The drone's address on its own access point, from the firmware's constants.
pub fn default_address() -> String {
    let [a, b, c, d] = mini_params::AP_IP;
    format!("{a}.{b}.{c}.{d}:{}", mini_params::UDP_PORT)
}

/// A socket bound to any local port and aimed at the drone.
pub struct UdpTransport {
    socket: UdpSocket,
    address: String,
    closed: Option<String>,
}

impl UdpTransport {
    /// Aim at `address` (`ip:port`). Nothing is sent yet: UDP has no connection to refuse, so
    /// a wrong address shows as "waiting for the drone".
    pub fn open(address: &str) -> Result<Self, String> {
        let socket = UdpSocket::bind("0.0.0.0:0").map_err(|e| format!("cannot open a UDP socket: {e}"))?;
        socket
            .connect(address)
            .map_err(|e| format!("cannot reach {address}: {e}"))?;
        socket
            .set_nonblocking(true)
            .map_err(|e| format!("cannot use the UDP socket: {e}"))?;
        Ok(Self {
            socket,
            address: address.to_owned(),
            closed: None,
        })
    }
}

/// Errors that mean "nobody there right now", not "the socket is broken": the operating
/// system reports an unanswered datagram to a connected socket on the next call.
fn transient(kind: ErrorKind) -> bool {
    matches!(
        kind,
        ErrorKind::WouldBlock
            | ErrorKind::ConnectionRefused
            | ErrorKind::ConnectionReset
            | ErrorKind::HostUnreachable
            | ErrorKind::NetworkUnreachable
            | ErrorKind::Interrupted
            | ErrorKind::TimedOut
    )
}

impl Transport for UdpTransport {
    fn send(&mut self, frame: &[u8]) {
        if let Err(e) = self.socket.send(frame)
            && !transient(e.kind())
            && self.closed.is_none()
        {
            self.closed = Some(format!("UDP send failed: {e}"));
        }
    }

    fn poll(&mut self) -> Vec<Event> {
        let mut out = Vec::new();
        let mut datagram = [0u8; 4 * MAX_FRAME];
        // bounded: a flood of datagrams must not hold the window's frame
        for _ in 0..256 {
            match self.socket.recv(&mut datagram) {
                // anything that is not exactly one reply frame is dropped, as the drone does
                Ok(n) => {
                    if let Ok((_, reply)) = mini_proto::decode_reply(&datagram[..n]) {
                        out.push(Event::Reply(reply));
                    }
                }
                Err(e) if e.kind() == ErrorKind::WouldBlock => break,
                Err(e) if transient(e.kind()) => {}
                Err(e) => {
                    self.closed = Some(format!("UDP receive failed: {e}"));
                    break;
                }
            }
        }
        if let Some(why) = self.closed.take() {
            out.push(Event::Closed(why));
        }
        out
    }

    fn describe(&self) -> String {
        format!("UDP {}", self.address)
    }

    fn telemetry_hz(&self) -> u32 {
        mini_params::TELEMETRY_HZ
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use mini_proto::{Ack, AckCode, Command, Reply, decode_command, encode_command, encode_reply};

    use super::*;

    #[test]
    fn the_default_address_is_the_access_point_and_the_firmware_port() {
        assert_eq!(default_address(), "192.168.4.1:2392");
    }

    #[test]
    fn one_datagram_is_one_frame_both_ways() {
        // a stand-in for the drone on the loopback interface: it answers a ping with an ack
        let drone = UdpSocket::bind("127.0.0.1:0").unwrap();
        drone.set_read_timeout(Some(Duration::from_secs(2))).unwrap();
        let mut link = UdpTransport::open(&drone.local_addr().unwrap().to_string()).unwrap();
        assert_eq!(link.telemetry_hz(), 50);
        assert!(link.poll().is_empty());

        let mut frame = [0u8; MAX_FRAME];
        let n = encode_command(41, &Command::Ping, &mut frame);
        link.send(&frame[..n]);
        let mut got = [0u8; 2 * MAX_FRAME];
        let (m, from) = drone.recv_from(&mut got).unwrap();
        let (seq, command_type, command) = decode_command(&got[..m]).unwrap();
        assert_eq!(
            (seq, command),
            (41, Command::Ping),
            "the frame travels bare, no COBS"
        );

        let ack = Reply::Ack(Ack {
            command_type,
            command_seq: seq,
            code: AckCode::Ok,
        });
        let n = encode_reply(1, &ack, &mut frame);
        drone.send_to(&frame[..n], from).unwrap();
        drone.send_to(b"not a frame", from).unwrap();
        let mut events = Vec::new();
        for _ in 0..200 {
            events.extend(link.poll());
            if !events.is_empty() {
                break;
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        std::thread::sleep(Duration::from_millis(20));
        events.extend(link.poll());
        assert_eq!(events, [Event::Reply(ack)], "the junk datagram is dropped");
    }

    #[test]
    fn a_drone_that_is_not_there_is_silence_not_a_broken_link() {
        // a port nobody listens on: the system may answer "connection refused"
        let unused = UdpSocket::bind("127.0.0.1:0").unwrap().local_addr().unwrap();
        let mut link = UdpTransport::open(&unused.to_string()).unwrap();
        let mut frame = [0u8; MAX_FRAME];
        let n = encode_command(1, &Command::Stop, &mut frame);
        for _ in 0..5 {
            link.send(&frame[..n]);
            std::thread::sleep(Duration::from_millis(5));
            assert!(link.poll().is_empty());
        }
        assert!(UdpTransport::open("not an address").is_err());
    }
}

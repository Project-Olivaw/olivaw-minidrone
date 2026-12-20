//! Commands and telemetry over UDP (`docs/protocol.md`). Every datagram is one frame; the core
//! parses it, and whoever sent the last valid frame receives the telemetry.

use embassy_futures::select::{Either, select};
use embassy_net::Stack;
use embassy_net::udp::{PacketMetadata, UdpMetadata, UdpSocket};
use embassy_time::{Duration, Ticker};
use esp_radio::wifi::WifiController;
use mini_proto::{MAX_FRAME, Reply, encode_reply};

use crate::shared::{SharedCore, now_ms, serial_active, with_core};

/// The link task. It owns the radio controller so the access point stays up.
#[embassy_executor::task]
pub async fn run(core: &'static SharedCore, stack: Stack<'static>, controller: WifiController<'static>) {
    let _keep_radio_alive = controller;
    stack.wait_link_up().await;
    let (mut rx_meta, mut tx_meta) = ([PacketMetadata::EMPTY; 8], [PacketMetadata::EMPTY; 8]);
    let (mut rx_buf, mut tx_buf) = ([0u8; 512], [0u8; 1024]);
    let mut socket = UdpSocket::new(stack, &mut rx_meta, &mut rx_buf, &mut tx_meta, &mut tx_buf);
    let port = mini_params::UDP_PORT;
    if let Err(e) = socket.bind(port) {
        log::error!("link: cannot bind UDP port {port}: {e:?}");
        return;
    }
    log::info!("link: listening on UDP port {port}");

    let mut telemetry = Ticker::every(Duration::from_hz(u64::from(mini_params::TELEMETRY_HZ)));
    let mut peer: Option<UdpMetadata> = None;
    let mut frame = [0u8; 2 * MAX_FRAME];
    let mut reply = [0u8; MAX_FRAME];
    loop {
        match select(socket.recv_from(&mut frame), telemetry.next()).await {
            Either::First(Ok((n, from))) => {
                let (len, valid) = with_core(core, |c| {
                    let bad = c.bad_frames();
                    let len = c.handle_frame(now_ms(), &frame[..n], &mut reply);
                    (len, c.bad_frames() == bad)
                });
                if valid {
                    peer = Some(from);
                }
                if len > 0 {
                    let _ = socket.send_to(&reply[..len], from).await;
                }
            }
            Either::First(Err(e)) => log::warn!("link: receive error {e:?}"),
            Either::Second(()) => {
                let Some(to) = peer else { continue };
                // the answer of a calibration that ended goes to the bench (serial) if it is there
                if !serial_active() {
                    let len = with_core(core, |c| c.poll_reply(&mut reply));
                    if len > 0 {
                        let _ = socket.send_to(&reply[..len], to).await;
                    }
                }
                let len = with_core(core, |c| {
                    let seq = c.telemetry_seq();
                    encode_reply(seq, &Reply::Telemetry(c.telemetry()), &mut reply)
                });
                let _ = socket.send_to(&reply[..len], to).await;
                // protocol 2: the tick count and the motor test progress follow every telemetry frame
                let len = with_core(core, |c| {
                    let seq = c.telemetry_seq();
                    encode_reply(seq, &Reply::Status(c.status()), &mut reply)
                });
                let _ = socket.send_to(&reply[..len], to).await;
            }
        }
    }
}

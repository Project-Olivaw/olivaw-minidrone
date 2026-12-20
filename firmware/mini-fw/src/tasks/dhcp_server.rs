//! DHCP server on the access point (edge-dhcp), so a laptop that joins gets an address.
//! As in olivaw-drone.

use core::net::{IpAddr, Ipv4Addr, SocketAddr};

use edge_dhcp::io::server::run as serve;
use edge_dhcp::server::{Server, ServerOptions};
use edge_nal::UdpBind;
use edge_nal_embassy::{Udp, UdpBuffers};
use embassy_net::Stack;
use embassy_time::{Duration, Instant, Timer};

use crate::config;
use crate::net::ap_ip;

/// Leases tracked (the pool size).
const LEASES: usize = (config::DHCP_POOL.1 - config::DHCP_POOL.0 + 1) as usize;

/// Serve DHCP forever (restarts after socket errors).
#[embassy_executor::task]
pub async fn run(stack: Stack<'static>) {
    stack.wait_link_up().await;
    let ip = ap_ip();
    let [a, b, c, _] = ip.octets();
    let mut server = Server::<_, LEASES>::new(|| Instant::now().as_secs(), ip);
    server.range_start = Ipv4Addr::new(a, b, c, config::DHCP_POOL.0);
    server.range_end = Ipv4Addr::new(a, b, c, config::DHCP_POOL.1);
    let mut gateways = [ip];
    let mut options = ServerOptions::new(ip, Some(&mut gateways));
    options.lease_duration_secs = config::DHCP_LEASE_SECS;

    // edge-nal-embassy's pool is not `Sync`: it lives in this task's (static) future instead.
    let buffers: UdpBuffers<1, 768, 768, 2> = UdpBuffers::new();
    let udp = Udp::new(stack, &buffers);
    let mut buf = [0u8; 768];
    loop {
        let bind = udp
            .bind(SocketAddr::new(
                IpAddr::V4(Ipv4Addr::UNSPECIFIED),
                edge_dhcp::io::DEFAULT_SERVER_PORT,
            ))
            .await;
        match bind {
            Ok(mut socket) => {
                log::info!(
                    "dhcp: serving .{} to .{}",
                    config::DHCP_POOL.0,
                    config::DHCP_POOL.1
                );
                if let Err(e) = serve(&mut server, &options, &mut socket, &mut buf).await {
                    log::warn!("dhcp: server error {e:?}; restarting");
                }
            }
            Err(e) => log::warn!("dhcp: bind failed {e:?}"),
        }
        Timer::after(Duration::from_secs(1)).await;
    }
}

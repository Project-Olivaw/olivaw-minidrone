//! Wi-Fi and IP bring-up (not a task): the esp-radio controller as an access point and one
//! embassy-net stack with a static address on it. As in olivaw-drone: an access point only.

use core::fmt::Write as _;
use core::net::Ipv4Addr;

use embassy_net::{Ipv4Cidr, Runner, Stack, StackResources, StaticConfigV4};
use esp_hal::peripherals::WIFI;
use esp_radio::wifi::ap::AccessPointConfig;
use esp_radio::wifi::{
    AuthenticationMethodConfig, Config, ControllerConfig, Interface, WifiController, WifiError,
};
use heapless::String;
use static_cell::StaticCell;

use crate::config;

/// Sockets on the stack: the DHCP server and the command socket.
const SOCKETS: usize = 2;

static RESOURCES: StaticCell<StackResources<SOCKETS>> = StaticCell::new();

/// Everything the Wi-Fi side needs, created once at boot.
pub struct Net {
    /// The radio controller (kept alive by the link task).
    pub controller: WifiController<'static>,
    /// The IP stack on the access point.
    pub stack: Stack<'static>,
    /// Drives the stack.
    pub runner: Runner<'static, Interface>,
}

/// The drone's address.
pub fn ap_ip() -> Ipv4Addr {
    let [a, b, c, d] = mini_params::AP_IP;
    Ipv4Addr::new(a, b, c, d)
}

/// `olivaw-mini-1a2b` from the MAC.
pub fn ap_ssid(mac_suffix: [u8; 2]) -> String<32> {
    let mut s = String::new();
    let _ = write!(
        s,
        "{}{:02x}{:02x}",
        mini_params::AP_SSID_PREFIX,
        mac_suffix[0],
        mac_suffix[1]
    );
    s
}

/// Start the radio as an access point and create the IP stack.
///
/// # Errors
///
/// The esp-radio error if the controller cannot start.
pub fn init(wifi: WIFI<'static>, seed: u64, ssid: &str) -> Result<Net, WifiError> {
    let ap = AccessPointConfig::default()
        .with_ssid(ssid.try_into().unwrap_or_default())
        .with_authentication(AuthenticationMethodConfig::Wpa2Personal(
            mini_params::AP_PASSWORD.try_into().unwrap_or_default(),
        ))
        .with_channel(mini_params::AP_CHANNEL)
        .with_max_connections(config::AP_MAX_CLIENTS);
    let controller = WifiController::new(
        wifi,
        ControllerConfig::default().with_initial_config(Config::AccessPoint(ap)),
    )?;
    let cfg = embassy_net::Config::ipv4_static(StaticConfigV4 {
        address: Ipv4Cidr::new(ap_ip(), config::AP_PREFIX),
        gateway: Some(ap_ip()),
        dns_servers: heapless::Vec::new(),
    });
    let (stack, runner) = embassy_net::new(
        Interface::access_point(),
        cfg,
        RESOURCES.init(StackResources::new()),
        seed,
    );
    Ok(Net {
        controller,
        stack,
        runner,
    })
}

//! Plumbing numbers of the binary. Anything the simulator also needs lives in `mini_params`.

/// Heap taken from normal RAM on top of the reclaimed bootloader RAM. The radio is the only user.
pub const HEAP_MAIN_BYTES: usize = 32 * 1024;
/// Stations allowed on the access point: one phone, one spare.
pub const AP_MAX_CLIENTS: u16 = 2;
/// Network prefix of the access point.
pub const AP_PREFIX: u8 = 24;
/// DHCP pool: last octet, first and last.
pub const DHCP_POOL: (u8, u8) = (2, 9);
/// DHCP lease.
pub const DHCP_LEASE_SECS: u32 = 3600;
/// The battery is sampled every this many control ticks (20 Hz), one conversion each time.
pub const BATTERY_EVERY_TICKS: u32 = mini_params::LOOP_HZ / 20;
/// The battery reading is smoothed over about this many samples.
pub const BATTERY_SMOOTHING: u32 = 8;
/// Loop timing is logged this often.
pub const TIMING_LOG_EVERY_S: u64 = 30;
/// Board code in the information frame: classic ESP32 DevKit V1 on the XW_Z1 V2.0.
pub const BOARD_CODE: u8 = 0;

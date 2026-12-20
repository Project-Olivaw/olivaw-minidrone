//! What the tasks share: the core behind a short critical section, and who is talking to it.

use core::cell::RefCell;
use core::sync::atomic::{AtomicU32, Ordering};

use embassy_sync::blocking_mutex::Mutex;
use embassy_sync::blocking_mutex::raw::CriticalSectionRawMutex;
use mini_core::Core;

/// The flight controller, shared by the control task and the two link tasks.
pub type SharedCore = Mutex<CriticalSectionRawMutex, RefCell<Core>>;

/// When the last valid frame arrived over USB serial, milliseconds since boot (0: never).
static SERIAL_LAST_MS: AtomicU32 = AtomicU32::new(0);

/// Run `f` with the core locked. Keep `f` short and synchronous.
pub fn with_core<R>(core: &SharedCore, f: impl FnOnce(&mut Core) -> R) -> R {
    core.lock(|cell| f(&mut cell.borrow_mut()))
}

/// Milliseconds since boot (the core's clock; it wraps after 49 days and the core uses wrapping math).
pub fn now_ms() -> u32 {
    embassy_time::Instant::now().as_millis() as u32
}

/// A valid frame just arrived over USB serial.
pub fn note_serial_frame() {
    SERIAL_LAST_MS.store(now_ms().max(1), Ordering::Relaxed);
}

/// True while somebody is talking over USB serial: telemetry and the answers that are not tied
/// to a datagram go there, and nothing is printed on the wire otherwise.
pub fn serial_active() -> bool {
    let last = SERIAL_LAST_MS.load(Ordering::Relaxed);
    last != 0 && now_ms().wrapping_sub(last) <= mini_params::SESSION_TIMEOUT_MS
}

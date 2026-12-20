//! Drives the embassy-net stack.

use embassy_net::Runner;
use esp_radio::wifi::Interface;

/// Poll the stack forever.
#[embassy_executor::task]
pub async fn run(mut runner: Runner<'static, Interface>) -> ! {
    runner.run().await
}

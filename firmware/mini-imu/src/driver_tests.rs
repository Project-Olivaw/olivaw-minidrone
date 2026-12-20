//! The driver against a scripted chip: a register file behind the SPI protocol.
#![allow(clippy::unused_async_trait_impl, clippy::pedantic)]
extern crate std;

use core::convert::Infallible;
use core::future::Future;
use core::pin::pin;
use core::task::{Context, Poll, Waker};
use std::vec::Vec;

use embedded_hal_async::delay::DelayNs;
use embedded_hal_async::spi::{ErrorType, Operation, SpiDevice};

use super::*;

/// The mocks never wait, so one poll finishes any future.
fn block_on<F: Future>(f: F) -> F::Output {
    let mut f = pin!(f);
    match f.as_mut().poll(&mut Context::from_waker(Waker::noop())) {
        Poll::Ready(v) => v,
        Poll::Pending => panic!("a mock future was pending"),
    }
}

struct FakeChip {
    regs: [u8; 128],
    /// Every register written, in order.
    writes: Vec<(u8, u8)>,
    /// Writes are dropped: MOSI is not connected.
    deaf: bool,
}

impl FakeChip {
    fn new(who_am_i: u8) -> Self {
        let mut regs = [0u8; 128];
        regs[regs::WHO_AM_I as usize] = who_am_i;
        Self {
            regs,
            writes: Vec::new(),
            deaf: false,
        }
    }

    fn exchange(&mut self, bytes: &mut [u8], reply: bool) {
        let Some((&first, _)) = bytes.split_first() else {
            return;
        };
        let mut reg = (first & 0x7F) as usize;
        let reading = first & regs::READ != 0;
        for b in &mut bytes[1..] {
            if reading {
                if reply {
                    *b = self.regs[reg];
                }
            } else {
                self.writes.push((reg as u8, *b));
                if !self.deaf {
                    self.regs[reg] = *b;
                }
            }
            reg = (reg + 1) % 128;
        }
    }
}

impl ErrorType for FakeChip {
    type Error = Infallible;
}

impl SpiDevice for FakeChip {
    async fn transaction(&mut self, operations: &mut [Operation<'_, u8>]) -> Result<(), Infallible> {
        for op in operations {
            match op {
                Operation::Write(w) => {
                    let mut copy = w.to_vec();
                    self.exchange(&mut copy, false);
                }
                Operation::TransferInPlace(b) => self.exchange(b, true),
                _ => panic!("the driver only writes and transfers in place"),
            }
        }
        Ok(())
    }
}

struct NoDelay;
impl DelayNs for NoDelay {
    async fn delay_ns(&mut self, _ns: u32) {}
}

const CFG: Config = Config {
    accel_fs: 2,
    gyro_fs: 3,
    dlpf: 2,
    sample_div: 1,
};

fn probe(chip: FakeChip) -> Result<Mpu6500<FakeChip>, Error<Infallible>> {
    block_on(Mpu6500::probe(chip))
}

#[test]
fn probe_identifies_the_chip_or_says_what_it_read() {
    let dev = probe(FakeChip::new(0x70)).ok().unwrap();
    assert_eq!((dev.chip(), dev.who_am_i()), (Chip::Mpu6500, 0x70));
    assert_eq!(dev.chip().name(), "MPU6500");
    // MISO floating low: nothing answers
    assert!(matches!(
        probe(FakeChip::new(0x00)),
        Err(Error::UnknownChip(0x00))
    ));
    // an MPU-6050 (I2C only) would say 0x68 and is not accepted here
    assert!(matches!(
        probe(FakeChip::new(0x68)),
        Err(Error::UnknownChip(0x68))
    ));
}

#[test]
fn init_writes_the_documented_sequence() {
    let mut dev = probe(FakeChip::new(0x70)).ok().unwrap();
    block_on(dev.init(CFG, &mut NoDelay)).unwrap();
    // docs/derivations/05-imu-mpu6500.md, "The register sequence"
    assert_eq!(
        dev.spi.writes,
        [
            (0x6B, 0x80), // PWR_MGMT_1: reset
            (0x68, 0x07), // SIGNAL_PATH_RESET
            (0x6A, 0x10), // USER_CTRL: SPI only
            (0x6B, 0x01), // PWR_MGMT_1: PLL clock
            (0x6C, 0x00), // PWR_MGMT_2: all axes on
            (0x19, 0x01), // SMPLRT_DIV: 1 kHz / 2 = 500 Hz
            (0x1A, 0x02), // CONFIG: DLPF 2, gyro 92 Hz
            (0x1B, 0x18), // GYRO_CONFIG: 2000 deg/s
            (0x1C, 0x10), // ACCEL_CONFIG: 8 g
            (0x1D, 0x02), // ACCEL_CONFIG2: DLPF 2
        ]
    );
}

#[test]
fn init_fails_when_writes_do_not_arrive() {
    let mut chip = FakeChip::new(0x70);
    chip.deaf = true;
    let mut dev = probe(chip).ok().unwrap();
    assert_eq!(
        block_on(dev.init(CFG, &mut NoDelay)),
        Err(Error::Readback(0x1B, 0x00))
    );
}

#[test]
fn read_decodes_the_burst_in_register_order() {
    let mut chip = FakeChip::new(0x70);
    let burst = [
        0x10, 0x00, 0xFF, 0xFF, 0x00, 0x02, 0x01, 0x00, 0x00, 0x64, 0x80, 0x00, 0x7F, 0xFF,
    ];
    chip.regs[0x3B..0x3B + 14].copy_from_slice(&burst);
    let mut dev = probe(chip).ok().unwrap();
    let s = block_on(dev.read()).unwrap();
    assert_eq!(s.accel, [4096, -1, 2]);
    assert_eq!(s.temp, 256);
    assert_eq!(s.gyro, [100, i16::MIN, i16::MAX]);
}

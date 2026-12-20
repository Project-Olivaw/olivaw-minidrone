# Pin map

The DevKit is a classic ESP32 "DevKit V1" with 2 x 15 pins `[measure]`: read the shield, it must
say ESP-WROOM-32 or ESP32-WROOM-32, and count the pins. A 38-pin board or an S3 board does not
fit this table. The one place every number lives is `hardware/params.toml`, section `[pins]`;
`firmware/mini-board/src/board.rs` refuses to compile if it disagrees.

Pin 1 of both rows is at the **antenna end** (the front of the drone). The USB connector is at
the tail, over the battery connector.

![Where the pads are](../../hardware/schematics/10-find-the-pads.png)

## H1 (the row with EN and VIN)

| Pin | DevKit label | GPIO | On this board | Notes |
| --- | --- | --- | --- | --- |
| 1 | EN | | not connected | reset |
| 2 | VP | 36 | **battery divider** | input only, ADC1 channel 0 |
| 3 | VN | 39 | not connected | input only |
| 4 | D34 | 34 | not connected | input only |
| 5 | D35 | 35 | not connected | input only |
| 6 | D32 | 32 | not connected | free |
| 7 | D33 | 33 | not connected | free |
| 8 | D25 | 25 | not connected | free |
| 9 | D26 | 26 | not connected | free |
| 10 | D27 | 27 | not connected | free |
| 11 | D14 | 14 | **PWM4, front left motor** | pull-up after reset: see below |
| 12 | D12 | 12 | **PWM3, rear left motor** | strapping pin, pull-down at reset |
| 13 | D13 | 13 | **PWM2, rear right motor** | pull-down at reset |
| 14 | GND | | ground | |
| 15 | VIN | | +5V net, goes only to U9 | **not the battery** |

## H2 (the row with D23 and 3V3)

| Pin | DevKit label | GPIO | On this board | Notes |
| --- | --- | --- | --- | --- |
| 1 | D23 | 23 | **IMU MOSI** (module pin SDA) | |
| 2 | D22 | 22 | not connected | free (I2C clock by habit) |
| 3 | TX0 | 1 | not connected | USB serial, used by the DevKit itself |
| 4 | RX0 | 3 | not connected | USB serial |
| 5 | D21 | 21 | not connected | free (I2C data by habit) |
| 6 | D19 | 19 | **IMU MISO** (module pin ADO) | |
| 7 | D18 | 18 | **IMU SCK** (module pin SCL) | |
| 8 | D5 | 5 | **IMU chip select** (module pin NCS) | strapping pin, pull-up |
| 9 | TX2 | 17 | not connected | free |
| 10 | RX2 | 16 | not connected | the pack firmware's receiver pin |
| 11 | D4 | 4 | **H3 pin 1** (receiver signal) | `[measure]`, see below |
| 12 | D2 | 2 | not connected | the DevKit's own LED; strapping pin |
| 13 | D15 | 15 | **PWM1, front right motor** | strapping pin, pull-up at and after reset |
| 14 | GND | | ground | |
| 15 | 3V3 | | +3V3 rail | joined to the output of U1 |

## What the reset state of the motor pins means

From the ESP32 datasheet's IO_MUX table (opened; source D6 in [../sources.md](../sources.md)):

| GPIO | Pad name | During reset | After reset | Motor |
| --- | --- | --- | --- | --- |
| 15 | MTDO | pull-up | input, pull-up | M1 front right |
| 13 | MTCK | pull-down | input, pull-down | M2 rear right |
| 12 | MTDI | pull-down | input, pull-down | M3 rear left |
| 14 | MTMS | floating | input, pull-up | M4 front left |

Two consequences:

1. **The two front motors can turn before the firmware runs**: about 0.6 V on the gate, worked
   in [01-circuit.md](01-circuit.md) and
   [../derivations/07-mosfet-stage.md](../derivations/07-mosfet-stage.md).
2. **GPIO12 must be low at reset.** It selects the flash voltage; high would make a module with
   3.3 V flash fail to boot. The 10 k pull-down on PWM3 guarantees it. Good: the board cannot
   stop its own DevKit from booting. GPIO15 low at reset only silences the ROM's boot messages;
   the 10 k pulls it part of the way down, so the boot log on the serial port may or may not
   appear `[measure]`. Neither is a fault.

## Disagreements about pins

Full table with sources in [../sources.md](../sources.md), rows 3 and 4.

- **Motors.** Every source for this board agrees. Stock Flix, the project this firmware descends
  from, swaps the two front pins (front right 14, front left 15). Never flash a stock Flix image
  on this board.
- **Receiver.** Schematic, current upstream firmware and an independent firmware: GPIO4. The
  firmware in the vendor's pack: GPIO16. Our firmware uses neither. `[measure]` by continuity
  from the H3 signal pad to D4 and to RX2 before ever wiring a receiver.
- **ESP32-S3.** The vendor's source also carries a pin table for an S3 board (motors 4, 5, 6, 7;
  SPI 12, 13, 11, 10; battery 1). It belongs to another board of the same family. It is kept in
  `params.toml` under `[pins_s3]` so that, if the DevKit that arrives is an S3 after all, the
  starting point is written down. Nothing is built for it.

## How to prove the map on the bench

Power off, multimeter on continuity, the picture above in hand. This is check C4 of the manual,
extended:

| From | To | Expect |
| --- | --- | --- |
| H2 pin 13 (D15) | the pad of R1 away from Q1 | beep |
| H1 pin 13 (D13) | R3 | beep |
| H1 pin 12 (D12) | R5 | beep |
| H1 pin 11 (D14) | R7 | beep |
| H1 pin 2 (VP) | the joint of R10 and R11 | beep |
| H2 pins 1, 6, 7, 8 | module pads SDA, ADO, SCL, NCS | beep, each |
| H1 pin 15 (VIN) | battery plus | **no** beep |

Then the bench app's pin check does the same thing with electricity: one motor at a time, low
duty, propellers off, and you say which corner turned (`docs/07-bench-bring-up.md`).

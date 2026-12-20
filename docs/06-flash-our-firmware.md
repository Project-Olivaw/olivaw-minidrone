# 6. Flash our firmware

**Our firmware has never run on a real ESP32.** It builds for the chip, and its flight
controller core passes its tests and flies in the simulator, compiled for the computer. The
drivers (PWM, SPI, ADC, Wi-Fi, serial) have only been compiled. The first boot is an
experiment: propellers off, battery unplugged.

What it is: `firmware/` is a Rust workspace. `mini-core` is the flight controller with no
hardware in it; `mini-board` is the board (pins, PWM, SPI, ADC); `mini-fw` is the binary;
`mini-proto` is the wire protocol shared with the desktop app. The control maths comes from
the Olivaw drone project's `drone-control` crate by path, so **`olivaw-drone` has to be
checked out next to this repository**.

## Once: the tools

```sh
cargo install espup espflash
espup install                 # the Xtensa Rust toolchain; writes ~/export-esp.sh
```

`uv` for the code generator if you change `hardware/params.toml`.

## Before flashing

- **Propellers off. Battery unplugged.** USB alone cannot turn the motors: they are on the
  battery rail.
- The DevKit's own contents are backed up ([05-stock-firmware.md](05-stock-firmware.md),
  part A).
- The DevKit may be on the drone board or off it. If this is the first firmware it ever gets,
  it is off the board.

## Flash

```sh
./scripts/flash.sh                      # or: ./scripts/flash.sh /dev/cu.usbserial-XXXX
```

The script asks you to confirm the propellers and the battery, builds `mini-fw` in release
mode, writes it, and opens the serial monitor. First build: several minutes.

If the tool cannot connect: hold BOOT on the DevKit while it tries. If it connects only with
the DevKit off the drone board, write that down: GPIO12 is a motor pin and also a strapping
pin, and the board's pull-down should make it harmless ([reverse-engineering/02-pin-map.md](reverse-engineering/02-pin-map.md)).

## What a good boot looks like

In the monitor, in this order (wording may differ slightly):

1. the firmware name and version, and the board name `XW_Z1 V2.0 + ESP32 DevKit V1`;
2. `imu: MPU-6500 (WHO_AM_I 0x70) on SPI`. With the DevKit off the board there is no sensor,
   and it says so and that the drone will not arm. That is correct;
3. `wifi: access point 'olivaw-mini-xxxx' (password 'props-off-1st'), drone at
   192.168.4.1:2392`;
4. `link: listening on UDP port 2392`;
5. every 30 seconds, a line about loop timing.

The DevKit's on-board LED shows the state: fast blinking while it calibrates the gyro (keep
it still), one short flash a second when disarmed, steady on when armed, very fast blinking in
failsafe, on with a short gap during a motor test. **Steady on means the motors may spin.**

## What can go wrong at first boot, and what it means

| You see | Likely | Do |
| --- | --- | --- |
| Nothing at all in the monitor | wrong port, or another program holds it (the bench app) | one program per port |
| A reset loop with a panic message | a driver fault we could not test | copy the text into an issue; put the stock image back |
| `WHO_AM_I read 0x00` or `0xff` | the sensor does not answer: joint, orientation, or SPI mode | [12-troubleshooting.md](12-troubleshooting.md) |
| `WHO_AM_I` another value | another chip on the module | write it down; 0x68 would be an MPU-6050, which this driver does not speak |
| `imu: init failed` | reads arrive, writes do not: the MOSI or clock joint | reflow the module pads SDA and SCL |
| No Wi-Fi network | radio start failed | the log says why |
| The loop timing line shows overruns | the 500 Hz loop does not fit | write it down; the bench app shows the measured rate |

## Change a number

Every constant lives in `hardware/params.toml`. After editing it:

```sh
cd sim && uv run mini codegen && uv run mini fixtures && cd ..
./scripts/verify.sh
./scripts/flash.sh
```

`mini codegen` rewrites `firmware/mini-params/src/lib.rs` and the phone app's constants. Never
edit those by hand. Change the Wi-Fi password (`[link] ap_password`) in your fork: the default
is public.

## Going back

```sh
./scripts/restore-flash.sh ~/Downloads/XW-Drone.ino.merged.bin     # the stock firmware
./scripts/restore-flash.sh backups/devkit-....bin                  # exactly as it came
```

Next: [07-bench-bring-up.md](07-bench-bring-up.md).

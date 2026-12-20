# Sources 2: the upstream project (Flix) and its lineage

Back to the index: [../sources.md](../sources.md).

The line of descent, as far as the sources show it:

```
Bitcraze Crazyflie firmware
        |  (ported to ESP32 by Espressif)
Espressif ESP-Drone  ------------------------------.
                                                    |  credited as inspiration
Oleg Kalachev: Flix  -->  malagis: "ESP32 mini drone" PCB (OSHWHub)
        |                         |  credited as inspiration
        '---------------->  Cherglow: E1 Mini PCB + CF-Drone firmware
                                  |  relabelled
                            Zave / 欣薇: XW_Z1 V2.0 + XW-Drone   <- the kit on the table
```

Flix to CF-Drone is a code derivation (file-by-file match documented in K7). ESP-Drone and malagis
are named by Cherglow as inspiration (K9, K10), not as code sources.

| ID | Source | Lang | What it is | What we took from it or checked against it | Trust | Licence | Opened |
| --- | --- | --- | --- | --- | --- | --- | --- |
| F1 | [okalachev/flix](https://github.com/okalachev/flix) | en | "Making an ESP32-based quadcopter from scratch": firmware, frame, simulator. Last commit on our clone 2026-12-08 | Reference hardware: ESP32 Mini, MPU-9250 or MPU-6500 on SPI (SCK 18, MOSI 23, MISO 19, NCS 5), four 8520 3.7 V brushed motors, 65 mm propellers, one 100N03A MOSFET and a 10 k pull-down per motor, 1S pack of 1000 mAh or more at 25C. Stock classic-ESP32 motor pins are RL 12, RR 13, FR 14, FL 15: the two front motors are swapped relative to our board, so a stock Flix binary must not be flashed on it unmodified. PWM default 78 kHz, 38 kHz on C3 and S3 (`flix/config.h`, `flix/motors.ino`) | Primary | No licence file in the repository (checked on the clone); each file carries only a copyright line. Read, never copied | 2026-12-19, clone and read |
| F2 | Flix [assembly guide](https://github.com/okalachev/flix/blob/master/docs/assembly.md) | en | Photographs of the reference build and the motor table | Motor table: rear left counter-clockwise with a B propeller and black and white leads; rear right clockwise, A, blue and red; front right counter-clockwise, B, black and white; front left clockwise, A, blue and red. A warning that the photographed drone is an early build with inverted directions. Motors must sit tight, because vibration ruins the attitude estimate | Primary | As F1 | 2026-12-19, clone and read |
| F3 | Flix [usage guide](https://github.com/okalachev/flix/blob/master/docs/usage.md) | en | Flashing, console, calibration, first flight, tuning | Merged images are written at address 0; console at 115200 baud; `ca` accelerometer calibration; ESP32 Arduino core 3.3.x; the stock Flix network is `flix` with password `flixwifi` (which is how to tell Flix from the vendor firmware on the air) | Primary | As F1 | 2026-12-19, clone and read |
| F4 | Flix [troubleshooting](https://github.com/okalachev/flix/blob/master/docs/troubleshooting.md) | en | A checklist for a drone that does not fly | The bench checks we reuse in order: battery at about 4.2 V and able to give 15 A; `imu` shows status OK and a rate near 1000 Hz; `mfr`, `mfl`, `mrl`, `mrr` turn the named motor in the named direction; propeller type per corner; motors must be 3.7 V types, not 3.7 to 6 V | Primary | As F1 | 2026-12-19, clone and read |
| F5 | Flix [firmware overview](https://github.com/okalachev/flix/blob/master/docs/firmware.md) | en | Architecture in two pages | 1000 Hz single loop paced by the IMU read; complementary filter; two-level cascade (attitude, then rates, then torque); parameters in non-volatile storage; never block in flight. Used as the comparison point for our own derivations | Primary | As F1 | 2026-12-19, read |
| F6 | Flix [user builds](https://github.com/okalachev/flix/blob/master/docs/user.md) | en | A gallery of about thirty builds | Proof that the design flies on MPU-6500 with 8520 motors and 75 mm propellers (the Nerush build), and that the Chinese PCB family is known upstream: the malagis board is listed there | Anecdotal (a gallery) | As F1 | 2026-12-19, read |
| F7 | [okalachev/flixperiph](https://github.com/okalachev/flixperiph) | en | The driver library the firmware includes for the IMU, SBUS and CRSF | Confirms MPU-6500 is supported with the magnetometer reading as zero; derived from Bolder Flight's InvenSense and SBUS libraries. We write our own SPI driver from the datasheet (D1) | Primary | A LICENSE file exists; its type was not read | 2026-12-19, read |
| F8 | O. Kalachev, ["Как я разработал квадрокоптер на ESP32 с нуля"](https://habr.com/ru/articles/814127/), Habr, 2024-05-14 | ru | The author's account of four years of development | Why the design is what it is: 8520 motors because they are cheap and need only a MOSFET; an IMU that was silently running at 50 Hz instead of 1000 Hz made stabilisation impossible; the derivative term needed a low-pass filter; a simulator running the real firmware was the tool that made progress possible; motors rated for 6 V gave almost no thrust on one cell | Primary (author's own account) | n/a | 2026-12-19, read |
| F9 | [quadcopter.dev](https://quadcopter.dev) | ru | The Flix site: assembly, firmware downloads and a textbook in progress (vectors and quaternions, gyroscope, and more planned) | Location of the prebuilt Flix images (`flix.esp32.merged.bin` answers HTTP 200; not downloaded). Listed so nobody flashes it on this board without reading F1's pin note | Primary | Not stated | 2026-12-19, read |
| F10 | [Espressif ESP-Drone documentation](https://docs.espressif.com/projects/espressif-esp-drone/en/latest/) and [espressif/esp-drone](https://github.com/espressif/esp-drone) | en, zh | Espressif's port of the Crazyflie firmware to ESP32, ESP32-S2 and ESP32-S3; limited support since December 2022 | Named by Cherglow as inspiration. Its [hardware page](https://docs.espressif.com/projects/espressif-esp-drone/en/latest/hardware.html) lists four 716 motors (720 optional), 46 mm propellers and a 300 mAh cell: the most likely source of the "716" in our listing (our inference). The repository page was only checked for existence | Primary for ESP-Drone | GPL-3.0 | 2026-12-19, read (docs), status (repo) |

Ten sources.

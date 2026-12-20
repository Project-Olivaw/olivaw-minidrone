# The circuit, net by net

Read off the vendor's schematic `SCH_XW_Z1_V2.0.pdf` (source K2 in [../sources.md](../sources.md)).
Our redrawn versions are in [`hardware/schematics/`](../../hardware/schematics/README.md):
power, battery divider, one motor channel, DevKit and IMU. The designators below are the ones
printed on the schematic; **the silkscreen of the board in your hand is the authority** if it
differs.

Nothing here was measured. `[measure]` marks what the schematic cannot tell.

## Power

![Power](../../hardware/schematics/01-power.png)

| Net | What is on it |
| --- | --- |
| VBAT | Battery connector U2 pin 1 (JST PH 2.0), the input of the regulator U1, the positive pin of all four motor connectors, the cathode of all four diodes, the top of the battery divider, the input capacitors C6, C5, C10 |
| GND | U2 pin 2, the source of all four MOSFETs, both GND pins of the DevKit |
| +3V3 | Output of U1, the DevKit's 3V3 pin, the IMU module's VCC, the power LED (LED1 through R9, 1 k), the output capacitors C11, C7, C8 |
| +5V | The DevKit's VIN pin and pin 2 of U9 only. **Not connected to VBAT** |

- **U1, ME6118A33PG**, a 3.3 V low-dropout regulator in SOT-89. Dropout from its datasheet:
  80 mV at 100 mA, 400 mV at 500 mA. With a cell at 3.5 V the regulator has 0.2 V of headroom;
  under that the 3.3 V rail follows the battery down.
- The battery feeds the motors directly. There is no switch, no fuse and no reverse-polarity
  protection: a battery plugged in backwards meets the body diodes of the MOSFETs and the
  regulator. That is why the manual measures the plug before it ever goes in (step D1).
- **USB alone does not power the motors.** The DevKit's 5 V goes nowhere on this board. With
  only USB connected the DevKit runs and feeds the 3.3 V rail backwards through its own
  regulator, so the IMU works and LED1 lights, but VBAT is dead.
- **USB and battery together** put two 3.3 V regulators on the same rail (the DevKit's and U1).
  The vendor does this in normal use. Which one wins and what current flows between them is
  `[measure]`.
- **Brown-out.** Four motors starting together pull VBAT down. If the 3.3 V rail dips the ESP32
  resets. Whether this board does that with a given battery is `[measure]`; a 25C cell is the
  designer's answer (K10).

## Battery measurement

![Battery divider](../../hardware/schematics/01b-battery-divider.png)

R11 (10 k) from VBAT to the node, R10 (33 k) from the node to ground, C9 across R10, node to the
DevKit's VP pin (GPIO36, ADC1 channel 0, input only).

    V_pin = VBAT x 33 / 43        VBAT = V_pin x 43 / 33

At 4.2 V the pin sees 3.22 V. The ESP32's converter at 11 dB attenuation is only trusted up to
about 2.45 V, which is VBAT = 3.19 V. So **the whole useful range of the battery sits in the
part of the converter that the datasheet does not guarantee**. The stock firmware reads it
anyway, and so do we, with a two-point calibration against a multimeter:
[../derivations/06-battery-adc.md](../derivations/06-battery-adc.md). The divider is always
connected: 43 k across the battery draws about 0.1 mA, enough to flatten a forgotten cell in
weeks. Unplug the battery.

## One motor channel, four times

![Motor channel](../../hardware/schematics/02-motor-channel.png)

    GPIO --[47 ohm]--+-- gate   AO3416   drain --+-- motor connector pin 1
                     |                           |
                  [10 k]        source           +-- diode anode      (cathode to VBAT)
                     |            |              +-- 100 nF           (other end to VBAT)
                    GND          GND             +-- 1 k -- LED       (other end to VBAT)

    motor connector pin 2 = VBAT

| Channel | Corner | Net | GPIO | Gate R | Pull-down | MOSFET | Diode | Capacitor | LED R | LED | Connector |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| M1 | front right | PWM1 | 15 | R1 | R2 | Q1 | D1 | C1 | R12 | LED2 | U3 |
| M2 | rear right | PWM2 | 13 | R3 | R4 | Q2 | D2 | C2 | R13 | LED3 | U4 |
| M3 | rear left | PWM3 | 12 | R5 | R6 | Q3 | D3 | C3 | R14 | LED4 | U5 |
| M4 | front left | PWM4 | 14 | R7 | R8 | Q4 | D4 | C4 | R15 | LED5 | U6 |

- The MOSFET switches the **low side**: the motor's positive lead is always on the battery.
  A motor lead touching ground turns that motor on at full power with nothing able to stop it
  but the battery plug.
- The **diode** (Schottky, 1N5819W in the parts list, B5819W on the schematic: the same part
  from two makers) carries the motor current when the MOSFET opens. Reversed, it shorts the
  battery through the MOSFET the first time the MOSFET closes. The designer says the bar
  printed on the board is the reference because orientation differs between board versions
  (disagreement 8 in `sources.md`); the manual beeps it out before soldering.
- The **LED** across the motor lights when the MOSFET conducts: a free indicator that a channel
  is being driven, with or without a motor plugged in.
- The **10 k pull-down** is meant to hold the gate low while the ESP32 pin floats. It does not
  fully do that on two channels: see the next section.
- Why we drive it at 20 kHz and not the stock 78 kHz:
  [../derivations/07-mosfet-stage.md](../derivations/07-mosfet-stage.md).

## The motors can turn before any firmware runs

GPIO14 (front left) and GPIO15 (front right) leave reset with their **internal pull-up on**
(ESP32 datasheet, IO_MUX table: MTMS and MTDO, `wpu`). The pull-up is typically 45 k. Against
the board's 10 k (plus the 47 ohm) that is a divider:

    V_gate = 3.3 V x 10.047 k / (45 k + 10.047 k) = 0.60 V

The AO3416 starts to conduct between 0.4 V and 1.1 V (typical 0.7 V). So 0.6 V is inside the
band: depending on the individual chip and transistor, the two front motors may creep, twitch
or do nothing between power-on and the moment the firmware drives the pins low. The designer's
FAQ confirms it from experience: a board without firmware can spin its motors (K10). GPIO12 and
GPIO13 (the rear motors) pull **down** at reset and are not affected.

What follows from it, everywhere in this repository:

- Flash the DevKit **before** it is plugged into the board.
- Never connect the battery with an unflashed or freshly erased DevKit on the board.
- Propellers off at every power-up on the bench. Expect a twitch at reset and during flashing.
- Our firmware drives all four gates low as its first action (`firmware/mini-board/src/board.rs`).
  The ROM and bootloader run before that, for a few hundred milliseconds `[measure]`.

## DevKit and IMU

![DevKit and IMU](../../hardware/schematics/03-devkit-imu.png)

The sensor module MPU1 is a 10-pin MPU-6500 board (GY-6500 style) on SPI:

| Module pin | Net | DevKit pin | GPIO |
| --- | --- | --- | --- |
| VCC | +3V3 | 3V3 | |
| GND | GND | GND | |
| SCL | SCK | D18 | 18 |
| SDA | MOSI | D23 | 23 |
| ADO | MISO | D19 | 19 |
| NCS | NCS | D5 | 5 |
| EDA, ECL, INT, FSYNC | not connected | | |

INT is not wired, so the firmware cannot wait for a data-ready pulse: it reads on its own
500 Hz timer. Where the module sits and which way round is `[measure]`; the stock firmware
assumes chip X towards the right of the drone and chip Y towards the front, and the bench app's
tilt check proves or corrects it (`docs/07-bench-bring-up.md`).

## Headers and unpopulated places

- **H1, H2**: the two 15-pin sockets for the DevKit. Pin order in [02-pin-map.md](02-pin-map.md).
- **H3**: three pads for a radio receiver (SBUS). Signal on net D4 (GPIO4) per the schematic.
  The pack's firmware listens on GPIO16 instead; current upstream and an independent firmware
  say 4. `[measure]` by continuity, and only if a receiver is ever fitted.
- **U7, U8, U9, U10**: on the schematic, not in the parts list. Leave them empty. U9 pin 2 is
  the only thing on the +5V net besides VIN.

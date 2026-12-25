# 12. Troubleshooting

By symptom. None of these was met on our board, which is not built: the causes come from the
circuit, from the designer's own fault list (K10 in [sources.md](sources.md)) and from what
other builders of this family of boards wrote (B9). Where the designer names a cause, it is
marked "designer".

**Before anything: battery out.** Then think.

## Soldering and first power

| Symptom | Likely cause | Check, fix |
| --- | --- | --- |
| Check C1 beeps (short across the battery pads) | a reversed diode; a bridge on a transistor, on U1 or on a motor socket | lift suspects one at a time, starting with the diodes: compare each bar with the board's |
| Power LED dark with the battery in | battery plug polarity; open joint on U1, R9 or LED1; LED1 reversed | 3V3 pad reads 3.3 V: only the LED. Reads 0 V: the regulator or the plug |
| 3V3 reads low (under 3.1 V) or U1 gets hot | a short or a heavy load on the 3.3 V rail: sensor module turned, a bridge at the header | unplug the DevKit; then check C2 again |
| A motor LED lights with no DevKit plugged in | that channel's pull-down (R2, R4, R6 or R8) is open, or its transistor is shorted | check C4 for that channel; diode test on the transistor |
| Something smells or smokes | a reversed electrolytic capacitor, a reversed diode | stop. Find it before powering again; a capacitor that has vented is replaced |

## Motors

| Symptom | Likely cause | Check, fix |
| --- | --- | --- |
| A motor does not turn; its LED lights | plug not seated, broken motor lead, dead motor | swap that motor with its diagonal twin (same wire colours): the fault moves with the motor or stays with the channel |
| A motor does not turn; its LED stays dark | designer: the 47 ohm gate resistor's joint, or the transistor's | check C4 for that channel; reflow R1/R3/R5/R7 and the transistor's three legs |
| **A motor runs by itself as soon as the battery is in** | designer: the 10 k pull-down's joint, or a burnt (shorted) transistor | battery out. Check C4. Diode test drain to source: a short both ways is a dead transistor. Replace it, and find out why it died first |
| The two front motors twitch at power-up or reset, then stop | normal on this board: their pins pull up before the firmware takes them | [derivations/07](derivations/07-mosfet-stage.md). Propellers off on the bench |
| A front motor keeps creeping with the DevKit plugged in | no firmware on the DevKit, or a firmware that crashed before driving the pins | battery out. Flash the DevKit, off the board |
| A motor turns the wrong way | its two wires are swapped in the plug | exchange the two contacts |
| The wrong corner turns | two plugs swapped, or the DevKit shifted by one pin | [07](07-bench-bring-up.md) |
| A transistor gets hot | designer: a motor lead shorted, a stalled motor, a reversed diode | checks C7 and C9 again. Never hold a motor still while it is driven |
| Transistors warm after a minute of hover on the stock firmware | 78 kHz switching | expected with the pack's image; the designer's current one uses 25 kHz |

## Flashing and serial

| Symptom | Likely cause | Check, fix |
| --- | --- | --- |
| No new `/dev/cu.*` entry when the DevKit is plugged in | charge-only cable (most common); a USB hub | another cable, straight into the computer |
| Still none; System Information shows a device with vendor `0x1a86` | the CH340 variant is not claimed by Apple's driver | install the chip maker's macOS driver (T6). Only then |
| Two ports for one board, one says "Resource busy" | both Apple's and the maker's driver are installed | use the one that works; remove the other driver |
| `espflash` cannot connect | auto-reset did not work | hold BOOT, start the command, release when it connects |
| It connects with the DevKit alone, not on the board | a strapping pin held by the board (GPIO12, GPIO15, GPIO5 are all used) | flash off the board; write it down |
| `board-info` says esp32s3 or esp32c3 | the DevKit is not the one the schematic expects | stop: the pin table and our build do not apply |
| The stock image flashes, no network appears | wrong file or wrong address; a 2 MB flash | size must be 4 194 304 bytes at 0x0; check the MD5 |
| A network `ESP_XXXXXX` | designer: the factory test program, no drone firmware | flash |
| The stock page does not load | wrong address for the image: `:8080` is the pack's, plain `192.168.4.1` the current one; the phone left the network because it has no internet | type `http://`; turn mobile data off; tell the phone to stay |
| Monitor shows nothing with our firmware | another program holds the port | close the bench app or the monitor |

## Sensor

| Symptom | Likely cause | Check, fix |
| --- | --- | --- |
| `WHO_AM_I` reads 0x00 or 0xFF | nothing drives the data line: module joint (ADO, NCS), module turned, no 3.3 V on it | check C10; reflow; then try SPI mode 0 (`spi_mode`) |
| `init failed`, WHO_AM_I correct | writes do not arrive: SDA or SCL pad | reflow those two |
| Attitude wrong by 90 or 180 degrees | the module sits differently from the model | `mount_rotation`, [07](07-bench-bring-up.md) step 2 |
| The gyro calibration never ends | the drone is being moved; a motor is creeping; a very noisy sensor | still table; battery out and USB only to compare |
| Level calibration refused | not level by more than 0.15 g (about 9 degrees), or it moved | a level surface |

## In the air

| Symptom | Likely cause | Check, fix |
| --- | --- | --- |
| Flips over at take-off | a motor on the wrong corner; a propeller of the wrong letter; sensor orientation | propellers off; [07](07-bench-bring-up.md) |
| Spins around its vertical axis, faster and faster | all spins opposite to the firmware's table | [derivations/02-mixer.md](derivations/02-mixer.md) |
| One corner will not rise | propeller upside down or wrong letter; weak motor | all four must blow down |
| Drifts steadily one way (stock firmware) | designer: calibration on a surface that was not level; `ps` shows more than 2 degrees | redo `ca`; the designer's video on drift (V3) |
| Drifts (ours) | level trim; an off-centre battery | level calibration; trims in the app; balance |
| **Resets or falls when the throttle goes up** | the battery sags and the 3.3 V rail dips: a weak or tired cell, a high-resistance plug | a 25C cell; measure the voltage at rest and under load; the regulator needs the battery above about 3.4 V to hold 3.3 V |
| Will not lift, or only at full throttle | weak motors, sagging battery, too heavy | without the bumper; fresh cell; weigh it; [11](11-tuning.md) |
| Flight time of a minute or two | cell too small or worn; storage-charged, not full | |
| Oscillates | gains against the real airframe | the rig, [11](11-tuning.md) |
| Stock firmware: the drone keeps flying after the phone lost it | its link timeout is 8 seconds | stay low; [05](05-stock-firmware.md) |
| Ours: motors cut in the air, reason "tilt" | a real tumble; or vibration fooling the estimator | check propellers and motor seating; log on the rig |
| Ours: comes down by itself, reason "link loss" | the phone dropped the network, or the app went to the background | keep the app in front; turn off the phone's "switch to mobile data" help |

## About battery sag

The plug on this board (JST PH 2.0) is rated for 2 A. Four of these motors at hover ask for
about twice that in total by our estimate, and far more at full throttle. Every toy drone
does this and it works, with a voltage drop. With a cell that cannot deliver the current, the
drop is deep enough that the regulator loses its headroom and the processor restarts in
flight. A cell rated 25C or more, a short lead and clean contacts are the whole remedy. The
numbers to record are in [derivations/06-battery-adc.md](derivations/06-battery-adc.md).

## Where else to look

- The designer's FAQ: <http://docs.cherglowtech.com/> (E1 Mini, FAQ).
- [sources.md](sources.md): thirteen points where sources disagree, each with its bench check.
- [reverse-engineering/04-open-points.md](reverse-engineering/04-open-points.md): what is
  still a guess.

If you find a cause that is not on this page, add a row. That is how this page becomes true.

# 6. Reading the battery

`firmware/mini-core/src/battery.rs` (the arithmetic, tested on the host) and
`firmware/mini-board/src/battery.rs` (the converter). The short version: this board's divider
puts a full battery outside the range the ESP32 measures well, so the reading is approximate at
the top, usable where it matters, and wants a two-point calibration against a multimeter.

## The divider

R11 = 10 k from the battery to the pin, R10 = 33 k from the pin to ground
([../reverse-engineering/01-circuit.md](../reverse-engineering/01-circuit.md)):

    V_pin  = V_bat x 33 / 43  = 0.767 V_bat
    V_bat  = V_pin x 43 / 33  = 1.303 V_pin

| Battery | At the pin | |
| --- | --- | --- |
| 4.20 V (full) | 3.22 V | beyond full scale: reads as "4.0 V or more" |
| 4.04 V | 3.10 V | about full scale |
| 3.70 V (nominal) | 2.84 V | above the trusted range: approximate |
| 3.50 V (low: arming refused) | 2.69 V | approximate |
| 3.20 V (critical under load) | 2.46 V | at the edge of the trusted range |
| 3.19 V | 2.45 V | the last voltage Espressif recommends at this setting |
| 3.00 V | 2.30 V | inside the trusted range |

The designer chose 10 k over 33 k, which wastes little of the 3.3 V range at the cost of
overshooting it. A divider of 33 k over 33 k would have kept a full cell at 2.1 V. We do not
change the board: we deal with it in software.

## The converter

GPIO36 is on ADC1, the only converter that works while Wi-Fi is on. 12 bits, 11 dB
attenuation. Espressif recommends 150 to 2450 mV at this setting; above that the response
bends, and it differs from chip to chip by several percent.

The classic ESP32 has factory calibration values in its eFuses, but the Rust hardware layer we
use does not read them for this chip. So the firmware uses a **nominal straight line** through
two points:

    code  190  <->   150 mV
    code 4095  <->  3100 mV

These two points are our own round numbers for a typical chip, not datasheet figures
(`[measure]` in `params.toml`). Then:

    pin_mv   = 150 + (code - 190) x (3100 - 150) / (4095 - 190)
    ideal_mv = pin_mv x 43 / 33
    vbat_mv  = ideal_mv x gain / 1000 + offset        gain = 1000, offset = 0 until calibrated

The board averages conversions (one every 50 ms, smoothed over about eight) because a single
conversion on this chip jitters by tens of millivolts and the motors put ripple on the rail.

The arithmetic keeps two marks beside each value: "above the linear range" (the pin is over
2450 mV: treat the number as approximate) and "clipped" (the converter is at full scale: the
battery is at least this). Telemetry carries the millivolt value and the "low" and "present"
flags ([../protocol.md](../protocol.md)).

## Why it is still good enough

What the firmware decides with this number:

| Decision | Threshold | Where it sits |
| --- | --- | --- |
| battery present | 2.5 V | far inside the trusted range |
| refuse to arm, at rest | 3.75 V | 0.5 V above the trusted range |
| low in the air: warn | 3.35 V | 0.1 V above the trusted range |
| critical for 1 s while armed: come down | 3.2 V | at the edge of the trusted range |

The critical threshold, the one that protects the cell, is where the converter is good. The
arming threshold is in the bent region, where an uncalibrated chip may be off by 0.1 to 0.2 V
`[measure]`. That is why the calibration below is part of the bench bring-up, not an extra.

## Two-point calibration

You need a multimeter and either a bench supply or two states of charge of the battery.
Propellers off, motors idle.

1. With a supply set near 3.3 V on the battery connector (or a nearly empty cell), read the
   real voltage with the multimeter on the battery pads: V1. Note what the bench app reports:
   R1.
2. The same near 3.9 V (or a cell charged to storage level): V2 and R2. Stay under 4.0 V: above
   that the converter clips and the point is useless.
3. Solve the line through the two points:

       gain   = (V2 - V1) / (R2 - R1)
       offset = V1 - gain x R1

4. Put `adc_gain_permille = round(1000 x gain)` and `adc_offset_mv = round(1000 x offset)` in
   `hardware/params.toml`, run `uv run mini codegen` in `sim/`, flash.

Worked example. The app says 3.42 V when the meter says 3.30 V, and 4.02 V when the meter says
3.90 V:

    gain   = (3.90 - 3.30) / (4.02 - 3.42) = 1.000
    offset = 3.30 - 1.000 x 3.42          = -0.12 V     ->  gain 1000, offset -120

A third point at 3.6 V tells how straight the line is. If it is off by more than 0.05 V, choose
the two calibration points at 3.2 V and 3.8 V instead: accuracy matters at the bottom, not at
the top.

## Under load

The number that matters in flight is the voltage **with the motors running**. A small cell
with a 2 A-rated plug sags by several tenths of a volt at hover current
(`docs/sources.md`, disagreement 10). So:

- "critical" has to hold for a full second before the firmware acts, so that a burst of
  throttle does not end the flight;
- a cell that reads 3.8 V at rest and 3.3 V at hover is worn or too weak (under 25C), and the
  next symptom is the ESP32 resetting in the air because the 3.3 V regulator has run out of
  headroom ([../12-troubleshooting.md](../12-troubleshooting.md));
- measure the sag once, held down, propellers on, and write both numbers in
  [../reverse-engineering/04-open-points.md](../reverse-engineering/04-open-points.md).

The divider stays connected with the drone "off": there is no switch. 43 k across the cell
draws about 0.1 mA, and the regulator and the DevKit draw far more. Unplug the battery after
every session.

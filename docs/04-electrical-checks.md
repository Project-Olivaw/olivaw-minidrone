# 4. Electrical checks and first power

A wrong joint found with the multimeter costs a minute. The same joint found with the battery
costs a transistor, or the DevKit. This page is chapters C and D of the
[manual](manual/README.md), with the reasons.

**For all of chapter C: no battery, no USB, no DevKit, no motors.**

## C. With no power

Where the probes go is drawn in the manual (the picture "Where the pads are"): every check
starts from the header positions H1 and H2 and the battery socket U2, which are large and easy
to find.

![Where the pads are](../hardware/schematics/10-find-the-pads.png)

| Check | Meter | Between | Good | What a bad reading means |
| --- | --- | --- | --- | --- |
| C1 | resistance | the two pads of the battery socket | climbs for a few seconds (the big capacitor charging), ends far above 1 k `[measure]` | a beep or near zero: a short on the battery rail. Reversed diode, bridge on a transistor, on U1 or on a motor socket |
| C2 | resistance | 3V3 pad and GND pad | above 1 k `[measure]` | bridge on U1, on a capacitor, or on the sensor module |
| C3 | continuity | battery plus and 3V3 | no beep | bridge across the regulator's legs |
| C4 | resistance | each gate pin (D15, D13, D12, D14) and GND | about 10 k, four times | near 47 ohm or a beep: R1/R2 (or R3/R4, and so on) swapped or bridged. No reading: an open joint |
| C5 | resistance | VP pad and battery plus | about 10 k, or a little less | 33 k: R10 and R11 are swapped |
| C6 | resistance | VP pad and GND | 20 k to 33 k `[measure]` | 10 k: swapped |
| C7 | diode test | red probe on each motor socket's pad that is **not** battery plus, black on battery plus | 0.15 to 0.45 V, four times | no reading: the diode is reversed or open. **Do not power the board** |
| C8 | diode test | the same pads, probes swapped | no low reading (the channel's LED may glow faintly) | a reading like C7: reversed |
| C9 | continuity | the two pins of each motor socket | no beep | a solder bridge between the pins |
| C10 | continuity | the module's VCC pad and 3V3; its GND pad and GND | beep, both | the module is turned round or a joint is open |

The ranges marked `[measure]` are ranges because the parts on the rail were not measured. What
matters: no beep, and nothing near zero. Write your readings down; they replace the marks.

Do not go on until every line is right.

## D1. The battery's polarity

PH 2.0 battery leads are not standard. Two batteries with the same plug can have plus and
minus swapped, and this board has no protection against a reversed battery.

Multimeter on DC volts, probes into the back of the battery's plug. Find which contact is
plus. Hold the plug next to the socket the way it will go in: plus must meet the pad of U2
that is battery plus (pin 1; it is the pad that beeps to the diodes' bar side). If not: swap
the two contacts in the plug housing (lift the tiny latch of each contact with a needle), or
use another battery. Mark every checked battery.

## D2. Power the board, alone

DevKit and motors still off the board. Plug the battery in, or a bench supply at 4.0 V limited
to 0.3 A.

- The power LED (LED1) lights.
- The four motor LEDs stay dark.
- 3V3 pad to GND reads **3.2 to 3.4 V**.
- After ten seconds, nothing is warm: touch U1, the four transistors, the two big capacitors.

Anything else: unplug at once and go back to C.

## Then: the DevKit gets its firmware before it meets the board

Unplug the battery. **Do not plug the DevKit in yet.** The DevKit as shipped carries a factory
test program or nothing; either way it leaves the two front motor pins pulled up, and a board
powered like that can spin motors
([derivations/07-mosfet-stage.md](derivations/07-mosfet-stage.md)). Flash it now, alone on its
USB cable: [05-stock-firmware.md](05-stock-firmware.md), part A.

## D3. Plug the DevKit in

Battery unplugged. USB socket of the DevKit on the same side as the battery socket (the tail);
antenna towards the front. All 30 pins in, none beside the header, none shifted by one: a
DevKit shifted by one pin connects the battery divider and the motor pins to the wrong places.

Connect USB only. The DevKit's LEDs light, and so does LED1 (the DevKit feeds the 3.3 V rail).
The motor LEDs stay dark.

**USB alone does not power the motors**: they hang on the battery rail, which USB does not
reach. That is useful. Flashing with the battery unplugged is always safe for fingers.

## What USB and battery together do

With both connected, two 3.3 V regulators feed the same rail (the DevKit's own and U1). The
vendor does this in normal use. We have not measured it `[measure]`. Plug the battery in only
when a test needs the motors or the battery reading, and unplug it first when done.

Next: motors into their mounts (manual, step E1), then
[06-flash-our-firmware.md](06-flash-our-firmware.md) and
[07-bench-bring-up.md](07-bench-bring-up.md) for the motor checks. **Propellers stay in the
bag.**

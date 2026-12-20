# 7. The motor driver: one MOSFET per motor

Two results on this page change how the kit is handled:

1. **The two front motors can turn before any firmware runs.** It follows from two datasheets
   and one resistor value.
2. **20 kHz is a better PWM frequency for this transistor than the stock 78 kHz.** The
   designer reached a similar conclusion and went to 25 kHz.

Circuit: [../reverse-engineering/01-circuit.md](../reverse-engineering/01-circuit.md).
Datasheet numbers are from the AO3416 and ESP32 datasheets, both opened (D2 and D6 in
[../sources.md](../sources.md)). Nothing was measured.

## The stage

    GPIO --[47 ohm]--+-- gate    AO3416
                     |
                  [10 k]         source to ground, drain to the motor's negative lead
                     |
                    GND          motor's positive lead straight to the battery

| AO3416 | Value |
| --- | --- |
| Gate threshold | 0.4 V minimum, 0.7 V typical, 1.1 V maximum |
| On-resistance | under 34 milliohm at 1.8 V gate drive, under 26 at 2.5 V, under 22 at 4.5 V |
| Resistor inside the gate (the part has ESD protection) | 1.8 k typical |
| Turn-on: delay + rise | 0.28 + 0.33 = 0.61 microseconds (at 4.5 V drive) |
| Turn-off: delay + fall | 3.76 + 2.24 = 6.0 microseconds (at 4.5 V drive) |

Driven from a 3.3 V pin the transistor is fully on (3.3 V is three times the worst-case
threshold) with an on-resistance under 26 milliohm.

## Result 1: 0.6 V on the gate at reset

The ESP32 datasheet's IO_MUX table gives the state of each pin after reset. GPIO14 (pad MTMS,
front left) and GPIO15 (MTDO, front right) come up as inputs **with the internal pull-up on**.
GPIO12 and GPIO13 (the rear motors) come up with the pull-down on. The pull-up is typically
45 k. It forms a divider with the board's pull-down:

            3.3 V
              |
           [45 k]      inside the ESP32
              |
    pin ------+--[47 ohm]--+-- gate
                           |
                        [10 k]
                           |
                          GND

    V_gate = 3.3 x 10 000 / (45 000 + 47 + 10 000) = 0.60 V

Compare with the threshold: 0.4 to 1.1 V, typically 0.7 V. **0.6 V is inside the band.** A
transistor from the low end of the range conducts a little; one from the high end does not.
The internal pull-up has its own spread, which moves the 0.6 V up or down. So on some boards
the front motors creep or twitch at power-up, on others nothing happens, and one cannot know
which from the documents. The designer's FAQ reports it from the field: a board with no
firmware may spin its motors.

The 10 k pull-down was the right idea and the wrong value for these two pins: 1 k would give
0.07 V. We do not rework the board; we handle it.

**How long it lasts.** From power-on or reset until the firmware makes the pins outputs and
drives them low. The ROM bootloader and the second-stage bootloader run first; our firmware
then drives all four gates low before it does anything else
(`firmware/mini-board/src/board.rs`). A few hundred milliseconds `[measure]`. With no firmware,
or a firmware that does not use these pins, or while flashing: for as long as the board is
powered.

**What to do about it.**

- Flash the DevKit before it is plugged into the board for the first time.
- Never connect the battery with an unflashed or erased DevKit on the board.
- Propellers off at every power-up on the bench, and for every flash.
- Expect the front motors to twitch at reset, and do not read it as a fault.
- With propellers on, connect the battery with the drone on the floor and your hands clear.

Bench check (propellers off): hold the DevKit in reset with its EN button and measure the gate
of Q1 and Q4 against ground. Write the value in
[../reverse-engineering/04-open-points.md](../reverse-engineering/04-open-points.md).

## Result 2: the PWM frequency

The stock firmware in the pack runs the motors at 78 kHz with 10 bits of duty. That number is
not a choice: 80 MHz / 2^10 = 78.125 kHz is simply the fastest a 10-bit counter can run from
the chip's clock.

Look at the turn-off time. Because of the 1.8 k resistor inside the gate, this transistor
takes about 6 microseconds to turn off and 0.6 to turn on.

| PWM | Period | Turn-off as a share of the period | Extra on-time per period (6.0 - 0.6) |
| --- | --- | --- | --- |
| 78 kHz | 12.8 us | 47 percent | 42 percent |
| 25 kHz | 40 us | 15 percent | 13 percent |
| 20 kHz | 50 us | 12 percent | 11 percent |

At 78 kHz the transistor spends half of every period switching off. Two consequences:

- **Heat.** While it turns off, the transistor carries the motor current with the battery
  voltage across it. A rough estimate of the energy per period, with 4 V and 1 A (hover) and
  the datasheet's rise and fall times:

      E = 1/2 x 4 V x 1 A x (2.24 + 0.33) us  =  5 microjoules

  | PWM | Switching loss at 1 A | Conduction loss at 1 A (26 milliohm) |
  | --- | --- | --- |
  | 78 kHz | 0.40 W | 0.03 W |
  | 25 kHz | 0.13 W | 0.03 W |
  | 20 kHz | 0.10 W | 0.03 W |

  At 78 kHz the switching loss is more than ten times the conduction loss, in a package the
  size of a grain of rice. At stall current (2.5 A assumed) multiply by 2.5. These are
  order-of-magnitude figures: the datasheet's times are for a 4.5 V drive from a test generator, and
  ours is 3.3 V from an ESP32 pin through 47 ohm. The ratio between the rows is what matters, and it is simply
  the ratio of the frequencies.
- **A bent duty curve.** The motor is on for longer than commanded by a fixed time each
  period. At 78 kHz a commanded 10 percent is closer to 50 percent; the curve from duty to
  thrust starts with a jump. At 20 kHz the jump is a tenth of the range.

The designer's change log says the same in fewer words: PWM lowered from 78 kHz to 25 kHz "to
reduce MOSFET stress" (K11), five days after the snapshot in the vendor's pack.

**Why 20 and not lower.** Below about 18 kHz the motors whine audibly. And a coreless motor
has little inductance: the lower the frequency, the larger the current ripple in the winding
and the more work for the 100 nF capacitor and the diode. The inductance of these motors is
not known `[measure]`, so 20 kHz, just above hearing, is the conservative choice. 80 MHz /
20 kHz = 4000 counts per period, so 10 bits fit with room for 11.

**How to check it.** With an oscilloscope: gate and drain of one channel at 20, 25 and 78 kHz,
propellers off; compare the fall time with the period. Without one: run one motor for 60 s at
hover duty at each frequency, battery unplugged afterwards, and touch the transistor. The
frequency is one line in `hardware/params.toml` (`pwm_hz`).

## The other parts of the channel

- **The diode** (Schottky, 1 A, 40 V) gives the motor current a path when the transistor
  opens. Without it the motor's inductance drives the drain far above the transistor's 20 V
  rating at every period. Reversed, it is a short across the battery through the transistor.
- **100 nF across the motor** absorbs the fast edges and brush noise.
- **LED and 1 k across the motor**: lights when the transistor conducts.
- **47 ohm in the gate line** limits the current the ESP32 pin has to deliver into the gate at
  each edge. Next to the 1.8 k inside the transistor it changes nothing about the timing.

## What kills these transistors

From the designer's fault list (K10): a motor lead shorted to ground or to the other lead, a
motor held still while driven (stall current for seconds), and a reversed diode. A dead
transistor is usually shorted: its motor runs at full power as soon as the battery is
connected, whatever the firmware does. That is one more reason the first battery connection
after any repair is made with the propellers off.

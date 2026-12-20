# 11. Measuring and tuning

**The gains in this repository are a starting point.** They were computed for a drone
described by guesses ([derivations/04-pid-design.md](derivations/04-pid-design.md)). This page
is how to replace the guesses by measurements, in order of value, and how to adjust the loop
when the rig says it is not right. None of it has been done.

The rule: **measure the model first, tune second.** Most "tuning problems" on a new airframe
are a wrong number in the model, and the model is one file.

## The loop of work

1. Measure something. Put it in `hardware/params.toml`; change its tag from `[measure]` to
   `[measured <date>]`.
2. `cd sim && uv run mini codegen && uv run mini design && uv run mini report`. The gains are
   recomputed; the margins and the simulated flights are printed.
3. `./scripts/verify.sh`. The tests fail if a margin drops under 45 degrees or 6 dB.
4. Flash. **Rig before free flight, every time a gain changes.**
5. Commit `params.toml`, the regenerated files and a line about what the rig showed.

## What to measure, most valuable first

### 1. Thrust: does it fly, and how much is left

A kitchen scale that reads 0.1 g. Tape one motor with its propeller **upside down** (blowing
upwards, pushing down) to a block on the scale, or mount the propeller inverted on a motor
held in a clamp above the scale so that it pushes on it. Keep fingers and face out of the
plane of the propeller; glasses on; the block must be heavy enough not to move.

Zero the scale. From the bench app's motor test, run that motor at 10, 15, 20, 25 and
30 percent (the bench limit) for two seconds each and read the grams. Multiply by 0.00981 for
newtons.

- Fit `f = f_max (a d + (1 - a) d^2)` through the points: two unknowns, five points.
  `max_thrust_n` and `thrust_linear_fraction`.
- The bench limit stops at 30 percent, so f_max is an extrapolation. It is still far better
  than the guess. The hover throttle from the first flights then checks it: hover duty is
  where four motors carry the weight.
- Expected with the guesses: about 1.3 g at 10 percent duty, 3.1 g at 20, 5.5 g at 30 (and
  35.7 g at full duty, which the bench never runs). If you read half of that, the drone will
  not lift.

### 2. Mass and balance

Weigh the drone ready to fly, and each part if you can. Balance it on a ruler edge along and
across: the balance point should be the board's centre. A battery pushed 5 mm to one side
makes a steady lean that the integrator has to carry.

### 3. The motor's time constant

On the rig, a small step on the roll stick, with telemetry recorded over USB
([08-tether-rig.md](08-tether-rig.md)). Compare the rise of the roll rate with the simulated
one (`uv run mini report`, "rig step"). Adjust `time_constant_s` until the simulated trace
lies on the measured one. This is the number the derivative gain is built from: too small a
value in the model gives too little damping on the real drone.

### 4. Sensor noise and vibration

Ten seconds of telemetry at rest, then with the motors at the rig throttle. If the
accelerometer's length leaves the 0.75 to 1.25 g band with the motors on, the estimator is
flying on the gyro alone ([derivations/03](derivations/03-attitude-estimator.md)): look for a
loose module, an unbalanced propeller, a motor not seated in its ring.

### 5. The battery under load

Voltage at rest and at hover. More than 0.5 V of sag: a weak cell
([12-troubleshooting.md](12-troubleshooting.md)).

## When the rig says the loop is wrong

Change **one** thing, by a factor of about 1.3, and repeat the same test. The run-time
parameters (set from a ground station while disarmed, forgotten at reboot, limited to between
a quarter and four times the designed value) are for trying; the lasting change goes through
`params.toml`.

| The rig shows | Likely | Try |
| --- | --- | --- |
| Slams into a stop at once | a sign: motor order, spin, propeller, sensor orientation | not tuning: [07](07-bench-bring-up.md) |
| Fast oscillation that grows (several per second) | rate gain too high for the real delay, or motors faster and stronger than modelled | lower `rate_crossover_rad_s` from 30 to 22; then find out why |
| Fast buzz, motors hiss, transistors warm | derivative amplifying noise | lower `derivative_filter_hz` from 40 to 25; check propeller balance |
| Slow swing, a second or more per cycle, that dies slowly | angle loop too fast for the rate loop, or integral too strong | raise `angle_bandwidth_ratio` from 5 to 7; then `integral_ratio` from 8 to 12 |
| Sluggish: slow to level, soft against a push | gain too low: motors weaker or inertia higher than modelled | measure thrust first; then raise the crossover to 38 |
| Levels, but leans a few degrees against a steady push for a long time | integral too weak | lower `integral_ratio` from 8 to 6 |
| Overshoots a step by a third or more | not enough damping: the motor is slower than modelled | raise `time_constant_s` (it sets the derivative) |
| Fine on the rig, wobbles in free flight near the ground | ground effect and its own wash | fly 30 cm higher before judging |

The four settings named here are the design's inputs: the crossover (how fast), the two
ratios (how the integral and the outer loop sit under it) and the motor's time constant. The
six gains follow from them. Typing a gain by hand into `params.toml` is not possible, on
purpose: the generated file is overwritten.

## Yaw

Cannot be tested on the rig. In free flight: if the drone turns slowly by itself, that is
gyro drift or unequal motors and the yaw integral should hold it; if it swings left and right
around a heading, lower `yaw_crossover_rad_s` from 8 to 5. Yaw has a tenth of roll's
authority ([derivations/01](derivations/01-quadrotor-dynamics.md)): it will always be the
soft axis.

## The PWM frequency

One line, `pwm_hz`. Reasons and how to compare 20, 25 and 78 kHz:
[derivations/07-mosfet-stage.md](derivations/07-mosfet-stage.md). The thrust curve must be
measured again after changing it: the transistor's slow turn-off bends the curve differently
at each frequency.

## When to stop

When rig tests 1 to 3 look like the simulated ones, the drone hovers hands-off for ten seconds
in still air, and a stick step does not ring. Then write the numbers down, tag the commit,
and fly.

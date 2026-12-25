# 4. The control loops

`sim/src/mini_sim/design.py` computes the gains from the model; this page is that file by hand.
The gains are **a starting point**: they are right for the numbers in `hardware/params.toml`,
most of which are guesses. What makes them usable is that they keep their stability margins
when those guesses are wrong by a lot. Numbers below are from `cd sim && uv run mini design`
on 2026-12-20.

## The cascade

    stick angle --> [ angle loop ] --> rate setpoint --> [ rate loop ] --> angular acceleration
                         ^                                    ^                    |
                    attitude estimate                      gyro                 x inertia
                                                                                   |
                                                                              torque --> mixer

- **Angle loop** (roll and pitch): proportional. Angle error times `angle_kp` is a rate.
- **Rate loop** (roll, pitch, yaw): PID on the gyro. Its output is an angular acceleration;
  multiplying by the inertia gives the torque the mixer gets. Working in acceleration means a
  change of inertia changes one multiplication, not the gains.
- **Yaw** has no angle loop: the stick commands a yaw rate.

## The plant the rate loop sees

From a commanded angular acceleration to the measured rate there are three things in the way:

    G(s) = exp(-s Td) / ( s (tau s + 1) )

- 1/s: acceleration integrates into rate;
- 1/(tau s + 1): the motors take tau = 50 ms `[measure]` to change thrust;
- exp(-s Td): Td = 6 ms of dead time: 3.9 ms in the gyro's own 92 Hz filter plus one 2 ms loop
  period, rounded up.

## Choosing the gains

A PID is `kp + ki/s + kd s`. Three choices:

1. **Cancel the motor lag with the derivative.** Set kd = kp tau. Then
   `kp + kd s = kp (tau s + 1)`, which cancels the motor's `1/(tau s + 1)`. What is left is an
   integrator and a delay, the easiest plant there is.
2. **Pick the crossover.** With the lag cancelled the loop gain is about kp / s, which is 1 at
   the frequency w = kp. So kp **is** the crossover frequency, in radians per second. We choose
   30 rad/s (about 5 Hz) for roll and pitch: fast enough to hold a 80 g drone, slow enough to
   sit well below the delay. The exact kp is solved numerically because the derivative has to
   be filtered (40 Hz) and the integral adds a little gain.
3. **Put the integral a factor of 8 below the crossover**: ki = kp x 30 / 8. It removes steady
   errors (a motor weaker than the others, an off-centre battery) without costing much phase.

| Gain | Value | From |
| --- | --- | --- |
| rate kp | 30.15 per second | crossover 30 rad/s |
| rate ki | 113.1 | kp x 30 / 8 |
| rate kd | 1.508 | kp x 0.050 |
| derivative filter | 40 Hz | |
| yaw kp, ki | 8.55, 8.55 | crossover 8 rad/s, no derivative |
| angle kp | 6.0 per second | 30 / 5: the outer loop five times slower than the inner |

## The margin, by hand

Phase margin is how much extra lag the loop tolerates at the crossover before it oscillates.
At w = 30 rad/s:

    the integrator                      -90   degrees
    the dead time: 30 x 0.006 rad       -10.3
    the PI term: -atan( (30/8) / 30 )    -7.1
    motor lag and derivative             about 0 (cancelled)
                                        ------
                                       -107.4      margin = 180 - 107.4 = 72.6 degrees

The program gets 72.4 (the derivative filter is not a perfect cancellation). Anything above 45
is comfortable.

## What if the guesses are wrong?

The same gains, against plants that differ from the model:

| Case | Crossover | Phase margin | Gain margin |
| --- | --- | --- | --- |
| rate loop, nominal | 30.0 rad/s | 72.4 deg | 15.7 dB |
| motors 50 percent slower (75 ms) | 22.3 | 63.7 | 18.9 |
| motors 50 percent faster (25 ms) | 52.7 | 77.1 | 10.7 |
| thrust 30 percent higher | 39.8 | 67.7 | 13.5 |
| thrust 30 percent lower | 20.1 | 74.9 | 18.8 |
| slower and 30 percent higher | 28.6 | 63.0 | 16.6 |
| angle loop, nominal | 7.4 | 56.9 | 14.4 |
| angle loop, thrust 30 percent lower | 7.5 | 48.7 | 11.6 |
| yaw loop, nominal | 8.0 | 58.3 | 25.5 |

The requirement in `params.toml` is 45 degrees and 6 dB in every case, and `sim/tests` fail if
any row drops under it. "Thrust 30 percent higher" also stands for "inertia 30 percent lower":
only the ratio matters. So the design survives the motor constant being off by half and the
thrust-to-inertia ratio by a third. It does not promise more than that, and the real numbers
may be further out. That is what the rig is for.

## Limits and the things that are not linear

- **Saturation.** The rate loop's output is limited to 200 rad/s^2 (yaw 15), under what the
  motors can give around hover (305 and 29,
  [01-quadrotor-dynamics.md](01-quadrotor-dynamics.md)).
- **Integrator wind-up.** When the output is at its limit, or the mixer reports it could not
  deliver, the integrator stops growing in that direction. Without this a drone held down on
  the bench winds its integrators to the stops and leaps when released.
- **Derivative on the measurement.** The D term acts on the gyro, not on the error, so a step
  on the stick does not produce a kick.
- **On the ground.** Armed with the throttle under 3 percent, the motors are off and the
  integrators are held at zero. What they learn with the throttle up and the feet still on the floor is thrown
  away at take-off, and the roll and pitch ones never learn more than 60.9 rad/s^2: [08-floor.md](08-floor.md).
- **Stick limits.** 25 degrees of tilt, 360 degrees per second, 180 for yaw.

## In simulation

`uv run mini report` flies the firmware's own core against the physics. With the nominal
model: a 10 degree roll step rises in 0.17 s, overshoots 11 percent and settles in 0.24 s;
hover holds within 0.6 degrees with sensor noise; the link-loss failsafe levels the drone and
puts it down at 0.8 m/s from half a metre ([08-floor.md](08-floor.md)); a tilt past 65 degrees cuts the motors 6 ms
after the limit is crossed. On the simulated rig, capped at 30 percent throttle, the step
overshoots 5 percent. `sim/tests` repeat these with the perturbed plants above.

A simulation proves the arithmetic and the logic. It does not prove the model.

## Changing gains

The six gains can be changed at run time while disarmed, between a quarter and four times the
designed value (`param_scale_min`, `param_scale_max`), and are lost at reboot. A value that
proves better on the rig goes back into `params.toml` through the crossover and ratio settings,
not by typing a gain: [../11-tuning.md](../11-tuning.md).

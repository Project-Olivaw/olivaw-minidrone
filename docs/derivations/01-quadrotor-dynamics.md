# 1. The drone as physics

What the simulator integrates (`sim/src/mini_sim/plant.py`) and where its numbers come from
(`sim/src/mini_sim/params.py`). **Every number on this page is computed from estimates**: the
masses and most lengths in `hardware/params.toml` are `[measure]`. Re-read them with
`cd sim && uv run mini design` after any change; the values printed here are from that command
on 2026-12-20.

## Frames and signs

Body frame: x forward (the antenna end of the DevKit), y left, z up, origin at the centre of the
board. World frame: z up. Right-hand rule on every axis:

- roll: about +x. Positive lifts the left side.
- pitch: about +y. Positive puts the nose **down**.
- yaw: about +z. Positive is counter-clockwise seen from above.

The attitude is a unit quaternion q that turns body vectors into world vectors.

## Forces

Each motor i sits at (x_i, y_i) = (+-h, +-h), with h = 42.2 mm (half the 84.4 mm motor square),
and pushes along body +z with thrust f_i. A propeller that turns counter-clockwise (spin
s_i = +1) pushes the body clockwise.

    F      = f_1 + f_2 + f_3 + f_4                    along body z
    tau_x  = sum( y_i f_i)                            roll
    tau_y  = sum(-x_i f_i)                            pitch
    tau_z  = sum(-s_i c f_i)                          yaw,  c = 8 mm [measure]

Why the signs: a force at +y (the left side) lifts the left side, which is positive roll. A
force at +x (the nose) lifts the nose, which is negative pitch.

    m dv/dt   = q (0, 0, F) q*  -  m g z_world  -  k_v v
    I dw/dt   = tau  -  w x (I w)  -  k_w w
    dq/dt     = 1/2  q (0, w)

The drag terms k_v, k_w are guesses that only matter in free flight.

## A motor is not instant

The firmware commands a duty d between 0 and 1. Thrust follows it with a lag and a curve:

    f_static(d) = f_max ( a d + (1 - a) d^2 )         a = 0.3 [measure], f_max = 0.35 N [measure]
    df/dt       = ( f_static(d) - f ) / tau           tau = 50 ms [measure]

The quadratic part is physics (thrust goes with the square of propeller speed, and speed goes
roughly with voltage); the linear part is a fitting freedom. The firmware inverts the curve so
that the controller can ask for newtons:

    u = f / f_max        d = ( -a + sqrt(a^2 + 4 (1 - a) u) ) / ( 2 (1 - a) )

All three numbers come from a thrust stand ([../11-tuning.md](../11-tuning.md)). Until then
the design has to survive them being wrong, and the tests check exactly that
([04-pid-design.md](04-pid-design.md)).

## Mass

| Part | Each | Count | Total |
| --- | --- | --- | --- |
| Soldered board | 16.0 g | 1 | 16.0 g |
| DevKit | 9.6 g | 1 | 9.6 g |
| Battery | 20.0 g | 1 | 20.0 g |
| Motor + mount and ring + propeller | 5.0 + 1.5 + 0.8 = 7.3 g | 4 | 29.2 g |
| Printed bumper | 8.0 g | 1 | 8.0 g |
| **All-up** | | | **82.8 g** (74.8 g without the bumper) |

The designer gives about 80 g with battery, which is the only outside check on this table.

## Does it hover?

    weight          = 0.0828 x 9.807            = 0.812 N
    thrust needed   = 0.812 / 4                 = 0.203 N per motor
    share of f_max  = 0.203 / 0.35              = 0.58
    duty            = (-0.3 + sqrt(0.09 + 4 x 0.7 x 0.58)) / 1.4 = 0.72
    thrust / weight = 1.4 / 0.812               = 1.72

So with the guessed 0.35 N per motor the drone hovers at 72 percent duty and has little to
spare. A thrust-to-weight ratio of 1.7 flies, gently. If the real motors give less than about
0.25 N each the bumper has to come off; under 0.21 N it does not leave the ground. This is the
single most valuable number to measure.

## Inertia

A sum of simple shapes about the centre (`Params.inertia_kg_m2`):

- the square core of the board as a plate, the four arms as rods from the core corner to the
  motor;
- four point masses of 7.3 g at the motors: 4 x 0.0073 x 0.0422^2 = 5.2e-5 kg m^2 about x,
  which is **two thirds of the total**. The motors dominate;
- the battery as a block under the board and the DevKit as a plate above it, each with its
  parallel-axis term;
- the bumper as four thin rings.

| Axis | With bumper | Without |
| --- | --- | --- |
| Ixx (roll) | 8.14e-5 kg m^2 | 6.08e-5 |
| Iyy (pitch) | 8.46e-5 | 6.39e-5 |
| Izz (yaw) | 1.62e-4 | 1.20e-4 |

## How hard can it turn?

The largest roll torque puts both left motors at full thrust and both right motors at zero:

    tau_x max = 2 x 0.35 x 0.0422 = 0.0295 N m      ->   363 rad/s^2

Around hover only the headroom is available. Each motor can go up by 0.35 - 0.203 = 0.147 N and
down by 0.203 N, so a pure roll torque is limited by the smaller:

    tau_x     = 4 x 0.0422 x 0.147 = 0.0248 N m     ->   305 rad/s^2

Yaw is weak, as on every quadrotor: it only has the reaction torque of the propellers.

    tau_z     = 4 x 0.008 x 0.147  = 0.0047 N m     ->    29 rad/s^2

That factor of ten between roll and yaw authority is why the mixer gives up yaw first when it
runs out of thrust ([02-mixer.md](02-mixer.md)), and why the yaw loop is designed four times
slower than the roll loop.

## The tether rig

On the rig (`hardware/cad/`, [../08-tether-rig.md](../08-tether-rig.md)) the drone is strapped
to a cradle that turns on two bearings about the body x axis, with stops at 35 degrees. One
equation is left:

    (Ixx + I_cradle) d2(phi)/dt2 = tau_x  -  k phi  -  friction

with I_cradle = 1.19e-5 kg m^2 from the CAD, a small pendulum term k because the centre of
mass hangs under the pivot, and bearing friction, both `[measure]`. Gravity does not help or
hurt much, the drone cannot fly away, and the roll loop can be proven at a capped throttle
before anything is free.

## What the simulator adds

A floor, gyro and accelerometer noise and bias, a centre of mass that can be put off-centre,
motors that differ from each other by a few percent, and the 2 ms sampling with the sensor's
filter delay. The firmware's own core (`firmware/mini-core`) flies in it, compiled for the
host: the same code that goes on the chip, minus the drivers.

# 2. The mixer

The controller asks for a total thrust F and three torques. The mixer turns them into four
motor thrusts, and decides what to give up when four motors cannot deliver all four requests.
Reference implementation: `sim/src/mini_sim/mixer.py`; the firmware uses the Olivaw drone
project's `drone-control` mixer and both are tested against the same file,
`fixtures/mixer.json`.

## The layout

Seen from above, x forward, y left. Spin: +1 counter-clockwise. `[measure]`: the corners and
the spins are the vendor's table and have to be proven on the bench (step E2 of the manual).

| Motor | Corner | x | y | Spin | Propeller |
| --- | --- | --- | --- | --- | --- |
| M1 | front right | +h | -h | +1 (counter-clockwise) | B |
| M2 | rear right | -h | -h | -1 (clockwise) | A |
| M3 | rear left | -h | +h | +1 | B |
| M4 | front left | +h | +h | -1 | A |

h = 42.2 mm. Diagonal partners turn the same way, neighbours turn opposite ways: that is what
lets the yaw torques cancel at hover.

## Forward

From [01-quadrotor-dynamics.md](01-quadrotor-dynamics.md), with c = 8 mm:

    [ F     ]   [  1    1    1    1 ] [ f1 ]
    [ tau_x ] = [ -h   -h   +h   +h ] [ f2 ]
    [ tau_y ]   [ -h   +h   +h   -h ] [ f3 ]
    [ tau_z ]   [ -c   +c   -c   +c ] [ f4 ]

Read a column to see what one motor does. M1, front right: lifts (+1), pushes the right side
up so rolls negative (-h), pushes the nose up so pitches negative (-h), and being
counter-clockwise turns the body clockwise (-c).

## Inverse

The four rows are orthogonal to each other (the dot product of any two is zero), so the inverse
is each row divided by its own squared length:

    f_i = F/4  +  tau_x y_i / (4 h^2)  +  tau_y (-x_i) / (4 h^2)  +  tau_z (-s_i) / (4 c)

In numbers, the thrust change per motor for one newton metre:

    roll:   1 / (4 x 0.0422) =  5.92 N per N m      signs (-, -, +, +)
    pitch:  5.92 N per N m                          signs (-, +, +, -)
    yaw:    1 / (4 x 0.008)  = 31.25 N per N m      signs (-, +, -, +)

The yaw number is five times the roll number: a yaw torque costs five times more thrust
difference than the same roll torque. Yaw is expensive.

## When there is not enough thrust

Each motor gives between 0 and f_max. Near the ground, at full throttle, or in a hard
correction, the ideal answer goes outside that range. Clipping each motor separately would
change all three torques at once and couple the axes, so the mixer gives things up in order of
how much they matter for staying upright:

1. **Roll and pitch first.** Compute their per-motor changes. If the spread (largest minus
   smallest) is more than f_max, scale both down together so that it fits. Direction is kept.
2. **Yaw gets what is left.** The room is f_max minus the roll and pitch spread. If the yaw
   changes need more, scale yaw down, to nothing if need be.
3. **Then the collective.** Put the mean thrust F/4 under the changes. If the highest motor
   would exceed f_max, lower the mean until it fits; if the lowest would go negative, raise it.
   The drone climbs or sinks a little rather than losing attitude control.
4. Report that it saturated, so the controller stops its integrators
   ([04-pid-design.md](04-pid-design.md)).

Heading can be wrong for a second. Attitude cannot.

## Worked example

Hover (F = 0.812 N, 0.203 N per motor) plus a roll torque of 0.01 N m and a yaw torque of
0.002 N m:

    roll changes: 0.01 x 5.92   = 0.0592 N     ->  (-0.059, -0.059, +0.059, +0.059)
    yaw changes:  0.002 x 31.25 = 0.0625 N     ->  (-0.063, +0.063, -0.063, +0.063)
    sum:                                           (-0.122, +0.003, -0.003, +0.122)
    motors:                                        ( 0.081,  0.206,  0.200,  0.325)  N

All inside 0 to 0.35 N: no saturation. Double both torques and M4 would need 0.446 N: yaw is
then scaled down first.

## What a wrong layout looks like

The mixer is the place where a wiring or a spin mistake turns into a crash, and the reason for
the bench pin check:

| Mistake | What happens at take-off |
| --- | --- |
| Two motor connectors swapped | the correction for a tilt pushes the wrong corner: flips at once |
| One propeller of the wrong kind (A on a B motor) | that corner blows upwards: tips over that corner |
| All four spins opposite to the table (propellers matched) | roll and pitch are fine, **yaw runs away**: the drone spins faster and faster |
| IMU turned 90 degrees | roll and pitch are exchanged: oscillates and flips |

One independent firmware for this board states the opposite spin table to the vendor's
(`docs/sources.md`, disagreement 7). If the bench shows that, change `spin` in the four
`[[motor]]` tables of `hardware/params.toml`, regenerate, and the mixer follows.

# Leaving the floor, and coming back to it

This drone does not know its height. In the first version of our firmware two things went wrong because of that.
Both were found by flying it in [olivaw-twin](https://github.com/Project-Olivaw/olivaw-twin), a simulator that runs
this firmware, before the kit was soldered. Every flight on this page is simulated.

The code is `drone-control/src/lift.rs`, shared with olivaw-drone. The reasoning and the equations, step by step,
are on that project's page
([05-floor.md](https://github.com/Project-Olivaw/olivaw-drone/blob/master/docs/derivations/05-floor.md)). Here are
the rules, this drone's numbers and what they do.

## Waiting on the floor with the throttle up

The feet hold the drone, so an error of the sensor cannot be corrected and the integrators add it up: 0.02 g of
offset makes 6 x 0.02 = 0.12 rad/s of wanted rate, and with k_i = 113 the integrator grows by 14 rad/s^2 every
second. At take-off all of it is still there, and the drone jumps sideways.

- To leave the floor, the throttle must go higher than it has been since the motors started. So at every new
  highest throttle the integrators are emptied, until 1.3 times the hover throttle. After that it has flown.
- Under 0.7 of the hover throttle (406 permille) they do not move. On the rig, with its cap of 300, they do: it
  cannot take off there, and the rig is where the integral is tried first.
- They never learn more than a centre of mass 4 mm off and two motors 10 percent too strong ask for:

```
lever  = 4.0 mm + 0.10 x 42.2 mm / 2 = 6.11 mm
torque = 0.0828 kg x 9.80665 m/s^2 x 6.11 mm = 4.96 mN m
limit  = 4.96e-3 / 8.14e-5 kg m^2 = 60.9 rad/s^2          (the output limit is 200)
```

| Five seconds on the floor with the throttle at | Largest tilt in the first 1.2 s of flight, before | Now |
| --- | --- | --- |
| 60 % of the hover throttle | 11 to 31 degrees | 1 to 3 |
| 80 % | 11 to 23 | 1 to 3 |
| 95 % | 11 to 18 | 1 to 3 |

## Coming down when nobody flies

The first version ramped the thrust to zero in 1.5 s, which is a fall from anything over knee height. Now:

1. **The hover throttle is measured in flight**: mean throttle over mean accelerometer reading along z, over two
   seconds. The sensor's own error is taken out on the floor before every flight, where it must read 1 g.
2. **A climb is braked**: 0.60 of the hover throttle until it sinks at 0.4 m/s, 1.5 s at most.
3. **The descent**: level, from 0.92 to 0.78 of the hover throttle in 3.5 s.
4. **The floor is felt** as a bump over 2 g, and the throttle goes to zero in 0.8 s. The same if nothing was felt.

It never gives more thrust than the pilot was giving, and with a throttle that cannot carry the drone only the last
step is left (tests `the_failsafe_never_gives_more_than_the_pilot_gave`,
`on_the_floor_or_on_the_rig_a_lost_link_stops_the_motors_at_once`).

| Link lost | Lands at, before | Now | Motors off after, before | Now |
| --- | --- | --- | --- | --- |
| hovering at 0.5 m | 1.7 m/s | 0.8 | 1.9 s | 2.5 s |
| at 1 m | 2.8 | 1.2 | 1.9 | 3.0 |
| at 2 m | 4.5 | 1.7 | 1.9 | 3.6 |
| at 3 m | 5.9 | 2.1 | 1.9 | 4.2 |
| at 5 m | 8.0 | 3.0 | 1.9 | 4.7 |
| climbing at 1.4 m/s, at 0.8 m | 8.1, after rising 3.5 m more | 1.8, after 1.7 m | 1.9 | 5.4 |

**The price: it comes down somewhere else.** Nothing on this drone measures where it goes. From a hover it lands 1
to 5 m from where the link was lost, before 1 to 3 m. Lost in the middle of a bank it goes 5 to 8 m. That is why
[09-first-flight.md](../09-first-flight.md) asks for five clear metres. A level calibration before flying makes the
drift smaller: it takes out the tilt that the sensor's offset causes.

## The battery, at rest and in use

A cell reads lower while it gives current. One limit of 3.5 V for both let a cell at 3.61 V (at rest) take off.

| Limit | When | Value |
| --- | --- | --- |
| `arm_v` | at rest | 3.75 V: no arming under it. 3.2 (critical) + 0.4 (sag of a hover) + 0.15 to fly on |
| `low_v` | in the air | 3.35 V: the warning, land soon |
| `critical_v` | in the air, for 1 s | 3.2 V: the descent above. No reading at all counts as this |

The sag is 4.6 A through an assumed 0.08 ohm, `[measure]`: read the app at rest and in a hover
([../11-tuning.md](../11-tuning.md), section 5) and correct `arm_v`.

## What only the real drone can say

Whether the vibration of a hover stays well under 2 g on the accelerometer, or the descent ends early. Whether its
mean stays right with the motors running. The sag. The rig shows the first two, before anything flies.

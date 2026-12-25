# 8. The tether rig: our firmware on one axis

**Our firmware does not fly free before it has passed this page.**

The rig is a printed stand. The drone is strapped to a cradle that turns on two bearings about
the drone's roll axis and hits stops at 35 degrees. It can roll and do nothing else. With the
throttle capped at 30 percent of full thrust, about half of what hover needs, the propellers
give enough torque to prove the control loop and not enough to lift anything. If the loop is unstable, the drone slaps a stop and you press
STOP.

Not printed or assembled yet. The parts are designed and checked for collisions in CAD
(`hardware/cad/CAD_REPORT.md`): through its whole travel nothing touches, and every propeller
disc turns clear of the rig, the strap and the DevKit **in the model**. The model's drone is
built from estimated dimensions. Check the clearances by hand before anything spins.

## Build it

Printed parts and print settings: [`hardware/cad/CAD_REPORT.md`](../hardware/cad/CAD_REPORT.md).
Hardware: two 623 bearings, seven M3 heat-set inserts, M3 screws (four of 8 mm, two of 12 mm,
one of 16 mm), a hook-and-loop strap ([`hardware/bom.md`](../hardware/bom.md), section 5).
Assembly: the manual's chapter G, four steps with pictures.

1. Print `fit_test` first. It has a bearing seat, an insert hole and a motor clip: if those
   three fit, the rest will.
2. Uprights: press a bearing into each, melt the inserts in.
3. Cradle: inserts, the TPU pad, the ballast screw underneath.
4. Base, uprights, cradle: the cradle's axle screws go through the bearings.
5. **Clamp the base to the table.** A rig that walks off the table is worse than no rig.

## Mount the drone

Propellers off for the mounting. Battery in its bracket, lead reachable. The drone sits on the
pad with its nose along the axle; the strap passes over the board and under the cradle (manual,
step G4). It must not press on a part, a wire or the DevKit, and no propeller disc may reach
it. Tug the drone: it must not shift.

- Turn the cradle by hand to both stops. Nothing may touch: propeller tips (fit one propeller
  loosely and turn it by hand at each corner), wires, the USB plug if it is in.
- Let go at 20 degrees with the motors off. It should swing back and settle near level within
  a few swings. If it hangs to one side, move the battery or turn the ballast screw. Count the
  swings: that is the rig's friction, an open point.

Then propellers on, for the first time under our firmware. Check A and B positions against
the bench report. Glasses on. Stand to the side, out of the plane of the propellers.

## The tests

Phone app in tethered mode (the default: it asks the drone to cap the throttle at 30 percent).
Battery fresh. Each test: arm, throttle to the cap, observe, STOP.

| # | Test | Pass | In the simulator |
| --- | --- | --- | --- |
| 1 | Arm, throttle slowly up to the cap, hands off | the cradle comes level and stays, without buzzing or swinging | holds within 0.8 degrees |
| 2 | Push one side down gently with a pencil (eraser end), let go | returns to level, at most one small overshoot, in under a second | a tap of 3.5 degrees recovers in 0.6 s |
| 3 | Roll stick to one side and back | the cradle follows to about the commanded angle and returns; no ringing | a 10 degree step rises in 0.18 s, overshoots 5 percent |
| 4 | Hold test 1 for a minute | no growing oscillation; the transistors are not hot afterwards (battery out, then touch) | |
| 5 | STOP at the cap | motors off at once | |
| 6 | Wi-Fi off on the phone at the cap | ramps down and disarms within a second and a half | off after 1.2 s |
| 7 | Battery down to "low" | the app warns; arming is refused | |

**Fail at once, STOP, and go to [11-tuning.md](11-tuning.md)** if: the cradle slams from stop
to stop (a sign error or far too much gain), it swings wider and wider (too much gain or more
delay than modelled), it buzzes audibly at rest (derivative noise), or it leans steadily
against one stop (a motor far weaker than the others, or a propeller on the wrong way).

Slamming into a stop on the first arm almost always means a sign: a motor on the wrong corner,
a spin table that does not match the propellers, or the sensor's orientation. Go back to
[07-bench-bring-up.md](07-bench-bring-up.md) before changing any gain.

## What the rig does not prove

- **Pitch and yaw.** Only roll is free. Pitch uses the same gains and the same code, and the
  drone is nearly symmetric; turn the drone 90 degrees on the cradle if the strap allows it
  and repeat tests 1 to 3 on the pitch axis `[measure]`. Yaw cannot be tested here.
- **Thrust.** Whether four motors lift 83 g is the thrust stand's question
  ([11-tuning.md](11-tuning.md)) and the stock firmware's flight.
- **The estimator in translation.** On the rig the drone does not accelerate sideways.
- **Hover throttle.** The model says 58 percent of full thrust; the rig runs at 30.

So the first free flight is still a first flight: low, short, over something soft
([09-first-flight.md](09-first-flight.md)).

## Record

The phone app shows the numbers live. For traces, connect the desktop app **over USB** with a
thin, slack cable taped to the cradle near the axle (check it at both stops): serial telemetry
is a separate stream at 25 Hz, the desktop app records it to CSV, and it cannot arm or fly.
Do not put a second ground station on the drone's Wi-Fi: telemetry over Wi-Fi goes to one
station only, and the phone must be that one ([protocol.md](protocol.md)). Save each CSV with
the date and what was changed.

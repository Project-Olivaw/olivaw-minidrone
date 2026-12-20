# 3. Knowing which way is up

The drone has a gyro and an accelerometer and nothing else. The estimator turns their readings
into an attitude, 500 times a second. It is a Mahony filter, from the Olivaw drone project's
`drone-control` crate, unchanged; this page says what it does and what this board's lack of a
magnetometer costs.

## Two sensors, two flaws

**The gyro** measures how fast the drone turns. Integrate it and you have the attitude, and it
is smooth and fast. But every gyro has a bias: it reports a small rotation when there is none
(up to 2 degrees per second assumed here before calibration, `[measure]`). Integrated, a bias
of 0.1 degrees per second is 6 degrees of error after a minute.

**The accelerometer** measures specific force. At rest that is 1 g straight up, so it tells
where "up" is without any drift. But in the air it measures thrust and vibration too, and it
is noisy: during a manoeuvre it lies.

So: follow the gyro from moment to moment, and let the accelerometer pull the estimate back
slowly, only when it looks trustworthy.

## The filter

State: the attitude quaternion q and a bias estimate b. Each step, with gyro w, accelerometer a
(in g) and time step dt:

    1.  up_est = where the estimate says "up" is, in body axes  =  q* (0, 0, 1) q
    2.  if | |a| - 1 | < 0.25:           (the accelerometer sees close to 1 g: trust it)
            e = (a / |a|)  x  up_est     (small rotation that would line them up)
            b = b + ki e dt
        else:
            e = 0
    3.  w_used = w + b + kp e
    4.  q = q * exp( w_used dt / 2 )     then normalise

The cross product e is the axis and, for small errors, the angle between measured and estimated
"up". Feeding kp e into the rate makes the estimate rotate towards the measurement; the
integral learns whatever constant rate is needed to keep them together, which is the gyro bias.

## The numbers

| Parameter | Value | Meaning |
| --- | --- | --- |
| kp | 0.4 per second | an attitude error decays with time constant 1 / kp = 2.5 s |
| ki | 0.05 per second squared | the bias is learnt over tens of seconds |
| trust band | 0.25 g | the accelerometer is ignored when it reads under 0.75 g or over 1.25 g |
| step | 2 ms | the control loop |

Why 2.5 s: short enough that an error from take-off is gone before it matters, long enough that
a half-second burst of thrust or vibration hardly moves the estimate. During a 10 degree roll
step in the simulator the estimate is off by about 4 degrees after 1.5 s of sustained
manoeuvre (`estimate_drift_after_1s5_deg` in `uv run mini report`): the price of trusting the
accelerometer while the drone accelerates sideways. A lower kp reduces that and lengthens the
recovery.

## Start-up

- **Gyro bias.** At boot the firmware averages the gyro for 1.5 s and refuses to finish if the
  drone moved (the spread of the samples is checked). The result is subtracted from every
  sample. That removes most of the bias before the filter ever has to learn it. The drone must
  be still when it powers on; it does not need to be level.
- **First attitude.** The first trustworthy accelerometer reading sets q directly, so the
  estimate does not have to swing round from "level" if the drone starts on a slope.
- **Level trim.** The accelerometer has its own offset, and the module is never soldered
  perfectly flat. On request (bench app, "level calibration"), with the drone on a level table,
  the firmware averages 1 s of accelerometer and stores the difference from (0, 0, 1) as a
  trim. A trim larger than 0.15 g is refused: the drone was not level, or the IMU orientation
  is wrong.

## What it cannot know

**Heading.** Gravity says nothing about rotation around the vertical. Yaw is the integral of
the gyro with nothing to correct it, so it drifts, slowly after calibration. The firmware
controls yaw **rate**, not heading: let go of the stick and the drone stops turning; it does
not return to where it pointed. This is the same on the stock firmware.

**Sideways acceleration.** A drone leaning into a steady wind, or accelerating, has a
specific force that is not straight up in the body, and the filter will slowly believe it. On
a drone this small indoors it is a small effect.

**A full six-position calibration.** The stock firmware's `ca` measures the accelerometer's
scale as well as its offset. We take one position. A scale error of a few percent changes the
trust band slightly and nothing else, because only the direction of the vector is used. If the
bench shows the level trim changing between flights, this is where to look.

## Compared with the stock firmware

The stock firmware applies the accelerometer **only while the motors are off**
([../reverse-engineering/03-stock-firmware.md](../reverse-engineering/03-stock-firmware.md)).
That is immune to vibration and thrust, and it means the level reference drifts for the whole
flight. Ours corrects in flight inside a trust band. Which is better on this airframe with
these motors depends on the vibration the accelerometer sees with the motors running, which is
`[measure]`: log telemetry on the rig at hover throttle and look at the accelerometer norm. If
it sits outside 0.75 to 1.25 g most of the time, the filter is already ignoring it and behaves
like the stock one.

## Tests

`drone-control` has unit tests for each property (the first reading seeds the attitude, an
error decays with time constant 1 / kp, the gyro alone is followed when the accelerometer is
not trusted, a constant bias is learnt). The simulator checks the whole chain: in
`uv run mini report` the hover scenario reports the largest estimate error against the true
attitude of the simulated body (0.6 degrees with the assumed noise).

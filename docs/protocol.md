# The wire protocol

Reverse engineered, designed and simulated. Not built yet. No byte of this has travelled over a
real radio or a real USB cable: it is exercised by host tests, the simulator and the simulated
drone in the desktop app.

One protocol for both links: Wi-Fi (flying, phone app) and USB serial (bench, desktop app).

| Where | What |
|---|---|
| `firmware/mini-proto` | the Rust crate: `no_std`, no esp dependency; the firmware and the desktop app use it by path |
| `app/src/features/link/logic/` | the same protocol in pure TypeScript |
| `sim/src/mini_sim/proto.py` | the same in Python; it writes the fixtures |
| `fixtures/proto.json` | 19 frames, byte for byte: all three implementations are tested against it |
| `fixtures/mixer.json` | motor mixing cases shared by the simulator and the firmware core |

## Frame

Every multi-byte value is little endian.

| Offset | Size | Field |
|---|---|---|
| 0 | 1 | magic `0xD8` |
| 1 | 1 | frame type |
| 2 | 2 | sequence number, u16, wraps |
| 4 | n | payload |
| 4 + n | 2 | CRC-16/CCITT-FALSE of bytes 0 .. 4 + n |

CRC-16/CCITT-FALSE: polynomial `0x1021`, initial value `0xFFFF`, no reflection, no final xor;
the check value of the ASCII text `123456789` is `0x29B1`. The longest frame is 64 bytes
(telemetry is 59).

**Sequence numbers.** A ground station numbers its commands as it likes; an Ack, Token or Param
answer repeats the number of the command it answers in its payload. The drone numbers
everything it sends from one counter shared by all reply types and both transports, starting at
1 after boot and wrapping at 65535. It may be used to notice lost frames. It must not be used to
reorder, and a drone that reboots starts again at 1: use `ms` in Telemetry and Status to tell a
late datagram from a reboot.

A receiver drops a frame with a wrong length for its type, a wrong magic, a wrong checksum, an
unknown type, a wrong key or an out-of-range enumeration, and counts it. It never answers a bad
frame.

## Transports

**Wi-Fi.** The drone is an access point: SSID `olivaw-mini-` followed by the last two bytes of
its MAC address in hex, WPA2 password `props-off-1st` (one place: `hardware/params.toml`
`[link]`; change it in your fork), address `192.168.4.1`, channel 6. One frame per UDP datagram,
to port **2392**. The drone answers every valid frame to its sender. Telemetry (50 Hz) goes to
whoever sent the last valid frame while the drone is disarmed; **while it is armed or in
failsafe, telemetry stays with the station it was already going to**, so a second ground station
cannot take the pilot's telemetry away with a ping. Commands are obeyed whoever sends them:
anybody on the network can stop the drone. A second station should not talk to a flying drone
except to stop it.

**USB serial.** UART0 through the DevKit's USB bridge, 115200 baud, 8N1. The firmware's text
log uses the same wire, so a frame is sent as

```
0x00  COBS(frame)  0x00
```

and the stream is cut at every zero byte: a piece that decodes to a frame with a good checksum
is a frame, anything else is log text. Text is also handed out at each newline, so a log line
does not wait for the next frame. Telemetry over serial is 25 Hz and is only sent while a serial
session is active (a valid frame arrived in the last 10 s).

COBS (consistent overhead byte stuffing) removes every zero from the data: each code byte says
how many bytes follow before the next zero that was removed. Worked examples:

| Data | Encoded |
|---|---|
| `11 00 22` | `02 11 02 22` |
| `00` | `01 01` |
| (empty) | `01` |

So the `ping` frame `d8 06 0b 00 5a c7` goes down the serial line as
`00 04 d8 06 0b 03 5a c7 00`. Each fixture has both forms: `hex` (the datagram) and
`serial_hex` (the bytes on the serial line).

## Commands (ground station to drone)

| Type | Name | Payload | Answer |
|---|---|---|---|
| `0x01` | Setpoint | `throttle_permille` u16 (0..1000), `roll_cdeg` i16, `pitch_cdeg` i16, `yaw_rate_ddps` i16 | none |
| `0x02` | Arm | key u16 = `0xA55A` | Ack |
| `0x03` | Stop | none | Ack |
| `0x04` | MotorTest | `motor` u8 (0..3), `duty_permille` u16, `duration_ms` u16, `token` u16 | Ack |
| `0x05` | ThrottleCap | `permille` u16 (0..1000) | Ack |
| `0x06` | Ping | none | Ack |
| `0x07` | PropsOff | key u16 = `0x0FF5`, `confirmed` u8 (0 or 1) | `confirmed` = 1 and accepted: Token. Otherwise Ack |
| `0x08` | Calibrate | `what` u8: 1 gyro, 2 level | Ack, when the calibration ends |
| `0x09` | GetInfo | none | Info |
| `0x0A` | SetParam | `id` u8, `value` f32 | Param, or Ack with the reason |
| `0x0B` | GetParam | `id` u8 | Param |

Units and signs: roll in hundredths of a degree, left side up positive (the drone moves right);
pitch in hundredths of a degree, nose down positive (the drone moves forward); yaw rate in
tenths of a degree per second, counter-clockwise seen from above positive. Angles are limited to
25 degrees and the yaw rate to 180 degrees per second by the drone, whatever is sent.

Motor numbers: 0 = M1 front right, 1 = M2 rear right, 2 = M3 rear left, 3 = M4 front left.

Parameter ids: 0 `rate_kp`, 1 `rate_ki`, 2 `rate_kd`, 3 `angle_kp`, 4 `yaw_kp`, 5 `yaw_ki`,
6 `accel_trim_x`, 7 `accel_trim_y`, 8 `accel_trim_z`. Gains can be set only while disarmed and
only between 0.25 and 4 times their designed value; they live in RAM and are lost at reset
(the designed values are generated from `hardware/params.toml`). Trims are in g.

## Replies (drone to ground station)

| Type | Name | Payload |
|---|---|---|
| `0x81` | Telemetry | 53 bytes, below |
| `0x82` | Ack | `command_type` u8, `command_seq` u16, `code` u8 |
| `0x83` | Info | `proto` u8 (2), `fw` 3 x u8, `board` u8 (0 real, 255 simulated), `who_am_i` u8, `motor_test_max_permille` u16, `motor_test_max_ms` u16, `loop_hz` u16 |
| `0x84` | Param | `id` u8, `value` f32, `min` f32, `max` f32 |
| `0x85` | Token | `command_seq` u16 (the PropsOff it answers), `token` u16 (never 0) |
| `0x86` | Status | `ms` u32, `ticks` u32, `test_motor` u8 (0..3, or 255 = none), `test_left_ms` u16 |

A Status frame follows every Telemetry frame. `ticks` counts control ticks since boot (it wraps)
on the same clock as `ms`, so any two Status frames give the **measured mean loop rate**,
`(ticks_b - ticks_a) * 1000 / (ms_b - ms_a)`, even when frames between them were lost.
`test_motor` and `test_left_ms` say which motor a running test drives and how long it has left.

Telemetry payload (offsets inside the payload):

| Offset | Type | Field |
|---|---|---|
| 0 | u32 | `ms`: milliseconds since boot |
| 4 | u8 | `state`: 0 calibrating, 1 disarmed, 2 armed, 3 failsafe, 4 motor test |
| 5 | u8 | `reason` the motors last stopped: 0 boot, 1 command, 2 link loss, 3 tilt, 4 IMU fault, 5 battery |
| 6 | u8 | `flags`, below |
| 7 | 3 x i16 | `rpy_cdeg`: roll, pitch, yaw, hundredths of a degree |
| 13 | 3 x i16 | `gyro_ddps`: body rates after bias removal, tenths of a degree per second |
| 19 | 3 x i16 | `accel_mg`: specific force in the body frame, thousandths of g |
| 25 | 3 x i16 | `raw_gyro`: chip counts, chip axes |
| 31 | 3 x i16 | `raw_accel`: chip counts, chip axes |
| 37 | 4 x u16 | `duty_permille`: M1..M4 |
| 45 | u16 | `vbat_mv`: battery, millivolt; 0 = not measured |
| 47 | u16 | `throttle_cap_permille` |
| 49 | u16 | `loop_us`: how long the last control tick took |
| 51 | u16 | `period_us`: the longest gap between two ticks since the previous telemetry frame |

Flags: bit 0 a motor is saturated, bit 1 the link is alive (setpoints are arriving), bit 2 the
IMU answers, bit 3 battery low, bit 4 some ground station holds a propellers-off token (not
necessarily yours: only the Token you were given counts), bit 5 gyro calibrated, bit 6
level calibrated, bit 7 a battery is present.

Ack codes: 0 ok, 1 calibrating, 2 throttle high, 3 not level, 4 moving, 5 IMU fault, 6 battery
low, 7 no setpoint, 8 busy, 9 bad value, 10 propellers not confirmed off, 11 armed.

## Behaviour the frames rely on

These are tests in `firmware/mini-core/tests/` (`safety.rs`, `stop.rs`, `bench.rs`,
`session.rs`), not intentions.

- The drone boots disarmed with every motor off.
- **Stop always works**: from any state, at once. **Every Stop frame is answered with its own
  Ack `ok`**, in every state (calibrating, disarmed, armed, failsafe, motor test, IMU dead, no
  battery), never refused, rate-limited or coalesced: a ground station may repeat Stop until it
  sees the Ack (`tests/stop.rs`).
- **Only setpoints are the heartbeat.** With no valid setpoint for 400 ms while armed the drone
  goes to failsafe: it levels itself, comes down on a little less than its hover throttle for up to 5 s (until it
  feels the floor), ramps the thrust to zero over 0.8 s and disarms. With a throttle that cannot carry it (under
  406 permille) only the ramp is left. It never gives more thrust than the last setpoint asked for. A ping does not
  keep it alive ([derivation](derivations/08-floor.md)).
- Arm is refused unless: the IMU answers, the gyro is calibrated, a battery is present and not
  low (USB power alone reads as no battery: `battery_low`), setpoints are arriving, the throttle
  is under 5 percent, the drone is level within 10 degrees and still. Arming clears the
  "propellers are off" confirmation.
- **MotorTest** is for the bench: refused with `armed` when armed, `busy` in failsafe,
  `props_not_confirmed` unless it carries the token in force (below), and
  `bad_value` for a motor over 3, a duty over 300 permille or a duration of 0. The duration is
  clipped to 3000 ms. One motor at a time: a new test replaces the running one.
- **The propellers-off confirmation belongs to the ground station that gave it.** An accepted
  PropsOff with `confirmed` = 1 is answered with a Token frame, sent only to that sender; a
  MotorTest must carry that token. Each accepted confirmation replaces the token before it, so
  a second ground station has to confirm for itself, and then the first one has to confirm
  again: one person at a time vouches for the propellers. The token dies 10 s after the last
  valid frame, on arming, on PropsOff with `confirmed` = 0, and at reset. Zero is never a token.
  The token is a session marker, not a secret.
- Calibrate is accepted only while disarmed. Its Ack arrives when the calibration ends: `ok`,
  `moving` (the drone was not still) or `not_level` (the level trim would be over 0.15 g).
- Armed and tilted more than 65 degrees from level: motors off at once, `reason` tilt. The IMU
  silent for 5 control ticks (10 ms): motors off, `reason` IMU fault.
- Battery: under 2.5 V nothing is taken as connected (`vbat_mv` = 0, flag bit 7
  clear). Under 3.75 V while not flying: flag bit 3, and Arm is refused. While armed or in failsafe, flag bit 3
  means under 3.35 V: land. Under 3.2 V, or no reading, for 1 s while armed: the failsafe, `reason` battery.
- ThrottleCap limits the collective throttle the drone will use; the phone app sets 300 permille
  until free flight is turned on.

The desktop app has no code path that sends Arm or Setpoint. The phone app has none that sends
MotorTest.

## Fixtures

`fixtures/proto.json` is a list of cases:

```json
{"name": "motor_test_token", "kind": "command", "hex": "d8041300029600e803175ac827",
 "serial_hex": "0004d8041303029607e803175ac82700",
 "fields": {"seq": 19, "motor": 2, "duty_permille": 150, "duration_ms": 1000, "token": 23063}}
```

`kind` is `command`, `reply`, or `legacy_command`: a layout of an older protocol version that
decoders still accept and encoders no longer produce (assert decode only).

Regenerate with `cd sim && uv run mini fixtures`. The checks that read it:
`firmware/mini-proto/tests/fixtures.rs`, `firmware/mini-core/tests/fixtures.rs`,
`desktop/tests/fixtures.rs`, `app/src/features/link/logic/fixtures.test.ts`,
`sim/tests/test_contracts.py`.

## Changing the protocol

Change `sim/src/mini_sim/proto.py` and `firmware/mini-proto` together, regenerate the fixtures,
then make the TypeScript module pass. Bump `proto` in Info when a frame's layout changes.

## Versions

A client that reads another `proto` in Info than the one it was written for must not arm and
must not run a motor test; it may show telemetry and it may always send Stop.

**2** (this document). Three changes to the wire; everything else is byte-identical to version 1.

1. **MotorTest (`0x04`)**: the payload grew from 5 to 7 bytes, `token` u16 appended. The 5 byte
   layout still decodes (as token 0) and is always answered `props_not_confirmed`. Fixtures:
   `motor_test` keeps its version 1 bytes and became `legacy_command`; `motor_test_token` is new.
2. **PropsOff (`0x07`)**: the frame is unchanged; an accepted `confirmed` = 1 is now answered
   with the new **Token (`0x85`)** frame instead of Ack `ok`. Fixture `token`.
3. **Status (`0x86`)** is new and follows every Telemetry frame. Fixtures `status`,
   `status_idle`. A version 1 client can ignore it.

Telemetry, Ack, Info (apart from the value of `proto`), Param and every other command did not
change. The `info` fixture still shows `proto` = 1: its bytes were left alone on purpose.

**1.** The first version.

/** What stands between the pilot and arming, in words, before they hold the button. */
import { PROTO_VERSION } from '../../link/logic/commands';
import { FLAG, type Info, type Telemetry } from '../../link/logic/replies';

/** Why the drone would refuse to arm right now, read from telemetry. Empty: it should accept. */
export function armBlockers(t: Telemetry | null, armLevelDeg: number): string[] {
  if (!t) return ['No telemetry yet'];
  const out: string[] = [];
  if (t.state === 'calibrating') out.push('Calibrating: keep it still');
  if (t.state === 'failsafe') out.push('Failsafe: the drone is coming down');
  if (t.state === 'motor_test') out.push('A motor test is running');
  if (!(t.flags & FLAG.imuOk)) out.push('The IMU does not answer');
  if (!(t.flags & FLAG.gyroCalibrated)) out.push('Gyro not calibrated');
  if (!(t.flags & FLAG.batteryPresent)) out.push('No battery');
  else if (t.flags & FLAG.batteryLow) out.push('Battery low');
  const [roll, pitch] = t.rpyCdeg;
  if (Math.abs(roll) > armLevelDeg * 100 || Math.abs(pitch) > armLevelDeg * 100)
    out.push('Not level');
  return out;
}

/**
 * What the app itself waits for before it asks: a drone that speaks this protocol version,
 * and the throttle cap it asked for confirmed by telemetry. `wantedCapPermille` null: no cap.
 */
export function appBlockers(
  info: Info | null,
  t: Telemetry | null,
  wantedCapPermille: number | null,
): string[] {
  const out: string[] = [];
  if (!info) out.push('Waiting for the firmware version');
  else if (info.proto !== PROTO_VERSION)
    out.push(`Firmware speaks protocol ${info.proto}, this app speaks ${PROTO_VERSION}`);
  if (t && wantedCapPermille !== null && t.throttleCapPermille !== wantedCapPermille)
    out.push('Waiting for the drone to accept the throttle cap');
  return out;
}

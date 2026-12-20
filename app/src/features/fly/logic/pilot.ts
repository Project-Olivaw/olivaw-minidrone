/**
 * The phone's side of the conversation, as a pure state machine: bytes in, bytes out, time
 * passed in. The store drives it from a timer and a socket; the tests drive it by hand.
 *
 * What it guarantees:
 * - `stop()` is never gated and goes out three times (UDP may drop one).
 * - Setpoints go out at a steady rate while connected, because they are the drone's link
 *   heartbeat. Unless the drone says it is armed, their throttle is zero whatever the stick says.
 * - Arming is only requested with the throttle stick down and fresh telemetry.
 */
import { COMMAND_TYPE, encodeCommand, type Command } from '../../link/logic/commands';
import {
  decodeReply,
  FLAG,
  type AckCode,
  type Info,
  type Telemetry,
} from '../../link/logic/replies';
import type { Setpoint } from './sticks';

export interface PilotConfig {
  setpointHz: number;
  /** No telemetry for this long: the link is lost. */
  linkTimeoutMs: number;
  /** Arm is refused locally above this throttle. */
  armThrottlePermille: number;
  /** Telemetry frames the drone sends per second, to turn a count into a quality. */
  telemetryHz: number;
}

export type LinkState = 'waiting' | 'live' | 'lost';
export type ArmRefusal = 'no_link' | 'throttle_high' | 'not_ready';

export interface Answer {
  what: string;
  code: AckCode;
  atMs: number;
}

const QUALITY_WINDOW_MS = 1000;
const NAMES: Record<number, string> = Object.fromEntries(
  Object.entries(COMMAND_TYPE).map(([name, type]) => [type, name]),
);

export class Pilot {
  telemetry: Telemetry | null = null;
  info: Info | null = null;
  /** The newest answers first, at most eight. */
  answers: Answer[] = [];
  badFrames = 0;

  private seq = 0;
  private outbox: Uint8Array[] = [];
  private lastTelemetryMs: number | null = null;
  private arrivals: number[] = [];
  private nextSetpointMs = 0;
  private lastInfoAskMs = -Infinity;
  private wantedCap: number | null = null;
  private lastCapAskMs = -Infinity;

  constructor(private readonly config: PilotConfig) {}

  private push(command: Command): void {
    this.outbox.push(encodeCommand(this.seq, command));
    this.seq = (this.seq + 1) & 0xffff;
  }

  /** Frames to send now, oldest first. Empties the queue. */
  take(): Uint8Array[] {
    const out = this.outbox;
    this.outbox = [];
    return out;
  }

  link(nowMs: number): LinkState {
    if (this.lastTelemetryMs === null) return 'waiting';
    return nowMs - this.lastTelemetryMs > this.config.linkTimeoutMs ? 'lost' : 'live';
  }

  /** Share of the expected telemetry that arrived in the last second, 0..1. */
  quality(nowMs: number): number {
    const from = nowMs - QUALITY_WINDOW_MS;
    this.arrivals = this.arrivals.filter((t) => t > from);
    return Math.min(
      1,
      this.arrivals.length / ((this.config.telemetryHz * QUALITY_WINDOW_MS) / 1000),
    );
  }

  armed(): boolean {
    return this.telemetry?.state === 'armed';
  }

  /** Motors off. Always allowed, whatever the link looks like. */
  stop(): void {
    for (let i = 0; i < 3; i++) this.push({ type: 'stop' });
  }

  /** Ask the drone to arm, or say why this app will not even ask. */
  arm(nowMs: number, stick: Setpoint): ArmRefusal | null {
    if (this.link(nowMs) !== 'live') return 'no_link';
    if (stick.throttlePermille > this.config.armThrottlePermille) return 'throttle_high';
    if (this.telemetry?.state !== 'disarmed') return 'not_ready';
    this.push({ type: 'arm' });
    return null;
  }

  /** The throttle ceiling the drone should enforce. Repeated until telemetry shows it. */
  setThrottleCap(permille: number): void {
    const cap = Math.max(0, Math.min(1000, Math.round(permille)));
    if (cap === this.wantedCap) return;
    this.wantedCap = cap;
    this.lastCapAskMs = -Infinity;
  }

  calibrate(what: 1 | 2): void {
    this.push({ type: 'calibrate', what });
  }

  /** Call at least as often as the setpoint rate. */
  tick(nowMs: number, stick: Setpoint): void {
    if (nowMs >= this.nextSetpointMs) {
      this.nextSetpointMs = nowMs + 1000 / this.config.setpointHz;
      const flying = this.armed() && this.link(nowMs) === 'live';
      this.push({
        type: 'setpoint',
        throttlePermille: flying ? stick.throttlePermille : 0,
        rollCdeg: stick.rollCdeg,
        pitchCdeg: stick.pitchCdeg,
        yawRateDdps: flying ? stick.yawRateDdps : 0,
      });
    }
    if (this.info === null && nowMs - this.lastInfoAskMs >= 1000) {
      this.lastInfoAskMs = nowMs;
      this.push({ type: 'getInfo' });
    }
    const cap = this.wantedCap;
    if (
      cap !== null &&
      this.telemetry !== null &&
      this.telemetry.throttleCapPermille !== cap &&
      nowMs - this.lastCapAskMs >= 500
    ) {
      this.lastCapAskMs = nowMs;
      this.push({ type: 'throttleCap', permille: cap });
    }
  }

  /** One datagram from the drone. */
  onDatagram(nowMs: number, bytes: Uint8Array): void {
    const got = decodeReply(bytes);
    if (!got.ok) {
      this.badFrames += 1;
      return;
    }
    const reply = got.reply;
    switch (reply.type) {
      case 'telemetry':
        this.telemetry = reply;
        this.lastTelemetryMs = nowMs;
        this.arrivals.push(nowMs);
        break;
      case 'info':
        this.info = reply;
        break;
      case 'ack': {
        const what = NAMES[reply.commandType] ?? `0x${reply.commandType.toString(16)}`;
        // setpoints and pings are not answered one by one; anything else is worth showing
        this.answers = [{ what, code: reply.code, atMs: nowMs }, ...this.answers].slice(0, 8);
        break;
      }
      case 'param':
        break;
    }
  }
}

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

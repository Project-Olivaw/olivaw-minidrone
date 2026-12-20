/**
 * The phone's side of the conversation, as a pure state machine: bytes in, bytes out, time
 * passed in. The store drives it from a timer and a socket; the tests drive it by hand.
 *
 * What it guarantees (each one is a test in `pilot.test.ts`):
 * - `stop()` is never gated. It goes out three times at once and then again every
 *   `stopRepeatMs` until the drone acknowledges one of them (UDP may drop any of them).
 * - Setpoints go out at a fixed rate while connected, because they are the drone's link
 *   heartbeat (`docs/protocol.md`: a ping does not keep it alive).
 * - Their throttle and yaw are zero unless the drone says it is armed, telemetry is fresh, no
 *   stop is waiting for its answer, and the throttle stick has been at the bottom since the
 *   last time any of those was false. A raised stick never starts the motors by itself.
 * - Arming is only requested with the throttle stick down, fresh telemetry and no stop pending.
 */
import { COMMAND_TYPE, encodeCommand, type Command } from '../../link/logic/commands';
import {
  decodeReply,
  FLAG,
  type AckCode,
  type Info,
  type Telemetry,
} from '../../link/logic/replies';
import { Latency } from './latency';
import { LoopRate } from './loopRate';
import { FixedRate } from './scheduler';
import type { Setpoint } from './sticks';

export interface PilotConfig {
  setpointHz: number;
  /** No telemetry for this long: the link is lost. */
  linkTimeoutMs: number;
  /** Arm is refused locally above this throttle. */
  armThrottlePermille: number;
  /** Telemetry frames the drone sends per second, to turn a count into a quality. */
  telemetryHz: number;
  /** An unanswered stop is sent again this often. */
  stopRepeatMs: number;
  /** Pings per second, for the latency figure only. */
  pingHz: number;
}

export type LinkState = 'waiting' | 'live' | 'lost';
export type ArmRefusal = 'no_link' | 'throttle_high' | 'not_ready' | 'stopping';

export interface Answer {
  what: string;
  code: AckCode;
  atMs: number;
}

const QUALITY_WINDOW_MS = 1000;
/** A telemetry frame this much older than the newest one is a late datagram, not a reboot. */
const REORDER_WINDOW_MS = 2000;
const LATENCY_STALE_MS = 2000;
/** How many stop sequence numbers are remembered while waiting for the answer. */
const STOP_SEQS = 64;
const NAMES: Record<number, string> = Object.fromEntries(
  Object.entries(COMMAND_TYPE).map(([name, type]) => [type, name]),
);

export class Pilot {
  telemetry: Telemetry | null = null;
  info: Info | null = null;
  /** The newest answers first, at most eight. */
  answers: Answer[] = [];
  badFrames = 0;
  /** Telemetry that arrived after a newer frame and was dropped. */
  lateFrames = 0;

  private seq = 0;
  private outbox: Uint8Array[] = [];
  private lastTelemetryMs: number | null = null;
  private arrivals: number[] = [];
  private readonly setpoints: FixedRate;
  private readonly stops: FixedRate;
  private readonly pings: FixedRate;
  private readonly latency = new Latency(LATENCY_STALE_MS);
  /** Sequence numbers of the stops still waiting for an answer. Empty: nothing pending. */
  private stopSeqs: number[] = [];
  private throttleOpen = false;
  private readonly loop = new LoopRate();
  private lastInfoAskMs = -Infinity;
  private wantedCap: number | null = null;
  private lastCapAskMs = -Infinity;

  constructor(private readonly config: PilotConfig) {
    this.setpoints = new FixedRate(1000 / config.setpointHz);
    this.stops = new FixedRate(config.stopRepeatMs);
    this.pings = new FixedRate(1000 / config.pingHz);
  }

  private push(command: Command): number {
    const seq = this.seq;
    this.outbox.push(encodeCommand(seq, command));
    this.seq = (this.seq + 1) & 0xffff;
    return seq;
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

  /** Round trip to the drone and back, milliseconds, or null when pings are not answered. */
  latencyMs(nowMs: number): number | null {
    return this.latency.ms(nowMs);
  }

  /** The drone's measured mean control loop rate, Hz, or null before it is known. */
  loopHz(): number | null {
    return this.loop.hz();
  }

  /** True from `stop()` until the drone acknowledges it. */
  stopPending(): boolean {
    return this.stopSeqs.length > 0;
  }

  /** True while the stick asks for throttle that is being held back until it is lowered. */
  throttleHeld(stick: Setpoint): boolean {
    return (
      this.armed() && !this.throttleOpen && stick.throttlePermille > this.config.armThrottlePermille
    );
  }

  private pushStop(): void {
    this.stopSeqs = [...this.stopSeqs, this.push({ type: 'stop' })].slice(-STOP_SEQS);
  }

  /** Motors off. Always allowed, whatever the link looks like. Repeated until acknowledged. */
  stop(): void {
    this.throttleOpen = false;
    for (let i = 0; i < 3; i++) this.pushStop();
    this.stops.reset();
  }

  /** Ask the drone to arm, or say why this app will not even ask. */
  arm(nowMs: number, stick: Setpoint): ArmRefusal | null {
    if (this.stopPending()) return 'stopping';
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
    // the stop first: if this tick sends anything, the stop is the first datagram out
    if (this.stopPending() && this.stops.due(nowMs)) this.pushStop();

    const flying = this.armed() && this.link(nowMs) === 'live' && !this.stopPending();
    if (!flying) this.throttleOpen = false;
    else if (stick.throttlePermille <= this.config.armThrottlePermille) this.throttleOpen = true;
    if (this.setpoints.due(nowMs)) {
      const go = flying && this.throttleOpen;
      this.push({
        type: 'setpoint',
        throttlePermille: go ? stick.throttlePermille : 0,
        rollCdeg: stick.rollCdeg,
        pitchCdeg: stick.pitchCdeg,
        yawRateDdps: go ? stick.yawRateDdps : 0,
      });
    }
    if (this.pings.due(nowMs)) this.latency.pinged(this.push({ type: 'ping' }), nowMs);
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
      case 'telemetry': {
        // UDP may deliver out of order: a frame from before the newest one is not news
        const behindMs = this.telemetry ? this.telemetry.ms - reply.ms : 0;
        if (behindMs > 0 && behindMs <= REORDER_WINDOW_MS) {
          this.lateFrames += 1;
          break;
        }
        this.telemetry = reply;
        this.lastTelemetryMs = nowMs;
        this.arrivals.push(nowMs);
        break;
      }
      case 'info':
        this.info = reply;
        break;
      case 'ack': {
        if (reply.commandType === COMMAND_TYPE.ping) {
          // a ping's answer is only a time measurement, not something to show
          this.latency.answered(reply.commandSeq, nowMs);
          break;
        }
        if (reply.commandType === COMMAND_TYPE.stop) {
          // only an ok to a stop that is still waiting counts; answers to its copies are noise
          if (reply.code !== 'ok' || !this.stopSeqs.includes(reply.commandSeq)) break;
          this.stopSeqs = [];
        }
        const what = NAMES[reply.commandType] ?? `0x${reply.commandType.toString(16)}`;
        this.answers = [{ what, code: reply.code, atMs: nowMs }, ...this.answers].slice(0, 8);
        break;
      }
      case 'status':
        this.loop.add(reply);
        break;
      case 'param':
      case 'token': // the phone app never confirms "propellers off": it has no motor test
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

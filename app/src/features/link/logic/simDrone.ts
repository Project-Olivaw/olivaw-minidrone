/**
 * A tiny simulated drone, so the whole app can be exercised with no hardware.
 *
 * It speaks the real protocol (bytes in, bytes out) and follows the behaviour section of
 * `docs/protocol.md`: boots disarmed, stop always works, only setpoints are the heartbeat,
 * the arming checks, the failsafe. It is NOT the flight controller: the attitude simply
 * follows the setpoint with a lag, there is no thrust, no drift and no noise. Info reports
 * `board` 255, the protocol's value for a simulated drone.
 *
 * Numbers the protocol document does not give are simulator choices, marked "sim only".
 */
import { decodeCommand } from './commandDecode';
import { PARAM_IDS, type Command, type ParamId } from './commands';
import { FLAG, NO_MOTOR, type AckCode, type DroneState, type Reason } from './replies';
import { encodeReply, type ReplyBody } from './replyEncode';

export interface SimConfig {
  telemetryHz: number;
  linkTimeoutMs: number;
  armThrottlePermille: number;
  armLevelDeg: number;
  maxAngleDeg: number;
  maxYawRateDps: number;
  batteryArmMv: number;
  batteryLowMv: number;
  batteryCriticalMv: number;
  batteryPresentMv: number;
  batteryCriticalHoldMs: number;
  /** Under this throttle the drone cannot be flying: the failsafe is only the ramp. */
  liftGatePermille: number;
  failsafeDescentMs: number;
  failsafeRampMs: number;
  sessionTimeoutMs: number;
  tiltLimitDeg: number;
}

const DESCENT_SHARE = 0.85; // sim only: the real one goes from 0.92 to 0.78 of the hover throttle
const MOTOR_TEST_MAX_PERMILLE = 300; // docs/protocol.md
const MOTOR_TEST_MAX_MS = 3000; // docs/protocol.md
const CALIBRATION_MS = 1500; // sim only
const SAG_MV = 250; // sim only: voltage drop at full throttle
const LAG_S = 0.12; // sim only: how fast the attitude follows the setpoint

type Inner = 'disarmed' | 'armed' | 'failsafe' | 'motor_test';
interface Heard {
  throttle: number;
  rollDeg: number;
  pitchDeg: number;
  yawDps: number;
  atMs: number;
}

export class SimDrone {
  /** Resting cell voltage, millivolt. 0: no battery (USB power only). */
  batteryMv = 4000;
  badFrames = 0;

  private bootMs: number | null = null;
  private inner: Inner = 'disarmed';
  private reason: Reason = 'boot';
  private calibratedAtMs = CALIBRATION_MS;
  private calibration: { seq: number; typeByte: number } | null = null;
  private heard: Heard | null = null;
  private cap = 1000;
  /** The propellers-off token in force; zero when nobody holds one. */
  private token = 0;
  private tokensIssued = 0;
  private lastFrameMs = 0;
  /** Telemetry goes to whoever sent the last valid frame: nobody, until one arrives. */
  private peer = false;
  private failsafe = { fromMs: 0, throttle: 0 };
  private test = { motor: 0, duty: 0, untilMs: 0 };
  private criticalSinceMs: number | null = null;
  private rpy: [number, number, number] = [0, 0, 0];
  private throttle = 0;
  private replySeq = 0;
  private nextTelemetryMs = 0;
  private params = new Map<ParamId, number>();

  constructor(private readonly config: SimConfig) {}

  private since(nowMs: number): number {
    this.bootMs ??= nowMs;
    return nowMs - this.bootMs;
  }

  private reply(body: ReplyBody): Uint8Array {
    this.replySeq = (this.replySeq + 1) & 0xffff;
    return encodeReply(this.replySeq, body);
  }

  /** Knock it over: the tilt limit stops the motors. */
  tip(): void {
    this.rpy[0] = 85;
  }

  state(ms: number): DroneState {
    return this.inner === 'disarmed' && ms < this.calibratedAtMs ? 'calibrating' : this.inner;
  }

  private linkAlive(ms: number): boolean {
    return this.heard !== null && ms - this.heard.atMs <= this.config.linkTimeoutMs;
  }

  private measuredMv(): number {
    const mv = Math.round(this.batteryMv - (SAG_MV * this.throttle) / 1000);
    return mv < this.config.batteryPresentMv ? 0 : mv;
  }

  private disarm(reason: Reason): void {
    this.inner = 'disarmed';
    this.reason = reason;
    this.throttle = 0;
  }

  private tryArm(ms: number): AckCode {
    const c = this.config;
    if (this.inner !== 'disarmed') return 'busy';
    if (ms < this.calibratedAtMs) return 'calibrating';
    if (this.measuredMv() < c.batteryArmMv) return 'battery_low';
    if (!this.heard || !this.linkAlive(ms)) return 'no_setpoint';
    if (this.heard.throttle > c.armThrottlePermille) return 'throttle_high';
    if (Math.max(Math.abs(this.rpy[0]), Math.abs(this.rpy[1])) > c.armLevelDeg) return 'not_level';
    this.inner = 'armed';
    this.criticalSinceMs = null;
    this.token = 0;
    return 'ok';
  }

  private busy(): AckCode | null {
    if (this.inner === 'armed' || this.inner === 'failsafe') return 'armed';
    return this.inner === 'motor_test' ? 'busy' : null;
  }

  /** The answer to a command: an ack code, a whole reply, or nothing. */
  private apply(ms: number, seq: number, typeByte: number, c: Command): AckCode | ReplyBody | null {
    switch (c.type) {
      case 'setpoint': {
        const angle = (cdeg: number) =>
          Math.max(-this.config.maxAngleDeg, Math.min(this.config.maxAngleDeg, cdeg / 100));
        const rate = this.config.maxYawRateDps;
        this.heard = {
          throttle: Math.min(1000, c.throttlePermille),
          rollDeg: angle(c.rollCdeg),
          pitchDeg: angle(c.pitchCdeg),
          yawDps: Math.max(-rate, Math.min(rate, c.yawRateDdps / 10)),
          atMs: ms,
        };
        return null;
      }
      case 'stop':
        if (this.inner !== 'disarmed') this.disarm('command');
        return 'ok';
      case 'arm':
        return this.tryArm(ms);
      case 'ping':
        return 'ok';
      case 'throttleCap':
        if (c.permille > 1000) return 'bad_value';
        this.cap = c.permille;
        return 'ok';
      case 'propsOff':
        if (c.confirmed && (this.inner === 'armed' || this.inner === 'failsafe')) return 'armed';
        if (!c.confirmed) {
          this.token = 0;
          if (this.inner === 'motor_test') this.inner = 'disarmed';
          return 'ok';
        }
        // an accepted confirmation is answered with a new token, which replaces the last one
        this.tokensIssued += 1;
        this.token = (this.tokensIssued * 0x9e37 + ms) & 0xffff || 1;
        return { type: 'token', commandSeq: seq, token: this.token };
      case 'motorTest':
        if (this.inner === 'armed') return 'armed';
        if (this.inner === 'failsafe') return 'busy';
        if (this.token === 0 || c.token !== this.token) return 'props_not_confirmed';
        if (c.motor > 3 || c.durationMs === 0 || c.dutyPermille > MOTOR_TEST_MAX_PERMILLE)
          return 'bad_value';
        this.test = {
          motor: c.motor,
          duty: c.dutyPermille,
          untilMs: ms + Math.min(c.durationMs, MOTOR_TEST_MAX_MS),
        };
        this.inner = 'motor_test';
        return 'ok';
      case 'calibrate': {
        const refusal = this.busy();
        if (refusal) return refusal;
        this.calibratedAtMs = ms + CALIBRATION_MS;
        this.calibration = { seq, typeByte }; // answered when the calibration ends
        return null;
      }
      case 'getInfo':
        return {
          type: 'info',
          proto: 2,
          fw: [0, 0, 0],
          board: 255,
          whoAmI: 0,
          motorTestMaxPermille: MOTOR_TEST_MAX_PERMILLE,
          motorTestMaxMs: MOTOR_TEST_MAX_MS,
          loopHz: 500,
        };
      case 'getParam':
        return this.param(c.id);
      case 'setParam': {
        const refusal = this.busy();
        if (refusal) return refusal;
        const { min, max } = this.param(c.id);
        if (!(c.value >= min && c.value <= max)) return 'bad_value';
        this.params.set(c.id, c.value);
        return this.param(c.id);
      }
    }
  }

  /** Sim only: every gain is 1 (the protocol's 0.25 to 4 times range), every trim 0. */
  private param(id: ParamId): Extract<ReplyBody, { type: 'param' }> {
    const gain = PARAM_IDS.indexOf(id) < 6;
    const value = this.params.get(id) ?? (gain ? 1 : 0);
    return { type: 'param', id, value, min: gain ? 0.25 : -0.15, max: gain ? 4 : 0.15 };
  }

  /** One datagram from the phone. Returns the datagrams to send back now. */
  receive(nowMs: number, bytes: Uint8Array): Uint8Array[] {
    const ms = this.since(nowMs);
    const got = decodeCommand(bytes);
    if (!got.ok) {
      this.badFrames += 1; // a bad frame is counted and never answered
      return [];
    }
    this.lastFrameMs = ms;
    this.peer = true;
    const answer = this.apply(ms, got.seq, got.typeByte, got.command);
    if (answer === null) return [];
    if (typeof answer !== 'string') return [this.reply(answer)];
    return [
      this.reply({ type: 'ack', commandType: got.typeByte, commandSeq: got.seq, code: answer }),
    ];
  }

  /** One telemetry period of the state machine and the pretend physics. */
  private advance(ms: number, dtS: number): void {
    if (ms - this.lastFrameMs > this.config.sessionTimeoutMs) {
      this.token = 0;
      if (this.inner === 'motor_test') this.inner = 'disarmed';
    }
    if (this.inner === 'armed') {
      const mv = this.measuredMv();
      const critical = mv < this.config.batteryCriticalMv; // no reading is no battery
      this.criticalSinceMs = critical ? (this.criticalSinceMs ?? ms) : null;
      const flat =
        this.criticalSinceMs !== null &&
        ms - this.criticalSinceMs >= this.config.batteryCriticalHoldMs;
      if (!this.linkAlive(ms) || flat) {
        this.inner = 'failsafe';
        this.reason = this.linkAlive(ms) ? 'battery' : 'link_loss';
        this.failsafe = { fromMs: ms, throttle: this.throttle };
      } else {
        this.throttle = Math.min(this.heard?.throttle ?? 0, this.cap);
      }
    }
    if (this.inner === 'failsafe') {
      const { failsafeDescentMs, failsafeRampMs, liftGatePermille } = this.config;
      const flying = this.failsafe.throttle >= liftGatePermille;
      const into = ms - this.failsafe.fromMs - (flying ? failsafeDescentMs : 0);
      const from = this.failsafe.throttle * (flying ? DESCENT_SHARE : 1);
      if (into >= failsafeRampMs) this.inner = 'disarmed'; // the reason was set on the way in
      const left = Math.min(1, Math.max(0, 1 - into / failsafeRampMs));
      this.throttle = Math.round(from * left);
    }
    if (this.inner === 'motor_test' && ms >= this.test.untilMs) this.inner = 'disarmed';
    const flying = this.inner === 'armed' || this.inner === 'failsafe';
    if (flying && Math.max(Math.abs(this.rpy[0]), Math.abs(this.rpy[1])) > this.config.tiltLimitDeg)
      this.disarm('tilt');
    if (!flying) this.throttle = 0;

    const follow = this.inner === 'armed' && this.throttle > 0 ? this.heard : null;
    const k = dtS / (LAG_S + dtS);
    this.rpy[0] += ((follow?.rollDeg ?? 0) - this.rpy[0]) * k;
    this.rpy[1] += ((follow?.pitchDeg ?? 0) - this.rpy[1]) * k;
    this.rpy[2] = ((((this.rpy[2] + (follow?.yawDps ?? 0) * dtS + 180) % 360) + 360) % 360) - 180;
  }

  private telemetry(ms: number): ReplyBody {
    const mv = this.measuredMv();
    const inUse = this.inner === 'armed' || this.inner === 'failsafe';
    const low = inUse ? this.config.batteryLowMv : this.config.batteryArmMv;
    const flags =
      FLAG.imuOk |
      FLAG.levelCalibrated |
      (ms >= this.calibratedAtMs ? FLAG.gyroCalibrated : 0) |
      (this.linkAlive(ms) ? FLAG.link : 0) |
      (mv > 0 ? FLAG.batteryPresent : 0) |
      (mv > 0 && mv < low ? FLAG.batteryLow : 0) |
      (this.token !== 0 ? FLAG.propsOff : 0);
    const duty: [number, number, number, number] = [0, 0, 0, 0];
    if (this.inner === 'motor_test') duty[this.test.motor] = this.test.duty;
    else duty.fill(this.throttle);
    const cdeg = (deg: number) => Math.round(deg * 100);
    return {
      type: 'telemetry',
      ms,
      state: this.state(ms),
      reason: this.reason,
      flags,
      rpyCdeg: [cdeg(this.rpy[0]), cdeg(this.rpy[1]), cdeg(this.rpy[2])],
      gyroDdps: [0, 0, 0],
      accelMg: [0, 0, 1000],
      rawGyro: [0, 0, 0],
      rawAccel: [0, 0, 0],
      dutyPermille: duty,
      vbatMv: mv,
      throttleCapPermille: this.cap,
      loopUs: 400,
      periodUs: 2000,
    };
  }

  /** Advance to `nowMs`. Returns the telemetry (and late answers) due since the last call. */
  step(nowMs: number): Uint8Array[] {
    const ms = this.since(nowMs);
    const period = 1000 / this.config.telemetryHz;
    if (ms - this.nextTelemetryMs > 1000) this.nextTelemetryMs = ms; // a stall: no burst
    const out: Uint8Array[] = [];
    while (this.nextTelemetryMs <= ms) {
      const at = this.nextTelemetryMs;
      this.advance(at, period / 1000);
      if (this.calibration && at >= this.calibratedAtMs) {
        const { seq, typeByte } = this.calibration;
        this.calibration = null;
        out.push(this.reply({ type: 'ack', commandType: typeByte, commandSeq: seq, code: 'ok' }));
      }
      if (this.peer) {
        out.push(this.reply(this.telemetry(at)));
        // protocol 2: a Status frame follows every telemetry frame
        const testing = this.inner === 'motor_test';
        out.push(
          this.reply({
            type: 'status',
            ms: at,
            ticks: Math.round(at / 2), // sim only: a 500 Hz loop that never misses
            testMotor: testing ? this.test.motor : NO_MOTOR,
            testLeftMs: testing ? Math.max(0, this.test.untilMs - at) : 0,
          }),
        );
      }
      this.nextTelemetryMs += period;
    }
    return out;
  }
}

import { describe, expect, it } from 'vitest';

import { DRONE } from '../../../drone/params.generated';
import { COMMAND_TYPE, encodeCommand, type Command } from './commands';
import { decodeReply, FLAG, type Ack, type Reply, type Telemetry } from './replies';
import { SimDrone } from './simDrone';

/** A drone on a bench clock: send commands, run time, read what came back. */
class Bench {
  drone = new SimDrone(DRONE);
  now = 0;
  seq = 0;
  replies: Reply[] = [];

  private take(frames: Uint8Array[]): Reply[] {
    const got = frames.map((f) => {
      const d = decodeReply(f);
      if (!d.ok) throw new Error(`the simulated drone sent a bad frame: ${d.error}`);
      return d.reply;
    });
    this.replies.push(...got);
    return got;
  }

  send(command: Command): Reply | undefined {
    return this.take(this.drone.receive(this.now, encodeCommand(this.seq++, command)))[0];
  }

  ack(command: Command): string {
    const reply = this.send(command);
    return reply?.type === 'ack' ? reply.code : `no ack (${reply?.type})`;
  }

  /** Run for `ms`, sending this setpoint at 50 Hz (or nothing). */
  run(ms: number, throttlePermille: number | null = 0, rollCdeg = 0): void {
    const end = this.now + ms;
    while (this.now < end) {
      if (throttlePermille !== null && this.now % 20 === 0)
        this.send({ type: 'setpoint', throttlePermille, rollCdeg, pitchCdeg: 0, yawRateDdps: 0 });
      this.now += 10;
      this.take(this.drone.step(this.now));
    }
  }

  /** Confirm the propellers are off and return the token the drone answers with. */
  token(): number {
    const reply = this.send({ type: 'propsOff', confirmed: true });
    if (reply?.type !== 'token') throw new Error(`no token (${reply?.type})`);
    return reply.token;
  }

  get last(): Telemetry {
    const t = this.replies.filter((r): r is Telemetry => r.type === 'telemetry').at(-1);
    if (!t) throw new Error('no telemetry yet');
    return t;
  }

  /** Calibrated, heartbeat running, armed. */
  armed(): this {
    this.run(2000);
    expect(this.ack({ type: 'arm' })).toBe('ok');
    this.run(40);
    expect(this.last.state).toBe('armed');
    return this;
  }
}

describe('simulated drone', () => {
  it('says nothing until someone talks to it, then sends telemetry at 50 Hz', () => {
    const b = new Bench();
    b.run(1000, null);
    expect(b.replies).toHaveLength(0);
    b.send({ type: 'ping' });
    b.replies = [];
    b.run(1000, null);
    expect(b.replies.filter((r) => r.type === 'telemetry')).toHaveLength(50);
    // protocol 2: a Status frame follows every telemetry frame
    expect(b.replies.map((r) => r.type).slice(0, 4)).toEqual([
      'telemetry',
      'status',
      'telemetry',
      'status',
    ]);
  });

  it('boots disarmed with every motor off, calibrating first', () => {
    const b = new Bench();
    b.run(100);
    expect(b.last.state).toBe('calibrating');
    expect(b.last.reason).toBe('boot');
    expect(b.last.dutyPermille).toEqual([0, 0, 0, 0]);
    expect(b.ack({ type: 'arm' })).toBe('calibrating');
    b.run(2000);
    expect(b.last.state).toBe('disarmed');
    expect(b.last.flags & FLAG.gyroCalibrated).toBeTruthy();
    expect(b.send({ type: 'getInfo' })).toMatchObject({ type: 'info', proto: 2, board: 255 });
  });

  it('refuses to arm for each reason the protocol lists', () => {
    const b = new Bench();
    b.run(2000, null);
    expect(b.ack({ type: 'arm' })).toBe('no_setpoint');
    b.run(100, 400);
    expect(b.ack({ type: 'arm' })).toBe('throttle_high');
    b.drone.batteryMv = 3400;
    b.run(100);
    expect(b.ack({ type: 'arm' })).toBe('battery_low');
    b.drone.batteryMv = 2400; // under 2.5 V nothing is connected: reported as 0
    b.run(100);
    expect(b.last.vbatMv).toBe(0);
    expect(b.ack({ type: 'arm' })).toBe('battery_low');
    b.drone.batteryMv = 4000;
    b.drone.tip();
    expect(b.ack({ type: 'arm' })).toBe('not_level');
    b.run(2000);
    expect(b.ack({ type: 'arm' })).toBe('ok');
    expect(b.ack({ type: 'arm' })).toBe('busy');
  });

  it('follows the sticks once armed, under the throttle cap', () => {
    const b = new Bench().armed();
    expect(b.ack({ type: 'throttleCap', permille: 1001 })).toBe('bad_value');
    expect(b.ack({ type: 'throttleCap', permille: 300 })).toBe('ok');
    b.run(1000, 800, 1500);
    expect(b.last.dutyPermille).toEqual([300, 300, 300, 300]);
    expect(b.last.throttleCapPermille).toBe(300);
    expect(b.last.rpyCdeg[0]).toBeGreaterThan(1400);
    expect(b.last.flags & FLAG.link).toBeTruthy();
    // angles are limited to 25 degrees by the drone, whatever is sent
    b.run(1500, 800, 9000);
    expect(b.last.rpyCdeg[0]).toBeLessThanOrEqual(2500);
  });

  it('stop always works: from every state, at once, answered ok', () => {
    const idle = new Bench();
    expect(idle.ack({ type: 'stop' })).toBe('ok');

    const flying = new Bench().armed();
    flying.run(500, 600);
    expect(flying.ack({ type: 'stop' })).toBe('ok');
    flying.run(20, 600);
    expect(flying.last.state).toBe('disarmed');
    expect(flying.last.reason).toBe('command');
    expect(flying.last.dutyPermille).toEqual([0, 0, 0, 0]);

    const failing = new Bench().armed();
    failing.run(500, 600);
    failing.run(600, null);
    expect(failing.last.state).toBe('failsafe');
    expect(failing.ack({ type: 'stop' })).toBe('ok');
    failing.run(20, null);
    expect(failing.last.state).toBe('disarmed');

    const testing = new Bench();
    testing.run(2000);
    const token = testing.token();
    expect(
      testing.ack({ type: 'motorTest', motor: 1, dutyPermille: 200, durationMs: 2000, token }),
    ).toBe('ok');
    testing.run(100);
    expect(testing.last.state).toBe('motor_test');
    expect(testing.last.dutyPermille).toEqual([0, 200, 0, 0]);
    expect(testing.replies.at(-1)).toMatchObject({ type: 'status', testMotor: 1 });
    expect(testing.ack({ type: 'stop' })).toBe('ok');
    testing.run(20);
    expect(testing.last.dutyPermille).toEqual([0, 0, 0, 0]);
  });

  it('only setpoints are the heartbeat: without them it comes down and disarms', () => {
    const b = new Bench().armed();
    b.run(500, 600);
    // pings keep coming, setpoints do not
    for (let i = 0; i < 30; i++) {
      b.send({ type: 'ping' });
      b.run(20, null);
    }
    expect(b.last.state).toBe('failsafe');
    expect(b.last.reason).toBe('link_loss');
    expect(b.last.dutyPermille[0]).toBeLessThan(600);
    expect(b.last.dutyPermille[0]).toBeGreaterThan(400); // a descent, not a fall
    b.run(DRONE.failsafeDescentMs + DRONE.failsafeRampMs, null);
    expect(b.last.state).toBe('disarmed');
    expect(b.last.reason).toBe('link_loss');
    expect(b.last.dutyPermille).toEqual([0, 0, 0, 0]);
    // setpoints coming back do not bring the motors back
    b.run(500, 600);
    expect(b.last.dutyPermille).toEqual([0, 0, 0, 0]);
  });

  it('a throttle that cannot fly stops within the ramp when the link is lost', () => {
    const b = new Bench().armed();
    b.run(500, 300);
    b.run(DRONE.linkTimeoutMs + DRONE.failsafeRampMs + 60, null);
    expect(b.last.state).toBe('disarmed');
    expect(b.last.reason).toBe('link_loss');
  });

  it('the battery is low at rest under what arming needs, in the air under the warning', () => {
    const b = new Bench();
    b.run(2000);
    b.drone.batteryMv = DRONE.batteryArmMv - 10;
    b.run(40);
    expect(b.last.flags & FLAG.batteryLow).toBeTruthy();
    expect(b.ack({ type: 'arm' })).toBe('battery_low');
    b.drone.batteryMv = 4000;
    b.run(40);
    expect(b.ack({ type: 'arm' })).toBe('ok');
    b.drone.batteryMv = DRONE.batteryArmMv - 10;
    b.run(40);
    expect(b.last.flags & FLAG.batteryLow).toBeFalsy();
  });

  it('a flat battery and a tumble both end the flight', () => {
    const flat = new Bench().armed();
    flat.drone.batteryMv = 3100;
    flat.run(1200, 300);
    expect(flat.last.state).toBe('failsafe');
    expect(flat.last.reason).toBe('battery');

    const tipped = new Bench().armed();
    tipped.run(300, 500);
    tipped.drone.tip();
    tipped.run(40, 500);
    expect(tipped.last.state).toBe('disarmed');
    expect(tipped.last.reason).toBe('tilt');
  });

  it('motor test is refused the way the protocol says', () => {
    const b = new Bench();
    b.run(2000);
    const bare: Command = {
      type: 'motorTest',
      motor: 0,
      dutyPermille: 150,
      durationMs: 500,
      token: 0,
    };
    expect(b.ack(bare)).toBe('props_not_confirmed');
    const old = b.token();
    const test = { ...bare, token: b.token() };
    // a new confirmation replaces the token given before; zero is never a token
    expect(test.token).not.toBe(old);
    expect(test.token).not.toBe(0);
    expect(b.ack({ ...bare, token: old })).toBe('props_not_confirmed');
    expect(b.ack({ ...test, motor: 4 })).toBe('bad_value');
    expect(b.ack({ ...test, dutyPermille: 301 })).toBe('bad_value');
    expect(b.ack({ ...test, durationMs: 0 })).toBe('bad_value');
    // arming clears the confirmation
    expect(b.ack({ type: 'arm' })).toBe('ok');
    expect(b.ack(test)).toBe('armed');
    expect(b.ack({ type: 'propsOff', confirmed: true })).toBe('armed');
    expect(b.ack({ type: 'stop' })).toBe('ok');
    expect(b.ack(test)).toBe('props_not_confirmed');
  });

  it('answers a calibration when it ends, and parameters at once', () => {
    const b = new Bench().armed();
    expect(b.ack({ type: 'calibrate', what: 1 })).toBe('armed');
    expect(b.ack({ type: 'setParam', id: 'rate_kp', value: 2 })).toBe('armed');
    b.send({ type: 'stop' });
    b.replies = [];
    expect(b.send({ type: 'calibrate', what: 1 })).toBeUndefined();
    b.run(1000);
    expect(b.last.state).toBe('calibrating');
    b.run(1000);
    const acks = b.replies.filter((r): r is Ack => r.type === 'ack');
    expect(acks).toHaveLength(1);
    expect(acks[0]).toMatchObject({ commandType: COMMAND_TYPE.calibrate, code: 'ok' });
    expect(b.last.state).toBe('disarmed');
    expect(b.send({ type: 'setParam', id: 'rate_kp', value: 2 })).toMatchObject({
      type: 'param',
      value: 2,
      min: 0.25,
      max: 4,
    });
    expect(b.ack({ type: 'setParam', id: 'rate_kp', value: 9 })).toBe('bad_value');
    expect(b.send({ type: 'getParam', id: 'rate_kp' })).toMatchObject({ value: 2 });
  });

  it('counts a damaged frame and never answers it', () => {
    const b = new Bench();
    const frame = encodeCommand(1, { type: 'stop' });
    frame[3] = (frame[3] ?? 0) ^ 0x10;
    expect(b.drone.receive(0, frame)).toEqual([]);
    expect(b.drone.badFrames).toBe(1);
  });
});

import { describe, expect, it } from 'vitest';

import { COMMAND_TYPE } from '../../link/logic/commands';
import { crc16 } from '../../link/logic/crc';
import { FLAG, type DroneState } from '../../link/logic/replies';
import { encodeReply } from '../../link/logic/replyEncode';
import { appBlockers, armBlockers } from './blockers';
import { Pilot } from './pilot';
import type { Setpoint } from './sticks';

const config = {
  setpointHz: 50,
  linkTimeoutMs: 400,
  armThrottlePermille: 50,
  telemetryHz: 50,
  stopRepeatMs: 40,
  pingHz: 2,
};
const idle: Setpoint = { throttlePermille: 0, rollCdeg: 0, pitchCdeg: 0, yawRateDdps: 0 };
const READY = FLAG.imuOk | FLAG.gyroCalibrated | FLAG.batteryPresent | FLAG.link;

/** A telemetry datagram the way the firmware lays it out. */
function telemetry(state: DroneState, flags = READY, cap = 1000, rollCdeg = 0, ms = 0): Uint8Array {
  const f = new Uint8Array(59);
  const v = new DataView(f.buffer);
  f[0] = 0xd8;
  f[1] = 0x81;
  v.setUint32(4, ms, true);
  v.setUint8(8, ['calibrating', 'disarmed', 'armed', 'failsafe', 'motor_test'].indexOf(state));
  v.setUint8(10, flags);
  v.setInt16(11, rollCdeg, true);
  v.setUint16(49, 3900, true);
  v.setUint16(51, cap, true);
  v.setUint16(57, crc16(f, 57), true);
  return f;
}

function ack(commandType: number, code: number, commandSeq = 0): Uint8Array {
  const f = new Uint8Array(10);
  f.set([0xd8, 0x82, 0, 0, commandType, commandSeq & 0xff, commandSeq >> 8, code]);
  new DataView(f.buffer).setUint16(8, crc16(f, 8), true);
  return f;
}

function info(proto = 2): Uint8Array {
  return encodeReply(1, {
    type: 'info',
    proto,
    fw: [0, 1, 0],
    board: 0,
    whoAmI: 0x70,
    motorTestMaxPermille: 300,
    motorTestMaxMs: 3000,
    loopHz: 500,
  });
}

const types = (frames: Uint8Array[]) => frames.map((f) => f[1]);
const seqOf = (f: Uint8Array) => new DataView(f.buffer, f.byteOffset).getUint16(2, true);
const only = (frames: Uint8Array[], type: number) => frames.filter((f) => f[1] === type);
/** Throttle and yaw rate of the last setpoint among these frames. */
function setpointOf(frames: Uint8Array[]): { throttle: number; yaw: number } {
  const f = only(frames, COMMAND_TYPE.setpoint).at(-1) as Uint8Array;
  const v = new DataView(f.buffer, f.byteOffset);
  return { throttle: v.getUint16(4, true), yaw: v.getInt16(10, true) };
}
const up: Setpoint = { throttlePermille: 700, rollCdeg: 100, pitchCdeg: 0, yawRateDdps: 300 };

/** A pilot whose drone reports armed, with the throttle gate opened by a lowered stick. */
function flying(): Pilot {
  const p = new Pilot(config);
  p.onDatagram(0, telemetry('armed'));
  p.tick(0, idle);
  p.take();
  return p;
}

describe('pilot', () => {
  it('stop goes out three times at once with no link at all', () => {
    const p = new Pilot(config);
    p.stop();
    expect(types(p.take())).toEqual([COMMAND_TYPE.stop, COMMAND_TYPE.stop, COMMAND_TYPE.stop]);
    expect(p.take()).toEqual([]);
    expect(p.stopPending()).toBe(true);
  });

  it('keeps sending stop until the drone acknowledges it, however long that takes', () => {
    const p = new Pilot(config);
    p.stop();
    p.take();
    let stops: Uint8Array[] = [];
    for (let t = 0; t < 10000; t += 10) {
      p.tick(t, idle);
      stops = stops.concat(only(p.take(), COMMAND_TYPE.stop));
    }
    // every 40 ms for ten seconds, and still going
    expect(stops.length).toBeGreaterThanOrEqual(249);
    expect(p.stopPending()).toBe(true);

    // an answer to something else, a refusal, and an ok for a stop nobody sent change nothing
    p.onDatagram(10000, ack(COMMAND_TYPE.arm, 0, seqOf(stops[0] as Uint8Array)));
    p.onDatagram(10000, ack(COMMAND_TYPE.stop, 8, seqOf(stops[0] as Uint8Array)));
    p.onDatagram(10000, ack(COMMAND_TYPE.stop, 0, 60000));
    expect(p.stopPending()).toBe(true);

    // the ok for any one of the copies ends it, and it is shown once
    p.onDatagram(10001, ack(COMMAND_TYPE.stop, 0, seqOf(stops.at(-1) as Uint8Array)));
    expect(p.stopPending()).toBe(false);
    p.onDatagram(10002, ack(COMMAND_TYPE.stop, 0, seqOf(stops.at(-2) as Uint8Array)));
    expect(p.answers.filter((a) => a.what === 'stop')).toHaveLength(1);
    for (let t = 10010; t < 11000; t += 10) p.tick(t, idle);
    expect(only(p.take(), COMMAND_TYPE.stop)).toHaveLength(0);
  });

  it('a stop is the first datagram of its tick and zeroes the throttle until answered', () => {
    const p = flying();
    p.tick(20, up);
    expect(setpointOf(p.take())).toEqual({ throttle: 700, yaw: 300 });
    p.stop();
    const stops = p.take();
    p.onDatagram(40, telemetry('armed', READY, 1000, 0, 40)); // the drone has not heard it yet
    p.tick(40, up);
    const sent = p.take();
    expect(sent[0]?.[1]).toBe(COMMAND_TYPE.stop);
    expect(setpointOf(sent)).toEqual({ throttle: 0, yaw: 0 });
    expect(p.arm(40, idle)).toBe('stopping');
    // acknowledged, and the drone still says armed for one more frame: the stick is up,
    // so nothing comes back until it has been lowered
    p.onDatagram(50, ack(COMMAND_TYPE.stop, 0, seqOf(stops[0] as Uint8Array)));
    p.tick(60, up);
    expect(setpointOf(p.take())).toEqual({ throttle: 0, yaw: 0 });
  });

  it('sends setpoints at the configured rate and asks who is there', () => {
    const p = new Pilot(config);
    for (let t = 0; t < 1000; t += 5) p.tick(t, idle);
    const sent = types(p.take());
    expect(sent.filter((t) => t === COMMAND_TYPE.setpoint)).toHaveLength(50);
    expect(sent.filter((t) => t === COMMAND_TYPE.getInfo)).toHaveLength(1);
  });

  it('never sends throttle unless the drone says it is armed and the link is live', () => {
    const p = new Pilot(config);
    p.onDatagram(0, telemetry('disarmed'));
    p.tick(0, up);
    expect(setpointOf(p.take())).toEqual({ throttle: 0, yaw: 0 });
    let t = 0;
    for (const state of ['calibrating', 'failsafe', 'motor_test'] as const) {
      p.onDatagram(t, telemetry(state, READY, 1000, 0, t));
      p.tick((t += 20), idle);
      p.tick((t += 20), up);
      expect(setpointOf(p.take())).toEqual({ throttle: 0, yaw: 0 });
    }
    p.onDatagram(t, telemetry('armed', READY, 1000, 0, t));
    p.tick((t += 20), idle);
    p.take();
    p.tick((t += 20), up);
    expect(setpointOf(p.take())).toEqual({ throttle: 700, yaw: 300 });
    // telemetry stops: the link is lost and the throttle goes with it
    p.tick(600, up);
    expect(p.link(600)).toBe('lost');
    expect(setpointOf(p.take())).toEqual({ throttle: 0, yaw: 0 });
  });

  it('a raised stick never starts the motors: it must come down first', () => {
    const p = new Pilot(config);
    // the drone reports armed while the stick is already up (armed by someone else, or the
    // stick was raised between the request and the answer)
    p.onDatagram(0, telemetry('armed'));
    p.tick(0, up);
    expect(setpointOf(p.take()).throttle).toBe(0);
    expect(p.throttleHeld(up)).toBe(true);
    p.tick(20, { ...up, throttlePermille: 50 });
    expect(p.throttleHeld(up)).toBe(false);
    p.take();
    p.tick(40, up);
    expect(setpointOf(p.take()).throttle).toBe(700);

    // the link drops and comes back with the drone still armed: same rule
    p.tick(1000, up);
    p.take();
    p.onDatagram(1010, telemetry('armed', READY, 1000, 0, 1010));
    p.tick(1020, up);
    expect(setpointOf(p.take()).throttle).toBe(0);
    p.tick(1040, idle);
    p.tick(1060, up);
    expect(setpointOf(p.take()).throttle).toBe(700);
  });

  it('measures latency from the answers to its pings and does not list them', () => {
    const p = new Pilot(config);
    expect(p.latencyMs(0)).toBeNull();
    p.tick(0, idle);
    const ping = only(p.take(), COMMAND_TYPE.ping)[0] as Uint8Array;
    p.onDatagram(18, ack(COMMAND_TYPE.ping, 0, seqOf(ping)));
    expect(p.latencyMs(20)).toBe(18);
    expect(p.answers).toEqual([]);
    for (let t = 10; t < 1000; t += 10) p.tick(t, idle);
    expect(only(p.take(), COMMAND_TYPE.ping)).toHaveLength(1); // 2 Hz: one more at 500 ms
    expect(p.latencyMs(2100)).toBeNull();
  });

  it('drops telemetry that arrives after a newer frame, but accepts a rebooted drone', () => {
    const p = new Pilot(config);
    p.onDatagram(0, telemetry('armed', READY, 1000, 0, 5000));
    p.onDatagram(1, telemetry('disarmed', READY, 1000, 0, 4980));
    expect(p.telemetry?.state).toBe('armed');
    expect(p.lateFrames).toBe(1);
    p.onDatagram(2, telemetry('calibrating', READY, 1000, 0, 12));
    expect(p.telemetry?.state).toBe('calibrating');
  });

  it('arming is refused here before it is refused there', () => {
    const p = new Pilot(config);
    expect(p.arm(0, idle)).toBe('no_link');
    p.onDatagram(0, telemetry('calibrating'));
    expect(p.arm(10, idle)).toBe('not_ready');
    p.onDatagram(20, telemetry('disarmed'));
    expect(p.arm(30, { ...idle, throttlePermille: 51 })).toBe('throttle_high');
    // a drone that has not said which protocol it speaks, or speaks another one
    expect(p.arm(30, idle)).toBe('protocol');
    p.onDatagram(30, info(1));
    expect(p.arm(30, idle)).toBe('protocol');
    p.onDatagram(30, info());
    // the tether cap was asked for and telemetry does not show it yet
    p.setThrottleCap(300);
    expect(p.arm(30, idle)).toBe('cap_pending');
    p.onDatagram(30, telemetry('disarmed', READY, 300, 0, 30));
    expect(types(p.take())).toEqual([]);
    expect(p.arm(30, idle)).toBeNull();
    expect(types(p.take())).toEqual([COMMAND_TYPE.arm]);
    expect(p.arm(900, idle)).toBe('no_link');
    p.stop();
    p.onDatagram(900, telemetry('disarmed', READY, 300, 0, 900));
    expect(p.arm(910, idle)).toBe('stopping');
  });

  it('repeats the throttle ceiling until telemetry shows it', () => {
    const p = new Pilot(config);
    p.setThrottleCap(300);
    p.onDatagram(0, telemetry('disarmed', READY, 1000));
    for (let t = 0; t < 1200; t += 20) {
      p.onDatagram(t, telemetry('disarmed', READY, 1000));
      p.tick(t, idle);
    }
    expect(types(p.take()).filter((t) => t === COMMAND_TYPE.throttleCap)).toHaveLength(3);
    p.onDatagram(1200, telemetry('disarmed', READY, 300, 0, 1200));
    for (let t = 1200; t < 2400; t += 20) p.tick(t, idle);
    expect(types(p.take()).filter((t) => t === COMMAND_TYPE.throttleCap)).toHaveLength(0);
  });

  it('link quality follows what arrives', () => {
    const p = new Pilot(config);
    expect(p.link(0)).toBe('waiting');
    for (let t = 0; t < 1000; t += 20) p.onDatagram(t, telemetry('disarmed'));
    expect(p.quality(1000)).toBeCloseTo(0.98, 1);
    for (let t = 1000; t < 2000; t += 40) p.onDatagram(t, telemetry('disarmed'));
    expect(p.quality(2000)).toBeCloseTo(0.5, 1);
    expect(p.quality(4000)).toBe(0);
  });

  it('keeps answers and counts damage', () => {
    const p = new Pilot(config);
    p.onDatagram(0, ack(COMMAND_TYPE.arm, 3));
    expect(p.answers[0]).toEqual({ what: 'arm', code: 'not_level', atMs: 0 });
    p.onDatagram(1, new Uint8Array([1, 2, 3]));
    const bad = telemetry('armed');
    bad[20] = 0xff;
    p.onDatagram(2, bad);
    expect(p.badFrames).toBe(2);
    expect(p.telemetry).toBeNull();
  });

  it('reads the Status frame: a measured loop rate, and no damage counted', () => {
    const status = (ms: number, ticks: number) => {
      const f = new Uint8Array(17);
      const v = new DataView(f.buffer);
      f.set([0xd8, 0x86]);
      v.setUint32(4, ms, true);
      v.setUint32(8, ticks, true);
      f[12] = 0xff;
      v.setUint16(15, crc16(f, 15), true);
      return f;
    };
    const p = new Pilot(config);
    expect(p.loopHz()).toBeNull();
    p.onDatagram(0, status(1000, 500));
    p.onDatagram(1, status(1020, 510));
    expect(p.loopHz()).toBeNull(); // not a second apart yet
    for (let ms = 1040; ms <= 6000; ms += 20) p.onDatagram(ms, status(ms, Math.round(ms * 0.49)));
    expect(p.loopHz()).toBeCloseTo(490, 0); // a loop that runs at 490 Hz, not the 500 it claims
    p.onDatagram(7000, status(40, 20)); // rebooted
    expect(p.loopHz()).toBeNull();
    expect(p.badFrames).toBe(0);
  });

  it('does not ask for more throttle than the cap it set', () => {
    const p = flying();
    p.setThrottleCap(300);
    p.tick(20, up);
    expect(setpointOf(p.take()).throttle).toBe(300);
    p.setThrottleCap(1000);
    p.tick(40, up);
    expect(setpointOf(p.take()).throttle).toBe(700);
  });

  it('names what blocks arming', () => {
    const view = (bytes: Uint8Array) => {
      const p = new Pilot(config);
      p.onDatagram(0, bytes);
      return armBlockers(p.telemetry, 10);
    };
    expect(armBlockers(null, 10)).toEqual(['No telemetry yet']);
    expect(view(telemetry('disarmed'))).toEqual([]);
    expect(view(telemetry('disarmed', FLAG.imuOk | FLAG.gyroCalibrated))).toEqual(['No battery']);
    expect(view(telemetry('disarmed', READY | FLAG.batteryLow))).toEqual(['Battery low']);
    expect(view(telemetry('disarmed', READY, 1000, 1200))).toEqual(['Not level']);
    expect(view(telemetry('calibrating', FLAG.imuOk | FLAG.batteryPresent))).toEqual([
      'Calibrating: keep it still',
      'Gyro not calibrated',
    ]);
    const t = (cap: number) => {
      const p = new Pilot(config);
      p.onDatagram(0, telemetry('disarmed', READY, cap));
      p.onDatagram(0, info());
      return [p.info, p.telemetry] as const;
    };
    expect(appBlockers(null, null, 300)).toEqual(['Waiting for the firmware version']);
    expect(appBlockers(...t(300), 300)).toEqual([]);
    expect(appBlockers(...t(1000), null)).toEqual([]);
    expect(appBlockers(...t(1000), 300)).toEqual([
      'Waiting for the drone to accept the throttle cap',
    ]);
    const old = new Pilot(config);
    old.onDatagram(0, info(1));
    expect(appBlockers(old.info, null, null)).toEqual([
      'Firmware speaks protocol 1, this app speaks 2',
    ]);
  });
});

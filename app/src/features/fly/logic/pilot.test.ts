import { describe, expect, it } from 'vitest';

import { COMMAND_TYPE } from '../../link/logic/commands';
import { crc16 } from '../../link/logic/crc';
import { FLAG, type DroneState } from '../../link/logic/replies';
import { armBlockers, Pilot } from './pilot';
import type { Setpoint } from './sticks';

const config = { setpointHz: 50, linkTimeoutMs: 400, armThrottlePermille: 50, telemetryHz: 50 };
const idle: Setpoint = { throttlePermille: 0, rollCdeg: 0, pitchCdeg: 0, yawRateDdps: 0 };
const READY = FLAG.imuOk | FLAG.gyroCalibrated | FLAG.batteryPresent | FLAG.link;

/** A telemetry datagram the way the firmware lays it out. */
function telemetry(state: DroneState, flags = READY, cap = 1000, rollCdeg = 0): Uint8Array {
  const f = new Uint8Array(59);
  const v = new DataView(f.buffer);
  f[0] = 0xd8;
  f[1] = 0x81;
  v.setUint8(8, ['calibrating', 'disarmed', 'armed', 'failsafe', 'motor_test'].indexOf(state));
  v.setUint8(10, flags);
  v.setInt16(11, rollCdeg, true);
  v.setUint16(49, 3900, true);
  v.setUint16(51, cap, true);
  v.setUint16(57, crc16(f, 57), true);
  return f;
}

function ack(commandType: number, code: number): Uint8Array {
  const f = new Uint8Array(10);
  f.set([0xd8, 0x82, 0, 0, commandType, 0, 0, code]);
  new DataView(f.buffer).setUint16(8, crc16(f, 8), true);
  return f;
}

const types = (frames: Uint8Array[]) => frames.map((f) => f[1]);
const throttleOf = (f: Uint8Array) => new DataView(f.buffer).getUint16(4, true);

describe('pilot', () => {
  it('stop goes out three times with no link at all', () => {
    const p = new Pilot(config);
    p.stop();
    expect(types(p.take())).toEqual([COMMAND_TYPE.stop, COMMAND_TYPE.stop, COMMAND_TYPE.stop]);
    expect(p.take()).toEqual([]);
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
    const stick: Setpoint = {
      throttlePermille: 700,
      rollCdeg: 100,
      pitchCdeg: 0,
      yawRateDdps: 300,
    };
    p.onDatagram(0, telemetry('disarmed'));
    p.tick(0, stick);
    expect(throttleOf(p.take().find((f) => f[1] === COMMAND_TYPE.setpoint) as Uint8Array)).toBe(0);
    p.onDatagram(20, telemetry('armed'));
    p.tick(20, stick);
    expect(throttleOf(p.take().find((f) => f[1] === COMMAND_TYPE.setpoint) as Uint8Array)).toBe(
      700,
    );
    // telemetry stops: the link is lost and the throttle goes with it
    p.tick(600, stick);
    expect(p.link(600)).toBe('lost');
    expect(throttleOf(p.take().find((f) => f[1] === COMMAND_TYPE.setpoint) as Uint8Array)).toBe(0);
  });

  it('arming is refused here before it is refused there', () => {
    const p = new Pilot(config);
    expect(p.arm(0, idle)).toBe('no_link');
    p.onDatagram(0, telemetry('calibrating'));
    expect(p.arm(10, idle)).toBe('not_ready');
    p.onDatagram(20, telemetry('disarmed'));
    expect(p.arm(30, { ...idle, throttlePermille: 51 })).toBe('throttle_high');
    expect(types(p.take())).toEqual([]);
    expect(p.arm(30, idle)).toBeNull();
    expect(types(p.take())).toEqual([COMMAND_TYPE.arm]);
    expect(p.arm(900, idle)).toBe('no_link');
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
    p.onDatagram(1200, telemetry('disarmed', READY, 300));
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
  });
});

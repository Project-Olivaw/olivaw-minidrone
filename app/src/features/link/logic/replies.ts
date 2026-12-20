/** Drone to phone: telemetry, acknowledgements, information and parameter values. */
import { MAGIC, PARAM_IDS, type ParamId } from './commands';
import { crc16 } from './crc';

export const STATES = ['calibrating', 'disarmed', 'armed', 'failsafe', 'motor_test'] as const;
export type DroneState = (typeof STATES)[number];

export const REASONS = ['boot', 'command', 'link_loss', 'tilt', 'imu_fault', 'battery'] as const;
export type Reason = (typeof REASONS)[number];

export const ACK_CODES = [
  'ok',
  'calibrating',
  'throttle_high',
  'not_level',
  'moving',
  'imu_fault',
  'battery_low',
  'no_setpoint',
  'busy',
  'bad_value',
  'props_not_confirmed',
  'armed',
] as const;
export type AckCode = (typeof ACK_CODES)[number];

export const FLAG = {
  saturated: 1 << 0,
  link: 1 << 1,
  imuOk: 1 << 2,
  batteryLow: 1 << 3,
  propsOff: 1 << 4,
  gyroCalibrated: 1 << 5,
  levelCalibrated: 1 << 6,
  batteryPresent: 1 << 7,
} as const;

type Triple = [number, number, number];

export interface Telemetry {
  type: 'telemetry';
  seq: number;
  ms: number;
  state: DroneState;
  reason: Reason;
  flags: number;
  rpyCdeg: Triple;
  gyroDdps: Triple;
  accelMg: Triple;
  rawGyro: Triple;
  rawAccel: Triple;
  dutyPermille: [number, number, number, number];
  vbatMv: number;
  throttleCapPermille: number;
  loopUs: number;
  periodUs: number;
}

export interface Ack {
  type: 'ack';
  seq: number;
  commandType: number;
  commandSeq: number;
  code: AckCode;
}

export interface Info {
  type: 'info';
  seq: number;
  proto: number;
  fw: Triple;
  board: number;
  whoAmI: number;
  motorTestMaxPermille: number;
  motorTestMaxMs: number;
  loopHz: number;
}

export interface Param {
  type: 'param';
  seq: number;
  id: ParamId;
  value: number;
  min: number;
  max: number;
}

/** The answer to an accepted PropsOff: the token a motor test must carry (protocol 2). */
export interface Token {
  type: 'token';
  seq: number;
  commandSeq: number;
  token: number;
}

/** Follows every telemetry frame (protocol 2). */
export interface Status {
  type: 'status';
  seq: number;
  ms: number;
  /** Control ticks since boot (wraps). */
  ticks: number;
  /** The motor a running test drives, 0..3, or `NO_MOTOR`. */
  testMotor: number;
  testLeftMs: number;
}
export const NO_MOTOR = 0xff;

export type Reply = Telemetry | Ack | Info | Param | Token | Status;
export type DecodeError = 'length' | 'magic' | 'crc' | 'type' | 'value';
export type Decoded = { ok: true; reply: Reply } | { ok: false; error: DecodeError };

const fail = (error: DecodeError): Decoded => ({ ok: false, error });

/** One datagram to one reply, or why not. Never throws. */
export function decodeReply(frame: Uint8Array): Decoded {
  if (frame.length < 6) return fail('length');
  if (frame[0] !== MAGIC) return fail('magic');
  const v = new DataView(frame.buffer, frame.byteOffset, frame.byteLength);
  const end = frame.length - 2;
  if (v.getUint16(end, true) !== crc16(frame, end)) return fail('crc');
  const seq = v.getUint16(2, true);
  const n = end - 4;
  const i16x3 = (at: number): Triple => [
    v.getInt16(at, true),
    v.getInt16(at + 2, true),
    v.getInt16(at + 4, true),
  ];
  switch (frame[1]) {
    case 0x81: {
      if (n !== 53) return fail('length');
      const state = STATES[v.getUint8(8)];
      const reason = REASONS[v.getUint8(9)];
      if (!state || !reason) return fail('value');
      return {
        ok: true,
        reply: {
          type: 'telemetry',
          seq,
          ms: v.getUint32(4, true),
          state,
          reason,
          flags: v.getUint8(10),
          rpyCdeg: i16x3(11),
          gyroDdps: i16x3(17),
          accelMg: i16x3(23),
          rawGyro: i16x3(29),
          rawAccel: i16x3(35),
          dutyPermille: [
            v.getUint16(41, true),
            v.getUint16(43, true),
            v.getUint16(45, true),
            v.getUint16(47, true),
          ],
          vbatMv: v.getUint16(49, true),
          throttleCapPermille: v.getUint16(51, true),
          loopUs: v.getUint16(53, true),
          periodUs: v.getUint16(55, true),
        },
      };
    }
    case 0x82: {
      if (n !== 4) return fail('length');
      const code = ACK_CODES[v.getUint8(7)];
      if (!code) return fail('value');
      return {
        ok: true,
        reply: {
          type: 'ack',
          seq,
          commandType: v.getUint8(4),
          commandSeq: v.getUint16(5, true),
          code,
        },
      };
    }
    case 0x83: {
      if (n !== 12) return fail('length');
      return {
        ok: true,
        reply: {
          type: 'info',
          seq,
          proto: v.getUint8(4),
          fw: [v.getUint8(5), v.getUint8(6), v.getUint8(7)],
          board: v.getUint8(8),
          whoAmI: v.getUint8(9),
          motorTestMaxPermille: v.getUint16(10, true),
          motorTestMaxMs: v.getUint16(12, true),
          loopHz: v.getUint16(14, true),
        },
      };
    }
    case 0x84: {
      if (n !== 13) return fail('length');
      const id = PARAM_IDS[v.getUint8(4)];
      if (!id) return fail('value');
      return {
        ok: true,
        reply: {
          type: 'param',
          seq,
          id,
          value: v.getFloat32(5, true),
          min: v.getFloat32(9, true),
          max: v.getFloat32(13, true),
        },
      };
    }
    case 0x85:
      if (n !== 4) return fail('length');
      return {
        ok: true,
        reply: {
          type: 'token',
          seq,
          commandSeq: v.getUint16(4, true),
          token: v.getUint16(6, true),
        },
      };
    case 0x86:
      if (n !== 11) return fail('length');
      return {
        ok: true,
        reply: {
          type: 'status',
          seq,
          ms: v.getUint32(4, true),
          ticks: v.getUint32(8, true),
          testMotor: v.getUint8(12),
          testLeftMs: v.getUint16(13, true),
        },
      };
    default:
      return fail('type');
  }
}

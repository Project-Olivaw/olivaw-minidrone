/**
 * Phone to drone: the commands. One frame per UDP datagram (`docs/protocol.md`).
 *
 * Frame: magic 0xD8, type, sequence (u16), payload, CRC-16/CCITT-FALSE over everything
 * before it. Every multi-byte value is little endian. The Rust side is `firmware/mini-proto`;
 * both are checked against `fixtures/proto.json`.
 */
import { crc16 } from './crc';

/** The protocol version this module implements (`proto` in the Info reply). */
export const PROTO_VERSION = 2;
export const MAGIC = 0xd8;
export const ARM_KEY = 0xa55a;
export const PROPS_OFF_KEY = 0x0ff5;

export const PARAM_IDS = [
  'rate_kp',
  'rate_ki',
  'rate_kd',
  'angle_kp',
  'yaw_kp',
  'yaw_ki',
  'accel_trim_x',
  'accel_trim_y',
  'accel_trim_z',
] as const;
export type ParamId = (typeof PARAM_IDS)[number];

export type Command =
  | {
      type: 'setpoint';
      /** 0..1000 */
      throttlePermille: number;
      /** Hundredths of a degree, left side up positive (the drone moves right). */
      rollCdeg: number;
      /** Hundredths of a degree, nose down positive (the drone moves forward). */
      pitchCdeg: number;
      /** Tenths of a degree per second, counter-clockwise positive. */
      yawRateDdps: number;
    }
  | { type: 'arm' }
  | { type: 'stop' }
  | {
      type: 'motorTest';
      motor: number;
      dutyPermille: number;
      durationMs: number;
      /** The session token from the Token reply to PropsOff (protocol 2). Zero is never valid. */
      token: number;
    }
  | { type: 'throttleCap'; permille: number }
  | { type: 'ping' }
  | { type: 'propsOff'; confirmed: boolean }
  | { type: 'calibrate'; what: 1 | 2 }
  | { type: 'getInfo' }
  | { type: 'setParam'; id: ParamId; value: number }
  | { type: 'getParam'; id: ParamId };

export const COMMAND_TYPE: Record<Command['type'], number> = {
  setpoint: 0x01,
  arm: 0x02,
  stop: 0x03,
  motorTest: 0x04,
  throttleCap: 0x05,
  ping: 0x06,
  propsOff: 0x07,
  calibrate: 0x08,
  getInfo: 0x09,
  setParam: 0x0a,
  getParam: 0x0b,
};

function payload(command: Command): Uint8Array {
  const buf = new Uint8Array(8);
  const v = new DataView(buf.buffer);
  switch (command.type) {
    case 'setpoint':
      v.setUint16(0, command.throttlePermille, true);
      v.setInt16(2, command.rollCdeg, true);
      v.setInt16(4, command.pitchCdeg, true);
      v.setInt16(6, command.yawRateDdps, true);
      return buf;
    case 'arm':
      v.setUint16(0, ARM_KEY, true);
      return buf.subarray(0, 2);
    case 'motorTest':
      v.setUint8(0, command.motor);
      v.setUint16(1, command.dutyPermille, true);
      v.setUint16(3, command.durationMs, true);
      v.setUint16(5, command.token, true);
      return buf.subarray(0, 7);
    case 'throttleCap':
      v.setUint16(0, command.permille, true);
      return buf.subarray(0, 2);
    case 'propsOff':
      v.setUint16(0, PROPS_OFF_KEY, true);
      v.setUint8(2, command.confirmed ? 1 : 0);
      return buf.subarray(0, 3);
    case 'calibrate':
      v.setUint8(0, command.what);
      return buf.subarray(0, 1);
    case 'setParam':
      v.setUint8(0, PARAM_IDS.indexOf(command.id));
      v.setFloat32(1, command.value, true);
      return buf.subarray(0, 5);
    case 'getParam':
      v.setUint8(0, PARAM_IDS.indexOf(command.id));
      return buf.subarray(0, 1);
    case 'stop':
    case 'ping':
    case 'getInfo':
      return buf.subarray(0, 0);
  }
}

/** One command as the bytes of one datagram. `seq` wraps at 65536. */
export function encodeCommand(seq: number, command: Command): Uint8Array {
  const body = payload(command);
  const frame = new Uint8Array(4 + body.length + 2);
  const v = new DataView(frame.buffer);
  frame[0] = MAGIC;
  frame[1] = COMMAND_TYPE[command.type];
  v.setUint16(2, seq & 0xffff, true);
  frame.set(body, 4);
  v.setUint16(4 + body.length, crc16(frame, 4 + body.length), true);
  return frame;
}

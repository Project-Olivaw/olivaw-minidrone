/**
 * Commands, read the way the drone reads them. The app itself never needs this; the
 * simulated drone does, and the fixtures check it against the firmware's own decoder.
 */
import { ARM_KEY, COMMAND_TYPE, MAGIC, PARAM_IDS, PROPS_OFF_KEY, type Command } from './commands';
import { crc16 } from './crc';
import type { DecodeError } from './replies';

export type DecodedCommand =
  { ok: true; seq: number; typeByte: number; command: Command } | { ok: false; error: DecodeError };

const PAYLOAD_LENGTH: Record<number, number> = {
  [COMMAND_TYPE.setpoint]: 8,
  [COMMAND_TYPE.arm]: 2,
  [COMMAND_TYPE.stop]: 0,
  [COMMAND_TYPE.motorTest]: 7,
  [COMMAND_TYPE.throttleCap]: 2,
  [COMMAND_TYPE.ping]: 0,
  [COMMAND_TYPE.propsOff]: 3,
  [COMMAND_TYPE.calibrate]: 1,
  [COMMAND_TYPE.getInfo]: 0,
  [COMMAND_TYPE.setParam]: 5,
  [COMMAND_TYPE.getParam]: 1,
};

function body(typeByte: number, v: DataView): Command | null {
  switch (typeByte) {
    case COMMAND_TYPE.setpoint:
      return {
        type: 'setpoint',
        throttlePermille: v.getUint16(4, true),
        rollCdeg: v.getInt16(6, true),
        pitchCdeg: v.getInt16(8, true),
        yawRateDdps: v.getInt16(10, true),
      };
    case COMMAND_TYPE.arm:
      return v.getUint16(4, true) === ARM_KEY ? { type: 'arm' } : null;
    case COMMAND_TYPE.stop:
      return { type: 'stop' };
    case COMMAND_TYPE.motorTest:
      return {
        type: 'motorTest',
        motor: v.getUint8(4),
        dutyPermille: v.getUint16(5, true),
        durationMs: v.getUint16(7, true),
        // the 5 byte layout of protocol 1 has no token: it reads as zero, which is refused
        token: v.byteLength >= 13 ? v.getUint16(9, true) : 0,
      };
    case COMMAND_TYPE.throttleCap:
      return { type: 'throttleCap', permille: v.getUint16(4, true) };
    case COMMAND_TYPE.ping:
      return { type: 'ping' };
    case COMMAND_TYPE.propsOff: {
      const confirmed = v.getUint8(6);
      if (v.getUint16(4, true) !== PROPS_OFF_KEY || confirmed > 1) return null;
      return { type: 'propsOff', confirmed: confirmed === 1 };
    }
    case COMMAND_TYPE.calibrate: {
      const what = v.getUint8(4);
      return what === 1 || what === 2 ? { type: 'calibrate', what } : null;
    }
    case COMMAND_TYPE.getInfo:
      return { type: 'getInfo' };
    case COMMAND_TYPE.setParam: {
      const id = PARAM_IDS[v.getUint8(4)];
      return id ? { type: 'setParam', id, value: v.getFloat32(5, true) } : null;
    }
    case COMMAND_TYPE.getParam: {
      const id = PARAM_IDS[v.getUint8(4)];
      return id ? { type: 'getParam', id } : null;
    }
    default:
      return null;
  }
}

/** One datagram to one command, or why not. Never throws. */
export function decodeCommand(frame: Uint8Array): DecodedCommand {
  if (frame.length < 6) return { ok: false, error: 'length' };
  if (frame[0] !== MAGIC) return { ok: false, error: 'magic' };
  const v = new DataView(frame.buffer, frame.byteOffset, frame.byteLength);
  const end = frame.length - 2;
  if (v.getUint16(end, true) !== crc16(frame, end)) return { ok: false, error: 'crc' };
  const typeByte = frame[1] ?? 0;
  const length = PAYLOAD_LENGTH[typeByte];
  if (length === undefined) return { ok: false, error: 'type' };
  const legacyMotorTest = typeByte === COMMAND_TYPE.motorTest && end - 4 === 5;
  if (end - 4 !== length && !legacyMotorTest) return { ok: false, error: 'length' };
  const command = body(typeByte, v);
  if (!command) return { ok: false, error: 'value' };
  return { ok: true, seq: v.getUint16(2, true), typeByte, command };
}

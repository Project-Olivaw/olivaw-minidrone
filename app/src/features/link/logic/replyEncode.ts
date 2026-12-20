/**
 * Replies, written the way the drone writes them. The app itself never needs this; the
 * simulated drone does, and the fixtures check it against the firmware's own encoder.
 */
import { MAGIC, PARAM_IDS } from './commands';
import { crc16 } from './crc';
import { ACK_CODES, REASONS, STATES, type Reply } from './replies';

/** A reply without its sequence number: the sender numbers the frames. */
export type ReplyBody = Reply extends infer R ? (R extends Reply ? Omit<R, 'seq'> : never) : never;

const TYPE: Record<Reply['type'], number> = {
  telemetry: 0x81,
  ack: 0x82,
  info: 0x83,
  param: 0x84,
  token: 0x85,
  status: 0x86,
};
const LENGTH: Record<Reply['type'], number> = {
  telemetry: 53,
  ack: 4,
  info: 12,
  param: 13,
  token: 4,
  status: 11,
};

export function encodeReply(seq: number, reply: ReplyBody): Uint8Array {
  const n = LENGTH[reply.type];
  const frame = new Uint8Array(4 + n + 2);
  const v = new DataView(frame.buffer);
  frame[0] = MAGIC;
  frame[1] = TYPE[reply.type];
  v.setUint16(2, seq & 0xffff, true);
  switch (reply.type) {
    case 'telemetry': {
      v.setUint32(4, reply.ms >>> 0, true);
      v.setUint8(8, STATES.indexOf(reply.state));
      v.setUint8(9, REASONS.indexOf(reply.reason));
      v.setUint8(10, reply.flags);
      const triples = [reply.rpyCdeg, reply.gyroDdps, reply.accelMg, reply.rawGyro, reply.rawAccel];
      triples.forEach((triple, i) =>
        triple.forEach((value, j) => v.setInt16(11 + i * 6 + j * 2, value, true)),
      );
      reply.dutyPermille.forEach((duty, i) => v.setUint16(41 + i * 2, duty, true));
      v.setUint16(49, reply.vbatMv, true);
      v.setUint16(51, reply.throttleCapPermille, true);
      v.setUint16(53, reply.loopUs, true);
      v.setUint16(55, reply.periodUs, true);
      break;
    }
    case 'ack':
      v.setUint8(4, reply.commandType);
      v.setUint16(5, reply.commandSeq, true);
      v.setUint8(7, ACK_CODES.indexOf(reply.code));
      break;
    case 'info':
      v.setUint8(4, reply.proto);
      reply.fw.forEach((part, i) => v.setUint8(5 + i, part));
      v.setUint8(8, reply.board);
      v.setUint8(9, reply.whoAmI);
      v.setUint16(10, reply.motorTestMaxPermille, true);
      v.setUint16(12, reply.motorTestMaxMs, true);
      v.setUint16(14, reply.loopHz, true);
      break;
    case 'param':
      v.setUint8(4, PARAM_IDS.indexOf(reply.id));
      v.setFloat32(5, reply.value, true);
      v.setFloat32(9, reply.min, true);
      v.setFloat32(13, reply.max, true);
      break;
    case 'token':
      v.setUint16(4, reply.commandSeq, true);
      v.setUint16(6, reply.token, true);
      break;
    case 'status':
      v.setUint32(4, reply.ms >>> 0, true);
      v.setUint32(8, reply.ticks >>> 0, true);
      v.setUint8(12, reply.testMotor);
      v.setUint16(13, reply.testLeftMs, true);
      break;
  }
  v.setUint16(4 + n, crc16(frame, 4 + n), true);
  return frame;
}

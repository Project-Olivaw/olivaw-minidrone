/// <reference types="node" />
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { describe, expect, it } from 'vitest';

import { decodeCommand } from './commandDecode';
import { crc16 } from './crc';
import { encodeCommand, type Command, type ParamId } from './commands';
import { fromHex, toHex } from './hex';
import { decodeReply } from './replies';
import { encodeReply } from './replyEncode';

interface Case {
  name: string;
  /** `legacy_command`: a layout of an older protocol that the drone still reads. */
  kind: 'command' | 'reply' | 'legacy_command';
  hex: string;
  fields: Record<string, unknown>;
}

/** The same file the Rust crate and the simulator are tested against. */
const cases = JSON.parse(
  readFileSync(
    fileURLToPath(new URL('../../../../../fixtures/proto.json', import.meta.url)),
    'utf8',
  ),
) as Case[];

function commandOf(typeByte: number, f: Record<string, unknown>): Command {
  const n = (key: string) => f[key] as number;
  switch (typeByte) {
    case 0x01:
      return {
        type: 'setpoint',
        throttlePermille: n('throttle_permille'),
        rollCdeg: n('roll_cdeg'),
        pitchCdeg: n('pitch_cdeg'),
        yawRateDdps: n('yaw_rate_ddps'),
      };
    case 0x02:
      return { type: 'arm' };
    case 0x03:
      return { type: 'stop' };
    case 0x04:
      return {
        type: 'motorTest',
        motor: n('motor'),
        dutyPermille: n('duty_permille'),
        durationMs: n('duration_ms'),
        token: n('token'),
      };
    case 0x05:
      return { type: 'throttleCap', permille: n('permille') };
    case 0x06:
      return { type: 'ping' };
    case 0x07:
      return { type: 'propsOff', confirmed: f.confirmed as boolean };
    case 0x08:
      return { type: 'calibrate', what: n('what') as 1 | 2 };
    case 0x09:
      return { type: 'getInfo' };
    case 0x0a:
      return { type: 'setParam', id: f.id as ParamId, value: n('value') };
    case 0x0b:
      return { type: 'getParam', id: f.id as ParamId };
    default:
      throw new Error(`fixture with an unknown command type ${typeByte}`);
  }
}

const snake = (key: string) => key.replace(/[A-Z]/g, (c) => `_${c.toLowerCase()}`);

describe('shared protocol fixtures', () => {
  it('cover every frame type', () => {
    const types = new Set(cases.map((c) => fromHex(c.hex)[1]));
    for (const t of [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 0x81, 0x82, 0x83, 0x84, 0x85, 0x86]) {
      expect(types.has(t), `type ${t}`).toBe(true);
    }
  });

  for (const c of cases.filter((x) => x.kind === 'command')) {
    it(`encodes ${c.name} to the same bytes as the firmware`, () => {
      const typeByte = fromHex(c.hex)[1] ?? 0;
      expect(toHex(encodeCommand(c.fields.seq as number, commandOf(typeByte, c.fields)))).toBe(
        c.hex,
      );
    });
  }

  for (const c of cases.filter((x) => x.kind === 'reply')) {
    it(`decodes ${c.name} to the same fields as the firmware`, () => {
      const got = decodeReply(fromHex(c.hex));
      expect(got.ok).toBe(true);
      if (!got.ok) return;
      const flat = Object.fromEntries(
        Object.entries(got.reply)
          .filter(([key]) => key !== 'type')
          .map(([key, value]) => [snake(key), value]),
      );
      expect(flat).toEqual(c.fields);
    });
  }

  for (const c of cases.filter((x) => x.kind !== 'reply')) {
    it(`reads ${c.name} the way the firmware does (for the simulated drone)`, () => {
      const bytes = fromHex(c.hex);
      const got = decodeCommand(bytes);
      expect(got.ok).toBe(true);
      if (!got.ok) return;
      expect(got.seq).toBe(c.fields.seq);
      expect(got.command).toEqual(commandOf(bytes[1] ?? 0, c.fields));
    });
  }

  for (const c of cases.filter((x) => x.kind === 'reply')) {
    it(`writes ${c.name} to the same bytes as the firmware (for the simulated drone)`, () => {
      const got = decodeReply(fromHex(c.hex));
      expect(got.ok).toBe(true);
      if (!got.ok) return;
      expect(toHex(encodeReply(got.reply.seq, got.reply))).toBe(c.hex);
    });
  }

  it('the drone side drops what the protocol says it drops', () => {
    const hex = (name: string) => fromHex(cases.find((c) => c.name === name)?.hex ?? '');
    const resealed = (bytes: Uint8Array, at: number, value: number) => {
      const out = Uint8Array.from(bytes);
      out[at] = value;
      const crc = crc16(out, out.length - 2);
      out[out.length - 2] = crc & 0xff;
      out[out.length - 1] = crc >> 8;
      return out;
    };
    const arm = hex('arm');
    expect(decodeCommand(arm).ok).toBe(true);
    // a wrong key, with a good checksum
    expect(decodeCommand(resealed(arm, 4, 0x00))).toEqual({ ok: false, error: 'value' });
    expect(decodeCommand(resealed(hex('props_off'), 4, 0x00))).toEqual({
      ok: false,
      error: 'value',
    });
    // an out-of-range enumeration, an unknown type, a reply sent to the drone
    expect(decodeCommand(resealed(hex('get_param'), 4, 9))).toEqual({ ok: false, error: 'value' });
    expect(decodeCommand(resealed(hex('calibrate_gyro'), 4, 3))).toEqual({
      ok: false,
      error: 'value',
    });
    expect(decodeCommand(resealed(hex('ping'), 1, 0x7f))).toEqual({ ok: false, error: 'type' });
    expect(decodeCommand(hex('ack'))).toEqual({ ok: false, error: 'type' });
    // a wrong length for the type, a wrong magic, a wrong checksum
    const long = new Uint8Array(7);
    long.set(hex('stop').subarray(0, 4));
    expect(decodeCommand(resealed(long, 4, 0))).toEqual({ ok: false, error: 'length' });
    expect(decodeCommand(resealed(arm, 0, 0xd7))).toEqual({ ok: false, error: 'magic' });
    const flipped = Uint8Array.from(arm);
    flipped[2] = (flipped[2] ?? 0) ^ 1;
    expect(decodeCommand(flipped)).toEqual({ ok: false, error: 'crc' });
    expect(decodeCommand(new Uint8Array(3))).toEqual({ ok: false, error: 'length' });
  });

  it('refuses a damaged frame and a command sent back', () => {
    const good = cases.find((c) => c.name === 'ack');
    expect(good).toBeDefined();
    const bytes = fromHex(good?.hex ?? '');
    const flipped = Uint8Array.from(bytes);
    flipped[5] = (flipped[5] ?? 0) ^ 1;
    expect(decodeReply(flipped)).toEqual({ ok: false, error: 'crc' });
    expect(decodeReply(bytes.subarray(0, 5))).toEqual({ ok: false, error: 'length' });
    expect(decodeReply(bytes.subarray(1))).toEqual({ ok: false, error: 'magic' });
    const command = cases.find((c) => c.name === 'ping');
    expect(decodeReply(fromHex(command?.hex ?? ''))).toEqual({ ok: false, error: 'type' });
  });
});

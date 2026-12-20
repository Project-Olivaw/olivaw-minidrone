import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { describe, expect, it } from 'vitest';

import { encodeCommand, type Command, type ParamId } from './commands';
import { fromHex, toHex } from './hex';
import { decodeReply } from './replies';

interface Case {
  name: string;
  kind: 'command' | 'reply';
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
    for (const t of [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 0x81, 0x82, 0x83, 0x84]) {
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

import { describe, expect, it } from 'vitest';

import { fromBase64, toBase64 } from './base64';
import { fromHex, toHex } from './hex';

describe('base64', () => {
  it('round-trips bytes of every length', () => {
    for (let n = 0; n < 70; n++) {
      const bytes = Uint8Array.from({ length: n }, (_, i) => (i * 37 + n) & 0xff);
      expect(toHex(fromBase64(toBase64(bytes)))).toBe(toHex(bytes));
    }
  });

  it('matches the standard encoding', () => {
    expect(toBase64(Uint8Array.from([1, 2, 3]))).toBe('AQID');
    expect(toBase64(Uint8Array.from([255]))).toBe('/w==');
    // the ping frame of docs/protocol.md
    expect(toBase64(fromHex('d8060b005ac7'))).toBe('2AYLAFrH');
    expect(toHex(fromBase64('2AYLAFrH'))).toBe('d8060b005ac7');
  });
});

import { describe, expect, it } from 'vitest';

import { Latency } from './latency';

describe('latency', () => {
  it('is unknown until a ping is answered', () => {
    const l = new Latency(2000);
    expect(l.ms(0)).toBeNull();
    l.pinged(7, 100);
    expect(l.ms(110)).toBeNull();
    l.answered(7, 112);
    expect(l.ms(113)).toBe(12);
  });

  it('ignores answers to pings it did not send, and repeats', () => {
    const l = new Latency(2000);
    l.pinged(1, 0);
    l.answered(2, 5);
    expect(l.ms(5)).toBeNull();
    l.answered(1, 8);
    l.answered(1, 500);
    expect(l.ms(500)).toBe(8);
  });

  it('reports the median, so one slow datagram does not jump the number', () => {
    const l = new Latency(2000);
    [10, 12, 300, 11, 9].forEach((rtt, i) => {
      l.pinged(i, i * 500);
      l.answered(i, i * 500 + rtt);
    });
    expect(l.ms(2100)).toBe(11);
  });

  it('goes back to unknown when the answers stop', () => {
    const l = new Latency(2000);
    l.pinged(1, 0);
    l.answered(1, 20);
    expect(l.ms(2000)).toBe(20);
    expect(l.ms(2021)).toBeNull();
  });
});

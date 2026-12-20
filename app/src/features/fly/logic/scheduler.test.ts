import { describe, expect, it } from 'vitest';

import { FixedRate } from './scheduler';

const count = (rate: FixedRate, times: number[]) => times.filter((t) => rate.due(t)).length;

describe('fixed-rate scheduler', () => {
  it('fires at once, then once per period', () => {
    const r = new FixedRate(20);
    expect(r.due(1000)).toBe(true);
    expect(r.due(1010)).toBe(false);
    expect(r.due(1019)).toBe(false);
    expect(r.due(1020)).toBe(true);
    expect(r.due(1021)).toBe(false);
  });

  it('keeps the average rate when the timer is always late', () => {
    // a 10 ms timer that fires every 13 ms: 50 Hz must stay 50 Hz
    const r = new FixedRate(20);
    const times = Array.from({ length: 770 }, (_, i) => i * 13);
    const fired = count(r, times);
    expect(fired).toBeGreaterThanOrEqual(499);
    expect(fired).toBeLessThanOrEqual(501);
  });

  it('never fires faster than the timer that drives it allows, and never twice at once', () => {
    const r = new FixedRate(20);
    expect(r.due(0)).toBe(true);
    expect(r.due(0)).toBe(false);
    expect(r.due(20)).toBe(true);
    expect(r.due(20)).toBe(false);
  });

  it('drops the periods missed in a stall instead of sending them in a row', () => {
    const r = new FixedRate(20);
    expect(r.due(0)).toBe(true);
    // the app was suspended for three seconds
    expect(r.due(3000)).toBe(true);
    expect(r.due(3001)).toBe(false);
    expect(r.due(3010)).toBe(false);
    expect(r.due(3020)).toBe(true);
  });

  it('survives a clock that goes backwards, and a reset', () => {
    const r = new FixedRate(20);
    expect(r.due(100000)).toBe(true);
    expect(r.due(5)).toBe(true);
    expect(r.due(10)).toBe(false);
    r.reset();
    expect(r.due(11)).toBe(true);
  });
});

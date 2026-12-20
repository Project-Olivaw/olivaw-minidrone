import { describe, expect, it } from 'vitest';

import { ARM_HOLD_MS, batteryShare, holdProgress } from './hold';

describe('hold to arm', () => {
  it('is zero when not pressed and full only after the whole hold', () => {
    expect(holdProgress(null, 5000)).toBe(0);
    expect(holdProgress(1000, 1000)).toBe(0);
    expect(holdProgress(1000, 1000 + ARM_HOLD_MS / 2)).toBeCloseTo(0.5);
    expect(holdProgress(1000, 1000 + ARM_HOLD_MS - 1)).toBeLessThan(1);
    expect(holdProgress(1000, 1000 + ARM_HOLD_MS)).toBe(1);
    expect(holdProgress(1000, 900)).toBe(0);
  });

  it('battery share is clamped', () => {
    expect(batteryShare(4200, 3200, 4200)).toBe(1);
    expect(batteryShare(3700, 3200, 4200)).toBeCloseTo(0.5);
    expect(batteryShare(3000, 3200, 4200)).toBe(0);
    expect(batteryShare(4400, 3200, 4200)).toBe(1);
  });
});

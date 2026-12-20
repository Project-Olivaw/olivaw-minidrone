import { describe, expect, it } from 'vitest';

import {
  NEUTRAL,
  NO_TRIM,
  nudgeTrim,
  shape,
  throttleOf,
  toSetpoint,
  TRIM_LIMIT_CDEG,
} from './sticks';

const shaping = { deadzone: 0.08, expo: 1.6 };
const limits = { maxAngleDeg: 25, maxYawRateDps: 180 };

describe('sticks', () => {
  it('neutral sticks ask for nothing', () => {
    expect(toSetpoint(NEUTRAL, shaping, limits, NO_TRIM)).toEqual({
      throttlePermille: 0,
      rollCdeg: 0,
      pitchCdeg: 0,
      yawRateDdps: 0,
    });
  });

  it('full travel reaches the limits and not beyond', () => {
    const s = toSetpoint(
      { left: { x: 1, y: 1 }, right: { x: 1, y: -1 } },
      shaping,
      limits,
      NO_TRIM,
    );
    expect(s).toEqual({
      throttlePermille: 1000,
      rollCdeg: 2500,
      pitchCdeg: -2500,
      yawRateDdps: -1800,
    });
    const wild = toSetpoint(
      { left: { x: -9, y: 9 }, right: { x: Number.NaN, y: 9 } },
      shaping,
      limits,
      NO_TRIM,
    );
    expect(wild).toEqual({
      throttlePermille: 1000,
      rollCdeg: 0,
      pitchCdeg: 2500,
      yawRateDdps: 1800,
    });
  });

  it('signs: right stick right moves right, up moves forward, left stick right turns clockwise', () => {
    const s = toSetpoint(
      { left: { x: 0.5, y: -1 }, right: { x: 0.5, y: 0.5 } },
      shaping,
      limits,
      NO_TRIM,
    );
    expect(s.rollCdeg).toBeGreaterThan(0);
    expect(s.pitchCdeg).toBeGreaterThan(0);
    expect(s.yawRateDdps).toBeLessThan(0);
  });

  it('the dead zone is dead and the curve is gentle near the centre', () => {
    expect(shape(0.07, shaping)).toBe(0);
    expect(shape(-0.07, shaping)).toBe(0);
    expect(shape(0.5, shaping)).toBeLessThan(0.5);
    expect(shape(1, shaping)).toBe(1);
    expect(shape(-1, shaping)).toBe(-1);
    expect(shape(0.5, { deadzone: 0, expo: 1 })).toBeCloseTo(0.5);
  });

  it('throttle is exactly zero at the bottom and monotonic', () => {
    expect(throttleOf(-1)).toBe(0);
    expect(throttleOf(-0.93)).toBe(0);
    expect(throttleOf(0)).toBeGreaterThan(450);
    expect(throttleOf(0)).toBeLessThan(500);
    expect(throttleOf(1)).toBe(1000);
    expect(throttleOf(Number.NaN)).toBe(0);
    let last = -1;
    for (let y = -1; y <= 1; y += 0.05) {
      expect(throttleOf(y)).toBeGreaterThanOrEqual(last);
      last = throttleOf(y);
    }
  });

  it('trims shift the angle, stay inside the angle limit, and stop at their own limit', () => {
    const trims = { rollCdeg: 150, pitchCdeg: -75 };
    const s = toSetpoint(NEUTRAL, shaping, limits, trims);
    expect([s.rollCdeg, s.pitchCdeg]).toEqual([150, -75]);
    const full = toSetpoint({ left: NEUTRAL.left, right: { x: 1, y: 0 } }, shaping, limits, trims);
    expect(full.rollCdeg).toBe(2500);
    let v = 0;
    for (let i = 0; i < 100; i++) v = nudgeTrim(v, 1);
    expect(v).toBe(TRIM_LIMIT_CDEG);
    expect(nudgeTrim(0, -1)).toBe(-25);
  });
});

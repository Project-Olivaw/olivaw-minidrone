import { describe, expect, it } from 'vitest';

import {
  clampLimits,
  NEUTRAL,
  NO_TRIM,
  nudgeTrim,
  releasedStick,
  restSticks,
  shape,
  throttleOf,
  throttleSide,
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

  it('rest is throttle down and everything else centred, in both stick modes', () => {
    const zero = { throttlePermille: 0, rollCdeg: 0, pitchCdeg: 0, yawRateDdps: 0 };
    for (const mode of [1, 2] as const) {
      expect(toSetpoint(restSticks(mode), shaping, limits, NO_TRIM, mode)).toEqual(zero);
    }
    expect(restSticks(2).left.y).toBe(-1);
    expect(restSticks(1).right.y).toBe(-1);
  });

  it('a lifted finger leaves the throttle where it was and centres everything else', () => {
    expect(throttleSide(2)).toBe('left');
    expect(throttleSide(1)).toBe('right');
    expect(releasedStick('left', 2, 0.4)).toEqual({ x: 0, y: 0.4 });
    expect(releasedStick('right', 2, 0.4)).toEqual({ x: 0, y: 0 });
    expect(releasedStick('left', 1, 0.4)).toEqual({ x: 0, y: 0 });
    expect(releasedStick('right', 1, 0.4)).toEqual({ x: 0, y: 0.4 });
  });

  it('mode 1 swaps throttle and pitch between the sticks, and nothing else', () => {
    const sticks = { left: { x: 1, y: 1 }, right: { x: -1, y: 0 } };
    expect(toSetpoint(sticks, shaping, limits, NO_TRIM, 2)).toEqual({
      throttlePermille: 1000,
      rollCdeg: -2500,
      pitchCdeg: 0,
      yawRateDdps: -1800,
    });
    expect(toSetpoint(sticks, shaping, limits, NO_TRIM, 1)).toEqual({
      throttlePermille: 479, // the bottom 4 percent of the travel is zero
      rollCdeg: -2500,
      pitchCdeg: 2500,
      yawRateDdps: -1800,
    });
  });

  it('the pilot can narrow the limits but never widen them past the drone', () => {
    const drone = { maxAngleDeg: 25, maxYawRateDps: 180 };
    expect(clampLimits({ maxAngleDeg: 10, maxYawRateDps: 90 }, drone)).toEqual({
      maxAngleDeg: 10,
      maxYawRateDps: 90,
    });
    expect(clampLimits({ maxAngleDeg: 80, maxYawRateDps: 900 }, drone)).toEqual(drone);
    expect(clampLimits({ maxAngleDeg: Number.NaN, maxYawRateDps: -5 }, drone)).toEqual({
      maxAngleDeg: 25,
      maxYawRateDps: 1,
    });
    const gentle = clampLimits({ maxAngleDeg: 10, maxYawRateDps: 90 }, drone);
    const full = { left: { x: 1, y: 1 }, right: { x: 1, y: 1 } };
    expect(toSetpoint(full, shaping, gentle, NO_TRIM)).toMatchObject({
      rollCdeg: 1000,
      pitchCdeg: 1000,
      yawRateDdps: -900,
    });
  });
});

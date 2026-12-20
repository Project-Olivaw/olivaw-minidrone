/**
 * Two sticks to one setpoint.
 *
 * Left stick: up is throttle (it stays where the thumb leaves it), right is a clockwise turn.
 * Right stick: up is forward (nose down), right is move right (left side up).
 * Sticks report x and y in -1..1, up and right positive.
 */

export interface Sticks {
  /** Left stick: x is yaw, y is throttle. */
  left: { x: number; y: number };
  /** Right stick: x is roll, y is pitch. */
  right: { x: number; y: number };
}

export interface Shaping {
  /** Stick travel around the centre that does nothing, 0..0.3. */
  deadzone: number;
  /** 1 is linear; larger is gentler near the centre. */
  expo: number;
}

export interface Limits {
  maxAngleDeg: number;
  maxYawRateDps: number;
}

export interface Trims {
  /** Added to roll, hundredths of a degree. Positive drifts the drone to the right. */
  rollCdeg: number;
  /** Added to pitch, hundredths of a degree. Positive drifts the drone forward. */
  pitchCdeg: number;
}

export interface Setpoint {
  throttlePermille: number;
  rollCdeg: number;
  pitchCdeg: number;
  yawRateDdps: number;
}

export const NEUTRAL: Sticks = { left: { x: 0, y: -1 }, right: { x: 0, y: 0 } };
export const NO_TRIM: Trims = { rollCdeg: 0, pitchCdeg: 0 };
/** The trim buttons move this far per press, and no further than the limit. */
export const TRIM_STEP_CDEG = 25;
export const TRIM_LIMIT_CDEG = 500;

const clamp = (v: number, lo: number, hi: number) => Math.min(hi, Math.max(lo, v));

/** A centred axis: dead in the middle, then a curve that reaches exactly 1 at full travel. */
export function shape(v: number, { deadzone, expo }: Shaping): number {
  const x = clamp(Number.isFinite(v) ? v : 0, -1, 1);
  const dz = clamp(deadzone, 0, 0.3);
  const mag = Math.abs(x);
  if (mag <= dz) return 0;
  const t = (mag - dz) / (1 - dz);
  return Math.sign(x) * t ** Math.max(1, expo);
}

/** The throttle axis: the bottom 4 percent of travel is zero, so "stick down" is exactly off. */
export function throttleOf(y: number): number {
  const t = (clamp(Number.isFinite(y) ? y : -1, -1, 1) + 1) / 2;
  return t <= 0.04 ? 0 : Math.round(((t - 0.04) / 0.96) * 1000);
}

export function nudgeTrim(value: number, direction: 1 | -1): number {
  return clamp(value + direction * TRIM_STEP_CDEG, -TRIM_LIMIT_CDEG, TRIM_LIMIT_CDEG);
}

/** What goes on the air. Trims are never applied to a zero-throttle setpoint's throttle. */
export function toSetpoint(
  sticks: Sticks,
  shaping: Shaping,
  limits: Limits,
  trims: Trims,
): Setpoint {
  const angle = limits.maxAngleDeg * 100;
  const roll = shape(sticks.right.x, shaping) * angle + trims.rollCdeg;
  const pitch = shape(sticks.right.y, shaping) * angle + trims.pitchCdeg;
  // stick right is a clockwise turn, and counter-clockwise is the positive direction
  const yaw = -shape(sticks.left.x, shaping) * limits.maxYawRateDps * 10;
  return {
    throttlePermille: throttleOf(sticks.left.y),
    rollCdeg: Math.round(clamp(roll, -angle, angle)),
    pitchCdeg: Math.round(clamp(pitch, -angle, angle)),
    // `|| 0` turns a negative zero into zero
    yawRateDdps: Math.round(yaw) || 0,
  };
}

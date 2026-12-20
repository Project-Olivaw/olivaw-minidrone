/**
 * Two sticks to one setpoint.
 *
 * Sticks report x and y in -1..1, up and right positive. Which stick carries what is the
 * stick mode, as on a radio transmitter:
 * - mode 2 (the default): left is throttle (up) and turn; right is forward and sideways;
 * - mode 1: left is forward and turn; right is throttle (up) and sideways.
 * The throttle axis stays where the thumb leaves it; every other axis springs to centre.
 * Up is forward (nose down), right is move right (left side up) or a clockwise turn.
 */

export interface Sticks {
  left: { x: number; y: number };
  right: { x: number; y: number };
}

export const STICK_MODES = [2, 1] as const;
export type StickMode = (typeof STICK_MODES)[number];
export type Side = 'left' | 'right';

/** The stick whose vertical axis is the throttle. */
export function throttleSide(mode: StickMode): Side {
  return mode === 2 ? 'left' : 'right';
}

/**
 * Sticks at rest: throttle at the bottom, everything else centred. This is where the sticks
 * go on STOP, when the app leaves the foreground and when the link is set up.
 */
export function restSticks(mode: StickMode): Sticks {
  const throttle = { x: 0, y: -1 };
  const centre = { x: 0, y: 0 };
  return mode === 2 ? { left: throttle, right: centre } : { left: centre, right: throttle };
}

/**
 * Where one stick goes when the finger lifts: the throttle axis keeps its place, every other
 * axis returns to centre. `y` is where the thumb left the stick.
 */
export function releasedStick(side: Side, mode: StickMode, y: number): { x: number; y: number } {
  return { x: 0, y: side === throttleSide(mode) ? y : 0 };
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

export const NEUTRAL: Sticks = restSticks(2);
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

/**
 * The pilot's own limits, never wider than the drone's: the drone clamps whatever is sent,
 * so a wider limit would only make the top of the stick travel do nothing.
 */
export function clampLimits(wanted: Limits, drone: Limits): Limits {
  const within = (v: number, max: number) => clamp(Number.isFinite(v) ? v : max, 1, max);
  return {
    maxAngleDeg: within(wanted.maxAngleDeg, drone.maxAngleDeg),
    maxYawRateDps: within(wanted.maxYawRateDps, drone.maxYawRateDps),
  };
}

/** What goes on the air. Trims shift roll and pitch only, and never past the angle limit. */
export function toSetpoint(
  sticks: Sticks,
  shaping: Shaping,
  limits: Limits,
  trims: Trims,
  mode: StickMode = 2,
): Setpoint {
  const angle = limits.maxAngleDeg * 100;
  const throttleY = mode === 2 ? sticks.left.y : sticks.right.y;
  const pitchY = mode === 2 ? sticks.right.y : sticks.left.y;
  const roll = shape(sticks.right.x, shaping) * angle + trims.rollCdeg;
  const pitch = shape(pitchY, shaping) * angle + trims.pitchCdeg;
  // stick right is a clockwise turn, and counter-clockwise is the positive direction
  const yaw = -shape(sticks.left.x, shaping) * limits.maxYawRateDps * 10;
  return {
    throttlePermille: throttleOf(throttleY),
    rollCdeg: Math.round(clamp(roll, -angle, angle)),
    pitchCdeg: Math.round(clamp(pitch, -angle, angle)),
    // `|| 0` turns a negative zero into zero
    yawRateDdps: Math.round(yaw) || 0,
  };
}

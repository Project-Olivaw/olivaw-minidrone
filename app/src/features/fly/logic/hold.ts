/** Hold-to-arm: the button must stay pressed this long, and releasing early does nothing. */
export const ARM_HOLD_MS = 1500;

/** 0..1 for the ring around the button. */
export function holdProgress(pressedAtMs: number | null, nowMs: number): number {
  if (pressedAtMs === null) return 0;
  return Math.max(0, Math.min(1, (nowMs - pressedAtMs) / ARM_HOLD_MS));
}

/** Battery charge as a rough share of the usable range, for the pill. Voltage sags under load. */
export function batteryShare(vbatMv: number, criticalMv: number, fullMv: number): number {
  return Math.max(0, Math.min(1, (vbatMv - criticalMv) / (fullMv - criticalMv)));
}

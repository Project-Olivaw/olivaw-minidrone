/**
 * A fixed-rate clock for the command stream.
 *
 * The phone's timer is late by a few milliseconds every time and can stall for much longer
 * (a garbage collection, the app leaving the foreground). Two rules follow:
 * - no drift: the next deadline is counted from the previous deadline, not from when the
 *   timer happened to fire, so the average rate is the configured rate;
 * - no burst: after a stall the missed periods are dropped, never sent in a row.
 */
export class FixedRate {
  private nextMs: number | null = null;

  constructor(readonly periodMs: number) {}

  /** True once per period. Call it more often than the period. */
  due(nowMs: number): boolean {
    if (this.nextMs === null || nowMs < this.nextMs - 10 * this.periodMs) {
      // first call, or the clock went backwards: start again from here
      this.nextMs = nowMs + this.periodMs;
      return true;
    }
    if (nowMs < this.nextMs) return false;
    this.nextMs += this.periodMs;
    if (this.nextMs <= nowMs) this.nextMs = nowMs + this.periodMs;
    return true;
  }

  /** The next call to `due` is true. */
  reset(): void {
    this.nextMs = null;
  }
}

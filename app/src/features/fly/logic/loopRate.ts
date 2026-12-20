/**
 * The drone's measured mean control loop rate, from Status frames (`docs/protocol.md`):
 * `ticks` and `ms` are on the same clock, so two frames give
 * `(ticks_b - ticks_a) * 1000 / (ms_b - ms_a)` even when frames between them were lost.
 */
import type { Status } from '../../link/logic/replies';

/** The rate is averaged over at least this much of the drone's clock, and at most twice it. */
const WINDOW_MS = 1000;

export class LoopRate {
  private from: Status | null = null;
  private to: Status | null = null;

  add(status: Status): void {
    if (!this.from || status.ms < this.from.ms) {
      // the first frame, or a clock that went back: a rebooted drone, start again
      this.from = status;
      this.to = null;
      return;
    }
    if (status.ms - this.from.ms < WINDOW_MS) return;
    if (this.to && status.ms - this.from.ms > 2 * WINDOW_MS) this.from = this.to;
    this.to = status;
  }

  /** Hz, or null until two frames far enough apart have arrived. */
  hz(): number | null {
    if (!this.from || !this.to || this.to.ms <= this.from.ms) return null;
    return (((this.to.ticks - this.from.ticks) >>> 0) * 1000) / (this.to.ms - this.from.ms);
  }
}

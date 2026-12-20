/**
 * Round-trip time from pings: the drone answers a Ping with an Ack that carries the ping's
 * sequence number (`docs/protocol.md`), so the time between the two is the latency.
 */
const KEEP = 5;

export class Latency {
  private sent = new Map<number, number>();
  private samples: number[] = [];
  private lastAnswerMs: number | null = null;

  constructor(private readonly staleMs: number) {}

  /** A ping with this sequence number went out. */
  pinged(seq: number, nowMs: number): void {
    this.sent.set(seq, nowMs);
    for (const [s, at] of this.sent) if (nowMs - at > this.staleMs) this.sent.delete(s);
  }

  /** An Ack for a ping came back. Unknown or repeated sequence numbers are ignored. */
  answered(seq: number, nowMs: number): void {
    const at = this.sent.get(seq);
    if (at === undefined) return;
    this.sent.delete(seq);
    this.samples = [...this.samples, Math.max(0, nowMs - at)].slice(-KEEP);
    this.lastAnswerMs = nowMs;
  }

  /** The median of the last few round trips, or null when no ping was answered lately. */
  ms(nowMs: number): number | null {
    if (this.lastAnswerMs === null || nowMs - this.lastAnswerMs > this.staleMs) return null;
    const sorted = [...this.samples].sort((a, b) => a - b);
    return sorted[Math.floor(sorted.length / 2)] ?? null;
  }
}

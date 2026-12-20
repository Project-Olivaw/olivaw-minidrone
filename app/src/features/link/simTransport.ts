/**
 * The simulated wire: frames go to a `SimDrone` in this process instead of a socket.
 * Latency and loss are applied in both directions, so the pilot logic is exercised the way
 * a bad radio link would exercise it. Selected in the developer menu.
 */
import type { SimDrone } from './logic/simDrone';
import type { Transport } from './transport';

export interface SimLink {
  /** One-way delay, milliseconds. */
  latencyMs: number;
  /** Share of datagrams dropped in each direction, 0..1. */
  loss: number;
}

const STEP_MS = 10;

/** A small deterministic generator, so a lossy run can be repeated in a test. */
export function mulberry32(seed: number): () => number {
  let a = seed >>> 0;
  return () => {
    a = (a + 0x6d2b79f5) >>> 0;
    let t = a;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

export function simTransport(
  drone: SimDrone,
  link: () => SimLink,
  now: () => number = Date.now,
  random: () => number = mulberry32(2392),
): Transport {
  let deliver: ((bytes: Uint8Array) => void) | null = null;
  let timer: ReturnType<typeof setInterval> | null = null;
  const pending = new Set<ReturnType<typeof setTimeout>>();

  /** Run `action` after the link's delay, unless the datagram is lost or the wire closes. */
  const carry = (action: () => void) => {
    const { latencyMs, loss } = link();
    if (random() < loss) return;
    if (latencyMs <= 0) {
      action();
      return;
    }
    const t = setTimeout(() => {
      pending.delete(t);
      action();
    }, latencyMs);
    pending.add(t);
  };
  const toPhone = (frames: Uint8Array[]) => {
    for (const frame of frames) carry(() => deliver?.(frame));
  };

  return {
    open(onDatagram) {
      deliver = onDatagram;
      timer = setInterval(() => toPhone(drone.step(now())), STEP_MS);
    },
    send(bytes) {
      if (!deliver) return;
      const copy = Uint8Array.from(bytes);
      carry(() => {
        if (deliver) toPhone(drone.receive(now(), copy));
      });
    },
    close() {
      deliver = null;
      if (timer) clearInterval(timer);
      timer = null;
      for (const t of pending) clearTimeout(t);
      pending.clear();
    },
  };
}

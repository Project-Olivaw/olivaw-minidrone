import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';

import { encodeCommand } from './logic/commands';
import { decodeReply } from './logic/replies';
import { SimDrone } from './logic/simDrone';
import { simTransport } from './simTransport';

const config = {
  telemetryHz: 50,
  linkTimeoutMs: 400,
  armThrottlePermille: 50,
  armLevelDeg: 10,
  maxAngleDeg: 25,
  maxYawRateDps: 180,
  batteryLowMv: 3500,
  batteryCriticalMv: 3200,
};

describe('simulated transport', () => {
  beforeEach(() => vi.useFakeTimers());
  afterEach(() => vi.useRealTimers());

  function open(link: { latencyMs: number; loss: number }) {
    const got: string[] = [];
    const wire = simTransport(new SimDrone(config), () => link);
    wire.open(
      (bytes) => {
        const reply = decodeReply(bytes);
        got.push(reply.ok ? reply.reply.type : reply.error);
      },
      () => {},
    );
    return { wire, got };
  }

  it('carries a ping there and its answer back, after the delay each way', () => {
    const { wire, got } = open({ latencyMs: 30, loss: 0 });
    wire.send(encodeCommand(1, { type: 'ping' }));
    vi.advanceTimersByTime(59);
    expect(got).toEqual([]);
    vi.advanceTimersByTime(2);
    expect(got).toEqual(['ack']);
    vi.advanceTimersByTime(1000);
    expect(got.filter((type) => type === 'telemetry').length).toBeGreaterThan(40);
    wire.close();
  });

  it('loses everything on a dead link, and goes quiet when closed', () => {
    const dead = open({ latencyMs: 0, loss: 1 });
    dead.wire.send(encodeCommand(1, { type: 'ping' }));
    vi.advanceTimersByTime(1000);
    expect(dead.got).toEqual([]);
    dead.wire.close();

    const { wire, got } = open({ latencyMs: 50, loss: 0 });
    wire.send(encodeCommand(1, { type: 'ping' }));
    vi.advanceTimersByTime(500);
    const before = got.length;
    expect(before).toBeGreaterThan(0);
    wire.close();
    wire.send(encodeCommand(2, { type: 'ping' }));
    vi.advanceTimersByTime(1000);
    expect(got.length).toBe(before);
  });
});

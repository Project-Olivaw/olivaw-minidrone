/**
 * The pilot logic against the simulated drone, over a pretend radio that loses datagrams:
 * the safety rules as whole flights, not as single calls.
 */
import { describe, expect, it } from 'vitest';

import { SimDrone } from '../../link/logic/simDrone';
import { mulberry32 } from '../../link/simTransport';
import { Pilot } from './pilot';
import { restSticks, toSetpoint, type Setpoint, type Sticks } from './sticks';

const DRONE = {
  setpointHz: 50,
  telemetryHz: 50,
  linkTimeoutMs: 400,
  armThrottlePermille: 50,
  armLevelDeg: 10,
  maxAngleDeg: 25,
  maxYawRateDps: 180,
  batteryLowMv: 3500,
  batteryCriticalMv: 3200,
};
const shaping = { deadzone: 0.08, expo: 1.6 };
const limits = { maxAngleDeg: 25, maxYawRateDps: 180 };
const trims = { rollCdeg: 0, pitchCdeg: 0 };

/** A phone and a drone joined by a link that drops a share of the datagrams each way. */
class Flight {
  pilot = new Pilot({ ...DRONE, stopRepeatMs: 40, pingHz: 2 });
  drone = new SimDrone(DRONE);
  sticks: Sticks = restSticks(2);
  now = 0;
  /** False: the radio is gone, nothing passes in either direction. */
  radio = true;
  private random: () => number;

  constructor(
    private loss = 0,
    seed = 1,
  ) {
    this.random = mulberry32(seed);
  }

  get stick(): Setpoint {
    return toSetpoint(this.sticks, shaping, limits, trims);
  }

  private passes(): boolean {
    return this.radio && this.random() >= this.loss;
  }

  run(ms: number): void {
    const end = this.now + ms;
    while (this.now < end) {
      this.now += 10;
      this.pilot.tick(this.now, this.stick);
      const back: Uint8Array[] = [];
      for (const frame of this.pilot.take())
        if (this.passes()) back.push(...this.drone.receive(this.now, frame));
      back.push(...this.drone.step(this.now));
      for (const frame of back) if (this.passes()) this.pilot.onDatagram(this.now, frame);
    }
  }
}

/** The duty the drone is driving its motors with, read from the telemetry it emits. */
function dutyOf(f: Flight): number {
  return f.pilot.telemetry?.dutyPermille[0] ?? -1;
}

describe('whole flights against the simulated drone', () => {
  it('arms, flies under the tether cap, and stops', () => {
    const f = new Flight();
    f.pilot.setThrottleCap(300);
    f.run(2500);
    expect(f.pilot.telemetry?.state).toBe('disarmed');
    expect(f.pilot.arm(f.now, f.stick)).toBeNull();
    f.run(100);
    expect(f.pilot.armed()).toBe(true);
    f.sticks = { left: { x: 0, y: 1 }, right: { x: 1, y: 0 } };
    f.run(1500);
    expect(dutyOf(f)).toBe(300);
    expect(f.pilot.telemetry?.rpyCdeg[0]).toBeGreaterThan(2000);
    expect(f.pilot.latencyMs(f.now)).not.toBeNull();
    f.pilot.stop();
    f.run(100);
    expect(f.pilot.telemetry?.state).toBe('disarmed');
    expect(f.pilot.telemetry?.reason).toBe('command');
    expect(dutyOf(f)).toBe(0);
    expect(f.pilot.stopPending()).toBe(false);
  });

  it('STOP gets through a link that loses most datagrams, on every seed tried', () => {
    let flights = 0;
    for (let seed = 1; seed <= 25; seed++) {
      const f = new Flight(0.7, seed);
      f.run(2500);
      for (let i = 0; i < 200 && f.drone.state(f.now) !== 'armed'; i++) {
        f.pilot.arm(f.now, f.stick);
        f.run(60);
      }
      if (f.drone.state(f.now) !== 'armed') continue; // this seed never got an arm through
      flights += 1;
      f.pilot.stop();
      f.run(2000);
      expect(f.drone.state(f.now), `seed ${seed}`).not.toBe('armed');
      expect(f.pilot.stopPending(), `seed ${seed}`).toBe(false);
    }
    expect(flights).toBeGreaterThanOrEqual(20);
  });

  it('with the radio gone the phone keeps sending STOP, and the drone lands itself', () => {
    const f = new Flight();
    f.run(2500);
    f.pilot.arm(f.now, f.stick);
    f.run(100);
    f.sticks = { left: { x: 0, y: 0.5 }, right: { x: 0, y: 0 } };
    f.run(500);
    expect(f.drone.state(f.now)).toBe('armed');
    f.radio = false;
    f.pilot.stop();
    f.run(300);
    expect(f.pilot.stopPending()).toBe(true);
    // the drone hears nothing: its own failsafe ramps down and disarms
    f.run(2200);
    expect(f.drone.state(f.now)).toBe('disarmed');
    expect(f.pilot.link(f.now)).toBe('lost');
    // the radio returns: the stop is finally answered, and nothing restarts
    f.radio = true;
    f.sticks = { left: { x: 0, y: 1 }, right: { x: 0, y: 0 } };
    f.run(500);
    expect(f.pilot.stopPending()).toBe(false);
    expect(f.drone.state(f.now)).toBe('disarmed');
    expect(dutyOf(f)).toBe(0);
  });

  it('sticks at rest ask for nothing: after a STOP the motors do not come back', () => {
    const f = new Flight();
    f.run(2500);
    f.pilot.arm(f.now, f.stick);
    f.run(100);
    f.sticks = { left: { x: 0, y: 0.8 }, right: { x: 0, y: 0 } };
    f.run(500);
    expect(dutyOf(f)).toBeGreaterThan(500);
    // STOP: the app also puts the sticks at rest (the store does this)
    f.pilot.stop();
    f.sticks = restSticks(2);
    f.run(200);
    expect(dutyOf(f)).toBe(0);
    // arming again with the stick down works, and the throttle is still zero until raised
    expect(f.pilot.arm(f.now, f.stick)).toBeNull();
    f.run(200);
    expect(f.pilot.armed()).toBe(true);
    expect(dutyOf(f)).toBe(0);
  });
});

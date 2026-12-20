/** The one simulated drone and its pretend radio link. The developer menu turns the knobs. */
import { DRONE } from '@/drone/params.generated';

import { SimDrone } from './logic/simDrone';
import type { SimLink } from './simTransport';

export const SIM_DEFAULTS = { latencyMs: 15, lossPercent: 0, batteryMv: 4000 } as const;

const link: SimLink = { latencyMs: SIM_DEFAULTS.latencyMs, loss: SIM_DEFAULTS.lossPercent / 100 };
let drone = new SimDrone(DRONE);

export const simBench = {
  drone: () => drone,
  link: () => link,
  setLink(latencyMs: number, lossPercent: number): void {
    link.latencyMs = Math.max(0, latencyMs);
    link.loss = Math.max(0, Math.min(100, lossPercent)) / 100;
  },
  setBatteryMv(mv: number): void {
    drone.batteryMv = Math.max(0, mv);
  },
  tip(): void {
    drone.tip();
  },
  /** Power cycle: a new drone that boots disarmed and calibrates again. */
  reboot(): void {
    const batteryMv = drone.batteryMv;
    drone = new SimDrone(DRONE);
    drone.batteryMv = batteryMv;
  },
};

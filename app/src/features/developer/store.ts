/** The knobs of the simulated drone, as state the developer screen can show. Not saved. */
import { create } from 'zustand';

import { SIM_DEFAULTS, simBench } from '@/features/link/simBench';

interface SimKnobs {
  latencyMs: number;
  lossPercent: number;
  batteryMv: number;
  set(patch: Partial<Pick<SimKnobs, 'latencyMs' | 'lossPercent' | 'batteryMv'>>): void;
}

export const useSimKnobs = create<SimKnobs>((set, get) => ({
  ...SIM_DEFAULTS,
  set: (patch) => {
    set(patch);
    const { latencyMs, lossPercent, batteryMv } = get();
    simBench.setLink(latencyMs, lossPercent);
    simBench.setBatteryMv(batteryMv);
  },
}));

import AsyncStorage from '@react-native-async-storage/async-storage';
import { create } from 'zustand';

import { DRONE } from '@/drone/params.generated';
import type { StickMode } from '@/features/fly/logic/sticks';
import type { TransportKind } from '@/features/link/transport';
import type { ThemeMode } from '@/ui/ThemeProvider';

export const BATTERY_UNITS = ['volts', 'percent'] as const;
export type BatteryUnit = (typeof BATTERY_UNITS)[number];

export interface Settings {
  deadzone: number;
  expo: number;
  /** The pilot's own limits; never wider than the drone's (`clampLimits`). */
  maxAngleDeg: number;
  maxYawRateDps: number;
  /** 2: throttle on the left stick. 1: throttle on the right stick. */
  stickMode: StickMode;
  batteryUnit: BatteryUnit;
  /** Client-side trims, hundredths of a degree. */
  trimRollCdeg: number;
  trimPitchCdeg: number;
  /**
   * False until the owner says the tethered bench passed (`docs/09-first-flight.md`).
   * While false the app asks the drone to cap the throttle at the rig limit.
   */
  freeFlight: boolean;
  haptics: boolean;
  themeMode: ThemeMode;
  /** Developer menu: the real drone over UDP, or the simulated one inside the app. */
  transport: TransportKind;
  /** Developer menu: another address for the drone. Empty: the drone's own (`DRONE.host`). */
  host: string;
}

export const DEFAULT_SETTINGS: Settings = {
  deadzone: 0.08,
  expo: 1.6,
  maxAngleDeg: DRONE.maxAngleDeg,
  maxYawRateDps: DRONE.maxYawRateDps,
  stickMode: 2,
  batteryUnit: 'volts',
  trimRollCdeg: 0,
  trimPitchCdeg: 0,
  freeFlight: false,
  haptics: true,
  themeMode: 'system',
  // A debug bundle can start somewhere else, for a simulator that nobody can tap:
  //   EXPO_PUBLIC_OLIVAW_TRANSPORT=sim pnpm start
  //   EXPO_PUBLIC_OLIVAW_HOST=127.0.0.1 pnpm start   (with `pnpm sim-drone` running)
  transport: process.env.EXPO_PUBLIC_OLIVAW_TRANSPORT === 'sim' ? 'sim' : 'udp',
  host: process.env.EXPO_PUBLIC_OLIVAW_HOST ?? '',
};

const KEY = '@olivaw/minidrone/settings/v1';

interface SettingsState {
  settings: Settings;
  hydrated: boolean;
  hydrate(): Promise<void>;
  update(patch: Partial<Settings>): void;
}

export const useSettings = create<SettingsState>((set, get) => ({
  settings: DEFAULT_SETTINGS,
  hydrated: false,
  hydrate: async () => {
    try {
      const raw = await AsyncStorage.getItem(KEY);
      if (raw)
        set({ settings: { ...DEFAULT_SETTINGS, ...(JSON.parse(raw) as Partial<Settings>) } });
    } catch {
      // Defaults are fine.
    } finally {
      set({ hydrated: true });
    }
  },
  update: (patch) => {
    const settings = { ...get().settings, ...patch };
    set({ settings });
    void AsyncStorage.setItem(KEY, JSON.stringify(settings)).catch(() => {});
  },
}));

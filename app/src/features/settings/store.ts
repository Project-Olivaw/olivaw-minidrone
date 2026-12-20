import AsyncStorage from '@react-native-async-storage/async-storage';
import { create } from 'zustand';

import type { ThemeMode } from '@/ui/ThemeProvider';

export interface Settings {
  deadzone: number;
  expo: number;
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
}

export const DEFAULT_SETTINGS: Settings = {
  deadzone: 0.08,
  expo: 1.6,
  trimRollCdeg: 0,
  trimPitchCdeg: 0,
  freeFlight: false,
  haptics: true,
  themeMode: 'system',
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

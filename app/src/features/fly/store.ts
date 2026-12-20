/** Glue: one Pilot, one socket, one timer. Screens read the snapshot and call the actions. */
import { create } from 'zustand';

import { DRONE } from '@/drone/params.generated';
import type { Info, Telemetry } from '@/features/link/logic/replies';
import { udpTransport, type Transport } from '@/features/link/transport';
import { useSettings } from '@/features/settings/store';

import { Pilot, type Answer, type ArmRefusal, type LinkState } from './logic/pilot';
import { NEUTRAL, toSetpoint, type Setpoint, type Sticks } from './logic/sticks';

const LIMITS = { maxAngleDeg: DRONE.maxAngleDeg, maxYawRateDps: DRONE.maxYawRateDps };
const TICK_MS = 10;
/** The screen redraws from telemetry at this rate; the radio runs faster. */
const SNAPSHOT_EVERY = 10;

interface FlyState {
  connected: boolean;
  link: LinkState;
  quality: number;
  telemetry: Telemetry | null;
  info: Info | null;
  answers: Answer[];
  error: string | null;
  /** Counts STOP presses: the throttle stick drops to the bottom when it changes. */
  stops: number;
  connect(): void;
  disconnect(): void;
  stop(): void;
  arm(): ArmRefusal | null;
  calibrate(what: 1 | 2): void;
  setSticks(patch: Partial<Sticks>): void;
}

let pilot = newPilot();
let transport: Transport | null = null;
let timer: ReturnType<typeof setInterval> | null = null;
let sticks: Sticks = NEUTRAL;
let ticks = 0;

function newPilot(): Pilot {
  return new Pilot({
    setpointHz: DRONE.setpointHz,
    linkTimeoutMs: DRONE.linkTimeoutMs,
    armThrottlePermille: DRONE.armThrottlePermille,
    telemetryHz: DRONE.telemetryHz,
  });
}

function setpoint(): Setpoint {
  const s = useSettings.getState().settings;
  return toSetpoint(sticks, { deadzone: s.deadzone, expo: s.expo }, LIMITS, {
    rollCdeg: s.trimRollCdeg,
    pitchCdeg: s.trimPitchCdeg,
  });
}

function flush(): void {
  for (const frame of pilot.take()) transport?.send(frame);
}

export const useFly = create<FlyState>((set, get) => ({
  connected: false,
  link: 'waiting',
  quality: 0,
  telemetry: null,
  info: null,
  answers: [],
  error: null,
  stops: 0,

  connect: () => {
    get().disconnect();
    pilot = newPilot();
    sticks = NEUTRAL;
    transport = udpTransport(DRONE.host, DRONE.udpPort);
    transport.open(
      (bytes) => pilot.onDatagram(Date.now(), bytes),
      (error) => set({ error }),
    );
    timer = setInterval(() => {
      const now = Date.now();
      const free = useSettings.getState().settings.freeFlight;
      pilot.setThrottleCap(free ? 1000 : DRONE.rigThrottleCapPermille);
      pilot.tick(now, setpoint());
      flush();
      ticks += 1;
      if (ticks % SNAPSHOT_EVERY === 0) {
        set({
          link: pilot.link(now),
          quality: pilot.quality(now),
          telemetry: pilot.telemetry,
          info: pilot.info,
          answers: pilot.answers,
        });
      }
    }, TICK_MS);
    set({
      connected: true,
      error: null,
      link: 'waiting',
      telemetry: null,
      info: null,
      answers: [],
    });
  },

  disconnect: () => {
    if (transport) {
      pilot.stop();
      flush();
      transport.close();
    }
    if (timer) clearInterval(timer);
    transport = null;
    timer = null;
    set({ connected: false, link: 'waiting', quality: 0 });
  },

  stop: () => {
    // throttle to zero on the phone as well, so releasing STOP does not bring the motors back
    sticks = { left: { x: 0, y: -1 }, right: sticks.right };
    pilot.stop();
    flush();
    set({ stops: get().stops + 1 });
  },

  arm: () => {
    const refusal = pilot.arm(Date.now(), setpoint());
    flush();
    return refusal;
  },

  calibrate: (what) => {
    pilot.calibrate(what);
    flush();
  },

  setSticks: (patch) => {
    sticks = { ...sticks, ...patch };
  },
}));

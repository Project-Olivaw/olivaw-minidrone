/**
 * Glue: one Pilot, one transport, one timer. Screens read the snapshot and call the actions.
 *
 * The link is opened once (root layout) and stays open across screens, so the connect screen
 * can show its state. Safe values are enforced here:
 * - `stop()` puts the sticks at rest on the phone as well, so nothing comes back by itself;
 * - leaving the foreground (a call, the app switcher, the lock button) is a stop;
 * - coming back opens a fresh socket and starts with a stop, so the pilot always resumes
 *   from a drone that was told to be disarmed.
 */
import { AppState, type AppStateStatus } from 'react-native';
import { create } from 'zustand';

import { DRONE } from '@/drone/params.generated';
import type { Info, Telemetry } from '@/features/link/logic/replies';
import { simBench } from '@/features/link/simBench';
import { simTransport } from '@/features/link/simTransport';
import type { Transport, TransportKind } from '@/features/link/transport';
import { udpTransport } from '@/features/link/udpTransport';
import { useSettings } from '@/features/settings/store';

import { Pilot, type Answer, type ArmRefusal, type LinkState } from './logic/pilot';
import {
  clampLimits,
  restSticks,
  toSetpoint,
  type Setpoint,
  type Side,
  type Sticks,
} from './logic/sticks';

const DRONE_LIMITS = { maxAngleDeg: DRONE.maxAngleDeg, maxYawRateDps: DRONE.maxYawRateDps };
const TICK_MS = 10;
/** The screen redraws from telemetry at this rate; the radio runs faster. */
const SNAPSHOT_EVERY = 10;

interface FlyState {
  connected: boolean;
  kind: TransportKind;
  link: LinkState;
  quality: number;
  latencyMs: number | null;
  telemetry: Telemetry | null;
  info: Info | null;
  answers: Answer[];
  error: string | null;
  /** A stop was sent and the drone has not acknowledged it yet. */
  stopPending: boolean;
  /** The throttle stick is up but held back until it has been lowered once. */
  throttleHeld: boolean;
  badFrames: number;
  /** The drone's measured control loop rate, Hz. */
  loopHz: number | null;
  /** Counts the times the sticks were put at rest: the stick views follow it. */
  rests: number;
  connect(): void;
  disconnect(): void;
  stop(): void;
  arm(): ArmRefusal | null;
  calibrate(what: 1 | 2): void;
  setStick(side: Side, x: number, y: number): void;
}

let pilot = newPilot();
let transport: Transport | null = null;
let timer: ReturnType<typeof setInterval> | null = null;
let sticks: Sticks = restSticks(2);
let ticks = 0;
let watching = false;

function newPilot(): Pilot {
  return new Pilot({
    setpointHz: DRONE.setpointHz,
    linkTimeoutMs: DRONE.linkTimeoutMs,
    armThrottlePermille: DRONE.armThrottlePermille,
    telemetryHz: DRONE.telemetryHz,
    stopRepeatMs: 40,
    pingHz: 2,
  });
}

function setpoint(): Setpoint {
  const s = useSettings.getState().settings;
  return toSetpoint(
    sticks,
    { deadzone: s.deadzone, expo: s.expo },
    clampLimits({ maxAngleDeg: s.maxAngleDeg, maxYawRateDps: s.maxYawRateDps }, DRONE_LIMITS),
    { rollCdeg: s.trimRollCdeg, pitchCdeg: s.trimPitchCdeg },
    s.stickMode,
  );
}

function flush(): void {
  for (const frame of pilot.take()) transport?.send(frame);
}

function snapshot(now: number) {
  return {
    link: pilot.link(now),
    quality: pilot.quality(now),
    latencyMs: pilot.latencyMs(now),
    telemetry: pilot.telemetry,
    info: pilot.info,
    answers: pilot.answers,
    stopPending: pilot.stopPending(),
    throttleHeld: pilot.throttleHeld(setpoint()),
    badFrames: pilot.badFrames,
    loopHz: pilot.loopHz(),
  };
}

function onAppState(status: AppStateStatus): void {
  const fly = useFly.getState();
  if (!fly.connected) return;
  if (status !== 'active') {
    fly.stop();
    return;
  }
  fly.connect();
  fly.stop();
}

export const useFly = create<FlyState>((set, get) => ({
  connected: false,
  kind: 'udp',
  link: 'waiting',
  quality: 0,
  latencyMs: null,
  telemetry: null,
  info: null,
  answers: [],
  error: null,
  stopPending: false,
  throttleHeld: false,
  badFrames: 0,
  loopHz: null,
  rests: 0,

  connect: () => {
    get().disconnect();
    const s = useSettings.getState().settings;
    pilot = newPilot();
    sticks = restSticks(s.stickMode);
    transport =
      s.transport === 'sim'
        ? simTransport(simBench.drone(), simBench.link)
        : udpTransport(s.host.trim() || DRONE.host, DRONE.udpPort);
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
      if (ticks % SNAPSHOT_EVERY === 0) set(snapshot(now));
    }, TICK_MS);
    if (!watching) {
      watching = true;
      AppState.addEventListener('change', onAppState);
    }
    set({
      ...snapshot(Date.now()),
      connected: true,
      kind: s.transport,
      error: null,
      rests: get().rests + 1,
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
    set({ connected: false, link: 'waiting', quality: 0, latencyMs: null, stopPending: false });
  },

  stop: () => {
    // rest on the phone as well, so releasing STOP does not bring the motors back
    sticks = restSticks(useSettings.getState().settings.stickMode);
    pilot.stop();
    flush();
    set({ rests: get().rests + 1, stopPending: true, throttleHeld: false });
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

  setStick: (side, x, y) => {
    sticks = { ...sticks, [side]: { x, y } };
  },
}));

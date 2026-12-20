# Olivaw Minidrone: the phone app

Reverse engineered, designed and simulated. Not built yet.

An Expo / React Native app that flies the drone over its own Wi-Fi network with two sticks.
It speaks the framed UDP protocol in `docs/protocol.md` to our firmware. It does not talk to
the vendor firmware (that one serves its own web page).

```sh
cd app
pnpm install
pnpm verify          # typecheck, lint, tests (60 tests, pure logic, on node)
pnpm ios             # development build on a connected iPhone
pnpm android         # development build on a connected Android phone
```

A **development build is required**: UDP needs a native module (`react-native-jsi-udp`), so the
app does not run in Expo Go. `ios/` and `android/` are build output, ignored by git; never
edit them.

## What it does

- **Two sticks.** Left: throttle (stays where you leave it) and turn. Right: forward / back
  and left / right (springs back to level).
- **Hold to arm**: 1.5 s, with the throttle stick down. The app shows what blocks arming
  (calibrating, no battery, not level, ...) before you try; the drone decides.
- **STOP** is always on the fly screen, acts on touch-down, is never disabled, and sends the
  stop command three times. It also drops the throttle stick to the bottom.
- **Telemetry**: link quality (share of telemetry frames that arrived in the last second),
  battery voltage, state, roll and pitch.
- **Trims** for roll and pitch, kept on the phone, 0.25 degree per press, at most 5 degrees.
- **Tethered mode by default**: until "Free flight" is turned on in Settings, the app asks
  the drone to cap the throttle at 30 percent (the tether rig limit) and shows the cap.

The app sends no throttle unless the drone itself reports that it is armed and telemetry is
fresh, whatever the stick says.

## Layout

| Path | What |
|---|---|
| `src/features/link/logic/` | the protocol in pure TypeScript, tested against `../fixtures/proto.json` |
| `src/features/link/transport.ts` | the only file that knows the UDP library |
| `src/features/fly/logic/` | sticks to setpoint, the `Pilot` state machine, hold-to-arm; pure, tested |
| `src/features/fly/store.ts` | one `Pilot`, one socket, one 100 Hz timer |
| `src/features/fly/components/`, `src/app/` | the screens |
| `src/drone/params.generated.ts` | generated from `hardware/params.toml` by `cd sim && uv run mini codegen` |
| `src/ui/theme.ts` | every visual constant; `theme.test.ts` checks contrast |
| `scripts/icon.py` | draws the icon (`uv run --with pillow python scripts/icon.py assets/images`) |

Conventions are those of `olivaw-pilot`: same Expo SDK line, pnpm, TypeScript strict, pure
logic under `logic/` with no React or native import (enforced by eslint).

## What has and has not been checked

- Checked: `pnpm verify`, `npx expo-doctor` (21 of 21), and `npx expo export --platform ios`
  bundles the JavaScript.
- Not checked: a native build, and anything on a phone. In particular
  `react-native-jsi-udp` 1.3.0 installs itself through the legacy native-module bridge; it has
  not been run here under React Native 0.86. If it fails to load, replace the body of
  `src/features/link/transport.ts`; nothing else imports the library.
- iOS asks for local network permission the first time a datagram is sent
  (`NSLocalNetworkUsageDescription` is set in `app.json`).

# Olivaw Minidrone: the phone app

Reverse engineered, designed and simulated. Not built yet.

**Nothing here was tested against a real drone.** The drone is a bag of parts and no radio
frame has ever left this app for one. What was checked, and how, is at the end.

An Expo / React Native app that flies the drone over its own Wi-Fi network with two sticks.
It speaks the framed UDP protocol in `docs/protocol.md` (version 2) to our firmware. It does
not talk to the vendor firmware (that one serves its own web page).

## Run it

```sh
cd app
pnpm install
pnpm verify          # typecheck, lint, tests (pure logic, on node)
pnpm ios             # development build on a connected iPhone
pnpm android         # development build on a connected Android phone
pnpm start           # the bundler, once a development build is installed
```

**A development build is required. Expo Go will not work**: UDP is native code (the local
module `modules/olivaw-udp`), and Expo Go only contains Expo's own modules. Without the module
the connect screen says that UDP needs a development build instead of failing silently.

`ios/` and `android/` are build output, ignored by git and rebuilt by `pnpm prebuild`. Never
edit them: every native setting comes from `app.json`, `plugins/` and `modules/`.

With no drone, open Settings, Developer and choose **Simulated**: a small simulated drone in
TypeScript answers inside the app. To exercise the real UDP path with no drone, run the same
simulated drone as a UDP server on the computer and point the app at it:

```sh
pnpm sim-drone       # listens on UDP 2392
# Settings, Developer, Real drone, drone address:
#   127.0.0.1 from the iOS simulator, 10.0.2.2 from the Android emulator
# or start the debug bundle already pointed there, for a simulator nobody can tap:
EXPO_PUBLIC_OLIVAW_HOST=127.0.0.1 pnpm start
EXPO_PUBLIC_OLIVAW_TRANSPORT=sim pnpm start      # or already on the in-app simulated drone
```

Those two variables only set the defaults of a fresh install. A debug build also takes the
developer screen's values from a link, `olivawminidrone://developer?transport=sim&loss=20`
(iOS asks to confirm before it opens the app).

## What it does

- **Connect screen**: how to join the drone's network, and the live link: state, latency
  (round trip of a ping), share of telemetry received, battery, firmware and protocol version.
- **Fly screen**, landscape, two sticks. Mode 2 by default: left is throttle and turn, right
  is forward and sideways. The throttle axis stays where the thumb leaves it; every other
  axis springs back to centre when the finger lifts.
- **Hold to arm**: 1.5 s. The screen says what blocks arming before you try.
- **STOP**: always on the fly screen, never disabled, acts when the finger lands.
- **Telemetry**: link quality and latency, battery, state and why the motors last stopped,
  roll and pitch, the throttle cap.
- **Trims** for roll and pitch, kept on the phone, 0.25 degree per press, at most 5 degrees.
- **Settings**: stick mode, largest tilt and fastest turn (never more than the drone allows),
  stick curve and dead zone, battery in volts or percent, free flight, haptics, appearance.
- **Developer menu**: real or simulated drone, the simulated radio's delay and loss, its
  battery, "tip over", the drone address, link diagnostics.

No ads, no analytics, no accounts.

## The safety rules

The drone's firmware is what keeps people safe: it boots disarmed, stops on a lost link, a
tumble or a dead IMU, and always obeys Stop. The phone only ever asks for less. Its own
rules, each one a unit test (`pilot.test.ts`, `flight.test.ts`, `sticks.test.ts`,
`scheduler.test.ts`):

1. **STOP is repeated until the drone answers.** Three frames at once, then one every 40 ms
   until an Ack `ok` for one of them arrives, with no limit. The screen says so while it
   waits. STOP is never gated by the link state, the drone state or anything else.
2. **STOP also puts the sticks at rest on the phone** (throttle at the bottom, the rest
   centred), so lifting the finger does not bring the motors back.
3. **Leaving the foreground is a STOP**: a call, the app switcher, the lock button. Coming
   back opens a fresh socket and starts with a STOP. Leaving the fly screen is a STOP too.
4. **No throttle unless the drone says it is armed and telemetry is fresh** (400 ms), and
   never while a STOP is unanswered.
5. **A raised stick never starts the motors.** After arming, a lost link or a STOP, the
   throttle stays zero until the stick has been at the bottom once.
6. **Arming is only requested** with the throttle stick down, fresh telemetry, no STOP
   pending, a firmware that speaks this protocol version, and the throttle cap confirmed by
   telemetry. Then the drone decides.
7. **Tethered mode by default**: until "Free flight" is turned on, the app asks the drone to
   cap the throttle at 30 percent (the tether rig limit) and does not send more itself.
8. **Commands at a fixed rate**: setpoints at 50 Hz from a scheduler that does not drift
   with a late timer and does not burst after a stall. They are the drone's heartbeat: if
   the app dies, the drone ramps down and disarms by itself.

What the phone cannot do: a phone that is frozen, out of range or out of battery sends
nothing. That case belongs to the drone's failsafe, which is why rule 8 matters.

## Layout

| Path | What |
|---|---|
| `src/features/link/logic/` | the protocol in pure TypeScript (both directions), the simulated drone; tested against `../fixtures/proto.json`, read in place |
| `src/features/link/transport.ts` | the wire as an interface |
| `src/features/link/udpTransport.ts` | the real wire; the only file that imports the native module |
| `src/features/link/simTransport.ts`, `simBench.ts` | the simulated wire, with delay and loss |
| `modules/olivaw-udp/` | local Expo module: one UDP socket (Swift `NWConnection`, Kotlin `DatagramSocket` bound to the Wi-Fi network) |
| `src/features/fly/logic/` | sticks to setpoint, the `Pilot` state machine, the fixed-rate scheduler, latency, arming blockers; pure, tested |
| `src/features/fly/store.ts` | one `Pilot`, one transport, one 100 Hz timer, the foreground rule |
| `src/features/fly/components/`, `src/app/` | the screens: `index` (connect), `fly`, `settings`, `developer` |
| `src/drone/params.generated.ts` | generated from `hardware/params.toml` by `cd sim && uv run mini codegen` |
| `src/ui/theme.ts` | every visual constant; `theme.test.ts` checks contrast in both schemes |
| `plugins/withSceneLifecycle.js` | adopts the UIScene lifecycle, which iOS 27 requires at launch (copied verbatim from `sesame-pilot`) |
| `scripts/sim-drone.ts` | the simulated drone as a UDP server on the computer |
| `scripts/icon.py` | draws the icon (`uv run --with pillow python scripts/icon.py assets/images`) |
| `PROTOCOL-REQUESTS.md` | what the app had to choose because the protocol document does not say |

Conventions are those of `olivaw-pilot` and `sesame-pilot`: Expo SDK 57, pnpm, TypeScript
strict, expo-router, Zustand, one `theme.ts`, pure logic under `logic/` with no React or
native import (eslint enforces it), `pnpm verify` green before anything is called done.

## Libraries, and why

| Library | Version | Why |
|---|---|---|
| expo, react-native | 57.0.x, 0.86.3 | the house line (`olivaw-pilot`); New Architecture only |
| `modules/olivaw-udp` | local | UDP. See below |
| react-native-gesture-handler | 2.32 | sticks and STOP: independent touches, so STOP works with both thumbs down |
| react-native-reanimated, worklets | 4.5.1, 0.10.1 | the stick thumb follows the finger off the JavaScript thread |
| zustand | 5 | stores, as in the house apps |
| vitest | 4 | tests of the pure modules on node |
| tsx | dev only | runs `scripts/sim-drone.ts` |

**Why a local UDP module and not a library.** The first version of this app used
`react-native-jsi-udp` 1.3.0. That is still its `latest` release on npm (November 2024) and it
does not compile under the New Architecture, the only one React Native 0.86 has: its header
imports a generated spec the package never declares. The fix is only in `1.4.0-beta` releases,
and on both platforms the package reaches into bridge internals to install itself. The other
candidate, `react-native-udp`, was last released in January 2023. A UDP socket to one address
is about a hundred lines per platform with the Expo Modules API, which is how `sesame-pilot`
already does its network code, and it let the Android side bind the socket to the Wi-Fi
network: the drone's access point has no internet, so Android keeps its default route on
mobile data and a plain socket would send the drone's datagrams there.

## What has and has not been checked

Checked on this computer (2026-12-20):

- `pnpm verify`: typecheck, lint, and the unit tests, including the protocol in both
  directions against the shared fixtures and whole simulated flights over a lossy link.
- The iOS app builds for the simulator (Xcode 27) and starts on an iOS 27 simulator. Before
  `plugins/withSceneLifecycle.js` was added it did not start at all: UIKit stopped it at
  launch for not adopting the scene lifecycle.
- **The real UDP path on the iOS simulator**, against `pnpm sim-drone` on the same computer:
  the connect screen showed the link live, 100 percent of telemetry, a latency of a few
  milliseconds, the battery and the firmware line; the simulated drone counted about 52
  frames a second from the app (50 setpoints and 2 pings); the fly screen showed the 30
  percent cap accepted and "Hold to arm" free. So the Swift half of `modules/olivaw-udp`
  sends and receives.
- The Kotlin half of `modules/olivaw-udp` compiles (`./gradlew :olivaw-udp:compileDebugKotlin`).

Not checked, by anyone:

- **Anything against a real drone, or on a real phone.**
- The Android module at run time, including the Wi-Fi binding it exists for.
- Touch: the sticks, hold-to-arm and STOP were never pressed, by a finger or by a script
  (the simulator here could not be tapped). In particular that STOP fires while two sticks
  are held, on both platforms, and that the fly screen fits a small phone.
- The settings and developer screens were not looked at on a device.
- The iOS Local Network permission prompt and what the link shows when it is refused (the
  simulator does not ask).
- What iOS and Android do to the socket and the timers when the app leaves the foreground
  (rule 3 is tested as logic, not on a device).
- Latency and telemetry loss figures on a real radio link.

## Sources

Opened while writing this app, so the next person can check or go further:

- The protocol: `../docs/protocol.md`, `../fixtures/proto.json`, `../firmware/mini-proto`,
  `../firmware/mini-core/src/supervisor.rs` (the behaviour the simulated drone imitates).
- House style: `../../olivaw-pilot` (CLAUDE.md, theme, joystick), `../../sesame-pilot`
  (local Expo module `modules/sesame-net`, `plugins/withSceneLifecycle.js`).
- react-native-jsi-udp, "Build fails on managed Expo with New Architecture":
  https://github.com/mybigday/react-native-jsi-udp/issues/25 and its releases:
  https://www.npmjs.com/package/react-native-jsi-udp?activeTab=versions
- react-native-udp releases: https://www.npmjs.com/package/react-native-udp?activeTab=versions
- Expo Modules API (Events, Function, OnDestroy): https://docs.expo.dev/modules/module-api/
- Expo development builds: https://docs.expo.dev/develop/development-builds/introduction/
- Android `Network.bindSocket(DatagramSocket)` ("the socket must not be connected"):
  https://developer.android.com/reference/android/net/Network

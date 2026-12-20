import { useRouter } from 'expo-router';
import { Switch } from 'react-native';

import { DRONE } from '@/drone/params.generated';
import { DEFAULT_SETTINGS, useSettings } from '@/features/settings/store';
import { Button } from '@/ui/Button';
import { Choice, Row, Stepper } from '@/ui/Row';
import { Screen } from '@/ui/Screen';
import { useTheme } from '@/ui/ThemeProvider';

export default function SettingsScreen() {
  const t = useTheme();
  const router = useRouter();
  const s = useSettings((x) => x.settings);
  const update = useSettings((x) => x.update);
  return (
    <Screen
      title="Settings"
      action={<Button label="Done" tone="quiet" onPress={() => router.back()} />}
    >
      <Row
        title="Free flight"
        detail={`Off: the drone caps the throttle at ${DRONE.rigThrottleCapPermille / 10} percent, for the tether rig. Turn it on only after the tethered bench has passed (docs/09-first-flight.md).`}
      >
        <Switch
          value={s.freeFlight}
          onValueChange={(freeFlight) => update({ freeFlight })}
          trackColor={{ true: t.colors.bad, false: t.colors.borderStrong }}
        />
      </Row>
      <Row
        title="Stick mode"
        detail="Mode 2: throttle and turn on the left stick. Mode 1: throttle on the right stick, forward and back on the left."
      >
        <Choice
          value={s.stickMode}
          options={[
            { value: 2, label: 'Mode 2' },
            { value: 1, label: 'Mode 1' },
          ]}
          onChange={(stickMode) => update({ stickMode })}
        />
      </Row>
      <Row
        title="Largest tilt"
        detail={`What a full stick asks for, in degrees. The drone itself stops at ${DRONE.maxAngleDeg}.`}
      >
        <Stepper
          value={s.maxAngleDeg}
          step={5}
          min={5}
          max={DRONE.maxAngleDeg}
          unit=" deg"
          onChange={(maxAngleDeg) => update({ maxAngleDeg })}
        />
      </Row>
      <Row
        title="Fastest turn"
        detail={`What a full stick asks for, in degrees per second. The drone itself stops at ${DRONE.maxYawRateDps}.`}
      >
        <Stepper
          value={s.maxYawRateDps}
          step={30}
          min={30}
          max={DRONE.maxYawRateDps}
          unit=" deg/s"
          onChange={(maxYawRateDps) => update({ maxYawRateDps })}
        />
      </Row>
      <Row title="Stick curve" detail="1.0 is linear. Larger is gentler near the centre.">
        <Stepper
          value={s.expo}
          step={0.2}
          min={1}
          max={3}
          digits={1}
          onChange={(expo) => update({ expo })}
        />
      </Row>
      <Row title="Stick dead zone" detail="Travel around the centre that does nothing.">
        <Stepper
          value={s.deadzone}
          step={0.02}
          min={0}
          max={0.3}
          digits={2}
          onChange={(deadzone) => update({ deadzone })}
        />
      </Row>
      <Row
        title="Trims"
        detail={`Roll ${(s.trimRollCdeg / 100).toFixed(2)} deg, pitch ${(s.trimPitchCdeg / 100).toFixed(2)} deg. Kept on this phone; a drone that needs a lot of trim needs its level calibration instead.`}
      >
        <Button
          label="Zero"
          tone="quiet"
          onPress={() => update({ trimRollCdeg: 0, trimPitchCdeg: 0 })}
        />
      </Row>
      <Row title="Battery shown in">
        <Choice
          value={s.batteryUnit}
          options={[
            { value: 'volts', label: 'volts' },
            { value: 'percent', label: 'percent' },
          ]}
          onChange={(batteryUnit) => update({ batteryUnit })}
        />
      </Row>
      <Row title="Haptics">
        <Switch value={s.haptics} onValueChange={(haptics) => update({ haptics })} />
      </Row>
      <Row title="Appearance">
        <Choice
          value={s.themeMode}
          options={[
            { value: 'system', label: 'system' },
            { value: 'light', label: 'light' },
            { value: 'dark', label: 'dark' },
          ]}
          onChange={(themeMode) => update({ themeMode })}
        />
      </Row>
      <Row
        title="Developer"
        detail={
          s.transport === 'sim'
            ? 'The app is talking to the simulated drone.'
            : 'Simulated drone, link diagnostics.'
        }
      >
        <Button label="Open" tone="quiet" onPress={() => router.push('/developer')} />
      </Row>
      <Button
        label="Restore defaults"
        tone="quiet"
        onPress={() => update({ ...DEFAULT_SETTINGS, transport: s.transport, host: s.host })}
      />
    </Screen>
  );
}

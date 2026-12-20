import { useRouter } from 'expo-router';
import { Switch, View } from 'react-native';

import { DRONE } from '@/drone/params.generated';
import { DEFAULT_SETTINGS, useSettings } from '@/features/settings/store';
import { Button } from '@/ui/Button';
import { Screen } from '@/ui/Screen';
import { THEME_MODES, useTheme } from '@/ui/ThemeProvider';
import { Text } from '@/ui/Text';

function Row({
  title,
  detail,
  children,
}: {
  title: string;
  detail?: string;
  children: React.ReactNode;
}) {
  const t = useTheme();
  return (
    <View
      style={{
        flexDirection: 'row',
        alignItems: 'center',
        gap: t.spacing.lg,
        padding: t.spacing.md,
        borderRadius: t.radii.control,
        backgroundColor: t.colors.surface,
        borderWidth: t.sizes.line,
        borderColor: t.colors.border,
      }}
    >
      <View style={{ flex: 1 }}>
        <Text variant="bodyStrong">{title}</Text>
        {detail ? (
          <Text variant="bodySmall" color="textMuted">
            {detail}
          </Text>
        ) : null}
      </View>
      {children}
    </View>
  );
}

function Stepper({
  value,
  step,
  min,
  max,
  digits,
  onChange,
}: {
  value: number;
  step: number;
  min: number;
  max: number;
  digits: number;
  onChange: (v: number) => void;
}) {
  const t = useTheme();
  const move = (d: number) =>
    onChange(Math.min(max, Math.max(min, Math.round((value + d * step) * 100) / 100)));
  return (
    <View style={{ flexDirection: 'row', alignItems: 'center', gap: t.spacing.sm }}>
      <Button label="less" tone="quiet" onPress={() => move(-1)} />
      <Text variant="mono" style={{ minWidth: 44, textAlign: 'center' }}>
        {value.toFixed(digits)}
      </Text>
      <Button label="more" tone="quiet" onPress={() => move(1)} />
    </View>
  );
}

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
      <Row title="Haptics">
        <Switch value={s.haptics} onValueChange={(haptics) => update({ haptics })} />
      </Row>
      <Row title="Appearance">
        <View style={{ flexDirection: 'row', gap: t.spacing.sm }}>
          {THEME_MODES.map((mode) => (
            <Button
              key={mode}
              label={mode}
              tone={s.themeMode === mode ? 'primary' : 'quiet'}
              onPress={() => update({ themeMode: mode })}
            />
          ))}
        </View>
      </Row>
      <Button label="Restore defaults" tone="quiet" onPress={() => update(DEFAULT_SETTINGS)} />
    </Screen>
  );
}

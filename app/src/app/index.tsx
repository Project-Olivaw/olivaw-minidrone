import { useRouter } from 'expo-router';
import { View } from 'react-native';

import { DRONE } from '@/drone/params.generated';
import { batteryText, latencyText, linkText } from '@/features/fly/components/StatusBar';
import { useFly } from '@/features/fly/store';
import { useSettings } from '@/features/settings/store';
import { Button } from '@/ui/Button';
import { Screen } from '@/ui/Screen';
import { useTheme } from '@/ui/ThemeProvider';
import { Text } from '@/ui/Text';
import type { ColorToken } from '@/ui/theme';

const BEFORE = [
  'The pin check in the desktop app passed, with the propellers off.',
  'The drone is on its tether rig, or the tethered bench has passed and you are in a clear room.',
  'Eye protection on. Nobody within reach of the propellers.',
  'The battery is not swollen, not hot, and was charged under supervision.',
];

const LINK_HELP = {
  waiting: "Nothing heard yet. Is the phone on the drone's Wi-Fi network?",
  live: 'The drone is answering.',
  lost: 'The drone stopped answering. Check the Wi-Fi network and the battery.',
} as const;

function Step({ n, children }: { n: number; children: string }) {
  const t = useTheme();
  return (
    <View style={{ flexDirection: 'row', gap: t.spacing.md }}>
      <Text variant="mono" color="accent">
        {n}
      </Text>
      <Text style={{ flex: 1 }}>{children}</Text>
    </View>
  );
}

function Fact({
  label,
  value,
  tone = 'text',
}: {
  label: string;
  value: string;
  tone?: ColorToken;
}) {
  const t = useTheme();
  return (
    <View style={{ minWidth: t.sizes.fact }}>
      <Text variant="label" color="textFaint">
        {label}
      </Text>
      <Text variant="numeral" color={tone}>
        {value}
      </Text>
    </View>
  );
}

export default function Connect() {
  const t = useTheme();
  const router = useRouter();
  const { kind, link, quality, latencyMs, telemetry, info, error } = useFly();
  const settings = useSettings((s) => s.settings);
  const [linkValue, linkTone] = linkText(link, quality);
  const live = link === 'live' && telemetry !== null;
  const battery: [string, ColorToken] = live
    ? batteryText(telemetry, settings.batteryUnit)
    : ['--', 'textMuted'];
  const who = info
    ? `Firmware ${info.fw.join('.')}, protocol ${info.proto}${info.board === 255 ? ', simulated board' : ''}`
    : 'No information from the drone yet';
  return (
    <Screen
      title="Olivaw Minidrone"
      subtitle="Reverse engineered, designed and simulated. Not built yet."
      action={<Button label="Settings" tone="quiet" onPress={() => router.push('/settings')} />}
    >
      <View style={{ flexDirection: 'row', gap: t.spacing.xl }}>
        <View style={{ flex: 1, gap: t.spacing.sm }}>
          <Text variant="heading">Connect</Text>
          <Step n={1}>{`Power the drone. Its light blinks slowly while it waits.`}</Step>
          <Step n={2}>
            {`In the phone's Wi-Fi settings join ${DRONE.apSsidPrefix}xxxx, password ${DRONE.apPassword}. The phone will say the network has no internet: stay on it.`}
          </Step>
          <Step n={3}>
            {`Come back here. The first time, allow access to the local network. The link below turns live within a second.`}
          </Step>
        </View>
        <View style={{ flex: 1, gap: t.spacing.sm }}>
          <Text variant="heading">Before the motors turn</Text>
          {BEFORE.map((line) => (
            <Text key={line} color="textMuted">
              {line}
            </Text>
          ))}
        </View>
      </View>

      <View
        style={{
          padding: t.spacing.md,
          gap: t.spacing.sm,
          borderRadius: t.radii.panel,
          backgroundColor: t.colors.surface,
          borderWidth: t.sizes.line,
          borderColor: t.colors.border,
        }}
      >
        <View style={{ flexDirection: 'row', flexWrap: 'wrap', gap: t.spacing.xl }}>
          <Fact label="Link" value={link === 'live' ? 'live' : linkValue} tone={linkTone} />
          <Fact label="Latency" value={live ? latencyText(latencyMs) : '--'} />
          <Fact label="Telemetry received" value={live ? linkValue : '--'} tone={linkTone} />
          <Fact label="Battery" value={battery[0]} tone={battery[1]} />
          <Fact label="State" value={live ? telemetry.state.replace('_', ' ') : '--'} />
        </View>
        <Text variant="bodySmall" color={error ? 'bad' : 'textMuted'}>
          {error ?? `${LINK_HELP[link]} ${who}.`}
        </Text>
        {kind === 'sim' ? (
          <Text variant="bodySmall" color="warn">
            Simulated drone: nothing is sent over the radio. Change it in Settings, Developer.
          </Text>
        ) : null}
      </View>

      <View
        style={{
          padding: t.spacing.md,
          borderRadius: t.radii.control,
          backgroundColor: settings.freeFlight ? t.colors.badSoft : t.colors.warnSoft,
        }}
      >
        <Text color={settings.freeFlight ? 'bad' : 'warn'}>
          {settings.freeFlight
            ? 'Free flight: the throttle is not capped. Only after the tethered bench has passed.'
            : `Tethered mode: the drone caps the throttle at ${DRONE.rigThrottleCapPermille / 10} percent. Change it in Settings once the tethered bench has passed.`}
        </Text>
      </View>
      <Button label="Open the controls" size="lg" onPress={() => router.push('/fly')} />
    </Screen>
  );
}

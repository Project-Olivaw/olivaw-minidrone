import { useRouter } from 'expo-router';
import { View } from 'react-native';

import { DRONE } from '@/drone/params.generated';
import { useSettings } from '@/features/settings/store';
import { Button } from '@/ui/Button';
import { Screen } from '@/ui/Screen';
import { useTheme } from '@/ui/ThemeProvider';
import { Text } from '@/ui/Text';

const BEFORE = [
  'The pin check in the desktop app passed, with the propellers off.',
  'The drone is on its tether rig, or the tethered bench has passed and you are outdoors or in a clear room.',
  'Eye protection on. Nobody within reach of the propellers.',
  'The battery is not swollen, not hot, and was charged under supervision.',
];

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

export default function Home() {
  const t = useTheme();
  const router = useRouter();
  const freeFlight = useSettings((s) => s.settings.freeFlight);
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
          <Step n={3}>{`Come back here and open the controls.`}</Step>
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
          borderRadius: t.radii.control,
          backgroundColor: freeFlight ? t.colors.badSoft : t.colors.warnSoft,
        }}
      >
        <Text color={freeFlight ? 'bad' : 'warn'}>
          {freeFlight
            ? 'Free flight: the throttle is not capped. Only after the tethered bench has passed.'
            : `Tethered mode: the drone caps the throttle at ${DRONE.rigThrottleCapPermille / 10} percent. Change it in Settings once the tethered bench has passed.`}
        </Text>
      </View>
      <Button label="Open the controls" size="lg" onPress={() => router.push('/fly')} />
    </Screen>
  );
}

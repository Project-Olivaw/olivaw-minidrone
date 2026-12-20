import { useKeepAwake } from 'expo-keep-awake';
import { useRouter } from 'expo-router';
import { useEffect } from 'react';
import { View } from 'react-native';
import { useSafeAreaInsets } from 'react-native-safe-area-context';

import { DRONE } from '@/drone/params.generated';
import { ArmHold } from '@/features/fly/components/ArmHold';
import { StatusBar } from '@/features/fly/components/StatusBar';
import { Stick } from '@/features/fly/components/Stick';
import { StopButton } from '@/features/fly/components/StopButton';
import { TrimPad } from '@/features/fly/components/TrimPad';
import { armBlockers } from '@/features/fly/logic/pilot';
import { nudgeTrim } from '@/features/fly/logic/sticks';
import { useFly } from '@/features/fly/store';
import { useSettings } from '@/features/settings/store';
import { Button } from '@/ui/Button';
import { useTheme } from '@/ui/ThemeProvider';
import { Text } from '@/ui/Text';

const REFUSAL = {
  no_link: 'No link to the drone',
  throttle_high: 'Throttle stick must be down',
  not_ready: 'The drone is not ready',
} as const;

export default function Fly() {
  useKeepAwake();
  const t = useTheme();
  const router = useRouter();
  const insets = useSafeAreaInsets();
  const { link, quality, telemetry, answers, error, stops } = useFly();
  const connect = useFly((s) => s.connect);
  const disconnect = useFly((s) => s.disconnect);
  const stop = useFly((s) => s.stop);
  const arm = useFly((s) => s.arm);
  const setSticks = useFly((s) => s.setSticks);
  const settings = useSettings((s) => s.settings);
  const update = useSettings((s) => s.update);

  useEffect(() => {
    connect();
    return disconnect;
  }, [connect, disconnect]);

  const live = link === 'live';
  const armed = live && telemetry?.state === 'armed';
  const blockers = live ? armBlockers(telemetry, DRONE.armLevelDeg) : ['No link to the drone'];
  const last = answers[0];

  return (
    <View
      style={{
        flex: 1,
        backgroundColor: t.colors.bg,
        paddingTop: insets.top + t.spacing.sm,
        paddingBottom: insets.bottom + t.spacing.sm,
        paddingLeft: insets.left + t.spacing.lg,
        paddingRight: insets.right + t.spacing.lg,
        gap: t.spacing.sm,
      }}
    >
      <View style={{ flexDirection: 'row', alignItems: 'center', gap: t.spacing.md }}>
        <Button
          label="Back"
          tone="quiet"
          disabled={armed}
          onPress={() => {
            stop();
            router.back();
          }}
        />
        <View style={{ flex: 1 }}>
          <StatusBar link={link} quality={quality} telemetry={telemetry} />
        </View>
      </View>

      <View
        style={{
          flex: 1,
          flexDirection: 'row',
          alignItems: 'center',
          justifyContent: 'space-between',
        }}
      >
        <Stick
          size={t.sizes.stick}
          label="Throttle and turn"
          hint="stays where you leave it"
          holdY
          resetKey={stops}
          onChange={(x, y) => setSticks({ left: { x, y } })}
        />

        <View style={{ alignItems: 'center', gap: t.spacing.md }}>
          <StopButton onPress={stop} />
          <ArmHold
            armed={armed}
            blockers={blockers}
            onArm={() => {
              const refusal = arm();
              if (refusal) useFly.setState({ error: REFUSAL[refusal] });
            }}
          />
          <Text variant="bodySmall" color={error ? 'bad' : 'textFaint'}>
            {error ?? (last ? `${last.what}: ${last.code.replace(/_/g, ' ')}` : ' ')}
          </Text>
          <View style={{ gap: t.spacing.xs }}>
            <TrimPad
              name="Roll"
              valueCdeg={settings.trimRollCdeg}
              minus="left"
              plus="right"
              onNudge={(d) => update({ trimRollCdeg: nudgeTrim(settings.trimRollCdeg, d) })}
            />
            <TrimPad
              name="Pitch"
              valueCdeg={settings.trimPitchCdeg}
              minus="back"
              plus="fwd"
              onNudge={(d) => update({ trimPitchCdeg: nudgeTrim(settings.trimPitchCdeg, d) })}
            />
          </View>
        </View>

        <Stick
          size={t.sizes.stick}
          label="Forward and sideways"
          hint="springs back to level"
          onChange={(x, y) => setSticks({ right: { x, y } })}
        />
      </View>
    </View>
  );
}

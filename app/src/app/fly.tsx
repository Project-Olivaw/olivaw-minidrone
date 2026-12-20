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
import { appBlockers, armBlockers } from '@/features/fly/logic/blockers';
import { nudgeTrim, releasedStick, throttleSide, type Side } from '@/features/fly/logic/sticks';
import { useFly } from '@/features/fly/store';
import { useSettings } from '@/features/settings/store';
import { Button } from '@/ui/Button';
import { useTheme } from '@/ui/ThemeProvider';
import { Text } from '@/ui/Text';

const REFUSAL = {
  no_link: 'No link to the drone',
  throttle_high: 'Throttle stick must be down',
  not_ready: 'The drone is not ready',
  stopping: 'A stop is still being sent',
  protocol: 'The firmware speaks another protocol version',
  cap_pending: 'The drone has not accepted the throttle cap yet',
} as const;

export default function Fly() {
  useKeepAwake();
  const t = useTheme();
  const router = useRouter();
  const insets = useSafeAreaInsets();
  const { kind, link, quality, latencyMs, telemetry, info, answers, error, rests } = useFly();
  const stopPending = useFly((s) => s.stopPending);
  const throttleHeld = useFly((s) => s.throttleHeld);
  const stop = useFly((s) => s.stop);
  const arm = useFly((s) => s.arm);
  const setStick = useFly((s) => s.setStick);
  const settings = useSettings((s) => s.settings);
  const update = useSettings((s) => s.update);

  // leaving the screen, by any road, is a stop
  useEffect(() => stop, [stop]);

  const live = link === 'live';
  const armed = live && telemetry?.state === 'armed';
  const wantedCap = settings.freeFlight ? 1000 : DRONE.rigThrottleCapPermille;
  const blockers = live
    ? [...appBlockers(info, telemetry, wantedCap), ...armBlockers(telemetry, DRONE.armLevelDeg)]
    : ['No link to the drone'];
  const last = answers[0];
  const throttle = throttleSide(settings.stickMode);
  let message: [string, 'bad' | 'warn' | 'textFaint'] = [
    last ? `${last.what}: ${last.code.replace(/_/g, ' ')}` : ' ',
    'textFaint',
  ];
  if (error) message = [error, 'bad'];
  if (throttleHeld) message = ['Lower the throttle stick to take control', 'warn'];
  if (stopPending) message = ['STOP sent: no answer from the drone yet', 'bad'];

  const stick = (side: Side) => (
    <Stick
      size={t.sizes.stick}
      label={
        side === throttle
          ? side === 'left'
            ? 'Throttle and turn'
            : 'Throttle and sideways'
          : side === 'left'
            ? 'Forward and turn'
            : 'Forward and sideways'
      }
      hint={side === throttle ? 'throttle stays put' : 'springs back'}
      holdY={side === throttle}
      resetKey={rests}
      onChange={(x, y) => setStick(side, x, y)}
      onRelease={(y) => {
        const rest = releasedStick(side, settings.stickMode, y);
        setStick(side, rest.x, rest.y);
      }}
    />
  );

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
          <StatusBar
            kind={kind}
            link={link}
            quality={quality}
            latencyMs={latencyMs}
            telemetry={telemetry}
            batteryUnit={settings.batteryUnit}
          />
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
        <View style={{ alignItems: 'center', gap: t.spacing.sm }}>
          {stick('left')}
          <TrimPad
            name="Pitch"
            valueCdeg={settings.trimPitchCdeg}
            minus="back"
            plus="fwd"
            onNudge={(d) => update({ trimPitchCdeg: nudgeTrim(settings.trimPitchCdeg, d) })}
          />
        </View>

        <View style={{ flex: 1, alignItems: 'center', gap: t.spacing.md }}>
          <StopButton pending={stopPending} onPress={stop} />
          <ArmHold
            armed={armed}
            blockers={blockers}
            onArm={() => {
              const refusal = arm();
              useFly.setState({ error: refusal ? REFUSAL[refusal] : null });
            }}
          />
          <Text variant="bodySmall" color={message[1]} align="center" numberOfLines={2}>
            {message[0]}
          </Text>
        </View>

        <View style={{ alignItems: 'center', gap: t.spacing.sm }}>
          {stick('right')}
          <TrimPad
            name="Roll"
            valueCdeg={settings.trimRollCdeg}
            minus="left"
            plus="right"
            onNudge={(d) => update({ trimRollCdeg: nudgeTrim(settings.trimRollCdeg, d) })}
          />
        </View>
      </View>
    </View>
  );
}

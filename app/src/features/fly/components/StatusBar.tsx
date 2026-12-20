import { View } from 'react-native';

import { DRONE } from '@/drone/params.generated';
import { FLAG, type Telemetry } from '@/features/link/logic/replies';
import { useTheme } from '@/ui/ThemeProvider';
import { Text } from '@/ui/Text';
import type { ColorToken } from '@/ui/theme';

import { batteryShare } from '../logic/hold';
import type { LinkState } from '../logic/pilot';

function Pill({ label, value, tone }: { label: string; value: string; tone: ColorToken }) {
  const t = useTheme();
  return (
    <View
      style={{
        flexDirection: 'row',
        alignItems: 'baseline',
        gap: t.spacing.xs,
        paddingHorizontal: t.spacing.md,
        paddingVertical: t.spacing.xs,
        borderRadius: t.radii.pill,
        backgroundColor: t.colors.surface,
        borderWidth: t.sizes.line,
        borderColor: t.colors.border,
      }}
    >
      <Text variant="label" color="textFaint">
        {label}
      </Text>
      <Text variant="mono" color={tone}>
        {value}
      </Text>
    </View>
  );
}

const STATE_TEXT: Record<Telemetry['state'], [string, ColorToken]> = {
  calibrating: ['calibrating', 'warn'],
  disarmed: ['disarmed', 'good'],
  armed: ['ARMED', 'bad'],
  failsafe: ['FAILSAFE', 'bad'],
  motor_test: ['motor test', 'warn'],
};

const REASON_TEXT: Record<Telemetry['reason'], string> = {
  boot: '',
  command: 'stopped',
  link_loss: 'link lost',
  tilt: 'tilt limit',
  imu_fault: 'IMU fault',
  battery: 'battery',
};

/** Link, battery, state and attitude in one row. Words, not icons. */
export function StatusBar({
  link,
  quality,
  telemetry,
}: {
  link: LinkState;
  quality: number;
  telemetry: Telemetry | null;
}) {
  const t = useTheme();
  const linkText =
    link === 'live' ? `${Math.round(quality * 100)} %` : link === 'lost' ? 'LOST' : 'waiting';
  const linkTone: ColorToken =
    link === 'live' ? (quality > 0.8 ? 'good' : 'warn') : link === 'lost' ? 'bad' : 'textMuted';
  const live = link === 'live' && telemetry !== null;
  let battery: [string, ColorToken] = ['--', 'textMuted'];
  if (live) {
    if (!(telemetry.flags & FLAG.batteryPresent)) battery = ['none', 'textMuted'];
    else {
      const share = batteryShare(telemetry.vbatMv, DRONE.batteryCriticalMv, DRONE.batteryFullMv);
      const low = (telemetry.flags & FLAG.batteryLow) !== 0;
      battery = [
        `${(telemetry.vbatMv / 1000).toFixed(2)} V  ${Math.round(share * 100)} %`,
        low ? 'bad' : 'text',
      ];
    }
  }
  const [stateText, stateTone] = live
    ? STATE_TEXT[telemetry.state]
    : (['--', 'textMuted'] as [string, ColorToken]);
  const reason = live && telemetry.state !== 'armed' ? REASON_TEXT[telemetry.reason] : '';
  const deg = (cdeg: number) => `${cdeg >= 0 ? '+' : ''}${(cdeg / 100).toFixed(0)}`;
  return (
    <View
      style={{ flexDirection: 'row', flexWrap: 'wrap', gap: t.spacing.sm, alignItems: 'center' }}
    >
      <Pill label="Link" value={linkText} tone={linkTone} />
      <Pill label="Battery" value={battery[0]} tone={battery[1]} />
      <Pill
        label="State"
        value={reason ? `${stateText} (${reason})` : stateText}
        tone={stateTone}
      />
      <Pill
        label="Roll / pitch"
        value={live ? `${deg(telemetry.rpyCdeg[0])} / ${deg(telemetry.rpyCdeg[1])} deg` : '--'}
        tone="text"
      />
      {live && telemetry.throttleCapPermille < 1000 ? (
        <Pill
          label="Throttle cap"
          value={`${Math.round(telemetry.throttleCapPermille / 10)} %`}
          tone="warn"
        />
      ) : null}
    </View>
  );
}

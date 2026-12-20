import { View } from 'react-native';

import { DRONE } from '@/drone/params.generated';
import { FLAG, type Telemetry } from '@/features/link/logic/replies';
import type { TransportKind } from '@/features/link/transport';
import type { BatteryUnit } from '@/features/settings/store';
import { useTheme } from '@/ui/ThemeProvider';
import { Text } from '@/ui/Text';
import type { ColorToken } from '@/ui/theme';

import { batteryShare } from '../logic/hold';
import type { LinkState } from '../logic/pilot';

export function Pill({ label, value, tone }: { label: string; value: string; tone: ColorToken }) {
  const t = useTheme();
  return (
    <View
      style={{
        flexDirection: 'row',
        alignItems: 'baseline',
        gap: t.spacing.xs,
        paddingHorizontal: t.spacing.sm,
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

export function linkText(link: LinkState, quality: number): [string, ColorToken] {
  if (link === 'live') return [`${Math.round(quality * 100)} %`, quality > 0.8 ? 'good' : 'warn'];
  return link === 'lost' ? ['LOST', 'bad'] : ['waiting', 'textMuted'];
}

export function latencyText(latencyMs: number | null): string {
  return latencyMs === null ? '-- ms' : `${Math.round(latencyMs)} ms`;
}

export function batteryText(telemetry: Telemetry, unit: BatteryUnit): [string, ColorToken] {
  if (!(telemetry.flags & FLAG.batteryPresent)) return ['none', 'textMuted'];
  const share = batteryShare(telemetry.vbatMv, DRONE.batteryCriticalMv, DRONE.batteryFullMv);
  const text =
    unit === 'percent'
      ? `${Math.round(share * 100)} %`
      : `${(telemetry.vbatMv / 1000).toFixed(2)} V`;
  return [text, telemetry.flags & FLAG.batteryLow ? 'bad' : 'text'];
}

/** Link, latency, battery, state and attitude in one row. Words, not icons. */
export function StatusBar({
  kind,
  link,
  quality,
  latencyMs,
  telemetry,
  batteryUnit,
}: {
  kind: TransportKind;
  link: LinkState;
  quality: number;
  latencyMs: number | null;
  telemetry: Telemetry | null;
  batteryUnit: BatteryUnit;
}) {
  const t = useTheme();
  const [linkValue, linkTone] = linkText(link, quality);
  const live = link === 'live' && telemetry !== null;
  const battery: [string, ColorToken] = live
    ? batteryText(telemetry, batteryUnit)
    : ['--', 'textMuted'];
  const [stateText, stateTone] = live
    ? STATE_TEXT[telemetry.state]
    : (['--', 'textMuted'] as [string, ColorToken]);
  const reason = live && telemetry.state !== 'armed' ? REASON_TEXT[telemetry.reason] : '';
  const deg = (cdeg: number) => `${cdeg >= 0 ? '+' : ''}${(cdeg / 100).toFixed(0)}`;
  return (
    <View
      style={{ flexDirection: 'row', flexWrap: 'wrap', gap: t.spacing.xs, alignItems: 'center' }}
    >
      {kind === 'sim' ? <Pill label="Simulated" value="no radio" tone="warn" /> : null}
      <Pill
        label="Link"
        value={link === 'live' ? `${linkValue}  ${latencyText(latencyMs)}` : linkValue}
        tone={linkTone}
      />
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
          label="Cap"
          value={`${Math.round(telemetry.throttleCapPermille / 10)} %`}
          tone="warn"
        />
      ) : null}
    </View>
  );
}

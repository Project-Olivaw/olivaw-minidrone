import type { ReactNode } from 'react';
import { View } from 'react-native';

import { Button } from './Button';
import { useTheme } from './ThemeProvider';
import { Text } from './Text';

/** One setting: what it is on the left, its control on the right. */
export function Row({
  title,
  detail,
  children,
}: {
  title: string;
  detail?: string;
  children?: ReactNode;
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

/** A number with a button on each side. */
export function Stepper({
  value,
  step,
  min,
  max,
  digits = 0,
  unit = '',
  onChange,
}: {
  value: number;
  step: number;
  min: number;
  max: number;
  digits?: number;
  unit?: string;
  onChange: (v: number) => void;
}) {
  const t = useTheme();
  const move = (d: number) =>
    onChange(Math.min(max, Math.max(min, Math.round((value + d * step) * 100) / 100)));
  return (
    <View style={{ flexDirection: 'row', alignItems: 'center', gap: t.spacing.sm }}>
      <Button label="less" tone="quiet" disabled={value <= min} onPress={() => move(-1)} />
      <Text variant="mono" style={{ minWidth: t.sizes.valueMin, textAlign: 'center' }}>
        {`${value.toFixed(digits)}${unit}`}
      </Text>
      <Button label="more" tone="quiet" disabled={value >= max} onPress={() => move(1)} />
    </View>
  );
}

/** One of a few choices, as a row of buttons. */
export function Choice<T extends string | number>({
  value,
  options,
  onChange,
}: {
  value: T;
  options: readonly { value: T; label: string }[];
  onChange: (v: T) => void;
}) {
  const t = useTheme();
  return (
    <View style={{ flexDirection: 'row', gap: t.spacing.sm }}>
      {options.map((o) => (
        <Button
          key={String(o.value)}
          label={o.label}
          tone={o.value === value ? 'primary' : 'quiet'}
          onPress={() => onChange(o.value)}
        />
      ))}
    </View>
  );
}

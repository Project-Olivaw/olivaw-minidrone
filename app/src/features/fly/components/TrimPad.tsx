import { Pressable, View } from 'react-native';

import { tapFeedback } from '@/lib/haptics';
import { useTheme } from '@/ui/ThemeProvider';
import { Text } from '@/ui/Text';

function Nudge({ label, hint, onPress }: { label: string; hint: string; onPress: () => void }) {
  const t = useTheme();
  return (
    <Pressable
      accessibilityRole="button"
      accessibilityLabel={hint}
      hitSlop={6}
      onPress={() => {
        tapFeedback();
        onPress();
      }}
      style={({ pressed }) => ({
        minWidth: t.sizes.tap,
        height: t.sizes.tap,
        paddingHorizontal: t.spacing.sm,
        borderRadius: t.radii.control,
        borderWidth: t.sizes.line,
        borderColor: t.colors.border,
        backgroundColor: pressed ? t.colors.surfacePressed : t.colors.surface,
        alignItems: 'center',
        justifyContent: 'center',
      })}
    >
      <Text variant="label" color="textMuted">
        {label}
      </Text>
    </Pressable>
  );
}

/** One trim axis: two buttons and the value, in degrees. */
export function TrimPad({
  name,
  valueCdeg,
  minus,
  plus,
  onNudge,
}: {
  name: string;
  valueCdeg: number;
  minus: string;
  plus: string;
  onNudge: (direction: 1 | -1) => void;
}) {
  const t = useTheme();
  return (
    <View style={{ flexDirection: 'row', alignItems: 'center', gap: t.spacing.sm }}>
      <Nudge label={minus} hint={`Trim ${name} ${minus}`} onPress={() => onNudge(-1)} />
      <View style={{ alignItems: 'center', minWidth: t.sizes.valueMin }}>
        <Text variant="bodySmall" color="textFaint">
          {name} trim
        </Text>
        <Text variant="mono">{`${valueCdeg >= 0 ? '+' : ''}${(valueCdeg / 100).toFixed(2)}`}</Text>
      </View>
      <Nudge label={plus} hint={`Trim ${name} ${plus}`} onPress={() => onNudge(1)} />
    </View>
  );
}

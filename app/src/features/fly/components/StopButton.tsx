import { Pressable, View } from 'react-native';

import { impactHeavy } from '@/lib/haptics';
import { useTheme } from '@/ui/ThemeProvider';
import { Text } from '@/ui/Text';

/** Motors off. On screen whenever the fly screen is, and never disabled. */
export function StopButton({ onPress }: { onPress: () => void }) {
  const t = useTheme();
  return (
    <Pressable
      accessibilityRole="button"
      accessibilityLabel="Stop the motors"
      onPressIn={() => {
        // on the way down, not on release: a stop should not wait for the finger to lift
        impactHeavy();
        onPress();
      }}
      style={({ pressed }) => ({ transform: [{ scale: pressed ? 0.96 : 1 }] })}
    >
      <View
        style={[
          {
            width: t.sizes.stop * 1.7,
            height: t.sizes.stop,
            borderRadius: t.radii.panel,
            backgroundColor: t.colors.bad,
            alignItems: 'center',
            justifyContent: 'center',
            borderWidth: 3,
            borderColor: t.colors.surface,
          },
          t.shadows.float,
        ]}
      >
        <Text variant="title" style={{ color: t.colors.textInverse }}>
          STOP
        </Text>
      </View>
    </Pressable>
  );
}

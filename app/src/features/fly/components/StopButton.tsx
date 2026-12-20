import { View } from 'react-native';
import { Gesture, GestureDetector } from 'react-native-gesture-handler';
import { runOnJS } from 'react-native-reanimated';

import { impactHeavy } from '@/lib/haptics';
import { useTheme } from '@/ui/ThemeProvider';
import { Text } from '@/ui/Text';

/**
 * Motors off. On screen whenever the fly screen is, and never disabled.
 *
 * It is a gesture-handler tap, like the sticks, and not a `Pressable`: a touch on a
 * `Pressable` can be cancelled while a stick gesture is active, and STOP must work with both
 * thumbs on the sticks. It fires when the finger lands (`onBegin`), not when it lifts.
 */
export function StopButton({ pending, onPress }: { pending: boolean; onPress: () => void }) {
  const t = useTheme();
  const fire = () => {
    impactHeavy();
    onPress();
  };
  const tap = Gesture.Tap()
    .maxDuration(60000)
    .maxDistance(10000)
    .onBegin(() => {
      runOnJS(fire)();
    });
  return (
    <GestureDetector gesture={tap}>
      <View
        accessible
        accessibilityRole="button"
        accessibilityLabel="Stop the motors"
        accessibilityActions={[{ name: 'activate' }]}
        onAccessibilityAction={fire}
        style={[
          {
            width: t.sizes.stopWidth,
            height: t.sizes.stop,
            borderRadius: t.radii.panel,
            backgroundColor: t.colors.bad,
            alignItems: 'center',
            justifyContent: 'center',
            borderWidth: t.sizes.lineHeavy,
            borderColor: t.colors.surface,
          },
          t.shadows.float,
        ]}
      >
        <Text variant="title" color="textInverse">
          STOP
        </Text>
        <Text variant="label" color="textInverse">
          {pending ? 'sending until the drone answers' : 'motors off'}
        </Text>
      </View>
    </GestureDetector>
  );
}

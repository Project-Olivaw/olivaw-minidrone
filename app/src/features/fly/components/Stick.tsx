// A two-axis stick: reports (x, y) in -1..1, up and right positive. With `holdY` the vertical
// axis stays where the thumb leaves it (throttle); otherwise both axes spring back to centre.

import { useCallback, useEffect } from 'react';
import { View } from 'react-native';
import { Gesture, GestureDetector } from 'react-native-gesture-handler';
import Animated, {
  runOnJS,
  useAnimatedStyle,
  useSharedValue,
  withSpring,
} from 'react-native-reanimated';

import { useTheme } from '@/ui/ThemeProvider';
import { Text } from '@/ui/Text';

export function Stick({
  size,
  label,
  hint,
  holdY = false,
  resetKey = 0,
  onChange,
  onRelease,
}: {
  size: number;
  label: string;
  hint: string;
  holdY?: boolean;
  /** When this changes the stick goes back to rest (bottom for a held axis). */
  resetKey?: number;
  onChange: (x: number, y: number) => void;
  /** The finger lifted; `y` is where it left the stick. */
  onRelease: (y: number) => void;
}) {
  const t = useTheme();
  const thumb = size * 0.32;
  const travel = size / 2 - thumb / 2 - 6;
  const rest = holdY ? travel : 0;
  const tx = useSharedValue(0);
  const ty = useSharedValue(rest);
  const active = useSharedValue(0);
  const report = useCallback((x: number, y: number) => onChange(x, y), [onChange]);
  const release = useCallback((y: number) => onRelease(y), [onRelease]);

  useEffect(() => {
    tx.set(withSpring(0, t.motion.spring));
    ty.set(withSpring(rest, t.motion.spring));
  }, [resetKey, rest, tx, ty, t.motion.spring]);

  const pan = Gesture.Pan()
    .onBegin(() => {
      active.set(1);
    })
    .onChange((e) => {
      const dx = Math.max(-travel, Math.min(travel, tx.get() + e.changeX));
      const dy = Math.max(-travel, Math.min(travel, ty.get() + e.changeY));
      tx.set(dx);
      ty.set(dy);
      runOnJS(report)(dx / travel, -dy / travel);
    })
    .onFinalize(() => {
      active.set(0);
      tx.set(withSpring(0, t.motion.spring));
      if (!holdY) ty.set(withSpring(0, t.motion.spring));
      // what the released stick asks for is decided in `logic/sticks.ts`, not here
      runOnJS(release)(-ty.get() / travel);
    });

  const thumbStyle = useAnimatedStyle(() => ({
    transform: [
      { translateX: tx.get() },
      { translateY: ty.get() },
      { scale: 1 + active.get() * 0.06 },
    ],
  }));

  return (
    <View style={{ alignItems: 'center', gap: t.spacing.xs }}>
      <GestureDetector gesture={pan}>
        <View
          accessibilityLabel={label}
          accessibilityRole="adjustable"
          style={{
            width: size,
            height: size,
            borderRadius: t.radii.panel,
            backgroundColor: t.colors.surface,
            borderWidth: t.sizes.line,
            borderColor: t.colors.border,
            alignItems: 'center',
            justifyContent: 'center',
          }}
        >
          <View
            style={{
              position: 'absolute',
              width: t.sizes.line,
              height: size - 24,
              backgroundColor: t.colors.border,
            }}
          />
          <View
            style={{
              position: 'absolute',
              height: t.sizes.line,
              width: size - 24,
              backgroundColor: t.colors.border,
            }}
          />
          <Animated.View
            style={[
              {
                width: thumb,
                height: thumb,
                borderRadius: thumb / 2,
                backgroundColor: t.colors.accent,
                borderWidth: t.sizes.lineHeavy,
                borderColor: t.colors.surface,
              },
              t.shadows.float,
              thumbStyle,
            ]}
          />
        </View>
      </GestureDetector>
      <Text variant="label" color="textMuted">
        {label}
        <Text variant="bodySmall" color="textFaint">{`  ${hint}`}</Text>
      </Text>
    </View>
  );
}

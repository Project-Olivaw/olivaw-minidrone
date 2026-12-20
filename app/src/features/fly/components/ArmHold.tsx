import { useEffect, useRef } from 'react';
import { Pressable, View } from 'react-native';
import Animated, {
  cancelAnimation,
  Easing,
  useAnimatedStyle,
  useSharedValue,
  withTiming,
} from 'react-native-reanimated';

import { successFeedback, warningFeedback } from '@/lib/haptics';
import { useTheme } from '@/ui/ThemeProvider';
import { Text } from '@/ui/Text';

import { ARM_HOLD_MS, holdProgress } from '../logic/hold';

/** Hold to arm: the bar fills while pressed, and letting go early does nothing. */
export function ArmHold({
  armed,
  blockers,
  onArm,
}: {
  armed: boolean;
  blockers: string[];
  onArm: () => void;
}) {
  const t = useTheme();
  const fill = useSharedValue(0);
  const timer = useRef<ReturnType<typeof setTimeout> | null>(null);
  const pressedAt = useRef<number | null>(null);
  const blocked = blockers.length > 0;

  const cancel = () => {
    if (timer.current) clearTimeout(timer.current);
    timer.current = null;
    pressedAt.current = null;
    cancelAnimation(fill);
    fill.set(withTiming(0, { duration: t.motion.fast }));
  };
  useEffect(
    () => () => {
      if (timer.current) clearTimeout(timer.current);
    },
    [],
  );

  const fillStyle = useAnimatedStyle(() => ({ width: `${fill.get() * 100}%` }));
  const label = armed ? 'Armed' : blocked ? 'Cannot arm' : 'Hold to arm';

  return (
    <View style={{ alignItems: 'center', gap: t.spacing.xs }}>
      <Pressable
        accessibilityRole="button"
        accessibilityLabel="Hold to arm"
        accessibilityHint="Keep pressing for one and a half seconds with the throttle stick down"
        disabled={armed || blocked}
        onPressIn={() => {
          fill.set(withTiming(1, { duration: ARM_HOLD_MS, easing: Easing.linear }));
          pressedAt.current = Date.now();
          timer.current = setTimeout(() => {
            timer.current = null;
            fill.set(0);
            // a timer can fire early or after a release it did not see: the clock decides
            if (holdProgress(pressedAt.current, Date.now() + 20) < 1) return;
            pressedAt.current = null;
            successFeedback();
            onArm();
          }, ARM_HOLD_MS);
        }}
        onPressOut={() => {
          if (timer.current) warningFeedback();
          cancel();
        }}
        style={{
          width: t.sizes.stopWidth,
          height: t.sizes.armHold,
          borderRadius: t.radii.control,
          borderWidth: t.sizes.lineStrong,
          borderColor: armed ? t.colors.bad : blocked ? t.colors.border : t.colors.accent,
          backgroundColor: armed ? t.colors.badSoft : t.colors.surface,
          overflow: 'hidden',
          alignItems: 'center',
          justifyContent: 'center',
          opacity: blocked && !armed ? 0.6 : 1,
        }}
      >
        <Animated.View
          style={[
            {
              position: 'absolute',
              left: 0,
              top: 0,
              bottom: 0,
              backgroundColor: t.colors.accentSoft,
            },
            fillStyle,
          ]}
        />
        <Text variant="button" color={armed ? 'bad' : blocked ? 'textMuted' : 'accentText'}>
          {label}
        </Text>
      </Pressable>
      {!armed &&
        blockers.slice(0, 2).map((b) => (
          <Text key={b} variant="bodySmall" color="warn">
            {b}
          </Text>
        ))}
    </View>
  );
}

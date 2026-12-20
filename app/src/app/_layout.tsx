import { Stack } from 'expo-router';
import * as SplashScreen from 'expo-splash-screen';
import { StatusBar } from 'expo-status-bar';
import { useEffect } from 'react';
import { GestureHandlerRootView } from 'react-native-gesture-handler';
import { SafeAreaProvider } from 'react-native-safe-area-context';

import { useFly } from '@/features/fly/store';
import { useSettings } from '@/features/settings/store';
import { setHapticsEnabled } from '@/lib/haptics';
import { useAppFonts } from '@/ui/fonts';
import { ThemeProvider, useTheme } from '@/ui/ThemeProvider';

SplashScreen.preventAutoHideAsync();

export default function RootLayout() {
  const [fontsLoaded, fontError] = useAppFonts();
  const hydrate = useSettings((s) => s.hydrate);
  const hydrated = useSettings((s) => s.hydrated);
  const themeMode = useSettings((s) => s.settings.themeMode);
  const haptics = useSettings((s) => s.settings.haptics);

  useEffect(() => {
    void hydrate();
  }, [hydrate]);
  useEffect(() => setHapticsEnabled(haptics), [haptics]);

  // One link for the whole app, opened again when the developer menu changes where it goes.
  const transport = useSettings((s) => s.settings.transport);
  const host = useSettings((s) => s.settings.host);
  const stickMode = useSettings((s) => s.settings.stickMode);
  const connect = useFly((s) => s.connect);
  const disconnect = useFly((s) => s.disconnect);
  useEffect(() => {
    if (!hydrated) return;
    connect();
    return disconnect;
  }, [hydrated, transport, host, stickMode, connect, disconnect]);

  const ready = (fontsLoaded || !!fontError) && hydrated;
  useEffect(() => {
    if (ready) void SplashScreen.hideAsync();
  }, [ready]);
  if (!ready) return null;

  return (
    <GestureHandlerRootView style={{ flex: 1 }}>
      <SafeAreaProvider>
        <ThemeProvider mode={themeMode}>
          <Routes />
        </ThemeProvider>
      </SafeAreaProvider>
    </GestureHandlerRootView>
  );
}

function Routes() {
  const t = useTheme();
  return (
    <>
      <StatusBar style={t.scheme === 'dark' ? 'light' : 'dark'} hidden />
      <Stack
        screenOptions={{
          headerShown: false,
          contentStyle: { backgroundColor: t.colors.bg },
          animation: 'fade',
        }}
      >
        <Stack.Screen name="index" />
        <Stack.Screen name="fly" options={{ gestureEnabled: false }} />
        <Stack.Screen name="settings" options={{ presentation: 'modal' }} />
        <Stack.Screen name="developer" options={{ presentation: 'modal' }} />
      </Stack>
    </>
  );
}

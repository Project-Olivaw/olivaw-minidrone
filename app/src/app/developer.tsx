import { useLocalSearchParams, useRouter } from 'expo-router';
import { useEffect } from 'react';
import { TextInput, View } from 'react-native';

import { DRONE } from '@/drone/params.generated';
import { useSimKnobs } from '@/features/developer/store';
import { latencyText } from '@/features/fly/components/StatusBar';
import { useFly } from '@/features/fly/store';
import { simBench } from '@/features/link/simBench';
import { TRANSPORT_KINDS, type TransportKind } from '@/features/link/transport';
import { udpAvailable } from '@/features/link/udpTransport';
import { useSettings } from '@/features/settings/store';
import { Button } from '@/ui/Button';
import { Choice, Row, Stepper } from '@/ui/Row';
import { Screen } from '@/ui/Screen';
import { useTheme } from '@/ui/ThemeProvider';
import { Text } from '@/ui/Text';

const isKind = (v: unknown): v is TransportKind => TRANSPORT_KINDS.some((kind) => kind === v);

export default function Developer() {
  const t = useTheme();
  const router = useRouter();
  const s = useSettings((x) => x.settings);
  const update = useSettings((x) => x.update);
  const knobs = useSimKnobs();
  const { link, latencyMs, telemetry, info, answers, badFrames, loopHz, error } = useFly();
  const connect = useFly((x) => x.connect);

  // In a debug build the bench can set this screen from a link, with no fingers:
  //   olivawminidrone://developer?transport=sim&loss=20&latency=40&battery=3400
  //   olivawminidrone://developer?transport=udp&host=127.0.0.1
  const params = useLocalSearchParams<{
    transport?: string;
    host?: string;
    loss?: string;
    latency?: string;
    battery?: string;
  }>();
  const setKnobs = knobs.set;
  useEffect(() => {
    if (!__DEV__) return;
    if (isKind(params.transport)) update({ transport: params.transport });
    if (params.host !== undefined) update({ host: params.host });
    const number = (text?: string) => (text !== undefined && text !== '' ? Number(text) : NaN);
    const [loss, latency, battery] = [params.loss, params.latency, params.battery].map(number);
    if (Number.isFinite(loss)) setKnobs({ lossPercent: loss });
    if (Number.isFinite(latency)) setKnobs({ latencyMs: latency });
    if (Number.isFinite(battery)) setKnobs({ batteryMv: battery });
  }, [
    params.transport,
    params.host,
    params.loss,
    params.latency,
    params.battery,
    update,
    setKnobs,
  ]);

  const sim = s.transport === 'sim';
  return (
    <Screen
      title="Developer"
      subtitle="For the bench. Nothing here is needed to fly."
      action={<Button label="Done" tone="quiet" onPress={() => router.back()} />}
    >
      <Row
        title="Talk to"
        detail={
          sim
            ? 'A simulated drone inside the app. It speaks the real protocol; nothing is sent over the radio.'
            : udpAvailable
              ? `The drone, over UDP, at ${s.host.trim() || DRONE.host} port ${DRONE.udpPort}.`
              : 'UDP is not in this build: it needs a development build, not Expo Go.'
        }
      >
        <Choice
          value={s.transport}
          options={[
            { value: 'udp', label: 'Real drone' },
            { value: 'sim', label: 'Simulated' },
          ]}
          onChange={(transport) => update({ transport })}
        />
      </Row>

      {sim ? (
        <>
          <Row title="Radio delay" detail="Each way, in milliseconds.">
            <Stepper
              value={knobs.latencyMs}
              step={15}
              min={0}
              max={300}
              unit=" ms"
              onChange={(latencyMs) => knobs.set({ latencyMs })}
            />
          </Row>
          <Row title="Datagrams lost" detail="Each way. STOP has to get through anyway.">
            <Stepper
              value={knobs.lossPercent}
              step={10}
              min={0}
              max={90}
              unit=" %"
              onChange={(lossPercent) => knobs.set({ lossPercent })}
            />
          </Row>
          <Row
            title="Battery"
            detail={`Resting voltage. At rest it needs ${DRONE.batteryArmMv} mV to arm; 0 is no battery (USB power only).`}
          >
            <Stepper
              value={knobs.batteryMv}
              step={100}
              min={0}
              max={DRONE.batteryFullMv}
              unit=" mV"
              onChange={(batteryMv) => knobs.set({ batteryMv: batteryMv < 3000 ? 0 : batteryMv })}
            />
            <Button
              label={knobs.batteryMv === 0 ? 'Plug in' : 'Unplug'}
              tone="quiet"
              onPress={() => knobs.set({ batteryMv: knobs.batteryMv === 0 ? 4000 : 0 })}
            />
          </Row>
          <Row title="Poke it" detail="Knock it over (the tilt limit stops it), or power cycle it.">
            <Button label="Tip over" tone="quiet" onPress={() => simBench.tip()} />
            <Button
              label="Reboot"
              tone="quiet"
              onPress={() => {
                simBench.reboot();
                connect();
              }}
            />
          </Row>
        </>
      ) : (
        <Row
          title="Drone address"
          detail={`Empty: ${DRONE.host}, the drone's own access point. Another address is for a simulated drone on a computer.`}
        >
          <TextInput
            value={s.host}
            onChangeText={(host) => update({ host })}
            placeholder={DRONE.host}
            placeholderTextColor={t.colors.textFaint}
            autoCapitalize="none"
            autoCorrect={false}
            keyboardType="numbers-and-punctuation"
            style={[
              t.typography.mono,
              {
                minWidth: t.sizes.field,
                minHeight: t.sizes.tap,
                paddingHorizontal: t.spacing.md,
                borderRadius: t.radii.control,
                borderWidth: t.sizes.line,
                borderColor: t.colors.borderStrong,
                color: t.colors.text,
              },
            ]}
          />
        </Row>
      )}

      <View style={{ gap: t.spacing.xs }}>
        <Text variant="heading">Link</Text>
        <Text variant="mono" color="textMuted">
          {`state ${link}   latency ${latencyText(latencyMs)}   damaged frames ${badFrames}`}
        </Text>
        <Text variant="mono" color="textMuted">
          {info
            ? `protocol ${info.proto}   firmware ${info.fw.join('.')}   board ${info.board}   loop ${info.loopHz} Hz, measured ${loopHz === null ? '--' : loopHz.toFixed(0)} Hz`
            : 'no Info reply yet'}
        </Text>
        <Text variant="mono" color="textMuted">
          {telemetry
            ? `drone clock ${telemetry.ms} ms   tick ${telemetry.loopUs} us   longest period ${telemetry.periodUs} us`
            : 'no telemetry yet'}
        </Text>
        {error ? (
          <Text variant="mono" color="bad">
            {error}
          </Text>
        ) : null}
        {answers.map((a) => (
          <Text key={`${a.atMs}-${a.what}`} variant="mono" color="textFaint">
            {`${a.what}: ${a.code}`}
          </Text>
        ))}
      </View>
    </Screen>
  );
}

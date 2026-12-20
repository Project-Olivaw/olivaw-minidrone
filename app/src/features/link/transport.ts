/**
 * The wire, behind an interface so nothing else in the app knows which UDP library is used.
 *
 * `react-native-jsi-udp` is a native module: the app needs a development build
 * (`pnpm ios` / `pnpm android`), it does not run in Expo Go.
 */
import { Buffer } from 'buffer';
import dgram from 'react-native-jsi-udp';

export interface Transport {
  /** Start listening. `onDatagram` gets every datagram that arrives. */
  open(onDatagram: (bytes: Uint8Array) => void, onError: (message: string) => void): void;
  /** Send one datagram to the drone. Never throws. */
  send(bytes: Uint8Array): void;
  close(): void;
}

type Socket = ReturnType<typeof dgram.createSocket>;

export function udpTransport(host: string, port: number): Transport {
  let socket: Socket | null = null;
  let report: (message: string) => void = () => {};
  const text = (e: unknown) => (e instanceof Error ? e.message : String(e));
  return {
    open(onDatagram, onError) {
      report = onError;
      try {
        const s = dgram.createSocket('udp4');
        s.on('message', (data: Uint8Array) => onDatagram(Uint8Array.from(data)));
        s.on('error', (e: unknown) => onError(text(e)));
        // any free local port: the drone answers whoever sent the last valid frame
        s.bind(0);
        socket = s;
      } catch (e) {
        onError(text(e));
      }
    },
    send(bytes) {
      if (!socket) return;
      try {
        // The library sends the whole ArrayBuffer behind the Buffer it is given, so the
        // Buffer must own exactly these bytes: copy into a fresh ArrayBuffer and wrap it.
        const exact = bytes.slice().buffer;
        socket.send(Buffer.from(exact), undefined, undefined, port, host, (e?: unknown) => {
          if (e) report(text(e));
        });
      } catch (e) {
        report(text(e));
      }
    },
    close() {
      try {
        socket?.close();
      } catch {
        // already closed
      }
      socket = null;
    },
  };
}

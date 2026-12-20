import { requireOptionalNativeModule } from 'expo';

type Subscription = { remove(): void };

interface Events {
  datagram: (event: { base64: string }) => void;
  error: (event: { message: string }) => void;
}

// The listener API is spelled out rather than taken from `NativeModule<...>`, as in
// sesame-pilot's `sesame-net`: in SDK 57 that alias has no `addListener`.
type NativeOlivawUdp = {
  addListener<K extends keyof Events>(event: K, listener: Events[K]): Subscription;
  open(host: string, port: number): void;
  send(base64: string): void;
  close(): void;
};

/**
 * The one native seam of the app: a UDP socket to one host and port.
 *
 * `requireOptionalNativeModule` gives `null` where the module is not linked (Expo Go, web, or
 * a build made before the module was added). `available` says which; every call is then a no-op.
 */
const native = requireOptionalNativeModule<NativeOlivawUdp>('OlivawUdp');

const nothing: Subscription = { remove() {} };

export const OlivawUdp = {
  available: native !== null,
  open(host: string, port: number): void {
    native?.open(host, port);
  },
  /** One datagram, as base64 text. */
  send(base64: string): void {
    native?.send(base64);
  },
  close(): void {
    native?.close();
  },
  addListener<K extends keyof Events>(event: K, listener: Events[K]): Subscription {
    return native ? native.addListener(event, listener) : nothing;
  },
};

export default OlivawUdp;

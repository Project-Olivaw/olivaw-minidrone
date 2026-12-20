/**
 * The real wire: one UDP socket to the drone, through the local Expo module
 * `modules/olivaw-udp`. This is the only file that imports it.
 *
 * It is native code, so the app needs a development build (`pnpm ios` / `pnpm android`);
 * in Expo Go the module is missing and `open` reports that instead of failing silently.
 */
import { OlivawUdp } from 'olivaw-udp';

import { fromBase64, toBase64 } from './logic/base64';
import type { Transport } from './transport';

export const udpAvailable = OlivawUdp.available;

export function udpTransport(host: string, port: number): Transport {
  let subscriptions: { remove(): void }[] = [];
  let open = false;
  return {
    open(onDatagram, onError) {
      if (!OlivawUdp.available) {
        onError('UDP needs a development build: this is Expo Go or an old build.');
        return;
      }
      subscriptions = [
        OlivawUdp.addListener('datagram', (e) => onDatagram(fromBase64(e.base64))),
        OlivawUdp.addListener('error', (e) => onError(e.message)),
      ];
      try {
        OlivawUdp.open(host, port);
        open = true;
      } catch (e) {
        onError(e instanceof Error ? e.message : String(e));
      }
    },
    send(bytes) {
      if (!open) return;
      try {
        OlivawUdp.send(toBase64(bytes));
      } catch {
        // a datagram that cannot be sent is a lost datagram; the link state shows it
      }
    },
    close() {
      for (const s of subscriptions) s.remove();
      subscriptions = [];
      if (!open) return;
      open = false;
      try {
        OlivawUdp.close();
      } catch {
        // already closed
      }
    },
  };
}

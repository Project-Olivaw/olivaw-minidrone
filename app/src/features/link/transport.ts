/**
 * The wire, behind an interface: the rest of the app does not know whether the frames go to
 * a real drone over UDP (`udpTransport.ts`) or to the simulated one (`simTransport.ts`).
 */
export interface Transport {
  /** Start listening. `onDatagram` gets every datagram that arrives. Never throws. */
  open(onDatagram: (bytes: Uint8Array) => void, onError: (message: string) => void): void;
  /** Send one datagram to the drone. Never throws. */
  send(bytes: Uint8Array): void;
  close(): void;
}

export const TRANSPORT_KINDS = ['udp', 'sim'] as const;
export type TransportKind = (typeof TRANSPORT_KINDS)[number];

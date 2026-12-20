/**
 * The simulated drone as a UDP server on this computer, for testing the app's real UDP path
 * (the native module) with no drone:
 *
 *   pnpm sim-drone            # listens on the drone's port, 2392
 *
 * Then, in the app: Settings, Developer, "Real drone", and the drone address set to this
 * computer (127.0.0.1 from the iOS simulator, 10.0.2.2 from the Android emulator, the
 * computer's Wi-Fi address from a phone on the same network).
 */
import { createSocket, type RemoteInfo } from 'node:dgram';

import { DRONE } from '../src/drone/params.generated';
import { SimDrone } from '../src/features/link/logic/simDrone';

const port = Number(process.argv[2] ?? DRONE.udpPort);
const drone = new SimDrone(DRONE);
const socket = createSocket('udp4');
let peer: RemoteInfo | null = null;
let received = 0;
let sent = 0;

const reply = (frames: Uint8Array[]) => {
  if (!peer) return;
  for (const frame of frames) {
    socket.send(frame, peer.port, peer.address);
    sent += 1;
  }
};

socket.on('message', (bytes, from) => {
  const bad = drone.badFrames;
  const answers = drone.receive(Date.now(), bytes);
  received += 1;
  // as the firmware does: telemetry goes to whoever sent the last valid frame
  if (drone.badFrames === bad) peer = from;
  reply(answers);
});
socket.on('listening', () => console.log(`simulated drone listening on UDP port ${port}`));
socket.bind(port);

setInterval(() => reply(drone.step(Date.now())), 10);
setInterval(() => {
  const who = peer ? `${peer.address}:${peer.port}` : 'nobody';
  console.log(
    `peer ${who}  received ${received}  sent ${sent}  damaged ${drone.badFrames}  state ${drone.state(Number.MAX_SAFE_INTEGER)}`,
  );
}, 2000);

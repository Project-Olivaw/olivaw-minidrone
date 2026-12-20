"""The firmware's own core in the loop: `mini-sitl` (firmware/mini-sitl) runs `mini-core`
behind stdin/stdout, and this file stands a physics body in front of it. The bytes exchanged
are the ones the real drone gets over Wi-Fi; the IMU counts are the ones the chip would send.
"""

from __future__ import annotations

import json
import subprocess
from collections import deque
from dataclasses import dataclass, field
from pathlib import Path

import numpy as np

from mini_sim import FIRMWARE, proto
from mini_sim.plant import FreeBody, RigBody

BINARY = FIRMWARE / "target" / "release" / "mini-sitl"
ACTUATION_DELAY_TICKS = 1          # a duty computed in one tick reaches the motors in the next


def build() -> Path:
    """Build the SITL binary (cargo is quick when nothing changed)."""
    subprocess.run(["cargo", "build", "--release", "-q", "-p", "mini-sitl"], cwd=FIRMWARE, check=True)
    return BINARY


@dataclass
class Log:
    """What happened, one row per control tick."""

    t: list[float] = field(default_factory=list)
    rpy_deg: list[tuple[float, float, float]] = field(default_factory=list)
    est_rpy_deg: list[tuple[float, float, float]] = field(default_factory=list)
    pos: list[tuple[float, float, float]] = field(default_factory=list)
    duty: list[tuple[int, int, int, int]] = field(default_factory=list)
    state: list[str] = field(default_factory=list)
    reason: list[str] = field(default_factory=list)
    flags: list[int] = field(default_factory=list)
    acks: list[tuple[float, str]] = field(default_factory=list)

    def array(self, name: str) -> np.ndarray:
        return np.array(getattr(self, name), dtype=float)

    def since(self, t0: float) -> slice:
        return slice(int(np.searchsorted(np.array(self.t), t0)), None)


class Sitl:
    """One firmware process and one body, stepped together."""

    def __init__(self, body: FreeBody | RigBody, vbat_mv: int | None = 3900) -> None:
        if not BINARY.exists():
            build()
        self.proc = subprocess.Popen([str(BINARY)], stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True, bufsize=1)
        self.body, self.vbat_mv = body, vbat_mv
        self.ms, self.seq = 0, 0
        self.tick_ms = round(1000 * body.dt)
        self.pending: deque[np.ndarray] = deque([np.zeros(4)] * ACTUATION_DELAY_TICKS)
        self.imu_alive = True
        self.last_reply: proto.Reply | None = None
        self.log = Log()

    def close(self) -> None:
        if self.proc.stdin:
            self.proc.stdin.close()
        self.proc.wait(timeout=5)

    def __enter__(self) -> Sitl:
        return self

    def __exit__(self, *_: object) -> None:
        self.close()

    def _ask(self, message: dict) -> dict:
        assert self.proc.stdin and self.proc.stdout
        self.proc.stdin.write(json.dumps(message) + "\n")
        line = self.proc.stdout.readline()
        if not line:
            raise RuntimeError("mini-sitl exited")
        return json.loads(line)

    def send(self, frame: bytes) -> proto.Ack | None:
        """Deliver one datagram; the acknowledgement, if the firmware sent one."""
        reply = bytes.fromhex(self._ask({"t": "udp", "hex": frame.hex()})["hex"])
        if not reply:
            return None
        _, ack = proto.decode_reply(reply)
        if not isinstance(ack, proto.Ack):
            self.last_reply = ack
            return None
        self.log.acks.append((self.ms / 1000.0, ack.code))
        return ack

    def next_seq(self) -> int:
        self.seq = (self.seq + 1) & 0xFFFF
        return self.seq

    def setpoint(self, throttle_permille: float, roll_deg: float = 0.0, pitch_deg: float = 0.0, yaw_rate_dps: float = 0.0) -> None:
        throttle = int(max(0, min(1000, round(throttle_permille))))
        self.send(proto.setpoint(self.next_seq(), throttle, round(roll_deg * 100), round(pitch_deg * 100), round(yaw_rate_dps * 10)))

    def arm(self) -> str:
        ack = self.send(proto.arm(self.next_seq()))
        return ack.code if ack else "none"

    def stop(self) -> None:
        self.send(proto.stop(self.next_seq()))

    def tick(self) -> dict:
        """One control period: IMU counts in, duties out, physics forward."""
        self.ms += self.tick_ms
        message: dict = {"t": "sim", "ms": self.ms}
        if self.imu_alive:
            message["acc"], message["gyr"] = self.body.imu_counts()
        if self.vbat_mv is not None:
            message["vbat"] = self.vbat_mv
        out = self._ask(message)
        for reply in out.get("tx", []):                 # acknowledgements of deferred work (a calibration that ended)
            _, m = proto.decode_reply(bytes.fromhex(reply))
            if isinstance(m, proto.Ack):
                self.log.acks.append((self.ms / 1000.0, m.code))
        self.pending.append(np.array(out["duty"], dtype=float) / 1000.0)
        self.body.step(self.pending.popleft())
        log, b = self.log, self.body
        log.t.append(self.ms / 1000.0)
        log.rpy_deg.append(tuple(np.degrees(b.rpy)))
        log.est_rpy_deg.append(tuple(v / 100.0 for v in out["rpy"]))
        log.pos.append(tuple(b.pos) if isinstance(b, FreeBody) else (0.0, 0.0, 0.0))
        log.duty.append(tuple(out["duty"]))
        log.state.append(proto.STATES[out["state"]])
        log.reason.append(proto.REASONS[out["reason"]])
        log.flags.append(out["flags"])
        return out

    def run(self, seconds: float, pilot=None) -> None:
        """Advance `seconds`. `pilot(sitl)` is called every 20 ms and may send a setpoint (or
        return without sending: that is a dead link)."""
        for _ in range(round(seconds * 1000 / self.tick_ms)):
            if pilot is not None and self.ms % 20 == 0:
                pilot(self)
            self.tick()

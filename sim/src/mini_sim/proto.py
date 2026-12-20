"""The wire protocol, Python side (docs/protocol.md). Mirrors firmware/mini-proto; the Rust
crate, the desktop app and the phone app are all tested against fixtures/proto.json, which
`uv run mini fixtures` writes from this file."""

from __future__ import annotations

import struct
from dataclasses import asdict, dataclass

MAGIC = 0xD8
ARM_KEY = 0xA55A
PROPS_OFF_KEY = 0x0FF5
(T_SETPOINT, T_ARM, T_STOP, T_MOTOR_TEST, T_THROTTLE_CAP, T_PING, T_PROPS_OFF, T_CALIBRATE, T_GET_INFO, T_SET_PARAM,
 T_GET_PARAM) = range(0x01, 0x0C)
T_TELEMETRY, T_ACK, T_INFO, T_PARAM, T_TOKEN, T_STATUS = 0x81, 0x82, 0x83, 0x84, 0x85, 0x86
PROTO_VERSION = 2
NO_MOTOR = 0xFF
STATES = ["calibrating", "disarmed", "armed", "failsafe", "motor_test"]
REASONS = ["boot", "command", "link_loss", "tilt", "imu_fault", "battery"]
ACK_CODES = ["ok", "calibrating", "throttle_high", "not_level", "moving", "imu_fault", "battery_low", "no_setpoint",
             "busy", "bad_value", "props_not_confirmed", "armed"]
PARAMS = ["rate_kp", "rate_ki", "rate_kd", "angle_kp", "yaw_kp", "yaw_ki", "accel_trim_x", "accel_trim_y", "accel_trim_z"]
(FLAG_SATURATED, FLAG_LINK, FLAG_IMU, FLAG_BATTERY_LOW, FLAG_PROPS_OFF, FLAG_GYRO_CALIBRATED, FLAG_LEVEL_CALIBRATED,
 FLAG_BATTERY_PRESENT) = (1 << k for k in range(8))
CAL_GYRO, CAL_LEVEL = 1, 2
_TELEMETRY = struct.Struct("<IBBB3h3h3h3h3h4HHHHH")
_INFO = struct.Struct("<B3BBBHHH")
_PARAM = struct.Struct("<Bfff")
_STATUS = struct.Struct("<IIBH")


def crc16(data: bytes) -> int:
    """CRC-16/CCITT-FALSE."""
    crc = 0xFFFF
    for byte in data:
        crc ^= byte << 8
        for _ in range(8):
            crc = ((crc << 1) ^ 0x1021 if crc & 0x8000 else crc << 1) & 0xFFFF
    return crc


def frame(frame_type: int, seq: int, payload: bytes = b"") -> bytes:
    body = struct.pack("<BBH", MAGIC, frame_type, seq & 0xFFFF) + payload
    return body + struct.pack("<H", crc16(body))


def cobs_encode(data: bytes) -> bytes:
    out, block = bytearray(), bytearray()
    for byte in data:
        if byte == 0:
            out += bytes([len(block) + 1]) + block
            block = bytearray()
        else:
            block.append(byte)
            if len(block) == 254:
                out += b"\xff" + block
                block = bytearray()
    return bytes(out + bytes([len(block) + 1]) + block)


def serial(frame_bytes: bytes) -> bytes:
    """A frame as it travels over USB serial: a zero, the COBS frame, a zero."""
    return b"\x00" + cobs_encode(frame_bytes) + b"\x00"


def setpoint(seq: int, throttle_permille: int, roll_cdeg: int = 0, pitch_cdeg: int = 0, yaw_rate_ddps: int = 0) -> bytes:
    return frame(T_SETPOINT, seq, struct.pack("<Hhhh", throttle_permille, roll_cdeg, pitch_cdeg, yaw_rate_ddps))


def arm(seq: int) -> bytes:
    return frame(T_ARM, seq, struct.pack("<H", ARM_KEY))


def stop(seq: int) -> bytes:
    return frame(T_STOP, seq)


def motor_test(seq: int, motor: int, duty_permille: int, duration_ms: int, token: int) -> bytes:
    """`token` is what the drone answered to props_off(True): see Token."""
    return frame(T_MOTOR_TEST, seq, struct.pack("<BHHH", motor, duty_permille, duration_ms, token))


def motor_test_v1(seq: int, motor: int, duty_permille: int, duration_ms: int) -> bytes:
    """The protocol 1 layout, without a token. Still decoded, always refused."""
    return frame(T_MOTOR_TEST, seq, struct.pack("<BHH", motor, duty_permille, duration_ms))


def throttle_cap(seq: int, permille: int) -> bytes:
    return frame(T_THROTTLE_CAP, seq, struct.pack("<H", permille))


def ping(seq: int) -> bytes:
    return frame(T_PING, seq)


def props_off(seq: int, confirmed: bool) -> bytes:
    return frame(T_PROPS_OFF, seq, struct.pack("<HB", PROPS_OFF_KEY, int(confirmed)))


def calibrate(seq: int, what: int) -> bytes:
    return frame(T_CALIBRATE, seq, struct.pack("<B", what))


def get_info(seq: int) -> bytes:
    return frame(T_GET_INFO, seq)


def set_param(seq: int, name: str, value: float) -> bytes:
    return frame(T_SET_PARAM, seq, struct.pack("<Bf", PARAMS.index(name), value))


def get_param(seq: int, name: str) -> bytes:
    return frame(T_GET_PARAM, seq, struct.pack("<B", PARAMS.index(name)))


@dataclass(frozen=True)
class Telemetry:
    ms: int
    state: str
    reason: str
    flags: int
    rpy_cdeg: tuple[int, int, int]
    gyro_ddps: tuple[int, int, int]
    accel_mg: tuple[int, int, int]
    raw_gyro: tuple[int, int, int]
    raw_accel: tuple[int, int, int]
    duty_permille: tuple[int, int, int, int]
    vbat_mv: int
    throttle_cap_permille: int
    loop_us: int
    period_us: int


@dataclass(frozen=True)
class Ack:
    command_type: int
    command_seq: int
    code: str


@dataclass(frozen=True)
class Info:
    proto: int
    fw: tuple[int, int, int]
    board: int
    who_am_i: int
    motor_test_max_permille: int
    motor_test_max_ms: int
    loop_hz: int


@dataclass(frozen=True)
class Param:
    id: str
    value: float
    min: float
    max: float


@dataclass(frozen=True)
class Token:
    command_seq: int
    token: int


@dataclass(frozen=True)
class Status:
    ms: int
    ticks: int
    test_motor: int
    test_left_ms: int


Reply = Telemetry | Ack | Info | Param | Token | Status


def telemetry(seq: int, t: Telemetry) -> bytes:
    payload = _TELEMETRY.pack(t.ms, STATES.index(t.state), REASONS.index(t.reason), t.flags, *t.rpy_cdeg, *t.gyro_ddps,
                              *t.accel_mg, *t.raw_gyro, *t.raw_accel, *t.duty_permille, t.vbat_mv, t.throttle_cap_permille,
                              t.loop_us, t.period_us)
    return frame(T_TELEMETRY, seq, payload)


def ack(seq: int, a: Ack) -> bytes:
    return frame(T_ACK, seq, struct.pack("<BHB", a.command_type, a.command_seq, ACK_CODES.index(a.code)))


def info(seq: int, i: Info) -> bytes:
    return frame(T_INFO, seq, _INFO.pack(i.proto, *i.fw, i.board, i.who_am_i, i.motor_test_max_permille,
                                         i.motor_test_max_ms, i.loop_hz))


def param(seq: int, p: Param) -> bytes:
    return frame(T_PARAM, seq, _PARAM.pack(PARAMS.index(p.id), p.value, p.min, p.max))


def token(seq: int, t: Token) -> bytes:
    return frame(T_TOKEN, seq, struct.pack("<HH", t.command_seq, t.token))


def status(seq: int, s: Status) -> bytes:
    return frame(T_STATUS, seq, _STATUS.pack(s.ms, s.ticks, s.test_motor, s.test_left_ms))


def decode_reply(data: bytes) -> tuple[int, Reply]:
    """Parse a frame from the drone. Raises ValueError on anything damaged."""
    if len(data) < 6 or data[0] != MAGIC:
        raise ValueError("not a frame")
    if crc16(data[:-2]) != struct.unpack("<H", data[-2:])[0]:
        raise ValueError("bad checksum")
    frame_type, seq = data[1], struct.unpack("<H", data[2:4])[0]
    payload = data[4:-2]
    if frame_type == T_TELEMETRY and len(payload) == _TELEMETRY.size:
        v = _TELEMETRY.unpack(payload)
        return seq, Telemetry(v[0], STATES[v[1]], REASONS[v[2]], v[3], tuple(v[4:7]), tuple(v[7:10]), tuple(v[10:13]),
                              tuple(v[13:16]), tuple(v[16:19]), tuple(v[19:23]), v[23], v[24], v[25], v[26])
    if frame_type == T_ACK and len(payload) == 4:
        t, s, c = struct.unpack("<BHB", payload)
        return seq, Ack(t, s, ACK_CODES[c])
    if frame_type == T_INFO and len(payload) == _INFO.size:
        v = _INFO.unpack(payload)
        return seq, Info(v[0], tuple(v[1:4]), v[4], v[5], v[6], v[7], v[8])
    if frame_type == T_PARAM and len(payload) == _PARAM.size:
        i, value, lo, hi = _PARAM.unpack(payload)
        return seq, Param(PARAMS[i], value, lo, hi)
    if frame_type == T_TOKEN and len(payload) == 4:
        return seq, Token(*struct.unpack("<HH", payload))
    if frame_type == T_STATUS and len(payload) == _STATUS.size:
        return seq, Status(*_STATUS.unpack(payload))
    raise ValueError(f"unknown frame type 0x{frame_type:02x} or wrong length")


def _case(name: str, kind: str, data: bytes, fields: dict) -> dict:
    return {"name": name, "kind": kind, "hex": data.hex(), "serial_hex": serial(data).hex(), "fields": fields}


def fixture() -> list[dict]:
    """Golden frames: name, direction, bytes as hex (bare and as sent over serial), the fields."""
    tel = Telemetry(123456, "armed", "boot", FLAG_LINK | FLAG_IMU | FLAG_GYRO_CALIBRATED | FLAG_BATTERY_PRESENT,
                    (1234, -567, 9000), (-15, 20, 3000), (-98, 212, 972), (-25, 33, 4920), (-401, 868, 3981),
                    (690, 700, 680, 710), 3870, 300, 412, 2031)
    idle = Telemetry(0, "disarmed", "boot", 0, (0, 0, 0), (0, 0, 0), (0, 0, 0), (0, 0, 0), (0, 0, 0), (0, 0, 0, 0), 0, 1000, 0, 0)
    a = Ack(T_MOTOR_TEST, 7, "props_not_confirmed")
    i = Info(1, (0, 1, 0), 0, 0x70, 300, 3000, 500)
    pv = Param("rate_kp", 30.5, 7.5, 120.0)
    tok = Token(12, 0x5A17)
    running = Status(123456, 61728, 2, 640)
    quiet = Status(0, 0, NO_MOTOR, 0)
    return [
        _case("setpoint", "command", setpoint(1, 420, -1500, 250, -900),
              {"seq": 1, "throttle_permille": 420, "roll_cdeg": -1500, "pitch_cdeg": 250, "yaw_rate_ddps": -900}),
        _case("arm", "command", arm(7), {"seq": 7}),
        _case("stop", "command", stop(65535), {"seq": 65535}),
        _case("stop_seq_zero", "command", stop(0), {"seq": 0}),
        # the protocol 1 layout, bytes unchanged: decoders still accept it (token 0), encoders no longer produce it
        _case("motor_test", "legacy_command", motor_test_v1(9, 2, 150, 1000),
              {"seq": 9, "motor": 2, "duty_permille": 150, "duration_ms": 1000, "token": 0}),
        _case("motor_test_token", "command", motor_test(19, 2, 150, 1000, 0x5A17),
              {"seq": 19, "motor": 2, "duty_permille": 150, "duration_ms": 1000, "token": 0x5A17}),
        _case("throttle_cap", "command", throttle_cap(10, 300), {"seq": 10, "permille": 300}),
        _case("ping", "command", ping(11), {"seq": 11}),
        _case("props_off", "command", props_off(12, True), {"seq": 12, "confirmed": True}),
        _case("props_off_clear", "command", props_off(13, False), {"seq": 13, "confirmed": False}),
        _case("calibrate_gyro", "command", calibrate(14, CAL_GYRO), {"seq": 14, "what": 1}),
        _case("calibrate_level", "command", calibrate(15, CAL_LEVEL), {"seq": 15, "what": 2}),
        _case("get_info", "command", get_info(16), {"seq": 16}),
        _case("set_param", "command", set_param(17, "rate_kd", 1.25), {"seq": 17, "id": "rate_kd", "value": 1.25}),
        _case("get_param", "command", get_param(18, "yaw_ki"), {"seq": 18, "id": "yaw_ki"}),
        _case("telemetry", "reply", telemetry(500, tel), {"seq": 500, **asdict(tel)}),
        _case("telemetry_idle", "reply", telemetry(0, idle), {"seq": 0, **asdict(idle)}),
        _case("ack", "reply", ack(3, a), {"seq": 3, **asdict(a)}),
        _case("info", "reply", info(4, i), {"seq": 4, **asdict(i)}),
        _case("param", "reply", param(5, pv), {"seq": 5, **asdict(pv)}),
        _case("token", "reply", token(6, tok), {"seq": 6, **asdict(tok)}),
        _case("status", "reply", status(501, running), {"seq": 501, **asdict(running)}),
        _case("status_idle", "reply", status(1, quiet), {"seq": 1, **asdict(quiet)}),
    ]

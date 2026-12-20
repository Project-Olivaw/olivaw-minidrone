//! `mini-sitl`: the flight controller's core with a simulator in place of the hardware.
//!
//! stdin, one JSON line each:
//!   `{"t":"sim","ms":N,"acc":[ax,ay,az],"gyr":[gx,gy,gz],"vbat":mV}`  one control tick with raw
//!   IMU counts in the chip frame (omit `acc` to simulate a failed read; `vbat` is optional);
//!   `{"t":"udp","hex":"d801..."}`  one frame from the ground station, as on the wire.
//! stdout: per tick `{"t":"mot","ms":N,"duty":[..],"state":N,"reason":N,"flags":N,"rpy":[..],"tx":[..]}`
//! (rpy in hundredths of a degree; `tx` holds frames the core sent on its own, as hex: the
//! acknowledgement of a calibration that ended); per frame `{"t":"udp","hex":".."}` with the
//! answer (empty for a setpoint). The bytes in and out are exactly what the real drone exchanges.

use std::io::{BufRead, Write};

use mini_core::{Core, Inputs, RawSample};

fn i16x3(v: &serde_json::Value) -> Option<[i16; 3]> {
    let a = v.as_array()?;
    if a.len() != 3 {
        return None;
    }
    let mut out = [0i16; 3];
    for (o, x) in out.iter_mut().zip(a) {
        *o = i16::try_from(x.as_i64()?).ok()?;
    }
    Some(out)
}

fn unhex(s: &str) -> Option<Vec<u8>> {
    if !s.len().is_multiple_of(2) {
        return None;
    }
    (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(s.get(i..i + 2)?, 16).ok())
        .collect()
}

fn hex(bytes: &[u8]) -> String {
    use std::fmt::Write as _;
    bytes.iter().fold(String::new(), |mut s, b| {
        let _ = write!(s, "{b:02x}");
        s
    })
}

fn main() -> std::io::Result<()> {
    let mut core = Core::new();
    core.set_identity(0x70, 255);
    let stdin = std::io::stdin();
    let mut out = std::io::BufWriter::new(std::io::stdout().lock());
    let mut now = 0u32;
    for line in stdin.lock().lines() {
        let line = line?;
        let v: serde_json::Value = serde_json::from_str(line.trim()).unwrap_or(serde_json::Value::Null);
        if v["t"] == "sim" {
            now = v["ms"].as_u64().map_or(now, |m| m as u32);
            let imu = match (i16x3(&v["acc"]), i16x3(&v["gyr"])) {
                (Some(accel), Some(gyro)) => Some(RawSample { accel, gyro, temp: 0 }),
                _ => None,
            };
            let vbat_mv = v["vbat"].as_u64().and_then(|m| u16::try_from(m).ok());
            let t0 = std::time::Instant::now();
            let duty = core.tick(&Inputs {
                now_ms: now,
                imu,
                vbat_mv,
            });
            core.set_timing_us(
                t0.elapsed().as_micros() as u32,
                mini_params::LOOP_PERIOD_US as u32,
            );
            let mut frame = [0u8; mini_proto::MAX_FRAME];
            let n = core.poll_reply(&mut frame);
            let tx = if n == 0 {
                String::new()
            } else {
                format!("\"{}\"", hex(&frame[..n]))
            };
            let t = core.telemetry();
            writeln!(
                out,
                "{{\"t\":\"mot\",\"ms\":{now},\"duty\":[{},{},{},{}],\"state\":{},\"reason\":{},\"flags\":{},\"rpy\":[{},{},{}],\"tx\":[{tx}]}}",
                duty[0],
                duty[1],
                duty[2],
                duty[3],
                t.state as u8,
                t.reason as u8,
                t.flags,
                t.rpy_cdeg[0],
                t.rpy_cdeg[1],
                t.rpy_cdeg[2]
            )?;
        } else if v["t"] == "udp" {
            let mut reply = [0u8; mini_proto::MAX_FRAME];
            let n = v["hex"]
                .as_str()
                .and_then(unhex)
                .map_or(0, |frame| core.handle_frame(now, &frame, &mut reply));
            writeln!(out, "{{\"t\":\"udp\",\"hex\":\"{}\"}}", hex(&reply[..n]))?;
        }
        out.flush()?;
    }
    Ok(())
}

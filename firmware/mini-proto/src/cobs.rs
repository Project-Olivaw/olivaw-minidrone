//! Consistent Overhead Byte Stuffing: a frame without any zero byte in it, so a zero can mark
//! where a frame ends on a byte stream. `docs/protocol.md`, "Serial".
//!
//! Each block starts with a code byte `n`: `n - 1` data bytes follow, and unless `n` is 255 a
//! zero stood after them in the original. Frames here are at most 64 bytes, so one block of 254
//! data bytes never fills, but both directions handle the general case.

/// Bytes [`encode`] needs for `len` input bytes, without the closing zero.
pub const fn max_encoded_len(len: usize) -> usize {
    len + len / 254 + 1
}

/// Encode `input` into `out` (no closing zero). Returns the length, or 0 if `out` is too short.
pub fn encode(input: &[u8], out: &mut [u8]) -> usize {
    if out.len() < max_encoded_len(input.len()) {
        return 0;
    }
    let mut code_at = 0;
    let mut n = 1;
    let mut code: u8 = 1;
    for &byte in input {
        if byte == 0 {
            out[code_at] = code;
            code_at = n;
            n += 1;
            code = 1;
        } else {
            out[n] = byte;
            n += 1;
            code += 1;
            if code == 0xFF {
                out[code_at] = code;
                code_at = n;
                n += 1;
                code = 1;
            }
        }
    }
    out[code_at] = code;
    n
}

/// Decode `input` (without its closing zero) into `out`. Returns the length, or `None` if the
/// input is not valid COBS or `out` is too short.
pub fn decode(input: &[u8], out: &mut [u8]) -> Option<usize> {
    let mut i = 0;
    let mut n = 0;
    while i < input.len() {
        let code = input[i] as usize;
        if code == 0 || i + code > input.len() {
            return None;
        }
        for &byte in &input[i + 1..i + code] {
            if byte == 0 {
                return None;
            }
            *out.get_mut(n)? = byte;
            n += 1;
        }
        i += code;
        if code != 0xFF && i < input.len() {
            *out.get_mut(n)? = 0;
            n += 1;
        }
    }
    Some(n)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn round_trip(data: &[u8]) {
        let mut enc = [0u8; 600];
        let n = encode(data, &mut enc);
        assert!(n > 0 && n <= max_encoded_len(data.len()));
        assert!(enc[..n].iter().all(|&b| b != 0), "an encoded frame holds no zero");
        let mut dec = [0u8; 600];
        assert_eq!(decode(&enc[..n], &mut dec), Some(data.len()));
        assert_eq!(&dec[..data.len()], data);
    }

    #[test]
    fn worked_examples() {
        // docs/protocol.md: 11 00 22 -> 02 11 02 22 ; 00 -> 01 01 ; nothing -> 01
        let mut out = [0u8; 8];
        assert_eq!(encode(&[0x11, 0x00, 0x22], &mut out), 4);
        assert_eq!(&out[..4], &[0x02, 0x11, 0x02, 0x22]);
        assert_eq!(encode(&[0x00], &mut out), 2);
        assert_eq!(&out[..2], &[0x01, 0x01]);
        assert_eq!(encode(&[], &mut out), 1);
        assert_eq!(out[0], 0x01);
    }

    #[test]
    fn round_trips() {
        round_trip(&[]);
        round_trip(&[0]);
        round_trip(&[0, 0, 0]);
        round_trip(&[1, 2, 3]);
        round_trip(&[0xD8, 0x03, 0x00, 0x00, 0x12, 0x00]);
        let long: [u8; 300] = core::array::from_fn(|i| (i % 255) as u8 + 1);
        round_trip(&long);
        let zeros_every_7: [u8; 300] = core::array::from_fn(|i| if i % 7 == 0 { 0 } else { i as u8 | 1 });
        round_trip(&zeros_every_7);
    }

    #[test]
    fn rejects_garbage() {
        let mut out = [0u8; 16];
        assert_eq!(decode(&[0x05, 0x01], &mut out), None); // the block runs past the end
        assert_eq!(decode(&[0x02, 0x00], &mut out), None); // a zero inside
        assert_eq!(decode(&[0x00], &mut out), None);
        assert_eq!(encode(&[1, 2, 3], &mut out[..3]), 0); // output too short
    }
}

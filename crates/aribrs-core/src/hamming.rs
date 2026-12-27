//! Odd parity, Hamming 8/4, and Hamming 24/18 FEC encoders/decoders per ETS 300 706.

/// Result error for Hamming decoding.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HammingError {
    /// Uncorrectable double-bit (or even-weight) error detected.
    DoubleBitError,
}

/// Encodes a 7-bit value with odd parity in bit 7.
#[inline]
pub fn parity_encode(val: u8) -> u8 {
    let v = val & 0x7F;
    if v.count_ones() % 2 == 0 {
        v | 0x80
    } else {
        v
    }
}

/// Decodes an odd-parity byte, returning `Some(7-bit value)` if parity is odd.
#[inline]
pub fn parity_decode(byte: u8) -> Option<u8> {
    if byte.count_ones() % 2 == 1 {
        Some(byte & 0x7F)
    } else {
        None
    }
}

/// Strips the parity bit unconditionally (returning bits 0..=6).
#[inline]
pub fn strip_odd_parity(byte: u8) -> u8 {
    byte & 0x7F
}

/// Encodes a 4-bit nibble using ETS 300 706 Hamming 8/4 (Table 2 / §8.2).
///
/// Bit ordering (LSB = bit 0 = P1, bit 1 = D1, bit 2 = P2, bit 3 = D2,
/// bit 4 = P3, bit 5 = D3, bit 6 = P4, bit 7 = D4).
pub const fn ham8_encode(nibble: u8) -> u8 {
    let d1 = nibble & 1;
    let d2 = (nibble >> 1) & 1;
    let d3 = (nibble >> 2) & 1;
    let d4 = (nibble >> 3) & 1;

    let p1 = 1 ^ d1 ^ d3 ^ d4;
    let p2 = 1 ^ d1 ^ d2 ^ d4;
    let p3 = 1 ^ d1 ^ d2 ^ d3;
    let p4 = 1 ^ p1 ^ d1 ^ p2 ^ d2 ^ p3 ^ d3 ^ d4;

    p1 | (d1 << 1) | (p2 << 2) | (d2 << 3) | (p3 << 4) | (d3 << 5) | (p4 << 6) | (d4 << 7)
}

/// Decodes a single Hamming 8/4 byte with single-bit error correction
/// and double-bit error detection.
pub const fn ham8_decode(byte: u8) -> Result<u8, HammingError> {
    let p1 = byte & 1;
    let d1 = (byte >> 1) & 1;
    let p2 = (byte >> 2) & 1;
    let d2 = (byte >> 3) & 1;
    let p3 = (byte >> 4) & 1;
    let d3 = (byte >> 5) & 1;
    let p4 = (byte >> 6) & 1;
    let d4 = (byte >> 7) & 1;

    let a = p1 ^ d1 ^ d3 ^ d4;
    let b = p2 ^ d1 ^ d2 ^ d4;
    let c = p3 ^ d1 ^ d2 ^ d3;
    let d = p1 ^ d1 ^ p2 ^ d2 ^ p3 ^ d3 ^ p4 ^ d4;

    // Parity tests pass when all are 1 (odd parity per ETS 300 706 §8.2).
    let syndrome = (a) | (b << 1) | (c << 2);
    let corrected = match (d, syndrome) {
        // All 4 parity checks passed.
        (1, 0b111) => byte,
        // Overall parity passed, but a sub-check failed -> uncorrectable double-bit error.
        (1, _) => return Err(HammingError::DoubleBitError),
        // Overall parity failed -> single-bit error; flip the bit indicated by (a,b,c).
        (0, 0b111) => byte ^ (1 << 6), // P4 error
        (0, 0b110) => byte ^ (1 << 0), // P1 error
        (0, 0b101) => byte ^ (1 << 2), // P2 error
        (0, 0b011) => byte ^ (1 << 4), // P3 error
        (0, 0b000) => byte ^ (1 << 1), // D1 error
        (0, 0b001) => byte ^ (1 << 3), // D2 error
        (0, 0b010) => byte ^ (1 << 5), // D3 error
        (0, 0b100) => byte ^ (1 << 7), // D4 error
        _ => return Err(HammingError::DoubleBitError),
    };

    let out = ((corrected >> 1) & 1)
        | (((corrected >> 3) & 1) << 1)
        | (((corrected >> 5) & 1) << 2)
        | (((corrected >> 7) & 1) << 3);
    Ok(out)
}

/// Decodes a Hamming 8/4 byte and also reports whether a single-bit error was corrected.
#[inline]
pub fn ham8_decode_with_status(byte: u8) -> Result<(u8, bool), HammingError> {
    let nibble = ham8_decode(byte)?;
    let reencoded = ham8_encode(nibble);
    Ok((nibble, reencoded != byte))
}

/// Decodes a pair of Hamming 8/4 bytes (LSB nibble first, MSB nibble second).
#[inline]
pub fn ham8_decode_pair(lsb: u8, msb: u8) -> Result<u8, HammingError> {
    let lo = ham8_decode(lsb)?;
    let hi = ham8_decode(msb)?;
    Ok(lo | (hi << 4))
}

/// Encodes an 18-bit data word using ETS 300 706 Hamming 24/18 (§8.3).
///
/// Returned triplet stores bits 0..23 in LSB-first order across `[b0, b1, b2]`.
/// Bit positions (1-indexed, 1..=24):
/// - Parity bits at powers of two: 1, 2, 4, 8, 16, and overall parity at 24.
/// - Data bits D1..D18 fill all remaining positions in order.
pub fn ham24_encode(data18: u32) -> [u8; 3] {
    let d = data18 & 0x3_FFFF;
    let mut cw: u32 = 0;

    // Map D1..D18 to 1-indexed codeword positions skipping 1, 2, 4, 8, 16, 24.
    let mut d_idx = 0u32;
    for pos in 1..=23u32 {
        if pos == 1 || pos == 2 || pos == 4 || pos == 8 || pos == 16 {
            continue;
        }
        let bit = (d >> d_idx) & 1;
        cw |= bit << (pos - 1);
        d_idx += 1;
    }

    // Compute Hamming parity bits P1..P5 (odd parity per ETS 300 706 §8.3).
    for &p_pos in &[1u32, 2, 4, 8, 16] {
        let mut ones = 0u32;
        for pos in 1..=23u32 {
            if (pos & p_pos) != 0 && pos != p_pos {
                ones += (cw >> (pos - 1)) & 1;
            }
        }
        if ones % 2 == 0 {
            cw |= 1 << (p_pos - 1);
        }
    }

    // Overall parity bit P6 at position 24 (bit index 23) so total parity is odd.
    let total_ones = (cw & 0x7F_FFFF).count_ones();
    if total_ones % 2 == 0 {
        cw |= 1 << 23;
    }

    [
        (cw & 0xFF) as u8,
        ((cw >> 8) & 0xFF) as u8,
        ((cw >> 16) & 0xFF) as u8,
    ]
}

/// Decodes a 3-byte Hamming 24/18 triplet with single-bit error correction
/// and double-bit error detection.
pub fn ham24_decode(bytes: [u8; 3]) -> Result<u32, HammingError> {
    let (val, _) = ham24_decode_with_status(bytes)?;
    Ok(val)
}

/// Decodes a Hamming 24/18 triplet and returns `(data18, corrected_single_bit)`.
pub fn ham24_decode_with_status(bytes: [u8; 3]) -> Result<(u32, bool), HammingError> {
    let mut cw: u32 = (bytes[0] as u32) | ((bytes[1] as u32) << 8) | ((bytes[2] as u32) << 16);

    // Syndrome bits: each check expects odd parity (result == 1 means OK, 0 means fail).
    let mut syndrome = 0u32;
    for (shift, &p_pos) in [1u32, 2, 4, 8, 16].iter().enumerate() {
        let mut ones = 0u32;
        for pos in 1..=23u32 {
            if (pos & p_pos) != 0 {
                ones += (cw >> (pos - 1)) & 1;
            }
        }
        if ones % 2 == 0 {
            // Check failed -> set syndrome bit.
            syndrome |= 1 << shift;
        }
    }

    let overall_ok = cw.count_ones() % 2 == 1;
    let corrected = match (overall_ok, syndrome) {
        (true, 0) => false,
        (true, _) => return Err(HammingError::DoubleBitError),
        (false, 0) => {
            // Error in overall parity bit (position 24, index 23).
            cw ^= 1 << 23;
            true
        }
        (false, pos) if (1..=23).contains(&pos) => {
            cw ^= 1 << (pos - 1);
            true
        }
        _ => return Err(HammingError::DoubleBitError),
    };

    // Extract D1..D18.
    let mut out = 0u32;
    let mut d_idx = 0u32;
    for pos in 1..=23u32 {
        if pos == 1 || pos == 2 || pos == 4 || pos == 8 || pos == 16 {
            continue;
        }
        let bit = (cw >> (pos - 1)) & 1;
        out |= bit << d_idx;
        d_idx += 1;
    }

    Ok((out, corrected))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parity_roundtrip_all_7bit() {
        for v in 0u8..=127 {
            let enc = parity_encode(v);
            assert_eq!(parity_decode(enc), Some(v));
            assert_eq!(strip_odd_parity(enc), v);
            assert_eq!(parity_decode(enc ^ 0x01), None);
        }
    }

    #[test]
    fn ham8_roundtrip_and_single_bit_correction() {
        for n in 0u8..16 {
            let enc = ham8_encode(n);
            assert_eq!(ham8_decode(enc), Ok(n));
            for bit in 0..8 {
                let corrupted = enc ^ (1 << bit);
                let (dec, fixed) = ham8_decode_with_status(corrupted).unwrap();
                assert_eq!(dec, n, "n={n} bit={bit}");
                assert!(fixed, "expected correction flag for n={n} bit={bit}");
            }
            // Double-bit error must be detected.
            for b1 in 0..8 {
                for b2 in (b1 + 1)..8 {
                    let corrupted = enc ^ (1 << b1) ^ (1 << b2);
                    assert_eq!(ham8_decode(corrupted), Err(HammingError::DoubleBitError));
                }
            }
        }
    }

    #[test]
    fn ham24_roundtrip_and_single_bit_correction() {
        let samples = [0u32, 1, 0x3_FFFF, 0x1_2345, 0x2_ABCD, 0x0_F0F0, 0x3_55AA];
        for &s in &samples {
            let enc = ham24_encode(s);
            assert_eq!(ham24_decode(enc), Ok(s));
            for bit in 0..24 {
                let mut corrupted = enc;
                corrupted[bit / 8] ^= 1 << (bit % 8);
                let (dec, fixed) = ham24_decode_with_status(corrupted).unwrap();
                assert_eq!(dec, s, "sample={s:#x} bit={bit}");
                assert!(fixed);
            }
            // Spot-check double-bit errors.
            let mut dbl = enc;
            dbl[0] ^= 0x05;
            assert_eq!(ham24_decode(dbl), Err(HammingError::DoubleBitError));
            let mut dbl2 = enc;
            dbl2[0] ^= 0x01;
            dbl2[2] ^= 0x80;
            assert_eq!(ham24_decode(dbl2), Err(HammingError::DoubleBitError));
        }
    }
}

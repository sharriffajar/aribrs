//! Odd parity, Hamming 8/4, and Hamming 24/18 FEC encoders/decoders per ETS 300 706.
//!
//! Uses precomputed compile-time lookup tables and branchless bitwise syndrome
//! computation for zero-allocation, high-throughput FEC decoding.

/// Result error for Hamming decoding.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HammingError {
    /// Uncorrectable double-bit (or even-weight) error detected.
    DoubleBitError,
}

/// Precomputed Hamming 8/4 encode table (ETS 300 706 §8.2).
const HAM8_ENCODE_LUT: [u8; 16] = [
    ham8_encode_const(0),
    ham8_encode_const(1),
    ham8_encode_const(2),
    ham8_encode_const(3),
    ham8_encode_const(4),
    ham8_encode_const(5),
    ham8_encode_const(6),
    ham8_encode_const(7),
    ham8_encode_const(8),
    ham8_encode_const(9),
    ham8_encode_const(10),
    ham8_encode_const(11),
    ham8_encode_const(12),
    ham8_encode_const(13),
    ham8_encode_const(14),
    ham8_encode_const(15),
];

/// Precomputed Hamming 8/4 decode table (256 entries):
/// - `0x00..=0x0F`: exact match (nibble, no error)
/// - `0x10..=0x1F`: single-bit corrected (`val & 0x0F`, corrected=true)
/// - `0xFF`: uncorrectable double-bit error
const HAM8_DECODE_LUT: [u8; 256] = build_ham8_decode_lut();

/// Precomputed ETS 300 706 Hamming 24/18 parity check masks over bits 0..23
/// (1-indexed codeword positions 1..=23 where `(pos & p_pos) != 0`).
const fn build_ham24_mask(p_pos: u32) -> u32 {
    let mut mask = 0u32;
    let mut pos = 1u32;
    while pos <= 23 {
        if (pos & p_pos) != 0 {
            mask |= 1 << (pos - 1);
        }
        pos += 1;
    }
    mask
}

const HAM24_MASK_P1: u32 = build_ham24_mask(1);
const HAM24_MASK_P2: u32 = build_ham24_mask(2);
const HAM24_MASK_P3: u32 = build_ham24_mask(4);
const HAM24_MASK_P4: u32 = build_ham24_mask(8);
const HAM24_MASK_P5: u32 = build_ham24_mask(16);

const fn ham8_encode_const(nibble: u8) -> u8 {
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

const fn build_ham8_decode_lut() -> [u8; 256] {
    let mut lut = [0xFFu8; 256];
    let mut n = 0usize;
    while n < 16 {
        let cw = ham8_encode_const(n as u8);
        lut[cw as usize] = n as u8;
        let mut bit = 0u32;
        while bit < 8 {
            let flipped = cw ^ (1 << bit);
            lut[flipped as usize] = 0x10 | (n as u8);
            bit += 1;
        }
        n += 1;
    }
    lut
}

/// Encodes a 7-bit value with odd parity in bit 7 (branchless).
#[inline(always)]
pub fn parity_encode(val: u8) -> u8 {
    let v = val & 0x7F;
    let odd_bit = ((v.count_ones() as u8) & 1) ^ 1;
    v | (odd_bit << 7)
}

/// Decodes an odd-parity byte, returning `Some(7-bit value)` if parity is odd.
#[inline(always)]
pub fn parity_decode(byte: u8) -> Option<u8> {
    if byte.count_ones() & 1 == 1 {
        Some(byte & 0x7F)
    } else {
        None
    }
}

/// Strips the parity bit unconditionally (returning bits 0..=6).
#[inline(always)]
pub fn strip_odd_parity(byte: u8) -> u8 {
    byte & 0x7F
}

/// Encodes a 4-bit nibble using ETS 300 706 Hamming 8/4 (Table 2 / §8.2).
#[inline(always)]
pub const fn ham8_encode(nibble: u8) -> u8 {
    HAM8_ENCODE_LUT[(nibble & 0x0F) as usize]
}

/// Decodes a single Hamming 8/4 byte with single-bit error correction
/// and double-bit error detection via O(1) lookup table.
#[inline(always)]
pub const fn ham8_decode(byte: u8) -> Result<u8, HammingError> {
    let v = HAM8_DECODE_LUT[byte as usize];
    if v == 0xFF {
        Err(HammingError::DoubleBitError)
    } else {
        Ok(v & 0x0F)
    }
}

/// Decodes a Hamming 8/4 byte and also reports whether a single-bit error was corrected.
#[inline(always)]
pub fn ham8_decode_with_status(byte: u8) -> Result<(u8, bool), HammingError> {
    let v = HAM8_DECODE_LUT[byte as usize];
    if v == 0xFF {
        Err(HammingError::DoubleBitError)
    } else {
        Ok((v & 0x0F, (v & 0x10) != 0))
    }
}

/// Decodes a pair of Hamming 8/4 bytes (LSB nibble first, MSB nibble second).
#[inline(always)]
pub fn ham8_decode_pair(lsb: u8, msb: u8) -> Result<u8, HammingError> {
    let lo = ham8_decode(lsb)?;
    let hi = ham8_decode(msb)?;
    Ok(lo | (hi << 4))
}

/// Packs 18 data bits (D1..D18) into codeword bit positions skipping 1, 2, 4, 8, 16, 24.
#[inline(always)]
fn pack_ham24_data(d: u32) -> u32 {
    // Positions (0-indexed bit indices):
    // D1 -> 2, D2..D4 -> 4..=6, D5..D11 -> 8..=14, D12..D18 -> 16..=22
    ((d & 0x0_0001) << 2)
        | ((d & 0x0_000E) << 3)
        | ((d & 0x0_07F0) << 4)
        | ((d & 0x3_F800) << 5)
}

/// Extracts 18 data bits (D1..D18) from a corrected 24-bit Hamming codeword.
#[inline(always)]
fn extract_ham24_data(cw: u32) -> u32 {
    ((cw >> 2) & 0x0_0001)
        | ((cw >> 3) & 0x0_000E)
        | ((cw >> 4) & 0x0_07F0)
        | ((cw >> 5) & 0x3_F800)
}

/// Encodes an 18-bit data word using ETS 300 706 Hamming 24/18 (§8.3).
///
/// Returned triplet stores bits 0..23 in LSB-first order across `[b0, b1, b2]`.
#[inline]
pub fn ham24_encode(data18: u32) -> [u8; 3] {
    let mut cw = pack_ham24_data(data18 & 0x3_FFFF);

    // Odd parity bits P1..P5 at bit indices 0, 1, 3, 7, 15.
    cw |= ((cw & HAM24_MASK_P1).count_ones() & 1) ^ 1;
    cw |= (((cw & HAM24_MASK_P2).count_ones() & 1) ^ 1) << 1;
    cw |= (((cw & HAM24_MASK_P3).count_ones() & 1) ^ 1) << 3;
    cw |= (((cw & HAM24_MASK_P4).count_ones() & 1) ^ 1) << 7;
    cw |= (((cw & HAM24_MASK_P5).count_ones() & 1) ^ 1) << 15;

    // Overall odd parity bit P6 at bit index 23.
    let p6 = ((cw & 0x7F_FFFF).count_ones() & 1) ^ 1;
    cw |= p6 << 23;

    [
        (cw & 0xFF) as u8,
        ((cw >> 8) & 0xFF) as u8,
        ((cw >> 16) & 0xFF) as u8,
    ]
}

/// Decodes a 3-byte Hamming 24/18 triplet with single-bit error correction
/// and double-bit error detection.
#[inline(always)]
pub fn ham24_decode(bytes: [u8; 3]) -> Result<u32, HammingError> {
    ham24_decode_with_status(bytes).map(|(v, _)| v)
}

/// Decodes a Hamming 24/18 triplet and returns `(data18, corrected_single_bit)`.
#[inline]
pub fn ham24_decode_with_status(bytes: [u8; 3]) -> Result<(u32, bool), HammingError> {
    let mut cw: u32 = (bytes[0] as u32) | ((bytes[1] as u32) << 8) | ((bytes[2] as u32) << 16);

    // Syndrome bits: check fails (even parity) sets the corresponding power-of-two bit.
    let s1 = ((cw & HAM24_MASK_P1).count_ones() & 1) ^ 1;
    let s2 = (((cw & HAM24_MASK_P2).count_ones() & 1) ^ 1) << 1;
    let s3 = (((cw & HAM24_MASK_P3).count_ones() & 1) ^ 1) << 2;
    let s4 = (((cw & HAM24_MASK_P4).count_ones() & 1) ^ 1) << 3;
    let s5 = (((cw & HAM24_MASK_P5).count_ones() & 1) ^ 1) << 4;
    let syndrome = s1 | s2 | s3 | s4 | s5;

    let overall_odd = (cw.count_ones() & 1) == 1;
    let corrected = if overall_odd {
        if syndrome == 0 {
            false
        } else {
            return Err(HammingError::DoubleBitError);
        }
    } else if syndrome == 0 {
        cw ^= 1 << 23;
        true
    } else if syndrome <= 23 {
        cw ^= 1 << (syndrome - 1);
        true
    } else {
        return Err(HammingError::DoubleBitError);
    };

    Ok((extract_ham24_data(cw), corrected))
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

//! Synthetic Teletext + ARIB STD-B24 corpus, FEC stress, fuzz, and throughput harness.

use std::time::Instant;

use aribrs_core::arib::{
    crc16_ccitt, encode_statement_data_group, AribDecoder, AribError, DataGroupKind,
};
use aribrs_core::hamming::{
    ham24_decode, ham24_decode_with_status, ham24_encode, ham8_decode, ham8_decode_with_status,
    ham8_encode, parity_decode, parity_encode, HammingError,
};
use aribrs_core::teletext::{
    encode_header_packet, encode_row_packet, flags, TeletextDecoder, TeletextEvent,
};

struct Rng(u64);

impl Rng {
    fn next_u64(&mut self) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        self.0
    }
    fn next_u8(&mut self) -> u8 {
        (self.next_u64() >> 32) as u8
    }
}

fn make_row(text: &[u8]) -> [u8; 40] {
    let mut row = [b' '; 40];
    let n = text.len().min(40);
    row[..n].copy_from_slice(&text[..n]);
    row
}

fn encode_management_data_group() -> Vec<u8> {
    // Minimal Caption Management data group (group_id = 0x00, TMD=00, 1 language, 0 data units).
    let body = [
        0x00, // TMD = 00
        0x01, // num_languages = 1
        0x00, b'j', b'p', b'n', 0x00, // lang tag, ISO 639-2 "jpn", DMF
        0x00, 0x00, 0x00, // data_unit_loop_length = 0
    ];
    let mut group = Vec::with_capacity(5 + body.len() + 2);
    group.push(0x00); // group_id 0x00 << 2
    group.push(0x00);
    group.push(0x00);
    group.extend_from_slice(&(body.len() as u16).to_be_bytes());
    group.extend_from_slice(&body);
    let crc = crc16_ccitt(&group);
    group.extend_from_slice(&crc.to_be_bytes());
    group
}

fn verify_fec() {
    for v in 0u8..=127 {
        let enc = parity_encode(v);
        assert_eq!(parity_decode(enc), Some(v));
        assert_eq!(parity_decode(enc ^ 0x80), None);
    }

    let mut ham8_fixed = 0usize;
    let mut ham8_dbl_detected = 0usize;
    for n in 0u8..16 {
        let enc = ham8_encode(n);
        assert_eq!(ham8_decode(enc), Ok(n));
        for bit in 0..8 {
            let (dec, fixed) = ham8_decode_with_status(enc ^ (1 << bit)).expect("ham8 single-bit");
            assert_eq!(dec, n);
            assert!(fixed);
            ham8_fixed += 1;
        }
        for b1 in 0..8 {
            for b2 in (b1 + 1)..8 {
                assert_eq!(
                    ham8_decode(enc ^ (1 << b1) ^ (1 << b2)),
                    Err(HammingError::DoubleBitError)
                );
                ham8_dbl_detected += 1;
            }
        }
    }

    let samples = [0u32, 0x0_0001, 0x1_2345, 0x2_ABCD, 0x3_55AA, 0x3_FFFF];
    let mut ham24_fixed = 0usize;
    for &s in &samples {
        let enc = ham24_encode(s);
        assert_eq!(ham24_decode(enc), Ok(s));
        for bit in 0..24 {
            let mut corrupted = enc;
            corrupted[bit / 8] ^= 1 << (bit % 8);
            let (dec, fixed) = ham24_decode_with_status(corrupted).expect("ham24 single-bit");
            assert_eq!(dec, s);
            assert!(fixed);
            ham24_fixed += 1;
        }
        let mut dbl = enc;
        dbl[0] ^= 0x03;
        assert_eq!(ham24_decode(dbl), Err(HammingError::DoubleBitError));
    }

    println!(
        "[PASS] FEC: parity=128/128, ham8_single_bit_fixed={ham8_fixed}/128, ham8_double_bit_detected={ham8_dbl_detected}/448, ham24_single_bit_fixed={ham24_fixed}/{}",
        samples.len() * 24
    );
}

fn verify_teletext_carousel_corpus() {
    let mut dec = TeletextDecoder::new();

    // Page 100: News index
    let p100_hdr = encode_header_packet(0x100, 1, flags::ERASE_PAGE, "NVM LAB NEWS  100");
    dec.decode_packet(&p100_hdr);
    dec.decode_packet(&encode_row_packet(
        0x100,
        1,
        &make_row(b"\x03PURE-RUST TELETEXT CAROUSEL"),
    ));
    dec.decode_packet(&encode_row_packet(
        0x100,
        2,
        &make_row(b"\x07101 Headlines   150 Weather   888 Sub"),
    ));

    // Page 101: Double-height header
    let p101_hdr = encode_header_packet(0x101, 2, flags::ERASE_PAGE, "HEADLINES     101");
    dec.decode_packet(&p101_hdr);
    dec.decode_packet(&encode_row_packet(
        0x101,
        1,
        &make_row(b"\x04\x1D\x07\x0DBREAKING: ARIBRS V0.1"),
    ));
    dec.decode_packet(&encode_row_packet(
        0x101,
        3,
        &make_row(b"\x07268/268 LIBZVBI SYMBOLS VERIFIED"),
    ));

    // Page 150: Mosaic graphics
    let p150_hdr = encode_header_packet(0x150, 1, flags::ERASE_PAGE, "WEATHER       150");
    dec.decode_packet(&p150_hdr);
    dec.decode_packet(&encode_row_packet(
        0x150,
        2,
        &make_row(b"\x16\x7F\x7F\x7F\x7F\x7F\x7F\x7F\x7F\x7F\x7F\x7F\x7F\x7F\x7F\x7F\x7F"),
    ));
    dec.decode_packet(&encode_row_packet(
        0x150,
        3,
        &make_row(b"\x13\x7F\x7F\x03 TOKYO 22C   LONDON 18C"),
    ));

    // Page 888: Boxed subtitles
    let p888_hdr = encode_header_packet(
        0x888,
        0,
        flags::ERASE_PAGE | flags::SUBTITLE,
        "SUBTITLES     888",
    );
    dec.decode_packet(&p888_hdr);
    dec.decode_packet(&encode_row_packet(
        0x888,
        20,
        &make_row(b"\x07\x0BLive broadcast subtitle stream\x0A"),
    ));

    assert_eq!(dec.page_count(), 4);
    assert_eq!(
        dec.fetch_page(0x100).unwrap().row_text(1).trim(),
        "PURE-RUST TELETEXT CAROUSEL"
    );
    let p101 = dec.fetch_page(0x101).unwrap();
    assert!(p101.cells[1].iter().any(|c| c.double_height));
    let p150 = dec.fetch_page(0x150).unwrap();
    assert!(p150.cells[2].iter().any(|c| c.mosaic));
    let p888 = dec.fetch_page(0x888).unwrap();
    assert!(p888.cells[20].iter().any(|c| c.boxed));

    let mut total_lit = 0usize;
    for pgno in [0x100u16, 0x101, 0x150, 0x888] {
        let img = dec.fetch_page(pgno).unwrap().render_rgba(false);
        total_lit += img
            .pixels
            .chunks_exact(4)
            .filter(|p| p[0] > 0 || p[1] > 0 || p[2] > 0)
            .count();
    }
    assert!(total_lit > 4000);
    println!(
        "[PASS] Teletext carousel: pages=4 (100/101/150/888), total_lit_pixels={total_lit}"
    );
}

fn verify_burst_and_random_bit_errors() {
    let mut dec = TeletextDecoder::new();
    let base_hdr = encode_header_packet(0x200, 3, flags::ERASE_PAGE, "FEC STRESS    200");

    // Single-bit flip in every Hamming byte (MRAG + 8 header bytes = 10 bytes * 8 bits = 80 cases).
    let mut single_recovered = 0usize;
    for byte_idx in 0..10 {
        for bit in 0..8 {
            let mut pkt = base_hdr;
            pkt[byte_idx] ^= 1 << bit;
            assert_eq!(
                dec.decode_packet(&pkt),
                TeletextEvent::PageHeader {
                    page_number: 0x200,
                    subpage: 3
                }
            );
            single_recovered += 1;
        }
    }

    // Double-bit burst errors in MRAG must be rejected cleanly.
    let mut burst_rejected = 0usize;
    for bit in 0..7 {
        let mut pkt = base_hdr;
        pkt[0] ^= 0b11 << bit;
        if dec.decode_packet(&pkt) == TeletextEvent::FecError {
            burst_rejected += 1;
        }
    }
    assert_eq!(burst_rejected, 7);

    // Random multi-byte corruption sweep (zero panics).
    let mut rng = Rng(0xC0DE_5EED_1234_5678);
    for _ in 0..200 {
        let mut pkt = base_hdr;
        for _ in 0..4 {
            let idx = (rng.next_u8() as usize) % pkt.len();
            pkt[idx] ^= 1 << (rng.next_u8() & 7);
        }
        let _ = dec.decode_packet(&pkt);
    }

    println!(
        "[PASS] FEC stress: single_bit_hdr_recovered={single_recovered}/80, mrag_burst_rejected={burst_rejected}/7, corrected_bits_total={}",
        dec.corrected_bits
    );
}

fn verify_arib_multi_message_corpus() {
    let mut dec = AribDecoder::new();

    // 1. Caption Management group
    let mgmt_dg = encode_management_data_group();
    let mgmt = dec.parse_data_group(&mgmt_dg).expect("arib mgmt");
    assert_eq!(mgmt.kind, DataGroupKind::CaptionManagement);

    // 2. Statement group with SWF/SDF/SDP/COL/APS/APR + ASCII
    let mut stmt1 = Vec::new();
    stmt1.extend_from_slice(&[0x9B, b'7', 0x53]); // SWF 7 (960x540)
    stmt1.extend_from_slice(&[0x9B, b'6', b'2', b'0', b';', b'4', b'8', b'0', 0x56]); // SDF
    stmt1.extend_from_slice(&[0x9B, b'1', b'2', b'0', b';', b'3', b'6', b'0', 0x5F]); // SDP
    stmt1.extend_from_slice(&[0x90, 0x43]); // COL yellow fg
    stmt1.extend_from_slice(b"ARIB STD-B24 MSG 1");
    stmt1.push(0x0D); // APR newline
    stmt1.extend_from_slice(&[0x90, 0x47]); // COL white fg
    stmt1.extend_from_slice(b"CAPTION LINE 2");
    let cap1 = dec
        .parse_data_group(&encode_statement_data_group(0, &stmt1))
        .expect("arib stmt1");
    assert_eq!(cap1.text, "ARIB STD-B24 MSG 1\nCAPTION LINE 2");
    assert_eq!(cap1.csi_commands.len(), 3);

    // 3. Statement group with CS (clear screen) + APS + 2-byte JIS X 0208 pair
    let mut stmt2 = Vec::new();
    stmt2.extend_from_slice(b"DROPPED");
    stmt2.push(0x0C); // CS clears previous text/glyphs
    stmt2.extend_from_slice(&[0x1C, 0x05, 0x02]); // APS row 5 col 2
    stmt2.extend_from_slice(&[0xA4, 0xA2, b' ', b'J', b'P', b'N']); // 2-byte JIS + ASCII
    let cap2 = dec
        .parse_data_group(&encode_statement_data_group(1, &stmt2))
        .expect("arib stmt2");
    assert_eq!(cap2.kind, DataGroupKind::CaptionStatement { language_tag: 1 });
    assert_eq!(cap2.text, "□ JPN");

    // 4. CRC mismatch rejected
    let mut bad = encode_statement_data_group(0, b"BADCRC");
    let last = bad.len() - 1;
    bad[last] ^= 0x01;
    assert_eq!(dec.parse_data_group(&bad), Err(AribError::CrcMismatch));

    let img1 = cap1.render_rgba(960, 540);
    let lit1 = img1.pixels.chunks_exact(4).filter(|p| p[3] > 0).count();
    assert!(lit1 > 500);

    println!(
        "[PASS] ARIB corpus: data_groups={}, stmt1_csi={}, stmt2_text=\"{}\", lit_pixels={lit1}",
        dec.data_groups_decoded,
        cap1.csi_commands.len(),
        cap2.text
    );
}

fn verify_malformed_fuzz_sweep() {
    let mut tt = TeletextDecoder::new();
    let mut arib = AribDecoder::new();
    let mut rng = Rng(0xBADF_00D0_DEAD_BEEF);
    let mut arib_errs = 0usize;
    for i in 0..500usize {
        let len = i % 129;
        let mut buf = vec![0u8; len];
        for b in &mut buf {
            *b = rng.next_u8();
        }
        let _ = tt.decode_packet(&buf);
        if arib.parse_data_group(&buf).is_err() {
            arib_errs += 1;
        }
    }
    println!("[PASS] Fuzz sweep: 500 malformed/truncated packets (0 panics, arib_rejected={arib_errs})");
}

fn bench_throughput() {
    let mut dec = TeletextDecoder::new();
    let hdr = encode_header_packet(0x100, 0, flags::ERASE_PAGE, "BENCH 100");
    let mut row = [b' '; 40];
    row[0] = 0x07;
    row[1..21].copy_from_slice(b"THROUGHPUT BENCHMARK");
    let pkt = encode_row_packet(0x100, 1, &row);

    let iters = 100_000usize;
    let start = Instant::now();
    dec.decode_packet(&hdr);
    for _ in 0..iters {
        let _ = dec.decode_packet(&pkt);
    }
    let elapsed = start.elapsed().as_secs_f64();
    println!(
        "[BENCH] Teletext decode: {iters} packets in {:.3}s ({:.2}M packets/sec)",
        elapsed,
        (iters as f64 / elapsed) / 1_000_000.0
    );

    let h8_iters = 5_000_000usize;
    let mut acc8 = 0u8;
    let enc8 = ham8_encode(0xA);
    let h8_start = Instant::now();
    for i in 0..h8_iters {
        let c = enc8 ^ (1 << (i & 7));
        if let Ok(v) = ham8_decode(c) {
            acc8 ^= v;
        }
    }
    let h8_elapsed = h8_start.elapsed().as_secs_f64();
    println!(
        "[BENCH] Hamming 8/4 decode: {h8_iters} ops in {:.3}s ({:.2}M ops/sec, chk={acc8:#x})",
        h8_elapsed,
        (h8_iters as f64 / h8_elapsed) / 1_000_000.0
    );

    let h_iters = 1_000_000usize;
    let mut acc = 0u32;
    let enc24 = ham24_encode(0x2_ABCD);
    let h_start = Instant::now();
    for i in 0..h_iters {
        let mut c = enc24;
        c[0] ^= (i & 1) as u8;
        if let Ok(v) = ham24_decode(c) {
            acc ^= v;
        }
    }
    let h_elapsed = h_start.elapsed().as_secs_f64();
    println!(
        "[BENCH] Hamming 24/18 decode: {h_iters} ops in {:.3}s ({:.2}M ops/sec, chk={acc:#x})",
        h_elapsed,
        (h_iters as f64 / h_elapsed) / 1_000_000.0
    );

    let page = dec.fetch_page(0x100).unwrap();
    let r_iters = 2_000usize;
    let mut r_chk = 0u8;
    let r_start = Instant::now();
    for _ in 0..r_iters {
        let img = page.render_rgba(false);
        r_chk ^= img.pixels[0];
    }
    let r_elapsed = r_start.elapsed().as_secs_f64();
    println!(
        "[BENCH] Teletext 40x24 RGBA render: {r_iters} pages in {:.3}s ({:.0} pages/sec, chk={r_chk:#x})",
        r_elapsed,
        r_iters as f64 / r_elapsed
    );
}

fn main() {
    println!("aribrs differential harness (map node: {})", aribrs_core::MAP_ID);
    println!("Target FFmpeg surface: libavcodec/libzvbi-teletextdec.c, libaribb24.c, libaribcaption.c");
    verify_fec();
    verify_teletext_carousel_corpus();
    verify_burst_and_random_bit_errors();
    verify_arib_multi_message_corpus();
    verify_malformed_fuzz_sweep();
    bench_throughput();
    println!("[ALL PASS] aribrs-diff-test complete.");
}

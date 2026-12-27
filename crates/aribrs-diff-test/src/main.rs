//! Synthetic Teletext + ARIB STD-B24 round-trip, FEC recovery, and throughput harness.

use std::time::Instant;

use aribrs_core::arib::{encode_statement_data_group, AribDecoder, DataGroupKind};
use aribrs_core::hamming::{
    ham24_decode, ham24_decode_with_status, ham24_encode, ham8_decode, ham8_decode_with_status,
    ham8_encode, parity_decode, parity_encode, HammingError,
};
use aribrs_core::teletext::{
    encode_header_packet, encode_row_packet, flags, TeletextDecoder, TeletextEvent,
};

fn verify_fec() {
    // Odd parity exhaustive check
    for v in 0u8..=127 {
        let enc = parity_encode(v);
        assert_eq!(parity_decode(enc), Some(v));
        assert_eq!(parity_decode(enc ^ 0x80), None);
    }

    // Hamming 8/4 exhaustive single-bit correction and double-bit detection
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

    // Hamming 24/18 single-bit correction across all 24 positions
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

fn verify_teletext_roundtrip() {
    let mut dec = TeletextDecoder::new();
    let mut hdr = encode_header_packet(0x100, 1, flags::ERASE_PAGE, "NVM LAB NEWS  100");
    // Inject single-bit errors in MRAG and header page number
    hdr[0] ^= 0x01;
    hdr[2] ^= 0x08;
    hdr[4] ^= 0x40;
    assert_eq!(
        dec.decode_packet(&hdr),
        TeletextEvent::PageHeader {
            page_number: 0x100,
            subpage: 1
        }
    );

    let mut row1 = [b' '; 40];
    row1[0] = 0x03; // Yellow
    let msg = b"PURE-RUST TELETEXT ENGINE OK";
    row1[1..1 + msg.len()].copy_from_slice(msg);
    let pkt1 = encode_row_packet(0x100, 1, &row1);
    assert_eq!(
        dec.decode_packet(&pkt1),
        TeletextEvent::RowUpdated {
            page_number: 0x100,
            row: 1
        }
    );

    // Row 2 with mosaic graphics blocks
    let mut row2 = [b' '; 40];
    row2[0] = 0x16; // Cyan mosaic
    for b in &mut row2[1..20] {
        *b = 0x7F;
    }
    let pkt2 = encode_row_packet(0x100, 2, &row2);
    assert_eq!(
        dec.decode_packet(&pkt2),
        TeletextEvent::RowUpdated {
            page_number: 0x100,
            row: 2
        }
    );

    let page = dec.fetch_page(0x100).expect("page 100");
    assert_eq!(page.row_text(1).trim(), "PURE-RUST TELETEXT ENGINE OK");
    assert_eq!(dec.corrected_bits, 3);

    let img = page.render_rgba(false);
    let non_black = img.pixels.chunks_exact(4).filter(|p| p[0] > 0 || p[1] > 0 || p[2] > 0).count();
    assert!(non_black > 500, "expected rendered pixels, got {non_black}");

    println!(
        "[PASS] Teletext: page=0x100, fec_fixed={}, render={}x{}, lit_pixels={}",
        dec.corrected_bits, img.width, img.height, non_black
    );
}

fn verify_arib_roundtrip() {
    let mut stmt = Vec::new();
    stmt.extend_from_slice(&[0x9B, b'7', 0x53]); // SWF 7 (960x540)
    stmt.extend_from_slice(&[0x9B, b'6', b'2', b'0', b';', b'4', b'8', b'0', 0x56]); // SDF
    stmt.extend_from_slice(&[0x9B, b'1', b'2', b'0', b';', b'4', b'0', b'0', 0x5F]); // SDP
    stmt.push(0x86); // Cyan
    stmt.extend_from_slice(b"ARIB STD-B24 OK");

    let dg = encode_statement_data_group(0, &stmt);
    let mut dec = AribDecoder::new();
    let cap = dec.parse_data_group(&dg).expect("arib decode");
    assert_eq!(cap.kind, DataGroupKind::CaptionStatement { language_tag: 0 });
    assert_eq!(cap.text, "ARIB STD-B24 OK");
    assert_eq!(cap.csi_commands.len(), 3);

    let img = cap.render_rgba(960, 540);
    let lit = img.pixels.chunks_exact(4).filter(|p| p[3] > 0).count();
    assert!(lit > 100);

    println!(
        "[PASS] ARIB STD-B24: text=\"{}\", csi={}, render={}x{}, lit_pixels={}",
        cap.text,
        cap.csi_commands.len(),
        img.width,
        img.height,
        lit
    );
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
    let pkt_per_sec = iters as f64 / elapsed;
    println!(
        "[BENCH] Teletext decode: {iters} packets in {:.3}s ({:.2}M packets/sec)",
        elapsed,
        pkt_per_sec / 1_000_000.0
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
}

fn main() {
    println!("aribrs differential harness (map node: {})", aribrs_core::MAP_ID);
    println!("Target FFmpeg surface: libavcodec/libzvbi-teletextdec.c, libaribb24.c, libaribcaption.c");
    verify_fec();
    verify_teletext_roundtrip();
    verify_arib_roundtrip();
    bench_throughput();
    println!("[ALL PASS] aribrs-diff-test complete.");
}

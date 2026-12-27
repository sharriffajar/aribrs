//! Zero-dependency `wasm32-unknown-unknown` Teletext & ARIB STD-B24 renderer.

use std::sync::Mutex;

use aribrs_core::arib::{encode_statement_data_group, AribDecoder};
use aribrs_core::teletext::{encode_header_packet, encode_row_packet, flags, TeletextDecoder};

struct WasmState {
    width: u32,
    height: u32,
    pixels: Vec<u8>,
    corrected_bits: u32,
    uncorrectable_errors: u32,
    packets: u32,
}

static STATE: Mutex<WasmState> = Mutex::new(WasmState {
    width: 320,
    height: 240,
    pixels: Vec::new(),
    corrected_bits: 0,
    uncorrectable_errors: 0,
    packets: 0,
});

fn make_row(text: &[u8]) -> [u8; 40] {
    let mut row = [b' '; 40];
    let n = text.len().min(40);
    row[..n].copy_from_slice(&text[..n]);
    row
}

fn flip_single_bit(buf: &mut [u8], byte_idx: usize, bit_idx: u8) {
    if let Some(b) = buf.get_mut(byte_idx) {
        *b ^= 1 << (bit_idx & 7);
    }
}

/// Renders one of the built-in broadcast samples:
/// - `0`: Teletext Page 100 (News index)
/// - `1`: Teletext Page 888 (Subtitles)
/// - `2`: Teletext Page 150 (Weather Mosaic)
/// - `3`: ARIB STD-B24 HD Caption (960x540 scaled to 320x240? No, native 960x540)
#[no_mangle]
pub extern "C" fn aribrs_render_sample(sample_id: u32, inject_bit_errors: u32) -> u32 {
    let mut guard = match STATE.lock() {
        Ok(g) => g,
        Err(_) => return 0,
    };

    if sample_id == 3 {
        let mut stmt = Vec::new();
        stmt.extend_from_slice(&[0x9B, b'7', 0x53]); // SWF 960x540
        stmt.extend_from_slice(&[0x9B, b'6', b'2', b'0', b';', b'4', b'8', b'0', 0x56]); // SDF
        stmt.extend_from_slice(&[0x9B, b'1', b'2', b'0', b';', b'3', b'8', b'0', 0x5F]); // SDP
        stmt.push(0x83);
        stmt.extend_from_slice(b"ARIB STD-B24 BROADCAST CAPTION");
        stmt.push(0x0D); // APR newline
        stmt.push(0x87);
        stmt.extend_from_slice(b"ISDB-T CLOSED CAPTION STREAM OK");
        let mut dg = encode_statement_data_group(0, &stmt);
        if inject_bit_errors > 0 {
            let last = dg.len() - 1;
            flip_single_bit(&mut dg, last, 0);
        }
        let mut dec = AribDecoder::new();
        match dec.parse_data_group(&dg) {
            Ok(cap) => {
                let img = cap.render_rgba(960, 540);
                guard.width = img.width;
                guard.height = img.height;
                guard.pixels = img.pixels;
                guard.corrected_bits = 0;
                guard.uncorrectable_errors = 0;
                guard.packets = 1;
                return 1;
            }
            Err(_) => {
                guard.width = 960;
                guard.height = 540;
                guard.pixels = vec![0u8; 960 * 540 * 4];
                guard.corrected_bits = 0;
                guard.uncorrectable_errors = 1;
                guard.packets = 1;
                return 0;
            }
        }
    }

    let mut dec = TeletextDecoder::new();
    let (pgno, hdr_title, rows): (u16, &str, Vec<[u8; 40]>) = match sample_id {
        1 => (
            0x888,
            "SUBTITLES 888",
            vec![
                make_row(b""),
                make_row(b""),
                make_row(b""),
                make_row(b""),
                make_row(b""),
                make_row(b""),
                make_row(b""),
                make_row(b""),
                make_row(b""),
                make_row(b""),
                make_row(b""),
                make_row(b""),
                make_row(b""),
                make_row(b""),
                make_row(b""),
                make_row(b""),
                make_row(b""),
                make_row(b""),
                make_row(b"\x07\x0B  Pure-Rust Teletext decoder active  \x0A"),
                make_row(b"\x03\x0B  Hamming 8/4 + 24/18 FEC online   \x0A"),
            ],
        ),
        2 => (
            0x150,
            "WEATHER   150",
            vec![
                make_row(b"\x06\x1D\x07        METEOROLOGY SERVICE          "),
                make_row(b""),
                make_row(b"\x16 \x7F\x7F\x7F\x7F\x7F\x7F\x7F\x7F\x7F\x7F\x7F\x7F\x7F\x7F\x7F\x7F\x7F\x7F\x7F\x7F\x7F\x7F\x7F\x7F\x7F\x7F\x7F\x7F\x7F\x7F\x7F\x7F\x7F\x7F\x7F\x7F\x7F "),
                make_row(b"\x13 \x7F\x7F\x7F\x7F\x7F\x03  LONDON    18C   SUNNY       "),
                make_row(b"\x12 \x7F\x7F\x7F\x7F\x7F\x02  TOKYO     22C   CLEAR       "),
                make_row(b"\x16 \x7F\x7F\x7F\x7F\x7F\x06  JAKARTA   31C   BREEZE      "),
                make_row(b"\x15 \x7F\x7F\x7F\x7F\x7F\x05  ZURICH    14C   CLOUDY      "),
                make_row(b"\x16 \x7F\x7F\x7F\x7F\x7F\x7F\x7F\x7F\x7F\x7F\x7F\x7F\x7F\x7F\x7F\x7F\x7F\x7F\x7F\x7F\x7F\x7F\x7F\x7F\x7F\x7F\x7F\x7F\x7F\x7F\x7F\x7F\x7F\x7F\x7F\x7F\x7F "),
                make_row(b""),
                make_row(b"\x07 Level 1.5 mosaic graphics rendered   "),
            ],
        ),
        _ => (
            0x100,
            "NVM LAB   100",
            vec![
                make_row(b"\x04\x1D\x07\x0D          ARIBRS TELETEXT           "),
                make_row(b""),
                make_row(b"\x03 Pure-Rust libzvbi.so.0 + ARIB STD-B24"),
                make_row(b""),
                make_row(b"\x07 100  Headlines & Broadcast Index     "),
                make_row(b"\x06 150  Weather & Mosaic Graphics       "),
                make_row(b"\x02 888  DVB Subtitles (Live Feed)       "),
                make_row(b"\x05 B24  ARIB STD-B24 Caption Stream     "),
                make_row(b""),
                make_row(b"\x01\x1D\x07  STATUS: 268/268 ABI SYMBOLS OK    "),
                make_row(b""),
                make_row(b"\x07  Zero unsafe in aribrs-core          "),
                make_row(b"\x07  ETS 300 706 Hamming 8/4 & 24/18 FEC "),
            ],
        ),
    };

    let page_flags = if sample_id == 1 {
        flags::ERASE_PAGE | flags::SUBTITLE
    } else {
        flags::ERASE_PAGE
    };
    let mut hdr = encode_header_packet(pgno, 1, page_flags, hdr_title);
    if inject_bit_errors > 0 {
        // Flip 1 bit in MRAG, page units, and subpage bytes (all single-bit recoverable).
        flip_single_bit(&mut hdr, 0, 1);
        flip_single_bit(&mut hdr, 2, 3);
        flip_single_bit(&mut hdr, 4, 5);
    }
    dec.decode_packet(&hdr);

    for (idx, row_data) in rows.iter().enumerate() {
        let mut pkt = encode_row_packet(pgno, (idx + 1) as u8, row_data);
        if inject_bit_errors > 0 && idx < 3 {
            flip_single_bit(&mut pkt, 0, (idx as u8) + 2);
        }
        dec.decode_packet(&pkt);
    }

    if let Some(page) = dec.fetch_page(pgno) {
        let img = page.render_rgba(false);
        guard.width = img.width;
        guard.height = img.height;
        guard.pixels = img.pixels;
        guard.corrected_bits = dec.corrected_bits as u32;
        guard.uncorrectable_errors = dec.uncorrectable_errors as u32;
        guard.packets = dec.packets_decoded as u32;
        1
    } else {
        0
    }
}

#[no_mangle]
pub extern "C" fn aribrs_width() -> u32 {
    STATE.lock().map(|g| g.width).unwrap_or(0)
}

#[no_mangle]
pub extern "C" fn aribrs_height() -> u32 {
    STATE.lock().map(|g| g.height).unwrap_or(0)
}

#[no_mangle]
pub extern "C" fn aribrs_pixels_ptr() -> *const u8 {
    STATE.lock().map(|g| g.pixels.as_ptr()).unwrap_or(std::ptr::null())
}

#[no_mangle]
pub extern "C" fn aribrs_pixels_len() -> usize {
    STATE.lock().map(|g| g.pixels.len()).unwrap_or(0)
}

#[no_mangle]
pub extern "C" fn aribrs_corrected_bits() -> u32 {
    STATE.lock().map(|g| g.corrected_bits).unwrap_or(0)
}

#[no_mangle]
pub extern "C" fn aribrs_uncorrectable_errors() -> u32 {
    STATE.lock().map(|g| g.uncorrectable_errors).unwrap_or(0)
}

#[no_mangle]
pub extern "C" fn aribrs_packets() -> u32 {
    STATE.lock().map(|g| g.packets).unwrap_or(0)
}

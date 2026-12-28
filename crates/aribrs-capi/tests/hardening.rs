use std::collections::BTreeSet;
use std::ffi::CStr;
use std::path::PathBuf;
use std::process::Command;
use std::ptr;

use aribrs_core::hamming::{ham24_encode, ham8_encode};
use aribrs_core::teletext::{encode_header_packet, encode_row_packet, flags as teletext_flags};
use zvbi::{
    _vbi_bit_reverse, _vbi_hamm8_fwd, _vbi_hamm8_inv, aribrs_version, vbi_decode_teletext,
    vbi_decoder_delete, vbi_decoder_new, vbi_draw_vt_page_region, vbi_fetch_vt_page,
    vbi_get_max_rendered_size, vbi_get_vt_cell_size, vbi_ham24p, vbi_par, vbi_unham24p, vbi_unpar,
    vbi_unref_page, vbi_version, VbiPage,
};

#[test]
fn version_strings_are_valid_cstrs() {
    for p in [aribrs_version(), vbi_version()] {
        assert!(!p.is_null());
        let s = unsafe { CStr::from_ptr(p) }.to_str().unwrap();
        assert!(!s.is_empty());
    }
}

#[test]
fn null_and_corrupt_inputs_are_safe() {
    assert_eq!(unsafe { vbi_unham24p(ptr::null()) }, -1);
    assert_eq!(unsafe { vbi_decode_teletext(ptr::null_mut(), ptr::null()) }, 0);
    unsafe {
        vbi_decoder_delete(ptr::null_mut());
        vbi_unref_page(ptr::null_mut());
        vbi_draw_vt_page_region(ptr::null(), 0, ptr::null_mut(), 0, 0, 0, 0, 0, 0, 0);
    }

    let dec = vbi_decoder_new();
    assert!(!dec.is_null());
    assert_eq!(unsafe { vbi_decode_teletext(dec, ptr::null()) }, 0);
    assert_eq!(
        unsafe { vbi_fetch_vt_page(dec, ptr::null_mut(), 0x100, -1, 1, 24, 0) },
        0
    );

    // Feed corrupted / random 42-byte packets.
    let mut state: u64 = 0xDEAD_BEEF_CAFE_BABE;
    for _ in 0..64 {
        let mut pkt = [0u8; 42];
        for b in &mut pkt {
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            *b = (state >> 32) as u8;
        }
        let _ = unsafe { vbi_decode_teletext(dec, pkt.as_ptr()) };
    }
    unsafe { vbi_decoder_delete(dec) };
}

#[test]
fn capi_teletext_roundtrip_and_render() {
    let mut w = 0;
    let mut h = 0;
    let mut cw = 0;
    let mut ch = 0;
    unsafe {
        vbi_get_max_rendered_size(&mut w, &mut h);
        vbi_get_vt_cell_size(&mut cw, &mut ch);
    }
    assert_eq!((w, h), (320, 240));
    assert_eq!((cw, ch), (8, 10));

    // Parity and Hamming 24/18 C API checks.
    for v in [0u32, 1, 0x41, 0x7F] {
        let p = vbi_par(v);
        assert_eq!(vbi_unpar(p), v as i32);
    }
    for v in [0u32, 0x12345, 0x3_FFFF] {
        let packed = vbi_ham24p(v);
        let b = [
            (packed & 0xFF) as u8,
            ((packed >> 8) & 0xFF) as u8,
            ((packed >> 16) & 0xFF) as u8,
        ];
        assert_eq!(b, ham24_encode(v));
        assert_eq!(unsafe { vbi_unham24p(b.as_ptr()) }, v as i32);
    }

    let dec = vbi_decoder_new();
    assert!(!dec.is_null());

    let mut hdr = encode_header_packet(0x100, 0, teletext_flags::ERASE_PAGE, "CAPI TEST 100");
    // Inject a single-bit error into MRAG to verify FEC recovery through C ABI.
    hdr[0] = ham8_encode(1) ^ 0x02;
    assert_eq!(unsafe { vbi_decode_teletext(dec, hdr.as_ptr()) }, 1);

    let mut row1 = [b' '; 40];
    row1[0] = 0x02; // Green
    row1[1..10].copy_from_slice(b"ARIBRS OK");
    let pkt1 = encode_row_packet(0x100, 1, &row1);
    assert_eq!(unsafe { vbi_decode_teletext(dec, pkt1.as_ptr()) }, 1);

    let mut pg = VbiPage {
        pgno: 0,
        subno: 0,
        rows: 0,
        columns: 0,
        rgba: Vec::new(),
        width: 0,
        height: 0,
        dirty_rows: 0,
    };
    let ok = unsafe { vbi_fetch_vt_page(dec, &mut pg, 0x100, -1, 1, 24, 0) };
    assert_eq!(ok, 1);
    assert_eq!(pg.pgno, 0x100);
    assert_eq!(pg.width, 320);
    assert_eq!(pg.height, 240);

    let mut canvas = vec![0u8; 320 * 240 * 4];
    unsafe {
        vbi_draw_vt_page_region(
            &pg,
            0,
            canvas.as_mut_ptr().cast(),
            320 * 4,
            0,
            0,
            40,
            24,
            0,
            0,
        );
        vbi_unref_page(&mut pg);
        vbi_decoder_delete(dec);
    }
    assert!(canvas.iter().any(|&b| b > 0));
}

#[test]
fn locked_abi_symbols_are_all_exported() {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let lock_path = manifest_dir.join("../../docs/abi_symbols_lock.txt");
    let lock_text = std::fs::read_to_string(&lock_path).expect("read abi_symbols_lock.txt");
    let expected: BTreeSet<String> = lock_text
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .map(ToString::to_string)
        .collect();
    assert_eq!(expected.len(), 268, "expected 268 locked symbols");

    let target_dir = manifest_dir.join("../../target");
    let candidates = [
        target_dir.join("release/libzvbi.so"),
        target_dir.join("debug/libzvbi.so"),
    ];
    let Some(so_path) = candidates.iter().find(|p| p.exists()) else {
        // When run under cargo test without cdylib already built, skip binary check gracefully.
        return;
    };

    let output = Command::new("nm")
        .args(["-D", "--defined-only"])
        .arg(so_path)
        .output()
        .expect("run nm -D");
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    let exported: BTreeSet<String> = stdout
        .lines()
        .filter_map(|line| line.split_whitespace().nth(2))
        .filter(|sym| sym.starts_with("vbi_"))
        .map(ToString::to_string)
        .collect();

    let missing: Vec<&String> = expected.difference(&exported).collect();
    assert!(
        missing.is_empty(),
        "missing {} locked symbols from {}: {:?}",
        missing.len(),
        so_path.display(),
        missing
    );
}

#[test]
fn data_lookup_tables_match_spec_and_export_sizes() {
    assert_eq!(_vbi_bit_reverse.len(), 256);
    for (i, &rev) in _vbi_bit_reverse.iter().enumerate() {
        assert_eq!(rev, (i as u8).reverse_bits());
    }

    assert_eq!(_vbi_hamm8_fwd.len(), 16);
    assert_eq!(_vbi_hamm8_inv.len(), 256);
    for n in 0u8..16 {
        let cw = _vbi_hamm8_fwd[n as usize];
        assert_eq!(cw, ham8_encode(n));
        assert_eq!(_vbi_hamm8_inv[cw as usize], n as i8);
        for bit in 0..8 {
            assert_eq!(_vbi_hamm8_inv[(cw ^ (1 << bit)) as usize], n as i8);
        }
        for b1 in 0..8 {
            for b2 in (b1 + 1)..8 {
                assert_eq!(
                    _vbi_hamm8_inv[(cw ^ (1 << b1) ^ (1 << b2)) as usize],
                    -1
                );
            }
        }
    }

    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let target_dir = manifest_dir.join("../../target");
    let candidates = [
        target_dir.join("release/libzvbi.so"),
        target_dir.join("debug/libzvbi.so"),
    ];
    let Some(so_path) = candidates.iter().find(|p| p.exists()) else {
        return;
    };

    let output = Command::new("nm")
        .args(["-D", "-S", "--defined-only"])
        .arg(so_path)
        .output()
        .expect("run nm -D -S");
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    let mut found = std::collections::BTreeMap::new();
    for line in stdout.lines() {
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.len() == 4 {
            if let Ok(sz) = usize::from_str_radix(parts[1], 16) {
                found.insert(parts[3].to_string(), (parts[2].to_string(), sz));
            }
        }
    }

    for (sym, expected_size) in [
        ("_vbi_bit_reverse", 256usize),
        ("_vbi_hamm8_fwd", 16usize),
        ("_vbi_hamm8_inv", 256usize),
    ] {
        let (sym_type, size) = found
            .get(sym)
            .unwrap_or_else(|| panic!("missing data symbol {sym} in {}", so_path.display()));
        assert_eq!(sym_type, "R", "symbol {sym} should be read-only (R)");
        assert_eq!(*size, expected_size, "symbol {sym} size mismatch");
    }
}

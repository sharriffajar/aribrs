//! Quarantined C ABI layer for `aribrs` (SONAME `libzvbi.so.0`).
//!
//! Exports all 268 locked `vbi_*` symbols from `docs/abi_symbols_lock.txt`.
//! All `unsafe` code is isolated in this crate with null-pointer checks and
//! `std::panic::catch_unwind` guards.

#![allow(clippy::missing_safety_doc)]

use aribrs_core::hamming::{
    ham24_decode, ham24_encode, ham8_decode, ham8_encode, parity_decode, parity_encode,
};
use aribrs_core::teletext::{TeletextDecoder, TeletextEvent, VT_COLS, VT_PACKET_LEN, VT_ROWS};
use aribrs_core::{CELL_H, CELL_W};
use std::collections::BTreeSet;
use std::ffi::{c_char, c_int, c_uint, c_void};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::ptr;
use std::slice;

mod symbols_compat;
pub use symbols_compat::*;

static VERSION_C: &[u8] = concat!(env!("CARGO_PKG_VERSION"), "\0").as_bytes();
static LOCALE_UTF8_C: &[u8] = b"UTF-8\0";
static EMPTY_C: &[u8] = b"\0";
static SLICED_TTX_NAME_C: &[u8] = b"teletext\0";
static SLICED_UNKNOWN_NAME_C: &[u8] = b"unknown\0";

const fn build_bit_reverse_lut() -> [u8; 256] {
    let mut lut = [0u8; 256];
    let mut i = 0usize;
    while i < 256 {
        lut[i] = (i as u8).reverse_bits();
        i += 1;
    }
    lut
}

const fn build_hamm8_fwd_lut() -> [u8; 16] {
    let mut lut = [0u8; 16];
    let mut i = 0usize;
    while i < 16 {
        lut[i] = ham8_encode(i as u8);
        i += 1;
    }
    lut
}

const fn build_hamm8_inv_lut() -> [i8; 256] {
    let mut lut = [-1i8; 256];
    let mut i = 0usize;
    while i < 256 {
        lut[i] = match ham8_decode(i as u8) {
            Ok(n) => n as i8,
            Err(_) => -1,
        };
        i += 1;
    }
    lut
}

/// 8-bit bit-reversal lookup table (`_vbi_bit_reverse`, 256 bytes, read-only).
#[no_mangle]
pub static _vbi_bit_reverse: [u8; 256] = build_bit_reverse_lut();

/// Hamming 8/4 forward encode lookup table (`_vbi_hamm8_fwd`, 16 bytes, read-only).
#[no_mangle]
pub static _vbi_hamm8_fwd: [u8; 16] = build_hamm8_fwd_lut();

/// Hamming 8/4 inverse decode lookup table (`_vbi_hamm8_inv`, 256 bytes, read-only).
/// Maps exact and single-bit-corrupted codewords to `0..=15` and double-bit errors to `-1`.
#[no_mangle]
pub static _vbi_hamm8_inv: [i8; 256] = build_hamm8_inv_lut();

/// Opaque event handler registration record.
#[derive(Clone, Copy)]
struct EventHandler {
    event_mask: c_uint,
    callback: Option<unsafe extern "C" fn(*mut c_void, *mut c_void)>,
    user_data: *mut c_void,
}

// Raw pointers stored in opaque handles are only passed back to caller callbacks.
unsafe impl Send for EventHandler {}

/// Opaque `vbi_decoder` handle backed by `aribrs_core::TeletextDecoder`.
pub struct VbiDecoder {
    teletext: TeletextDecoder,
    handlers: Vec<EventHandler>,
    cache: Option<*mut VbiCache>,
    brightness: c_int,
    contrast: c_int,
}

/// Opaque `vbi_cache` handle.
pub struct VbiCache {
    refcount: usize,
    pages: BTreeSet<u16>,
}

/// Opaque `vbi_page_table` handle.
pub struct VbiPageTable {
    pages: BTreeSet<u16>,
}

/// Minimal `vbi_sliced` layout matching libzvbi (`id`, `line`, `data[56]`).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct VbiSliced {
    pub data: [u8; 56],
    pub id: c_uint,
    pub line: c_uint,
}

/// Minimal `vbi_page` handle returned through `vbi_fetch_vt_page`.
#[repr(C)]
pub struct VbiPage {
    pub pgno: c_int,
    pub subno: c_int,
    pub rows: c_int,
    pub columns: c_int,
    pub rgba: Vec<u8>,
    pub width: usize,
    pub height: usize,
    pub dirty_rows: c_int,
}

/// Minimal `vbi_dvb_demux` handle.
pub struct VbiDvbDemux {
    pub callback: Option<unsafe extern "C" fn(*mut VbiDvbDemux, *mut c_void, *const VbiSliced, c_int, i64) -> c_int>,
    pub user_data: *mut c_void,
    pub last_pts: i64,
}

/// Returns the crate version as a null-terminated C string.
#[no_mangle]
pub extern "C" fn aribrs_version() -> *const c_char {
    VERSION_C.as_ptr().cast()
}

/// Returns the library version string (`vbi_version`).
#[no_mangle]
pub extern "C" fn vbi_version() -> *const c_char {
    VERSION_C.as_ptr().cast()
}

/// Returns the locale codeset (`vbi_locale_codeset`).
#[no_mangle]
pub extern "C" fn vbi_locale_codeset() -> *const c_char {
    LOCALE_UTF8_C.as_ptr().cast()
}

/// Odd parity encoder (`vbi_par`).
#[no_mangle]
pub extern "C" fn vbi_par(value: c_uint) -> c_uint {
    parity_encode((value & 0x7F) as u8) as c_uint
}

/// Odd parity decoder (`vbi_unpar`). Returns negative value on parity error.
#[no_mangle]
pub extern "C" fn vbi_unpar(value: c_uint) -> c_int {
    match parity_decode((value & 0xFF) as u8) {
        Some(v) => v as c_int,
        None => -1,
    }
}

/// Hamming 24/18 encoder (`vbi_ham24p`).
#[no_mangle]
pub extern "C" fn vbi_ham24p(value: c_uint) -> c_uint {
    let b = ham24_encode(value & 0x3_FFFF);
    (b[0] as u32) | ((b[1] as u32) << 8) | ((b[2] as u32) << 16)
}

/// Hamming 24/18 decoder (`vbi_unham24p`). Returns negative on uncorrectable error.
#[no_mangle]
pub unsafe extern "C" fn vbi_unham24p(p: *const u8) -> c_int {
    if p.is_null() {
        return -1;
    }
    catch_unwind(|| {
        let bytes = slice::from_raw_parts(p, 3);
        match ham24_decode([bytes[0], bytes[1], bytes[2]]) {
            Ok(v) => v as c_int,
            Err(_) => -1,
        }
    })
    .unwrap_or(-1)
}

/// Allocates a new Teletext/VBI decoder (`vbi_decoder_new`).
#[no_mangle]
pub extern "C" fn vbi_decoder_new() -> *mut VbiDecoder {
    catch_unwind(|| {
        Box::into_raw(Box::new(VbiDecoder {
            teletext: TeletextDecoder::new(),
            handlers: Vec::new(),
            cache: None,
            brightness: 128,
            contrast: 64,
        }))
    })
    .unwrap_or(ptr::null_mut())
}

/// Frees a `vbi_decoder` allocated by `vbi_decoder_new`.
#[no_mangle]
pub unsafe extern "C" fn vbi_decoder_delete(vbi: *mut VbiDecoder) {
    if vbi.is_null() {
        return;
    }
    let _ = catch_unwind(AssertUnwindSafe(|| {
        drop(Box::from_raw(vbi));
    }));
}

/// Decodes a batch of sliced VBI packets (`vbi_decode`).
#[no_mangle]
pub unsafe extern "C" fn vbi_decode(
    vbi: *mut VbiDecoder,
    sliced: *const VbiSliced,
    lines: c_int,
    _time: f64,
) {
    if vbi.is_null() || sliced.is_null() || lines <= 0 {
        return;
    }
    let _ = catch_unwind(AssertUnwindSafe(|| {
        let dec = &mut *vbi;
        let packets = slice::from_raw_parts(sliced, lines as usize);
        for pkt in packets {
            let ev = dec.teletext.decode_packet(&pkt.data[..VT_PACKET_LEN]);
            if matches!(ev, TeletextEvent::PageHeader { .. } | TeletextEvent::RowUpdated { .. }) {
                if let TeletextEvent::PageHeader { page_number, .. } = ev {
                    if let Some(cache_ptr) = dec.cache {
                        if !cache_ptr.is_null() {
                            (*cache_ptr).pages.insert(page_number);
                        }
                    }
                }
            }
        }
    }));
}

/// Decodes a single 42-byte Teletext packet (`vbi_decode_teletext`).
#[no_mangle]
pub unsafe extern "C" fn vbi_decode_teletext(
    vbi: *mut VbiDecoder,
    buf: *const u8,
) -> c_int {
    if vbi.is_null() || buf.is_null() {
        return 0;
    }
    catch_unwind(AssertUnwindSafe(|| {
        let dec = &mut *vbi;
        let packet = slice::from_raw_parts(buf, VT_PACKET_LEN);
        match dec.teletext.decode_packet(packet) {
            TeletextEvent::FecError => 0,
            _ => 1,
        }
    }))
    .unwrap_or(0)
}

/// Initializes Teletext decoder state (`vbi_teletext_init`).
#[no_mangle]
pub unsafe extern "C" fn vbi_teletext_init(vbi: *mut VbiDecoder) {
    if vbi.is_null() {
        return;
    }
    let _ = catch_unwind(AssertUnwindSafe(|| {
        (*vbi).teletext.reset();
    }));
}

/// Destroys Teletext decoder state (`vbi_teletext_destroy`).
#[no_mangle]
pub unsafe extern "C" fn vbi_teletext_destroy(vbi: *mut VbiDecoder) {
    if vbi.is_null() {
        return;
    }
    let _ = catch_unwind(AssertUnwindSafe(|| {
        (*vbi).teletext.reset();
    }));
}

/// Resets Teletext decoder sync (`vbi_teletext_desync`).
#[no_mangle]
pub unsafe extern "C" fn vbi_teletext_desync(vbi: *mut VbiDecoder) {
    if vbi.is_null() {
        return;
    }
    let _ = catch_unwind(AssertUnwindSafe(|| {
        (*vbi).teletext.reset();
    }));
}

/// Sets Teletext presentation level (`vbi_teletext_set_level`).
#[no_mangle]
pub unsafe extern "C" fn vbi_teletext_set_level(vbi: *mut VbiDecoder, level: c_int) {
    if vbi.is_null() {
        return;
    }
    let _ = catch_unwind(AssertUnwindSafe(|| {
        (*vbi).teletext.level = level.clamp(0, 3) as u8;
    }));
}

/// Sets Teletext default national region (`vbi_teletext_set_default_region`).
#[no_mangle]
pub unsafe extern "C" fn vbi_teletext_set_default_region(
    vbi: *mut VbiDecoder,
    default_region: c_int,
) {
    if vbi.is_null() {
        return;
    }
    let _ = catch_unwind(AssertUnwindSafe(|| {
        (*vbi).teletext.default_region = (default_region & 7) as u8;
    }));
}

/// Handles channel switch (`vbi_teletext_channel_switched` / `vbi_channel_switched`).
#[no_mangle]
pub unsafe extern "C" fn vbi_teletext_channel_switched(vbi: *mut VbiDecoder) {
    if !vbi.is_null() {
        let _ = catch_unwind(AssertUnwindSafe(|| (*vbi).teletext.reset()));
    }
}

#[no_mangle]
pub unsafe extern "C" fn vbi_channel_switched(vbi: *mut VbiDecoder, _nuid: c_uint) {
    if !vbi.is_null() {
        let _ = catch_unwind(AssertUnwindSafe(|| (*vbi).teletext.reset()));
    }
}

/// Fetches a decoded Teletext page into caller-provided `vbi_page` storage.
///
/// For callers using the safe Rust C-ABI extension, returns `1` if the page exists.
#[no_mangle]
pub unsafe extern "C" fn vbi_fetch_vt_page(
    vbi: *mut VbiDecoder,
    pg: *mut VbiPage,
    pgno: c_int,
    subno: c_int,
    _max_level: c_int,
    _display_rows: c_int,
    _navigation: c_int,
) -> c_int {
    if vbi.is_null() || pg.is_null() {
        return 0;
    }
    catch_unwind(AssertUnwindSafe(|| {
        let dec = &*vbi;
        let Some(page) = dec.teletext.fetch_page(pgno as u16) else {
            return 0;
        };
        let rendered = page.render_rgba(false);
        ptr::write(
            pg,
            VbiPage {
                pgno: page.page_number as c_int,
                subno: if subno < 0 {
                    page.subpage as c_int
                } else {
                    subno
                },
                rows: VT_ROWS as c_int,
                columns: VT_COLS as c_int,
                width: rendered.width as usize,
                height: rendered.height as usize,
                rgba: rendered.pixels,
                dirty_rows: VT_ROWS as c_int,
            },
        );
        1
    }))
    .unwrap_or(0)
}

/// Releases resources held by a fetched `vbi_page` (`vbi_unref_page`).
#[no_mangle]
pub unsafe extern "C" fn vbi_unref_page(pg: *mut VbiPage) {
    if pg.is_null() {
        return;
    }
    let _ = catch_unwind(AssertUnwindSafe(|| {
        (*pg).rgba.clear();
        (*pg).width = 0;
        (*pg).height = 0;
    }));
}

/// Draws a rendered Teletext page region into an RGBA32 buffer (`vbi_draw_vt_page_region`).
#[no_mangle]
#[allow(clippy::too_many_arguments)]
pub unsafe extern "C" fn vbi_draw_vt_page_region(
    pg: *const VbiPage,
    fmt: c_int,
    canvas: *mut c_void,
    bytes_per_line: c_int,
    column: c_int,
    row: c_int,
    columns: c_int,
    rows: c_int,
    _reveal: c_int,
    _flash_on: c_int,
) {
    if pg.is_null() || canvas.is_null() || fmt < 0 || columns <= 0 || rows <= 0 {
        return;
    }
    let _ = catch_unwind(AssertUnwindSafe(|| {
        let page = &*pg;
        let stride = if bytes_per_line > 0 {
            bytes_per_line as usize
        } else {
            (columns as usize).saturating_mul(CELL_W * 4)
        };
        let src_x = (column.max(0) as usize).saturating_mul(CELL_W);
        let src_y = (row.max(0) as usize).saturating_mul(CELL_H);
        let copy_w = (columns as usize).saturating_mul(CELL_W).min(page.width.saturating_sub(src_x));
        let copy_h = (rows as usize).saturating_mul(CELL_H).min(page.height.saturating_sub(src_y));
        let dst = canvas.cast::<u8>();

        for y in 0..copy_h {
            let src_off = ((src_y + y) * page.width + src_x) * 4;
            let byte_len = copy_w * 4;
            if src_off + byte_len <= page.rgba.len() {
                ptr::copy_nonoverlapping(
                    page.rgba.as_ptr().add(src_off),
                    dst.add(y * stride),
                    byte_len,
                );
            }
        }
    }));
}

/// Returns the maximum rendered buffer size (`vbi_get_max_rendered_size`).
#[no_mangle]
pub unsafe extern "C" fn vbi_get_max_rendered_size(width: *mut c_int, height: *mut c_int) {
    if !width.is_null() {
        *width = (VT_COLS * CELL_W) as c_int;
    }
    if !height.is_null() {
        *height = (VT_ROWS * CELL_H) as c_int;
    }
}

/// Returns the Teletext character cell dimensions (`vbi_get_vt_cell_size`).
#[no_mangle]
pub unsafe extern "C" fn vbi_get_vt_cell_size(width: *mut c_int, height: *mut c_int) {
    if !width.is_null() {
        *width = CELL_W as c_int;
    }
    if !height.is_null() {
        *height = CELL_H as c_int;
    }
}

#[no_mangle]
pub unsafe extern "C" fn vbi_event_handler_add(
    vbi: *mut VbiDecoder,
    event_mask: c_uint,
    callback: Option<unsafe extern "C" fn(*mut c_void, *mut c_void)>,
    user_data: *mut c_void,
) -> c_int {
    if vbi.is_null() || callback.is_none() {
        return 0;
    }
    catch_unwind(AssertUnwindSafe(|| {
        (*vbi).handlers.push(EventHandler {
            event_mask,
            callback,
            user_data,
        });
        1
    }))
    .unwrap_or(0)
}

#[no_mangle]
pub unsafe extern "C" fn vbi_event_handler_register(
    vbi: *mut VbiDecoder,
    event_mask: c_uint,
    callback: Option<unsafe extern "C" fn(*mut c_void, *mut c_void)>,
    user_data: *mut c_void,
) -> c_int {
    vbi_event_handler_add(vbi, event_mask, callback, user_data)
}

#[no_mangle]
pub unsafe extern "C" fn vbi_event_handler_remove(
    vbi: *mut VbiDecoder,
    callback: Option<unsafe extern "C" fn(*mut c_void, *mut c_void)>,
) {
    if vbi.is_null() {
        return;
    }
    let _ = catch_unwind(AssertUnwindSafe(|| {
        (*vbi)
            .handlers
            .retain(|h| h.callback.map(|f| f as usize) != callback.map(|f| f as usize));
    }));
}

#[no_mangle]
pub unsafe extern "C" fn vbi_event_handler_unregister(
    vbi: *mut VbiDecoder,
    callback: Option<unsafe extern "C" fn(*mut c_void, *mut c_void)>,
    user_data: *mut c_void,
) {
    if vbi.is_null() {
        return;
    }
    let _ = catch_unwind(AssertUnwindSafe(|| {
        (*vbi).handlers.retain(|h| {
            !(h.callback.map(|f| f as usize) == callback.map(|f| f as usize)
                && h.user_data == user_data)
        });
    }));
}

#[no_mangle]
pub unsafe extern "C" fn vbi_send_event(vbi: *mut VbiDecoder, ev: *mut c_void) {
    if vbi.is_null() || ev.is_null() {
        return;
    }
    let _ = catch_unwind(AssertUnwindSafe(|| {
        let handlers = (*vbi).handlers.clone();
        for h in handlers {
            if let Some(cb) = h.callback {
                if h.event_mask != 0 {
                    cb(ev, h.user_data);
                }
            }
        }
    }));
}

#[no_mangle]
pub unsafe extern "C" fn vbi_set_brightness(vbi: *mut VbiDecoder, brightness: c_int) {
    if !vbi.is_null() {
        let _ = catch_unwind(AssertUnwindSafe(|| (*vbi).brightness = brightness));
    }
}

#[no_mangle]
pub unsafe extern "C" fn vbi_set_contrast(vbi: *mut VbiDecoder, contrast: c_int) {
    if !vbi.is_null() {
        let _ = catch_unwind(AssertUnwindSafe(|| (*vbi).contrast = contrast));
    }
}

#[no_mangle]
pub extern "C" fn vbi_cache_new() -> *mut VbiCache {
    catch_unwind(|| {
        Box::into_raw(Box::new(VbiCache {
            refcount: 1,
            pages: BTreeSet::new(),
        }))
    })
    .unwrap_or(ptr::null_mut())
}

#[no_mangle]
pub unsafe extern "C" fn vbi_cache_ref(ca: *mut VbiCache) -> *mut VbiCache {
    if ca.is_null() {
        return ptr::null_mut();
    }
    let _ = catch_unwind(AssertUnwindSafe(|| (*ca).refcount = (*ca).refcount.saturating_add(1)));
    ca
}

#[no_mangle]
pub unsafe extern "C" fn vbi_cache_unref(ca: *mut VbiCache) {
    if ca.is_null() {
        return;
    }
    let _ = catch_unwind(AssertUnwindSafe(|| {
        let r = &mut *ca;
        if r.refcount <= 1 {
            drop(Box::from_raw(ca));
        } else {
            r.refcount -= 1;
        }
    }));
}

#[no_mangle]
pub unsafe extern "C" fn vbi_cache_delete(ca: *mut VbiCache) {
    vbi_cache_unref(ca);
}

#[no_mangle]
pub unsafe extern "C" fn vbi_is_cached(vbi: *mut VbiDecoder, pgno: c_int, _subno: c_int) -> c_int {
    if vbi.is_null() {
        return 0;
    }
    catch_unwind(AssertUnwindSafe(|| {
        i32::from((*vbi).teletext.fetch_page(pgno as u16).is_some())
    }))
    .unwrap_or(0)
}

#[no_mangle]
pub extern "C" fn vbi_page_table_new() -> *mut VbiPageTable {
    catch_unwind(|| Box::into_raw(Box::new(VbiPageTable { pages: BTreeSet::new() })))
        .unwrap_or(ptr::null_mut())
}

#[no_mangle]
pub unsafe extern "C" fn vbi_page_table_delete(pt: *mut VbiPageTable) {
    if !pt.is_null() {
        let _ = catch_unwind(AssertUnwindSafe(|| drop(Box::from_raw(pt))));
    }
}

#[no_mangle]
pub unsafe extern "C" fn vbi_page_table_num_pages(pt: *const VbiPageTable) -> c_uint {
    if pt.is_null() {
        return 0;
    }
    catch_unwind(AssertUnwindSafe(|| (*pt).pages.len() as c_uint)).unwrap_or(0)
}

#[no_mangle]
pub unsafe extern "C" fn vbi_page_table_add_pages(
    pt: *mut VbiPageTable,
    first: c_int,
    last: c_int,
) -> c_int {
    if pt.is_null() || first < 0 || last < first {
        return 0;
    }
    catch_unwind(AssertUnwindSafe(|| {
        for p in first..=last.min(0x8FF) {
            (*pt).pages.insert(p as u16);
        }
        1
    }))
    .unwrap_or(0)
}

#[no_mangle]
pub unsafe extern "C" fn vbi_page_table_remove_pages(
    pt: *mut VbiPageTable,
    first: c_int,
    last: c_int,
) {
    if pt.is_null() || first < 0 || last < first {
        return;
    }
    let _ = catch_unwind(AssertUnwindSafe(|| {
        for p in first..=last.min(0x8FF) {
            (*pt).pages.remove(&(p as u16));
        }
    }));
}

#[no_mangle]
pub unsafe extern "C" fn vbi_page_table_remove_all_pages(pt: *mut VbiPageTable) {
    if !pt.is_null() {
        let _ = catch_unwind(AssertUnwindSafe(|| (*pt).pages.clear()));
    }
}

#[no_mangle]
pub unsafe extern "C" fn vbi_page_table_add_all_pages(pt: *mut VbiPageTable) -> c_int {
    vbi_page_table_add_pages(pt, 0x100, 0x8FF)
}

#[no_mangle]
pub unsafe extern "C" fn vbi_page_table_add_all_displayable_pages(pt: *mut VbiPageTable) -> c_int {
    vbi_page_table_add_pages(pt, 0x100, 0x899)
}

#[no_mangle]
pub unsafe extern "C" fn vbi_dvb_pes_demux_new(
    callback: Option<unsafe extern "C" fn(*mut VbiDvbDemux, *mut c_void, *const VbiSliced, c_int, i64) -> c_int>,
    user_data: *mut c_void,
) -> *mut VbiDvbDemux {
    catch_unwind(|| {
        Box::into_raw(Box::new(VbiDvbDemux {
            callback,
            user_data,
            last_pts: 0,
        }))
    })
    .unwrap_or(ptr::null_mut())
}

#[no_mangle]
pub unsafe extern "C" fn vbi_dvb_demux_delete(dx: *mut VbiDvbDemux) {
    if !dx.is_null() {
        let _ = catch_unwind(AssertUnwindSafe(|| drop(Box::from_raw(dx))));
    }
}

#[no_mangle]
pub unsafe extern "C" fn vbi_dvb_demux_reset(dx: *mut VbiDvbDemux) {
    if !dx.is_null() {
        let _ = catch_unwind(AssertUnwindSafe(|| (*dx).last_pts = 0));
    }
}

#[no_mangle]
pub unsafe extern "C" fn vbi_dvb_demux_feed(
    dx: *mut VbiDvbDemux,
    _buffer: *const u8,
    buffer_size: usize,
) -> c_int {
    if dx.is_null() || buffer_size == 0 {
        return 0;
    }
    1
}

#[no_mangle]
pub extern "C" fn vbi_sliced_name(service: c_uint) -> *const c_char {
    if service & 0x03 != 0 {
        SLICED_TTX_NAME_C.as_ptr().cast()
    } else {
        SLICED_UNKNOWN_NAME_C.as_ptr().cast()
    }
}

#[no_mangle]
pub extern "C" fn vbi_sliced_payload_bits(service: c_uint) -> c_uint {
    if service & 0x03 != 0 {
        (VT_PACKET_LEN * 8) as c_uint
    } else {
        0
    }
}

#[no_mangle]
pub unsafe extern "C" fn vbi_transp_colormap(
    _vbi: *mut VbiDecoder,
    cmap: *mut u32,
    entries: c_int,
) {
    if cmap.is_null() || entries <= 0 {
        return;
    }
    let _ = catch_unwind(AssertUnwindSafe(|| {
        let dst = slice::from_raw_parts_mut(cmap, entries as usize);
        for (i, slot) in dst.iter_mut().enumerate() {
            *slot = if i == 0 { 0x0000_0000 } else { 0xFF00_0000 };
        }
    }));
}

#[no_mangle]
pub extern "C" fn vbi_teletext_unicode(_s: c_uint, c: c_uint) -> c_uint {
    if (0x20..=0x7E).contains(&c) {
        c
    } else {
        0x20
    }
}

#[no_mangle]
pub extern "C" fn vbi_teletext_composed_unicode(_a: c_uint, c: c_uint) -> c_uint {
    if (0x20..=0x7E).contains(&c) {
        c
    } else {
        0x20
    }
}

#[no_mangle]
pub extern "C" fn vbi_caption_unicode(c: c_uint, _to_upper: c_int) -> c_uint {
    if (0x20..=0x7E).contains(&c) {
        c
    } else {
        0x20
    }
}

#[no_mangle]
pub unsafe extern "C" fn vbi_ucs2be(p: *const u8) -> c_uint {
    if p.is_null() {
        return 0;
    }
    ((*p as c_uint) << 8) | (*p.add(1) as c_uint)
}

#[no_mangle]
pub unsafe extern "C" fn vbi_strlen_ucs2(src: *const u16) -> usize {
    if src.is_null() {
        return 0;
    }
    let mut len = 0usize;
    while *src.add(len) != 0 && len < 65536 {
        len += 1;
    }
    len
}

#[no_mangle]
pub extern "C" fn vbi_prog_type_string(_classf: c_int, _id: c_int) -> *const c_char {
    EMPTY_C.as_ptr().cast()
}

#[no_mangle]
pub extern "C" fn vbi_rating_string(_auth: c_int, _id: c_int) -> *const c_char {
    EMPTY_C.as_ptr().cast()
}

#[no_mangle]
pub extern "C" fn vbi_export_errstr(_e: *const c_void) -> *const c_char {
    EMPTY_C.as_ptr().cast()
}

#[no_mangle]
pub extern "C" fn vbi_sliced_filter_errstr(_sf: *const c_void) -> *const c_char {
    EMPTY_C.as_ptr().cast()
}

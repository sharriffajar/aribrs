//! ETS 300 706 Teletext Level 1.5 packet parser, page state machine, and RGBA renderer.

use crate::font::{RgbaBuffer, CELL_H, CELL_W};
use crate::hamming::{ham24_decode_with_status, ham8_decode_with_status, parity_encode, strip_odd_parity};
use crate::hamming::ham8_encode;
use std::collections::BTreeMap;

/// Number of columns on a standard Teletext page.
pub const VT_COLS: usize = 40;
/// Number of rows on a standard Teletext page.
pub const VT_ROWS: usize = 24;
/// Standard Teletext packet payload length (excluding clock run-in & framing code).
pub const VT_PACKET_LEN: usize = 42;

/// Teletext page control flags (ETS 300 706 §9.3.1.1).
pub mod flags {
    pub const ERASE_PAGE: u16 = 1 << 4;
    pub const NEWSFLASH: u16 = 1 << 5;
    pub const SUBTITLE: u16 = 1 << 6;
    pub const SUPPRESS_HEADER: u16 = 1 << 7;
    pub const UPDATE_INDICATOR: u16 = 1 << 8;
    pub const INTERRUPTED_SEQ: u16 = 1 << 9;
    pub const INHIBIT_DISPLAY: u16 = 1 << 10;
    pub const MAGAZINE_SERIAL: u16 = 1 << 11;
}

/// Standard 8-color Teletext palette (RGBA8888).
pub const TELETEXT_PALETTE: [[u8; 4]; 8] = [
    [0, 0, 0, 255],       // 0 Black
    [255, 48, 48, 255],   // 1 Red
    [48, 232, 80, 255],   // 2 Green
    [255, 224, 48, 255],  // 3 Yellow
    [56, 128, 255, 255],  // 4 Blue
    [232, 64, 224, 255],  // 5 Magenta
    [48, 224, 232, 255],  // 6 Cyan
    [245, 245, 245, 255], // 7 White
];

/// A single cell in a 40x24 Teletext page grid.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TeletextCell {
    pub ch: char,
    pub raw: u8,
    pub fg: u8,
    pub bg: u8,
    pub mosaic: bool,
    pub separated: bool,
    pub double_height: bool,
    pub flash: bool,
    pub conceal: bool,
    pub boxed: bool,
}

impl Default for TeletextCell {
    fn default() -> Self {
        Self {
            ch: ' ',
            raw: 0x20,
            fg: 7,
            bg: 0,
            mosaic: false,
            separated: false,
            double_height: false,
            flash: false,
            conceal: false,
            boxed: false,
        }
    }
}

/// Decoded Teletext page (40x24 grid).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TeletextPage {
    /// BCD page number (e.g., 0x100 for page 100, 0x888 for page 888).
    pub page_number: u16,
    /// Subpage code (0x0000..=0x3F7F).
    pub subpage: u16,
    /// Magazine number (1..=8).
    pub magazine: u8,
    /// Page header control flags (C4..C14).
    pub control_flags: u16,
    /// National option character subset (0..=7).
    pub national_subset: u8,
    /// 24 rows x 40 columns display grid.
    pub cells: [[TeletextCell; VT_COLS]; VT_ROWS],
    /// Raw 40-byte row storage (parity stripped) for Level 1.5 re-interpretation.
    raw_rows: [[u8; VT_COLS]; VT_ROWS],
    /// Whether this page has received a valid header packet.
    pub has_header: bool,
}

impl TeletextPage {
    /// Creates an empty page.
    pub fn new(page_number: u16, subpage: u16) -> Self {
        let magazine = ((page_number >> 8) & 0xF) as u8;
        Self {
            page_number,
            subpage,
            magazine: if magazine == 0 { 8 } else { magazine },
            control_flags: 0,
            national_subset: 0,
            cells: [[TeletextCell::default(); VT_COLS]; VT_ROWS],
            raw_rows: [[0x20u8; VT_COLS]; VT_ROWS],
            has_header: false,
        }
    }

    /// Extracts the plain text of a row (0..24), trimmed on the right.
    pub fn row_text(&self, row: usize) -> String {
        if row >= VT_ROWS {
            return String::new();
        }
        let mut s: String = self.cells[row]
            .iter()
            .map(|c| if c.mosaic { ' ' } else { c.ch })
            .collect();
        while s.ends_with(' ') {
            s.pop();
        }
        s
    }

    /// Renders this page into an RGBA8888 buffer (320x240).
    pub fn render_rgba(&self, transparent_bg: bool) -> RgbaBuffer {
        let w = (VT_COLS * CELL_W) as u32;
        let h = (VT_ROWS * CELL_H) as u32;
        let bg_default = if transparent_bg {
            [0, 0, 0, 0]
        } else {
            TELETEXT_PALETTE[0]
        };
        let mut buf = RgbaBuffer::filled(w, h, bg_default);

        let is_subtitle_or_flash = (self.control_flags & (flags::SUBTITLE | flags::NEWSFLASH)) != 0;

        let mut row = 0;
        while row < VT_ROWS {
            if row == 0 && (self.control_flags & flags::SUPPRESS_HEADER) != 0 {
                row += 1;
                continue;
            }
            let row_has_dh = self.cells[row].iter().any(|c| c.double_height);
            for (col, &cell) in self.cells[row].iter().enumerate().take(VT_COLS) {
                if is_subtitle_or_flash && !cell.boxed && row > 0 {
                    continue;
                }
                let fg = TELETEXT_PALETTE[(cell.fg & 7) as usize];
                let bg = if transparent_bg && cell.bg == 0 && !cell.boxed {
                    [0, 0, 0, 0]
                } else {
                    TELETEXT_PALETTE[(cell.bg & 7) as usize]
                };
                let ox = col * CELL_W;
                let oy = row * CELL_H;
                if cell.mosaic && ((0x20..=0x3F).contains(&cell.raw) || (0x60..=0x7F).contains(&cell.raw)) {
                    buf.draw_mosaic_cell(ox, oy, cell.raw, fg, bg, cell.separated);
                } else {
                    let dh = if cell.double_height { Some(false) } else { None };
                    buf.draw_glyph_cell(ox, oy, cell.ch, fg, bg, dh);
                }
                // Lower half of double-height row.
                if row_has_dh && row + 1 < VT_ROWS {
                    let oy2 = (row + 1) * CELL_H;
                    if cell.double_height {
                        buf.draw_glyph_cell(ox, oy2, cell.ch, fg, bg, Some(true));
                    } else {
                        buf.draw_glyph_cell(ox, oy2, ' ', fg, bg, None);
                    }
                }
            }
            row += if row_has_dh { 2 } else { 1 };
        }
        buf
    }

    fn apply_row_attributes(&mut self, row: usize) {
        let mut fg: u8 = 7;
        let mut bg: u8 = 0;
        let mut mosaic = false;
        let mut separated = false;
        let mut double_height = false;
        let mut flash = false;
        let mut conceal = false;
        let mut boxed = false;
        let mut hold_mosaics = false;
        let mut last_mosaic_raw: u8 = 0x20;

        for col in 0..VT_COLS {
            let code = self.raw_rows[row][col] & 0x7F;
            let is_ctrl = code < 0x20;
            if is_ctrl {
                // "Set-after" vs "set-at" attributes per ETS 300 706 §12.2.
                match code {
                    0x00..=0x07 => {
                        // Alpha foreground color (set-after).
                        let next_fg = code;
                        self.cells[row][col] = TeletextCell {
                            ch: ' ',
                            raw: 0x20,
                            fg,
                            bg,
                            mosaic: false,
                            separated: false,
                            double_height,
                            flash,
                            conceal: false,
                            boxed,
                        };
                        fg = next_fg;
                        mosaic = false;
                        conceal = false;
                        last_mosaic_raw = 0x20;
                        continue;
                    }
                    0x08 => flash = true,
                    0x09 => flash = false,
                    0x0A => boxed = false,
                    0x0B => boxed = true,
                    0x0C => double_height = false,
                    0x0D => double_height = true,
                    0x10..=0x17 => {
                        // Mosaic foreground color (set-after).
                        let next_fg = code - 0x10;
                        let draw_raw = if hold_mosaics { last_mosaic_raw } else { 0x20 };
                        self.cells[row][col] = TeletextCell {
                            ch: ' ',
                            raw: draw_raw,
                            fg,
                            bg,
                            mosaic: hold_mosaics,
                            separated,
                            double_height,
                            flash,
                            conceal: false,
                            boxed,
                        };
                        fg = next_fg;
                        mosaic = true;
                        conceal = false;
                        continue;
                    }
                    0x18 => conceal = true,
                    0x19 => separated = false,
                    0x1A => separated = true,
                    0x1C => {
                        // Black background (set-at).
                        bg = 0;
                    }
                    0x1D => {
                        // New background (set-at).
                        bg = fg;
                    }
                    0x1E => hold_mosaics = true,
                    0x1F => {
                        hold_mosaics = false;
                        last_mosaic_raw = 0x20;
                    }
                    _ => {}
                }
                let draw_raw = if hold_mosaics && mosaic {
                    last_mosaic_raw
                } else {
                    0x20
                };
                self.cells[row][col] = TeletextCell {
                    ch: ' ',
                    raw: draw_raw,
                    fg,
                    bg,
                    mosaic: hold_mosaics && mosaic,
                    separated,
                    double_height,
                    flash,
                    conceal,
                    boxed,
                };
            } else {
                let ch = if mosaic && ((0x20..=0x3F).contains(&code) || (0x60..=0x7F).contains(&code)) {
                    last_mosaic_raw = code;
                    ' '
                } else {
                    map_national_char(code, self.national_subset)
                };
                self.cells[row][col] = TeletextCell {
                    ch,
                    raw: code,
                    fg,
                    bg,
                    mosaic,
                    separated,
                    double_height,
                    flash,
                    conceal,
                    boxed,
                };
            }
        }
    }
}

/// Level 1.5 national option character subset mapping (compact core subset).
fn map_national_char(code: u8, subset: u8) -> char {
    match (subset & 7, code) {
        (0, 0x23) => '#', // English: £ mapped to '#' in 8x8 ASCII font
        (2, 0x40) => 'S', // Swedish/Finnish fallback
        _ if (0x20..=0x7E).contains(&code) => code as char,
        _ => ' ',
    }
}

/// Events emitted by [`TeletextDecoder::decode_packet`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TeletextEvent {
    /// A complete header packet arrived for the given BCD page number.
    PageHeader { page_number: u16, subpage: u16 },
    /// A display row (1..=23) was updated.
    RowUpdated { page_number: u16, row: u8 },
    /// An enhancement triplet packet (Y=26..=28) was parsed.
    EnhancementPacket { page_number: u16, row: u8, triplets: u8 },
    /// Packet discarded due to uncorrectable Hamming FEC error.
    FecError,
}

/// Stateful Teletext decoder and page cache.
#[derive(Debug, Clone)]
pub struct TeletextDecoder {
    /// Level setting (0=1.0, 1=1.5, 2=2.5, 3=3.5).
    pub level: u8,
    /// Default national region (0..=7).
    pub default_region: u8,
    /// Currently active page number per magazine (index 0..8, magazine 8 at index 0).
    active_page: [Option<u16>; 8],
    /// Currently active subpage per magazine.
    active_subpage: [u16; 8],
    /// Cached pages keyed by BCD page number.
    pages: BTreeMap<u16, TeletextPage>,
    /// Total Hamming single-bit corrections performed.
    pub corrected_bits: u64,
    /// Total uncorrectable FEC errors encountered.
    pub uncorrectable_errors: u64,
    /// Total packets processed.
    pub packets_decoded: u64,
}

impl Default for TeletextDecoder {
    fn default() -> Self {
        Self::new()
    }
}

impl TeletextDecoder {
    /// Creates a new Level 1.5 Teletext decoder.
    pub fn new() -> Self {
        Self {
            level: 1,
            default_region: 0,
            active_page: [None; 8],
            active_subpage: [0; 8],
            pages: BTreeMap::new(),
            corrected_bits: 0,
            uncorrectable_errors: 0,
            packets_decoded: 0,
        }
    }

    /// Resets all cached pages and counters.
    pub fn reset(&mut self) {
        self.active_page = [None; 8];
        self.active_subpage = [0; 8];
        self.pages.clear();
        self.corrected_bits = 0;
        self.uncorrectable_errors = 0;
        self.packets_decoded = 0;
    }

    /// Decodes a single 42-byte Teletext packet (starting at MRAG byte 0).
    pub fn decode_packet(&mut self, packet: &[u8]) -> TeletextEvent {
        if packet.len() < VT_PACKET_LEN {
            self.uncorrectable_errors += 1;
            return TeletextEvent::FecError;
        }
        self.packets_decoded += 1;

        let Ok((mrag_lo, f0)) = ham8_decode_with_status(packet[0]) else {
            self.uncorrectable_errors += 1;
            return TeletextEvent::FecError;
        };
        let Ok((mrag_hi, f1)) = ham8_decode_with_status(packet[1]) else {
            self.uncorrectable_errors += 1;
            return TeletextEvent::FecError;
        };
        self.corrected_bits += u64::from(f0) + u64::from(f1);

        let mag_raw = mrag_lo & 0x07;
        let mag_display = if mag_raw == 0 { 8 } else { mag_raw };
        let row = ((mrag_lo >> 3) & 0x01) | (mrag_hi << 1);

        if row == 0 {
            self.decode_header(mag_raw, mag_display, &packet[2..VT_PACKET_LEN])
        } else if (1..=23).contains(&row) {
            self.decode_row(mag_raw, row, &packet[2..VT_PACKET_LEN])
        } else if (26..=28).contains(&row) {
            self.decode_enhancement(mag_raw, row, &packet[2..VT_PACKET_LEN])
        } else {
            let page_number = self.active_page[mag_raw as usize].unwrap_or(0x100);
            TeletextEvent::EnhancementPacket {
                page_number,
                row,
                triplets: 0,
            }
        }
    }

    fn decode_header(&mut self, mag_raw: u8, mag_display: u8, body: &[u8]) -> TeletextEvent {
        if body.len() < 40 {
            self.uncorrectable_errors += 1;
            return TeletextEvent::FecError;
        }

        let mut h = [0u8; 8];
        for (i, slot) in h.iter_mut().enumerate() {
            match ham8_decode_with_status(body[i]) {
                Ok((nib, fixed)) => {
                    *slot = nib;
                    self.corrected_bits += u64::from(fixed);
                }
                Err(_) => {
                    self.uncorrectable_errors += 1;
                    return TeletextEvent::FecError;
                }
            }
        }

        let page_units = h[0];
        let page_tens = h[1];
        let page_number = ((mag_display as u16) << 8) | ((page_tens as u16) << 4) | (page_units as u16);

        let s1 = h[2];
        let s2 = h[3] & 0x07;
        let c4 = (h[3] >> 3) & 1;
        let s3 = h[4];
        let s4 = h[5] & 0x03;
        let c5 = (h[5] >> 2) & 1;
        let c6 = (h[5] >> 3) & 1;
        let c7_c10 = h[6];
        let c11_c14 = h[7];

        let subpage = (s1 as u16)
            | ((s2 as u16) << 4)
            | ((s3 as u16) << 8)
            | ((s4 as u16) << 12);

        let control_flags = ((c4 as u16) << 4)
            | ((c5 as u16) << 5)
            | ((c6 as u16) << 6)
            | ((c7_c10 as u16) << 7)
            | ((c11_c14 as u16) << 11);

        let national_subset = (c11_c14 >> 1) & 0x07;

        let mut page = TeletextPage::new(page_number, subpage);
        page.control_flags = control_flags;
        page.national_subset = if national_subset == 0 {
            self.default_region & 7
        } else {
            national_subset
        };
        page.has_header = true;

        // Zero-allocation header page label in columns 0..8; cols 8..40 hold broadcast header text.
        const HEX: &[u8; 16] = b"0123456789ABCDEF";
        let hdr_label = [
            b' ',
            b'P',
            HEX[((page_number >> 8) & 0xF) as usize],
            HEX[((page_number >> 4) & 0xF) as usize],
            HEX[(page_number & 0xF) as usize],
            b' ',
            b' ',
            b' ',
        ];
        page.raw_rows[0][..8].copy_from_slice(&hdr_label);
        for col in 8..VT_COLS {
            page.raw_rows[0][col] = strip_odd_parity(body[col]);
        }
        page.apply_row_attributes(0);

        self.active_page[mag_raw as usize] = Some(page_number);
        self.active_subpage[mag_raw as usize] = subpage;
        self.pages.insert(page_number, page);

        TeletextEvent::PageHeader {
            page_number,
            subpage,
        }
    }

    fn decode_row(&mut self, mag_raw: u8, row: u8, body: &[u8]) -> TeletextEvent {
        let Some(page_number) = self.active_page[mag_raw as usize] else {
            return TeletextEvent::FecError;
        };
        let subpage = self.active_subpage[mag_raw as usize];
        let page = self
            .pages
            .entry(page_number)
            .or_insert_with(|| TeletextPage::new(page_number, subpage));

        let r = row as usize;
        for col in 0..VT_COLS.min(body.len()) {
            page.raw_rows[r][col] = strip_odd_parity(body[col]);
        }
        page.apply_row_attributes(r);

        TeletextEvent::RowUpdated { page_number, row }
    }

    fn decode_enhancement(&mut self, mag_raw: u8, row: u8, body: &[u8]) -> TeletextEvent {
        let page_number = self.active_page[mag_raw as usize].unwrap_or(0x100);
        let mut valid_triplets = 0u8;
        if body.len() >= 40 {
            for t in 0..13 {
                let off = 1 + t * 3;
                if let Ok((_, fixed)) =
                    ham24_decode_with_status([body[off], body[off + 1], body[off + 2]])
                {
                    if fixed {
                        self.corrected_bits += 1;
                    }
                    valid_triplets += 1;
                } else {
                    self.uncorrectable_errors += 1;
                }
            }
        }
        TeletextEvent::EnhancementPacket {
            page_number,
            row,
            triplets: valid_triplets,
        }
    }

    /// Fetches a decoded page by BCD page number (e.g., `0x100` for page 100).
    pub fn fetch_page(&self, page_number: u16) -> Option<&TeletextPage> {
        self.pages.get(&page_number)
    }

    /// Returns the number of cached pages.
    pub fn page_count(&self) -> usize {
        self.pages.len()
    }

    /// Returns an iterator over cached page numbers.
    pub fn page_numbers(&self) -> impl Iterator<Item = u16> + '_ {
        self.pages.keys().copied()
    }
}

/// Encodes a Teletext page header packet (Y=0) into 42 bytes with proper Hamming 8/4 and odd parity.
pub fn encode_header_packet(
    page_number: u16,
    subpage: u16,
    control_flags: u16,
    header_text: &str,
) -> [u8; VT_PACKET_LEN] {
    let mut pkt = [0u8; VT_PACKET_LEN];
    let mag_display = ((page_number >> 8) & 0xF) as u8;
    let mag_raw = if mag_display == 8 { 0 } else { mag_display & 7 };
    let page_tens = ((page_number >> 4) & 0xF) as u8;
    let page_units = (page_number & 0xF) as u8;

    // MRAG: row 0
    pkt[0] = ham8_encode(mag_raw & 0x7);
    pkt[1] = ham8_encode(0);

    // Header Hamming 8/4 bytes
    let s1 = (subpage & 0xF) as u8;
    let s2 = ((subpage >> 4) & 0x7) as u8;
    let c4 = ((control_flags >> 4) & 1) as u8;
    let s3 = ((subpage >> 8) & 0xF) as u8;
    let s4 = ((subpage >> 12) & 0x3) as u8;
    let c5 = ((control_flags >> 5) & 1) as u8;
    let c6 = ((control_flags >> 6) & 1) as u8;
    let c7_c10 = ((control_flags >> 7) & 0xF) as u8;
    let c11_c14 = ((control_flags >> 11) & 0xF) as u8;

    pkt[2] = ham8_encode(page_units);
    pkt[3] = ham8_encode(page_tens);
    pkt[4] = ham8_encode(s1);
    pkt[5] = ham8_encode(s2 | (c4 << 3));
    pkt[6] = ham8_encode(s3);
    pkt[7] = ham8_encode(s4 | (c5 << 2) | (c6 << 3));
    pkt[8] = ham8_encode(c7_c10);
    pkt[9] = ham8_encode(c11_c14);

    let bytes = header_text.as_bytes();
    for col in 8..VT_COLS {
        let ch = bytes.get(col - 8).copied().unwrap_or(b' ');
        pkt[2 + col] = parity_encode(ch & 0x7F);
    }
    pkt
}

/// Encodes a Teletext display row packet (Y=1..=23) into 42 bytes.
pub fn encode_row_packet(page_number: u16, row: u8, data40: &[u8]) -> [u8; VT_PACKET_LEN] {
    let mut pkt = [0u8; VT_PACKET_LEN];
    let mag_display = ((page_number >> 8) & 0xF) as u8;
    let mag_raw = if mag_display == 8 { 0 } else { mag_display & 7 };
    let r = row.min(23);

    pkt[0] = ham8_encode((mag_raw & 0x7) | ((r & 1) << 3));
    pkt[1] = ham8_encode((r >> 1) & 0xF);

    for col in 0..VT_COLS {
        let b = data40.get(col).copied().unwrap_or(b' ');
        pkt[2 + col] = parity_encode(b & 0x7F);
    }
    pkt
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn teletext_header_and_row_roundtrip() {
        let mut dec = TeletextDecoder::new();
        let hdr = encode_header_packet(0x100, 1, flags::ERASE_PAGE, "NVM LAB NEWS  100");
        assert_eq!(
            dec.decode_packet(&hdr),
            TeletextEvent::PageHeader {
                page_number: 0x100,
                subpage: 1
            }
        );

        let mut row1 = [b' '; 40];
        row1[0] = 0x03; // Yellow alpha
        let msg = b"HELLO TELETEXT WORLD!";
        row1[1..1 + msg.len()].copy_from_slice(msg);
        let pkt = encode_row_packet(0x100, 1, &row1);
        assert_eq!(
            dec.decode_packet(&pkt),
            TeletextEvent::RowUpdated {
                page_number: 0x100,
                row: 1
            }
        );

        let page = dec.fetch_page(0x100).unwrap();
        assert_eq!(page.row_text(1).trim(), "HELLO TELETEXT WORLD!");
        assert_eq!(page.cells[1][1].fg, 3);

        let img = page.render_rgba(false);
        assert_eq!(img.width, 320);
        assert_eq!(img.height, 240);
        assert!(img.pixels.iter().any(|&b| b > 0));
    }

    #[test]
    fn teletext_recovers_single_bit_error_in_mrag() {
        let mut dec = TeletextDecoder::new();
        let mut hdr = encode_header_packet(0x888, 0, flags::SUBTITLE, "SUBTITLES");
        hdr[0] ^= 0x04; // flip 1 bit in MRAG
        hdr[2] ^= 0x10; // flip 1 bit in page units
        let ev = dec.decode_packet(&hdr);
        assert_eq!(
            ev,
            TeletextEvent::PageHeader {
                page_number: 0x888,
                subpage: 0
            }
        );
        assert_eq!(dec.corrected_bits, 2);
    }
}

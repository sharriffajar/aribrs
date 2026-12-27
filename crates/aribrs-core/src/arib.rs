//! ARIB STD-B24 data group parser, CSI/control code engine, and RGBA overlay renderer.

use crate::font::{RgbaBuffer, CELL_H, CELL_W};

/// Standard ARIB STD-B24 8-color foreground/background base palette (RGBA8888).
pub const ARIB_BASE_PALETTE: [[u8; 4]; 8] = [
    [0, 0, 0, 255],       // 0 Black
    [255, 48, 48, 255],   // 1 Red
    [48, 232, 80, 255],   // 2 Green
    [255, 224, 48, 255],  // 3 Yellow
    [56, 128, 255, 255],  // 4 Blue
    [232, 64, 224, 255],  // 5 Magenta
    [48, 224, 232, 255],  // 6 Cyan
    [248, 248, 248, 255], // 7 White
];

/// Errors returned while parsing ARIB STD-B24 data groups.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AribError {
    /// Input buffer is shorter than the required header or field.
    Truncated,
    /// Declared data group size exceeds available bytes.
    InvalidLength,
    /// CRC-16-CCITT mismatch (if validated).
    CrcMismatch,
}

/// ARIB STD-B24 Data Group classification.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DataGroupKind {
    CaptionManagement,
    CaptionStatement { language_tag: u8 },
    Unknown(u8),
}

/// Positioned glyph run inside a decoded ARIB caption frame.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AribGlyph {
    pub x: u16,
    pub y: u16,
    pub ch: char,
    pub fg_rgba: [u8; 4],
    pub bg_rgba: [u8; 4],
}

/// Decoded ARIB STD-B24 caption frame.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AribCaption {
    pub kind: DataGroupKind,
    pub format_width: u16,
    pub format_height: u16,
    pub display_x: u16,
    pub display_y: u16,
    pub display_w: u16,
    pub display_h: u16,
    pub glyphs: Vec<AribGlyph>,
    pub text: String,
    pub csi_commands: Vec<String>,
}

impl Default for AribCaption {
    fn default() -> Self {
        Self {
            kind: DataGroupKind::CaptionStatement { language_tag: 0 },
            format_width: 960,
            format_height: 540,
            display_x: 170,
            display_y: 30,
            display_w: 620,
            display_h: 480,
            glyphs: Vec::new(),
            text: String::new(),
            csi_commands: Vec::new(),
        }
    }
}

impl AribCaption {
    /// Renders this caption onto an RGBA8888 canvas scaled to `(out_w, out_h)`.
    pub fn render_rgba(&self, out_w: u32, out_h: u32) -> RgbaBuffer {
        let mut buf = RgbaBuffer::filled(out_w, out_h, [0, 0, 0, 0]);
        let fw = self.format_width.max(1) as f32;
        let fh = self.format_height.max(1) as f32;
        let sx = out_w as f32 / fw;
        let sy = out_h as f32 / fh;

        for g in &self.glyphs {
            let px = (g.x as f32 * sx) as usize;
            let py = (g.y as f32 * sy) as usize;
            if px + CELL_W <= out_w as usize && py + CELL_H <= out_h as usize {
                buf.draw_glyph_cell(px, py, g.ch, g.fg_rgba, g.bg_rgba, None);
            }
        }
        buf
    }
}

/// Computes CRC-16-CCITT (polynomial 0x1021, init 0x0000) used by ARIB STD-B24 data groups.
pub fn crc16_ccitt(data: &[u8]) -> u16 {
    let mut crc: u16 = 0;
    for &b in data {
        crc ^= (b as u16) << 8;
        for _ in 0..8 {
            if (crc & 0x8000) != 0 {
                crc = (crc << 1) ^ 0x1021;
            } else {
                crc <<= 1;
            }
        }
    }
    crc
}

/// Stateful ARIB STD-B24 decoder.
#[derive(Debug, Clone, Default)]
pub struct AribDecoder {
    pub last_format_width: u16,
    pub last_format_height: u16,
    pub data_groups_decoded: u64,
}

impl AribDecoder {
    /// Creates a new ARIB STD-B24 decoder (default 960x540 HD profile).
    pub fn new() -> Self {
        Self {
            last_format_width: 960,
            last_format_height: 540,
            data_groups_decoded: 0,
        }
    }

    /// Parses a complete ARIB STD-B24 data group (5-byte header + body + optional 2-byte CRC).
    pub fn parse_data_group(&mut self, data: &[u8]) -> Result<AribCaption, AribError> {
        if data.len() < 5 {
            return Err(AribError::Truncated);
        }

        let group_id_raw = (data[0] >> 2) & 0x3F;
        let kind = match group_id_raw & 0x0F {
            0x00 => DataGroupKind::CaptionManagement,
            n @ 0x01..=0x08 => DataGroupKind::CaptionStatement {
                language_tag: n - 1,
            },
            other => DataGroupKind::Unknown(other),
        };

        let group_size = u16::from_be_bytes([data[3], data[4]]) as usize;
        let body_end = 5usize.checked_add(group_size).ok_or(AribError::InvalidLength)?;
        if data.len() < body_end {
            return Err(AribError::InvalidLength);
        }
        let body = &data[5..body_end];

        // Optional trailing CRC-16 check when present.
        if data.len() >= body_end + 2 {
            let expected = u16::from_be_bytes([data[body_end], data[body_end + 1]]);
            let computed = crc16_ccitt(&data[..body_end]);
            if expected != computed {
                return Err(AribError::CrcMismatch);
            }
        }

        self.data_groups_decoded += 1;

        let mut caption = AribCaption {
            kind,
            format_width: self.last_format_width,
            format_height: self.last_format_height,
            ..AribCaption::default()
        };

        match kind {
            DataGroupKind::CaptionManagement => {
                // Skip TMD/OTM/num_languages headers and parse data_unit_loop if present.
                if body.len() >= 2 {
                    let tmd = (body[0] >> 6) & 0x03;
                    let mut pos = 1usize;
                    if tmd == 1 || tmd == 2 {
                        pos += 5;
                    }
                    if pos < body.len() {
                        let num_langs = body[pos] as usize;
                        pos += 1;
                        for _ in 0..num_langs {
                            if pos + 5 > body.len() {
                                break;
                            }
                            let lang_tmd = (body[pos] >> 6) & 0x03;
                            pos += 5;
                            if lang_tmd == 1 || lang_tmd == 2 {
                                pos += 1;
                            }
                        }
                        if pos + 3 <= body.len() {
                            let loop_len = ((body[pos] as usize) << 16)
                                | ((body[pos + 1] as usize) << 8)
                                | (body[pos + 2] as usize);
                            pos += 3;
                            let end = pos.saturating_add(loop_len).min(body.len());
                            self.parse_data_units(&body[pos..end], &mut caption);
                        }
                    }
                }
            }
            DataGroupKind::CaptionStatement { .. } | DataGroupKind::Unknown(_) => {
                if body.len() >= 4 {
                    let tmd = (body[0] >> 6) & 0x03;
                    let mut pos = 1usize;
                    if tmd == 1 || tmd == 2 {
                        pos += 5;
                    }
                    if pos + 3 <= body.len() {
                        let loop_len = ((body[pos] as usize) << 16)
                            | ((body[pos + 1] as usize) << 8)
                            | (body[pos + 2] as usize);
                        pos += 3;
                        let end = pos.saturating_add(loop_len).min(body.len());
                        self.parse_data_units(&body[pos..end], &mut caption);
                    }
                }
            }
        }

        self.last_format_width = caption.format_width;
        self.last_format_height = caption.format_height;
        Ok(caption)
    }

    fn parse_data_units(&self, data: &[u8], caption: &mut AribCaption) {
        let mut pos = 0usize;
        while pos + 5 <= data.len() {
            let unit_sep = data[pos];
            if unit_sep != 0x1F {
                break;
            }
            let unit_param = data[pos + 1];
            let unit_size = ((data[pos + 2] as usize) << 16)
                | ((data[pos + 3] as usize) << 8)
                | (data[pos + 4] as usize);
            pos += 5;
            let end = pos.saturating_add(unit_size).min(data.len());
            if unit_param == 0x20 {
                // Statement body (text + control codes).
                self.parse_statement_body(&data[pos..end], caption);
            }
            pos = end;
        }
    }

    fn parse_statement_body(&self, body: &[u8], caption: &mut AribCaption) {
        let mut fg = ARIB_BASE_PALETTE[7]; // white
        let mut bg = [0, 0, 0, 180]; // semi-transparent black box
        let mut cur_x = caption.display_x;
        let mut cur_y = caption.display_y + 360;
        let char_adv_x: u16 = 24;
        let line_adv_y: u16 = 34;

        let mut i = 0usize;
        while i < body.len() {
            let b = body[i];
            match b {
                // C0 controls
                0x0C => {
                    // CS: Clear Screen
                    caption.glyphs.clear();
                    caption.text.clear();
                    cur_x = caption.display_x;
                    cur_y = caption.display_y + 360;
                    i += 1;
                }
                0x0D => {
                    // APR: Active Position Return
                    cur_x = caption.display_x;
                    cur_y = cur_y.saturating_add(line_adv_y);
                    caption.text.push('\n');
                    i += 1;
                }
                0x0A => {
                    // APD: Active Position Down
                    cur_y = cur_y.saturating_add(line_adv_y);
                    caption.text.push('\n');
                    i += 1;
                }
                0x08 => {
                    // APB: Active Position Back
                    cur_x = cur_x.saturating_sub(char_adv_x);
                    i += 1;
                }
                0x09 => {
                    // APF: Active Position Forward
                    cur_x = cur_x.saturating_add(char_adv_x);
                    i += 1;
                }
                0x1C => {
                    // APS: Active Position Set (row, col)
                    if i + 2 < body.len() {
                        let row = (body[i + 1] & 0x3F) as u16;
                        let col = (body[i + 2] & 0x3F) as u16;
                        cur_x = caption.display_x.saturating_add(col.saturating_mul(char_adv_x));
                        cur_y = caption.display_y.saturating_add(row.saturating_mul(line_adv_y));
                        i += 3;
                    } else {
                        i = body.len();
                    }
                }
                0x1B => {
                    // ESC sequence (ISO 2022 bank switching) - consume safely.
                    i = (i + 3).min(body.len());
                }
                0x20 => {
                    cur_x = cur_x.saturating_add(char_adv_x / 2);
                    caption.text.push(' ');
                    i += 1;
                }
                // C1 color controls (BKF..WHF)
                0x80..=0x87 => {
                    fg = ARIB_BASE_PALETTE[(b - 0x80) as usize];
                    i += 1;
                }
                0x88..=0x8A => {
                    // SSZ / MSZ / NSZ
                    i += 1;
                }
                0x90 => {
                    // COL: Color Control
                    if i + 1 < body.len() {
                        let p = body[i + 1];
                        if (0x40..=0x4F).contains(&p) {
                            fg = ARIB_BASE_PALETTE[(p & 0x07) as usize];
                        } else if (0x50..=0x5F).contains(&p) {
                            bg = ARIB_BASE_PALETTE[(p & 0x07) as usize];
                        }
                        i += 2;
                    } else {
                        i = body.len();
                    }
                }
                0x9B => {
                    // CSI: Control Sequence Introducer (ends at 0x40..=0x7E)
                    let start = i + 1;
                    let mut end = start;
                    while end < body.len() && !(0x40..=0x7E).contains(&body[end]) {
                        end += 1;
                    }
                    if end < body.len() {
                        let final_byte = body[end];
                        let params_str = String::from_utf8_lossy(&body[start..end]);
                        let nums: Vec<u16> = params_str
                            .split(';')
                            .filter_map(|s| s.parse::<u16>().ok())
                            .collect();
                        match final_byte {
                            0x53 => {
                                // SWF: Set Writing Format
                                caption.csi_commands.push(format!("SWF({})", params_str));
                                if let Some(&mode) = nums.first() {
                                    match mode {
                                        5 | 7 => {
                                            caption.format_width = 960;
                                            caption.format_height = 540;
                                        }
                                        9 | 11 => {
                                            caption.format_width = 720;
                                            caption.format_height = 480;
                                        }
                                        _ => {}
                                    }
                                }
                            }
                            0x56 => {
                                // SDF: Set Display Format
                                caption.csi_commands.push(format!("SDF({})", params_str));
                                if nums.len() >= 2 {
                                    caption.display_w = nums[0];
                                    caption.display_h = nums[1];
                                }
                            }
                            0x5F => {
                                // SDP: Set Display Position
                                caption.csi_commands.push(format!("SDP({})", params_str));
                                if nums.len() >= 2 {
                                    caption.display_x = nums[0];
                                    caption.display_y = nums[1];
                                    cur_x = caption.display_x;
                                    cur_y = caption.display_y;
                                }
                            }
                            0x61 => caption.csi_commands.push(format!("SSM({})", params_str)),
                            _ => caption
                                .csi_commands
                                .push(format!("CSI({}{})", params_str, final_byte as char)),
                        }
                        i = end + 1;
                    } else {
                        i = body.len();
                    }
                }
                0x21..=0x7E => {
                    let ch = b as char;
                    caption.glyphs.push(AribGlyph {
                        x: cur_x,
                        y: cur_y,
                        ch,
                        fg_rgba: fg,
                        bg_rgba: bg,
                    });
                    caption.text.push(ch);
                    cur_x = cur_x.saturating_add(char_adv_x);
                    i += 1;
                }
                0xA1..=0xFE => {
                    // 2-byte JIS X 0208 pair: preserve as placeholder glyph for safe rendering.
                    if i + 1 < body.len() {
                        caption.glyphs.push(AribGlyph {
                            x: cur_x,
                            y: cur_y,
                            ch: '□',
                            fg_rgba: fg,
                            bg_rgba: bg,
                        });
                        caption.text.push('□');
                        cur_x = cur_x.saturating_add(char_adv_x);
                        i += 2;
                    } else {
                        i += 1;
                    }
                }
                _ => {
                    i += 1;
                }
            }
        }
    }
}

/// Encodes a synthetic ARIB STD-B24 Caption Statement data group with valid CRC-16-CCITT.
pub fn encode_statement_data_group(language_tag: u8, statement_body: &[u8]) -> Vec<u8> {
    let mut data_unit = Vec::with_capacity(5 + statement_body.len());
    data_unit.push(0x1F); // unit_separator
    data_unit.push(0x20); // statement body
    let sz = statement_body.len();
    data_unit.push(((sz >> 16) & 0xFF) as u8);
    data_unit.push(((sz >> 8) & 0xFF) as u8);
    data_unit.push((sz & 0xFF) as u8);
    data_unit.extend_from_slice(statement_body);

    let mut body = Vec::with_capacity(4 + data_unit.len());
    body.push(0x00); // TMD = 00
    let loop_len = data_unit.len();
    body.push(((loop_len >> 16) & 0xFF) as u8);
    body.push(((loop_len >> 8) & 0xFF) as u8);
    body.push((loop_len & 0xFF) as u8);
    body.extend_from_slice(&data_unit);

    let group_id = 0x01 + (language_tag & 0x07);
    let mut group = Vec::with_capacity(5 + body.len() + 2);
    group.push(group_id << 2);
    group.push(0x00); // group_link_number
    group.push(0x00); // last_group_link_number
    group.extend_from_slice(&(body.len() as u16).to_be_bytes());
    group.extend_from_slice(&body);

    let crc = crc16_ccitt(&group);
    group.extend_from_slice(&crc.to_be_bytes());
    group
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arib_statement_roundtrip_with_csi_and_crc() {
        let mut stmt = Vec::new();
        // CSI 7S (SWF 960x540), CSI 620;480V (SDF), CSI 100;400_ (SDP)
        stmt.extend_from_slice(&[0x9B, b'7', 0x53]);
        stmt.extend_from_slice(&[0x9B, b'6', b'2', b'0', b';', b'4', b'8', b'0', 0x56]);
        stmt.extend_from_slice(&[0x9B, b'1', b'0', b'0', b';', b'4', b'0', b'0', 0x5F]);
        stmt.push(0x83); // Yellow foreground
        stmt.extend_from_slice(b"ARIB STD-B24 LIVE");

        let dg = encode_statement_data_group(0, &stmt);
        let mut dec = AribDecoder::new();
        let cap = dec.parse_data_group(&dg).unwrap();
        assert_eq!(cap.kind, DataGroupKind::CaptionStatement { language_tag: 0 });
        assert_eq!(cap.text, "ARIB STD-B24 LIVE");
        assert_eq!(cap.format_width, 960);
        assert_eq!(cap.format_height, 540);
        assert_eq!(cap.display_x, 100);
        assert_eq!(cap.display_y, 400);
        assert_eq!(cap.csi_commands.len(), 3);

        let img = cap.render_rgba(960, 540);
        assert!(img.pixels.iter().any(|&p| p > 0));
    }

    #[test]
    fn arib_rejects_bad_crc_and_truncated() {
        let mut dg = encode_statement_data_group(0, b"TEST");
        let len = dg.len();
        dg[len - 1] ^= 0xFF;
        let mut dec = AribDecoder::new();
        assert_eq!(dec.parse_data_group(&dg), Err(AribError::CrcMismatch));
        assert_eq!(dec.parse_data_group(&[0, 1, 2]), Err(AribError::Truncated));
    }
}

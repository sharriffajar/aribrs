//! Core pure-Rust engine for `aribrs`.
//! Targets FFmpeg surface: `libavcodec/libzvbi-teletextdec.c, libaribb24.c, libaribcaption.c`.

#![forbid(unsafe_code)]

pub mod arib;
pub mod font;
pub mod hamming;
pub mod teletext;

pub use arib::{
    crc16_ccitt, encode_statement_data_group, AribCaption, AribDecoder, AribError, AribGlyph,
    DataGroupKind, ARIB_BASE_PALETTE,
};
pub use font::{RgbaBuffer, CELL_H, CELL_W};
pub use hamming::{
    ham24_decode, ham24_decode_with_status, ham24_encode, ham8_decode, ham8_decode_pair,
    ham8_decode_with_status, ham8_encode, parity_decode, parity_encode, strip_odd_parity,
    HammingError,
};
pub use teletext::{
    encode_header_packet, encode_row_packet, flags as teletext_flags, TeletextCell,
    TeletextDecoder, TeletextEvent, TeletextPage, TELETEXT_PALETTE, VT_COLS, VT_PACKET_LEN,
    VT_ROWS,
};

/// Crate version string.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// FFmpeg rewrite map node ID.
pub const MAP_ID: &str = "sub-teletext-arib";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn metadata_present() {
        assert!(!VERSION.is_empty());
        assert_eq!(MAP_ID, "sub-teletext-arib");
    }
}

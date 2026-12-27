//! Public safe Rust facade for `aribrs`.

#![forbid(unsafe_code)]

pub use aribrs_core::{
    crc16_ccitt, encode_header_packet, encode_row_packet, encode_statement_data_group,
    ham24_decode, ham24_decode_with_status, ham24_encode, ham8_decode, ham8_decode_pair,
    ham8_decode_with_status, ham8_encode, parity_decode, parity_encode, strip_odd_parity,
    teletext_flags, AribCaption, AribDecoder, AribError, AribGlyph, DataGroupKind, HammingError,
    RgbaBuffer, TeletextCell, TeletextDecoder, TeletextEvent, TeletextPage, ARIB_BASE_PALETTE,
    CELL_H, CELL_W, MAP_ID, TELETEXT_PALETTE, VERSION, VT_COLS, VT_PACKET_LEN, VT_ROWS,
};

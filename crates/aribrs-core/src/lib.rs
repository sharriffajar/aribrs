//! Core pure-Rust engine for `aribrs`.
//! Targets FFmpeg surface: `libavcodec/libzvbi-teletextdec.c, libaribb24.c, libaribcaption.c`.

#![forbid(unsafe_code)]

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

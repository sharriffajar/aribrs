# aribrs Roadmap

Target FFmpeg node: `sub-teletext-arib` (`libavcodec/libzvbi-teletextdec.c, libaribb24.c, libaribcaption.c`).
Goal: Replace legacy C `libzvbi.so.0` and `libaribb24` pointer-heavy packet parsers with a pure-Rust engine.

## Phases

- [x] **Phase 0:** Teletext Hamming 8/4 & 24/18 FEC decoding, odd parity, and page state machine
- [x] **Phase 1:** Level 1.5 character sets, mosaic graphics, and 40x24 RGBA subtitle page rendering
- [x] **Phase 2:** ARIB STD-B24 data group parser, CRC-16-CCITT, C0/C1/CSI controls, and RGBA overlay renderer
- [x] **Phase 3:** Full 268/268 locked `libzvbi.so.0` C ABI export with clean `DT_NEEDED` and hardening tests
- [x] **Release v0.1.0:** Differential FEC/round-trip harness green, zero-dep WASM demo (`web/aribrs_web.wasm`, 103 KB) built, CI workflow added.

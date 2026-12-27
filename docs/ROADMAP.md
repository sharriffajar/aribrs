# aribrs Roadmap

Target FFmpeg node: `sub-teletext-arib` (`libavcodec/libzvbi-teletextdec.c, libaribb24.c, libaribcaption.c`).
Goal: Replace legacy C `libzvbi.so.0` and `libaribb24` pointer-heavy packet parsers with a pure-Rust engine.

## Phases

- [x] **Phase 0:** Teletext Hamming 8/4 & 24/18 FEC decoding, odd parity, and page state machine
- [x] **Phase 1:** Level 1.5 character sets, mosaic graphics, and 40x24 RGBA subtitle page rendering
- [x] **Phase 2:** ARIB STD-B24 data group parser, CRC-16-CCITT, C0/C1/CSI controls, and RGBA overlay renderer
- [x] **Phase 3:** Full 268/268 locked `libzvbi.so.0` C ABI export with clean `DT_NEEDED` and hardening tests
- [x] **Phase 4 (Corpus & Optimization Pass):** Multi-page Teletext carousel (100/101/150/888), burst/random FEC stress (80/80 recovered, 7/7 MRAG bursts rejected), multi-message ARIB corpus, 500-packet fuzz sweep, precomputed Hamming 8/4 LUT (542.54M ops/sec), bitwise Hamming 24/18 (7.01M -> 969.19M ops/sec, ~138x), row-sliced RGBA renderer (13,052 pages/sec), WASM bundle shrunk 103 KB -> 100 KB.
- [x] **Release v0.1.0:** Differential FEC/round-trip harness green, zero-dep WASM demo (`web/aribrs_web.wasm`, 100 KB) built, CI workflow added.

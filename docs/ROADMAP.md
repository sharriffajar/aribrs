# aribrs Roadmap

Target FFmpeg node: `sub-teletext-arib` (`libavcodec/libzvbi-teletextdec.c, libaribb24.c, libaribcaption.c`).
Goal: Legacy C libzvbi.so.0 and libaribb24 pointer-heavy packet parsers.

## Phases

- [ ] **Phase 0:** Teletext Hamming 8/4 & 24/18 FEC decoding and page state machine
- [ ] **Phase 1:** Level 1.5/2.5 character sets, mosaic graphics, and subtitle page rendering
- [ ] **Phase 2:** ARIB STD-B24 data group parser, JIS/DRCS glyphs, and ruby text layout
- [ ] **Phase 3:** Locked libzvbi.so.0 C ABI subset for FFmpeg LD_PRELOAD verification
- [ ] **Release v0.1.0:** Differential parity green, WASM studio demo built, showcase page published on `nvm.web.id/aribrs/`.

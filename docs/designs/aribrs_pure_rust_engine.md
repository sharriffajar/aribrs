# Design: aribrs

## 1. Objective

Pure-Rust DVB Teletext (libzvbi.so.0) and ARIB STD-B24 broadcast caption decoder with safe bounds-checked Hamming/DRCS parsing.

Target surface: `libavcodec/libzvbi-teletextdec.c, libaribb24.c, libaribcaption.c` (FFmpeg map node `sub-teletext-arib`).

## 2. What It Eliminates

Legacy C libzvbi.so.0 and libaribb24 pointer-heavy packet parsers.

## 3. Architecture

4-crate workspace matching NVM Lab drop-in conventions:

1. `aribrs-core`: pure-Rust engine with `#![forbid(unsafe_code)]`.
2. `aribrs`: idiomatic safe Rust facade crate.
3. `aribrs-capi`: quarantined C ABI layer exporting locked `libzvbi.so.0` symbols with `catch_unwind`.
4. `aribrs-diff-test`: differential parity & throughput benchmark runner against system reference binaries/libraries.

## 4. Verification Criteria

- Unit tests green across all crates.
- Zero `unsafe` outside `aribrs-capi`.
- Differential parity verified against system FFmpeg / C library.
- Clean `DT_NEEDED` without unnecessary C++ or OpenMP runtime libraries.

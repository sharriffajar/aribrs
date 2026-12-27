# aribrs

**Pure-Rust Teletext & ISDB-T Captions (libzvbi / ARIB STD-B24)**

Pure-Rust DVB Teletext (`libzvbi.so.0`) and ARIB STD-B24 broadcast caption decoder with safe bounds-checked Hamming FEC and RGBA rendering.

- **FFmpeg Map Target:** `sub-teletext-arib` (`libavcodec/libzvbi-teletextdec.c, libaribb24.c, libaribcaption.c`)
- **Target SONAME:** `libzvbi.so.0` (268/268 locked `vbi_*` symbols exported)
- **Design Doc:** [docs/designs/aribrs_pure_rust_engine.md](docs/designs/aribrs_pure_rust_engine.md)
- **Roadmap:** [docs/ROADMAP.md](docs/ROADMAP.md)
- **Locked ABI Symbols:** [docs/abi_symbols_lock.txt](docs/abi_symbols_lock.txt)
- **License:** Dual-licensed under MIT or Apache-2.0.

## Workspace Structure

- **`crates/aribrs`**: Public facade crate (`#![forbid(unsafe_code)]`).
- **`crates/aribrs-core`**: Pure-Rust core engine (`#![forbid(unsafe_code)]`, zero external crates):
  - **Teletext (ETS 300 706):** Odd parity, Hamming 8/4 & 24/18 FEC decoders/encoders, magazine/packet header parsing, Level 1.5 character/mosaic page state machine, and 40x24 RGBA renderer (320x240).
  - **ARIB STD-B24:** Data group parser (management & statement), CRC-16-CCITT validation, C0/C1/CSI control code handling (`SWF`, `SDF`, `SDP`, `COL`, `APS`), and RGBA overlay renderer.
- **`crates/aribrs-capi`**: C ABI layer (`cdylib` + `rlib`, `SONAME libzvbi.so.0`). Exports all 268 locked `vbi_*` symbols with `catch_unwind` and null-pointer guards. All `unsafe` code is isolated here.
- **`crates/aribrs-diff-test`**: Synthetic Teletext + ARIB STD-B24 round-trip, FEC recovery, and throughput benchmark harness.
- **`crates/aribrs-web`** & **`web/`**: Zero-dependency `wasm32-unknown-unknown` renderer (`web/aribrs_web.wasm`, 103 KB) with obsidian `#070709` browser preview and bit-error injection toggle.

## Verification

```bash
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo build --workspace --release
./target/release/aribrs-diff-test
cargo build -p aribrs-web --target wasm32-unknown-unknown --release
```

### Benchmark & ABI Highlights

- **Exported ABI:** 268/268 locked `vbi_*` symbols (`SONAME libzvbi.so.0`)
- **`DT_NEEDED`:** `libgcc_s.so.1`, `libc.so.6`, `ld-linux-x86-64.so.2` (zero C++ or OpenMP runtime)
- **FEC Recovery:** Odd parity 128/128, Hamming 8/4 single-bit 128/128 & double-bit 448/448, Hamming 24/18 single-bit 144/144
- **Throughput:** 2.82M Teletext packets/sec, 7.01M Hamming 24/18 ops/sec (release)
- **WASM Bundle:** `web/aribrs_web.wasm` (103 KB)

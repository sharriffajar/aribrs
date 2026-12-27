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
  - **Teletext (ETS 300 706):** Precomputed Hamming 8/4 LUT, bitwise-mask Hamming 24/18 FEC, odd parity, magazine/packet header parsing (zero per-packet heap allocation), Level 1.5 character/mosaic page state machine, and row-sliced 40x24 RGBA renderer (320x240).
  - **ARIB STD-B24:** Data group parser (management & statement), CRC-16-CCITT validation, C0/C1/CSI control code handling (`SWF`, `SDF`, `SDP`, `COL`, `APS`, `APR`, `CS`), 2-byte JIS X 0208 pair handling, and RGBA overlay renderer.
- **`crates/aribrs-capi`**: C ABI layer (`cdylib` + `rlib`, `SONAME libzvbi.so.0`). Exports all 268 locked `vbi_*` symbols with `catch_unwind` and null-pointer guards. All `unsafe` code is isolated here.
- **`crates/aribrs-diff-test`**: Multi-page Teletext carousel, FEC burst/random stress, ARIB multi-message corpus, malformed fuzz sweep, and throughput benchmark harness.
- **`crates/aribrs-web`** & **`web/`**: Zero-dependency `wasm32-unknown-unknown` renderer (`web/aribrs_web.wasm`, 100 KB) with obsidian `#070709` browser preview and bit-error injection toggle.

## Verification

```bash
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo build --workspace --release
./target/release/aribrs-diff-test
cargo build -p aribrs-web --target wasm32-unknown-unknown --release
```

### Benchmark & ABI Highlights (Before / After Phase 2-3 Optimization)

- **Exported ABI:** 268/268 locked `vbi_*` symbols (`SONAME libzvbi.so.0`)
- **`DT_NEEDED`:** `libgcc_s.so.1`, `libc.so.6`, `ld-linux-x86-64.so.2` (zero C++ or OpenMP runtime)
- **FEC & Corpus:**
  - Odd parity: 128/128; Hamming 8/4: 128/128 single-bit fixed, 448/448 double-bit detected; Hamming 24/18: 144/144 single-bit fixed
  - Teletext carousel: pages 100 / 101 (double-height) / 150 (mosaic) / 888 (boxed subtitles), 12,644 lit pixels
  - FEC stress: 80/80 single-bit header flips recovered, 7/7 MRAG burst errors rejected, 273 total bits corrected
  - ARIB corpus: 3 data groups (Management + 2 Statements with `SWF`/`SDF`/`SDP`/`COL`/`APS`/`APR`/`CS` + JIS pair), 2,160 lit pixels
  - Fuzz sweep: 500 malformed/truncated packets (0 panics, 500 invalid ARIB groups rejected)
- **Throughput (release):**
  - Hamming 24/18 decode: `7.01M ops/sec` -> **`969.19M ops/sec`** (~138x speedup)
  - Hamming 8/4 decode (256-entry LUT): **`542.54M ops/sec`**
  - Teletext decode: `2.82M packets/sec` -> **`2.86M packets/sec`** (zero per-packet heap allocs)
  - Teletext 40x24 RGBA render: **`13,052 pages/sec`** (2,000 pages in 0.153s)
- **WASM Bundle:** `103 KB` -> **`100 KB`** (`web/aribrs_web.wasm`)

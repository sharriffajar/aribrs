# aribrs

**Pure-Rust Teletext & ISDB-T Captions (libzvbi / ARIB STD-B24)**

Pure-Rust DVB Teletext (libzvbi.so.0) and ARIB STD-B24 broadcast caption decoder with safe bounds-checked Hamming/DRCS parsing.

- **FFmpeg Map Target:** `sub-teletext-arib` (`libavcodec/libzvbi-teletextdec.c, libaribb24.c, libaribcaption.c`)
- **Target SONAME:** `libzvbi.so.0`
- **Design Doc:** [docs/designs/aribrs_pure_rust_engine.md](docs/designs/aribrs_pure_rust_engine.md)
- **Roadmap:** [docs/ROADMAP.md](docs/ROADMAP.md)
- **Locked ABI Symbols:** [docs/abi_symbols_lock.txt](docs/abi_symbols_lock.txt)
- **License:** Dual-licensed under MIT or Apache-2.0.

## Workspace Structure

- **`crates/aribrs`**: Public facade crate (`#![forbid(unsafe_code)]`).
- **`crates/aribrs-core`**: Pure-Rust core engine (`#![forbid(unsafe_code)]`).
- **`crates/aribrs-capi`**: C ABI layer (`cdylib` + `rlib`, target SONAME `libzvbi.so.0`). All `unsafe` code is isolated here with `catch_unwind` and null-pointer guards.
- **`crates/aribrs-diff-test`**: Dev-only differential parity and benchmark harness.

## Quick Check

```bash
cargo test --workspace
```

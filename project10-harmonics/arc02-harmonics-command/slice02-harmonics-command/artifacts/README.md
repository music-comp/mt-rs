# Replaying the harmonics command

The checked command is installed from the staged packages. The binaries are produced by the [Arc01 staged package runner](../../../arc01-frequency-series/slice01-frequency-series/artifacts/README.md) using the stable D2 extraction for both compiler runs. Replace the capitalised paths with absolute paths and select `RUSTUP_TOOLCHAIN=stable` or `RUSTUP_TOOLCHAIN=1.91.0`. Run from this directory. The verifier uses Rust and serde_json. It has its own workspace to keep it independent of the enclosing checkout.

```text
cargo build --locked --offline --target-dir BUILD
BUILD/debug/check-cli MT_OUT/installed/bin/mt
rustc --edition 2021 legacy-check.rs -o BUILD/legacy-check
BUILD/legacy-check BASELINE_MT_OUT MT_OUT
```

The [command probe](check-cli.rs) checks the full default A2 one-row schema, six independently computed multi-row series, alternate references, out-of-range MIDI, written inputs, malformed requests, both human formats and example output. It uses a direct equal-tempered formula as an independent witness. The provider checks exact midpoint arithmetic separately.

The [regression check](legacy-check.rs) uses the released 0.8.0 installation as its first argument and the current consumer as its second. It checks ten commands including OTH help, spelling, MIDI, dyads and graph output. Top-level help intentionally gains `harmonics`. It then exercises the entire library with defaults, no defaults, MIDI, serde and both on the staged workspace. For the stable coverage check run `cargo llvm-cov --workspace --all-features --locked --summary-only --fail-under-lines 90` inside MT_OUT/source using cargo-llvm-cov 0.9.4 with llvm-tools.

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

## Installed examples

Run these with the installed binary under `MT_OUT/installed/bin`. Compare with [A2](A2.txt), [C2](C2.md), [the alternate reference](A4-415.json) and [raw 256 Hz](raw-256.md).

```text
mt harmonics A2 --max-partial 7
mt harmonics C2 --max-partial 16 --format md
mt harmonics A4 --reference-pitch 415 --max-partial 1 --with-midi --format json
mt harmonics --frequency 256 --max-partial 1 --format md
```

The 11th partial above C2 is 48.68 cents flat of F♯5, just 1.32 cents above the halfway point from F5 to F♯5. The 13th is 40.53 cents sharp of G♯5. The Note column gives the nearest name. The signed cents tell a player how far away the actual partial sits. The A4 example shows how a perfect match at the chosen tuning can simultaneously fall a little flat of a conventional MIDI pitch.

## Supplementary verifiers

Sol’s [driver](c-extra.rs) builds a standalone check of the [installed command](c-probe.rs) using the packaged library and a JSON parser configured for correctly rounded binary64 input. Use a fresh replay directory. The coordinator’s [Unix output test](full.rs) passes a full nonblocking socket as stdout and forces a write failure in each format while the other end remains open. It distinguishes a nonzero error response from the established quiet success on broken pipes.

```text
rustc --edition 2021 c-extra.rs -o BUILD/c-extra
BUILD/c-extra MT_OUT /absolute/path/to/c-probe.rs
rustc --edition 2021 full.rs -o BUILD/full
BUILD/full MT_OUT/installed/bin/mt
```

## Project10 composer check

A reference change retunes a written note. It leaves an input in Hz fixed. Luna’s [Rust client](src/bin/composer-check.rs) compares five seven-partial runs against independent formulas. It checks selected and conventional MIDI names, registered octaves, exact ratios, frequencies and signed cents. These ordinary examples are away from ties. Use the periodic grid tests to check exact boundary behaviour.

Build from this directory, using the same locked standalone manifest as the command probe. Substitute absolute paths for BUILD and MT_OUT.

```text
cargo build --locked --offline --bin composer-check --target-dir BUILD
BUILD/debug/composer-check MT_OUT/installed/bin/mt
```

Compare with the [observed output](composer-check.txt). Both compiler installations produced these same lines.

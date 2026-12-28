# M2 library implementation proposal

Source commit `9176363efe190706fe92d929b71e88d0e6ab1f07`, tree `625d6240cf68913c80ea2fd12100cc0e49646877`, parent `bac52872b37f3b979823e1c5de3a61592412b0d3`. Clean local candidate. Provider extraction `d-stable/dist/music-comp-discrete-maths-0.1.0` identifies D2 `a9aa431`; SHA-256 `0a151829f8f7e379aab3e77e82a54deb02dba4f2416867633e88c457dd7a9408`.

## Proposed dispositions

- S1 · Written and raw constructors retain physical meaning. Shared strict parsing preserves the original pitch token, signed octave and checked sound coordinate. Tests include B#3, Cb4, C♭4, C-1, malformed and extreme inputs, A2=103.75 and A3=207.5 at A4=415, and raw 110 unchanged.
- S2 · The unchanged physical series supplies partials and exact ratios. D2 supplies nearest 12-EDO values and signed errors. Independent numerical tests cover A2 partials 3/7, C2 partials 11/13 and raw 256 Hz near C4.
- S3 · Shared checked MIDI conversion and sharp spelling serve the parser, analysis and identify. All 128 names round-trip, with range rejection at -1 and 128. Forced 415 Hz maps to MIDI 68, G♯4, -1.270624748447 cents. Eight MIDI identify cases matched a separately built pinned baseline byte for byte.
- S4 · Public owned records carry the ordered result and schema metadata. Serde skips disabled MIDI and emits null for an unavailable projection. The complete one-row JSON fixture and invalid count, input, reference and overflow cases pass.
- S5 · Stable and 1.91.0 passed fmt, warning-denied Clippy and docs, full library tests with default, MIDI, serde and both features, and workspace all-features tests. Cargo tree and locked metadata were generated with a single D2 path override in the disposable copy. Sol's independent package replay and acceptance remain pending.

## Commands

Explicit toolchains stable and 1.91.0, offline Cargo, isolated parent `.cargo/config.toml` and disposable lockfile:

- `cargo fmt --all -- --check`
- `cargo clippy --locked --workspace --all-targets --all-features -- -D warnings`
- `RUSTDOCFLAGS='-D warnings' cargo doc --locked --workspace --all-features --no-deps`
- `cargo test --locked -p music-comp-mt --no-default-features` with no features, `midi`, and `serde`
- `cargo test --locked --workspace --all-features`
- `cargo metadata --locked --format-version 1` and `cargo tree --locked -i music-comp-discrete-maths`
- Rust probe `luna/identify-check.rs` compared the candidate with a separately built baseline CLI.
- `git diff --check` and staged diff check passed.

## Limits and open items

Written octaves use signed i16 input syntax. Comparison errors propagate if a frequency or grid level cannot be represented. The nested MIDI option distinguishes disabled, unavailable and present. No canonical lockfile, manifest, version, planning or remote changes were made. CLI implementation and independent acceptance remain pending. The compiled scratch targets remain in `luna/build`.

## Local decision · 28 December 2026

S1–S5 accepted at `9176363` following [independent review](cdc-verification.md). See [retrospective](cdc-retrospective.md). The [coordinator client and replay instructions](artifacts/README.md) give independent formula checks for 65,536 rows and all 128 MIDI round trips. Stable 1.101.0 and Rust 1.91.0 each completed 2,655 test executions in 31 suites with the same reviewed D2 extraction. Both the workspace and installed-package metadata identified the selected provider. Extracted consumer packages matched across compilers and each VCS record names `9176363efe190706fe92d929b71e88d0e6ab1f07`. Stable library SHA-256 `fc7d4203ced8ab250570f46d56563c5f62efd6935207cac386f39b0b2b5ad5a2`. This is an intermediate package. Slice02 still has to supply the command, the feature-only CI provider pin and the final staged pair.

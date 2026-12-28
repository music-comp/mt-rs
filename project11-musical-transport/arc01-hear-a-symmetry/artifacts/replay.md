# Arc01 · Package and compatibility record

28 December 2026 · aarch64-apple-darwin · Local verification by the coordinator

The [baseline pair](../../artifacts/uat-0.2.0/pair.md) supplies the extracted discrete-maths archive. Both builds use the same stable 0.2.0 extraction at commit `7d2507691a6cfa6af33d0adceab5d98521df3576`, SHA-256 `160cdd3df75d1ac5d15abd7423286b574124d866375ae324bc078a145d6b3dcd`. Rebuild each consumer from clean, detached copies of `a0a13716a61a310be2a3034e6c497c905abc8948`, tree `618e9364eeaebbcaf42f3a31f2538dc8676d6048`, directly above `f514fb3`. The same five changed files serve both compilers. No manifest or lockfile change.

| Local archive SHA-256 | Stable 1.101.0 | Rust 1.91.0 |
|---|---|---|
| music-comp-mt 0.8.0 | `0fb7a48a43c70a25b4ffbdf14503af71c4e969d49320a76d39f48e649551a828` | `08199cf550976a60bad0dce7c882eb00fb0b1ee4fce22f2ea14ec60f6bc31e51` |
| music-comp-mt-cli 0.8.0 | `5fdee73c643f9dd1231428e892e11ad35e765660472367673c27c3972fb66609` | `6961f39c1561f009be67716fe1c68ddb966498395a27d3ad6f01e92c042896ad` |

The extracted distributions compare identically across compilers. The package runner uses local overrides and a separate extraction, installation and consumer check because the required provider is unpublished. Neither the local mt version nor the packaged CLI is a release candidate for publication under 0.8.0.

## Verification chain

1. Use the [provider Project04 replay](https://github.com/music-comp/discrete-maths/tree/3595204d6c6e4dbb5635799163ed2838e3f5ae2a/project04-acoustics/arc01-multiples-and-ratios/slice01-multiples-and-ratios/artifacts) in consumer mode. Its arguments are a fresh output path, `consumer`, candidate workspace, extracted provider directory and [m-probe.rs](../../../project10-harmonics/arc03-comparison-and-pure-fifths/artifacts/m-probe.rs). Pin the toolchain explicitly. Retain the parent Cargo override outside the workspace.
2. Each pass verified formatting, locked all-target all-feature Clippy and docs with warnings denied. Each passed 1,162 workspace tests with all features in debug and again in release. Additional library runs passed 109 with no defaults, 114 with MIDI and 112 with serde. The external README consumer passed 29 doctests. This gives 2,688 executions per compiler before the additional independent feature matrix and external probes.
3. The public comparison client passed 736 reference rows. Use [Project10’s checkers](../../../project10-harmonics/arc03-comparison-and-pure-fifths/artifacts/) to replay `m-run` with the output directory, `m-check.rs`, `d-oracle.rs` and provider directory. All 128 MIDI round trips, named/raw inputs, JSON, table, Markdown and failure cases passed. Two unused-function warnings belong to the archived external JSON checker. The shipped crates passed warnings-as-errors. Run `examples` on that output to parse `periodic_harmonics` and `pure_fifths` in both profiles.
4. Run `legacy-cli` on the baseline and current installed `mt` paths. All nine fixtures matched, including version, help, scales, chords, OTH identification, export and geodesic distribution. The historical checker prints “Arc02” in its label. Here the baseline is the previous UAT commit `f514fb3`.
5. Run `cargo run --locked --offline --example musical_actions` inside the extracted library. It reports C⟨5⟩, T₀ and I₉, orders [0,7,2,9] and [9,2,7,0], and pairing counts 8, 4 and 6. The separate [quartet client](README.md) returned identical pitch decisions, score bytes and MIDI on both packages. MIDI SHA-256 `c6ccdfddb81824d40cd9cbb9d829f284ceca2ed276e1e56a18d1da194045d5d4`.
6. Compare with the [independent composition review](../cdc-verification.md) and [slice matrix](../slice01-musical-actions/cdc-verification.md). Their external Rust clients do not import the maths library.

## Coverage of the two workspace members

The accepted local measure is **96.80%** with 8,757 lines and 280 missed. The action module has all 252 lines covered. The required workspace threshold stays at 90%. Use Rust 1.101.0 with llvm-tools and cargo-llvm-cov 0.9.4. Run from the UAT workspace.

```console
cargo llvm-cov --workspace --all-features --locked --summary-only --fail-under-lines 90 --ignore-filename-regex 'music-comp-discrete-maths-0[.]2[.]0/'
```

This is a local UAT adjustment. The unmodified coverage command counted the unpacked path dependency as workspace source. The installed 0.6.21 also missed test executables in Cargo’s build directory. The initial 74.18% became 85.78% when restricting the old tool to workspace files. Replaying with 0.9.4 and still including the path dependency measured 85.18%. A clean run with the dependency excluded passed as above. No workspace source or threshold was changed.

[coverage.rs](coverage.rs) independently supplies the 15 executed test binaries and `mt` to LLVM. It checks both source directories directly including embedded test sources that cargo-llvm-cov omits by default. This gives 96.87% on 8,942 lines with the same 280 missed. To reproduce that diagnostic with the original tool, capture both streams of its run with Cargo’s normal progress format and no colour. Compile the checker with `rustc --edition 2024 coverage.rs`. From the workspace pass it the captured log, the absolute `llvm-cov-target` directory holding `workspace.profdata` and the absolute toolchain `llvm-cov` path. Recheck the stock coverage job once the provider resolves from the registry.

## Independent client replay

The [arc output](composition.txt) comes from the final independent client, with catalogue membership derived directly from entered orders. Its original binary uses Rust 2021. The [slice output](../slice01-musical-actions/artifacts/oracle.txt) comes from a separate arithmetic reference and comparison.

Build [composition.rs](composition.rs) as the main file of a fresh Rust 2024 client in the same UAT parent. Use the single mt dependency shown in the [study](README.md) and the extracted library. Run it in debug and in release with `--features music-comp-mt/midi,music-comp-mt/serde`. For the [slice oracle](../slice01-musical-actions/artifacts/oracle.rs), copy that file to `src/main.rs` in a separate Rust 2021 client alongside [direct.rs](../slice01-musical-actions/artifacts/direct.rs) as `src/direct.rs`. Use the same dependency. The standalone arithmetic reference also runs with `rustc --edition 2021 direct.rs`.

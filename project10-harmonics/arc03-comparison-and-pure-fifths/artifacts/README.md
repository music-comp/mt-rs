# Reproducing the paired review

Check out the exact commits in the [close](../closing-report.md) in two clean source clones. Use a third directory with no Cargo configuration in its ancestry. Set an isolated Cargo home with cached dependencies, offline mode and an explicit compiler for each run. Keep a separate tree per compiler. Stable here means 1.101.0 and the floor is 1.91.0.

Build the [Arc01 Rust runner](../../arc01-frequency-series/slice01-frequency-series/artifacts/README.md). Use the D3 client in Project04 `arc03-explicit-periodic-grids/artifacts/d-probe.rs` and the [M3 client](m-probe.rs) here. Use absolute paths for capitalised terms. Name the four fresh output directories `d-stable-final`, `d-msrv-final`, `m-stable` and `m-msrv` below GATE_ROOT. Capture each run’s stdout and stderr in a sibling file named for its output directory with `.log` appended. Both mt-rs clients need the very same stable extraction.

```text
replay DM_OUT provider DM_SOURCE D_PROBE
replay MT_OUT consumer MT_SOURCE GATE_ROOT/d-stable-final/dist/music-comp-discrete-maths-0.1.0 m-probe.rs
rustc --edition 2024 m-run.rs -o BUILD/m-run
BUILD/m-run MT_OUT m-check.rs d-oracle.rs GATE_ROOT/d-stable-final/dist/music-comp-discrete-maths-0.1.0
rustc --edition 2024 legacy-cli.rs -o BUILD/legacy-cli
BUILD/legacy-cli M2_OUT/installed/bin/mt MT_OUT/installed/bin/mt
```

The [driver](m-run.rs) combines [the JSON and renderer checker](m-check.rs) with [the independent pitch oracle](d-oracle.rs) in an external Cargo client. The checker retains its Arc02 origins, including names in the output. Its JSON parser supports float round trips. The [command comparison](legacy-cli.rs) uses the installed Arc02 binary from the same compiler. Preserve the executable name `mt` so generated help messages remain comparable.

For the [package audit](audit.rs), copy that Rust file into `GATE_ROOT/m-stable/independent-json/src/bin/audit.rs` after running the driver. Run from the generated `independent-json` crate with the stable compiler selected. Supply the full commit IDs from the close.

```text
cargo run --locked --offline --bin audit -- GATE_ROOT D3_SHA M3_SHA
```

This checks resolved packages, archive identities and contents, VCS metadata, reverse dependencies and test counts. It expects the recorded crate versions and a local `shasum` command. See the [slice guide](../slice01-comparison/artifacts/README.md) for the packaged musical examples, feature checks and additional CLI comparisons.

Compile the [packaged example reader](examples.rs) separately. It runs both examples from the extracted library with `--locked` in debug and release and checks numerical output at printed precision. The first review script incorrectly expected an extra comma before the parenthesised residual. The corrected reader splits the label from the residual within field two. The packages were unchanged.

```text
rustc --edition 2024 examples.rs -o BUILD/examples
BUILD/examples MT_OUT
```

The separate historical audit belongs to DA09. See `project04-acoustics/arc03-explicit-periodic-grids/artifacts/README.md` on the discrete-maths planning branch.

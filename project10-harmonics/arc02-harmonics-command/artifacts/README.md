# Reproducing the independent comparison

Use the clean commits and stable D2 digest in the [close](../closing-report.md). Follow the [staged package instructions](../../arc01-frequency-series/slice01-frequency-series/artifacts/README.md) with the fresh provider client from Project04 Arc02 and the [consumer client](m-probe.rs) here. Both compiler runs use the same unpacked stable provider. Keep separate output roots for each compiler and set `RUSTUP_TOOLCHAIN` explicitly. The paired review used Rust 1.101.0 and 1.91.0.

For each consumer root run these commands from this directory with absolute paths in place of the capitals. Use fresh consumer roots. The first driver creates its own scratch client under that root. The second compares the staged binary against the accepted Arc01 binary. The release comparison is separately exercised in the [command slice](../slice02-harmonics-command/artifacts/README.md).

```text
rustc --edition 2021 m-run.rs -o BUILD/m-run
BUILD/m-run MT_OUT m-check.rs d-oracle.rs DM_STABLE_OUT/dist/music-comp-discrete-maths-0.1.0
rustc --edition 2021 legacy-cli.rs -o BUILD/legacy-cli
BUILD/legacy-cli ARC01_OUT/installed/bin/mt MT_OUT/installed/bin/mt
```

The [driver](m-run.rs) combines [the checker](m-check.rs) and [the independent search](d-oracle.rs) in a standalone client, which depends on the packaged library and a round-trip JSON parser. Use the driver to assemble them, since the checker contains an include marker for the scratch layout. The [prior command comparison](legacy-cli.rs) checks the intentional help addition separately.

Keep the name `mt` on both binaries for the help test. Clap uses the executable filename in usage messages. Renaming one file to `arc01-mt` caused a real usage-text difference in the first comparison. Repeating with the normal name retained the original help content except for the expected command entry and spacing.

For the [package audit](audit.rs), name the output directories `d-stable-final`, `d-msrv-final`, `m-stable` and `m-msrv` under the same absolute `GATE_ROOT`. Capture the consumer runner stdout and stderr in `m-stable.log` and `m-msrv.log` beside those directories. After running the first driver above, place `audit.rs` at `GATE_ROOT/m-stable/independent-json/src/bin/audit.rs` and run the following from the generated `independent-json` crate with stable selected.

```text
cargo run --locked --offline --bin audit -- GATE_ROOT
```

This audit checks the actual resolved paths, compressed archive identities, extracted package contents, VCS records and the number of test executions. It assumes the recorded versions and the local `shasum` command.

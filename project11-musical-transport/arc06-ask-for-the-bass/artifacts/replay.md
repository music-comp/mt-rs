# Arc06 · Local package verification

28 December 2026 · aarch64-apple-darwin · [Arc](../arc-plan.md) · [Study](README.md) · [Independent review](../cdc-verification.md)

## Tested pair

The local mt-rs UAT commit is `67ef6005697dac0a4a5a9799bc1169a7cf3ac3cc`, tree `69c8cb774ca293674e3745f7695ed6bc7e27750d`, following `5bdc38433090e2375f3b4682b96a2e8eb004b6fe`. The [UAT setup](../../artifacts/uat-0.2.0/pair.md) supplies discrete-maths `7d2507691a6cfa6af33d0adceab5d98521df3576`, archive SHA-256 `160cdd3df75d1ac5d15abd7423286b574124d866375ae324bc078a145d6b3dcd`. The external parent Cargo override selects one local provider. The manifests still carry mt 0.8.0 and require discrete-maths 0.2.0. These hashes identify local rehearsal files.

| SHA-256 | Stable 1.101.0 | Rust 1.91.0 |
|---|---|---|
| mt library | `4ed897d41a263a9d6393140f742e536c46df9e5de537ae374c92fa94b42e2b74` | `93ff3d852c10cea8458859759e4da6941c78fb911fb1b4ce0a6c360c91e562a2` |
| mt CLI | `d176b89538a1919793b1e5d64ca153f93a1d208793adece6b47f496272f4b84d` | `e296f4928bc865ea9aa4fcd087482b58683e803efbdf9636755ef7234555ae85` |

Both compilers’ tested trees matched, 202 files in the library and 12 in the CLI. The [slice inspection](../slice01-bounded-routes/artifacts/package-inspection.txt) accounts for the 196 shipped library sources, tests and example files, including `examples/four_returns/walk.txt`, plus the README and manifests. The [archive audit](provenance.txt) distinguishes the raw CLI lockfiles from the copies used after applying the local library override. Each raw lockfile names the corresponding library archive’s checksum. Local resolution removes that registry source and checksum from the temporary working lockfile.

## Rehearsal

Use [Arc01’s chain](../../arc01-hear-a-symmetry/artifacts/replay.md#verification-chain) in clean detached copies with separate compiler targets and the installed Arc05 binaries for CLI parity. Package the consumer and CLI, extract, resolve the staged provider and local library, inspect metadata and the inverse dependency tree, run locked offline tests and install the CLI. Run `cargo run --offline --locked --example borrowed_step -- --midi study.mid` from each extracted library and repeat without the MIDI arguments for `musical_actions`, `registered_motion`, `voicing_space`, `harmonic_connection` and `harmonic_return`.

| Check | Result per compiler |
|---|---|
| Workspace | Formatting, all-feature all-target Clippy and docs with warnings denied |
| All features | 1,183 passing executions each in debug and release |
| Library subsets | 109 without defaults, 114 MIDI, 112 serde |
| External README client | 34 doctests, giving 2,735 total rehearsal executions before the probes |
| Installed CLI | All nine comparisons with Arc05 passed. The original checker retains its Arc02 label. |
| Acoustics | 736 comparison rows, 128 MIDI round trips, named and raw input, JSON, table, Markdown, errors and the harmonics examples |

The archived Project10 external checker retains its two unused-function warnings. The separate [independent matrix](../slice01-bounded-routes/artifacts/matrix.txt) exercises each profile and feature combination. There is overlap with the rehearsal. Totals count executions across configurations.

The [Arc01 coverage setup](../../arc01-hear-a-symmetry/artifacts/replay.md#coverage-of-the-two-workspace-members) with cargo-llvm-cov 0.9.4 returned 96.70% line coverage for the two workspace members, 9,766 lines with 322 missed. The expanded `oth/harmonic_connection.rs` returned 95.48%, 442 lines with 20 missed. The staged provider path alone is excluded. Recheck the stock job after registry adoption. This arc includes no hosted CI, registry check or publication.

## Independent clients

Create a Rust 2024 crate inside the [UAT parent](../../artifacts/uat-0.2.0/pair.md) with a sole dependency on `music-comp-mt` pointing to the extracted library. Copy [main.rs](../slice01-bounded-routes/artifacts/main.rs) and [oracle.rs](../slice01-bounded-routes/artifacts/oracle.rs) together to `src/bin/audit/`. Copy [main.rs](composition/main.rs), [checks.rs](composition/checks.rs) and the [historical input](composition/four_returns_walk.txt) to `src/bin/composition/`.

```console
cargo run --offline --release --bin audit
cargo run --offline --release --bin composition
```

The coordinator replayed the formatted archived clients on the stable extraction. Their [slice results](../slice01-bounded-routes/artifacts/oracle.txt) and [six-arc results](composition.txt) each match both original package runs. The fresh verifier’s discovery threshold belongs to its particular sampled problem and catalogue order.

## Scores

Follow the [reproduction steps](README.md#reproduce-the-checks-and-previews). Save the example’s standard output as `example.txt`. To cross-check the printed walks and times against the historical file and independently reconstructed schedule, use the [transcript checker](compare.rs).

```console
rustc --edition 2024 compare.rs
./compare example.txt performance.txt four_returns/walk.txt
```

Both searches happened to select the historical sequence, as the [observations](comparison.txt) show. The clients use the reference fixture for the composed phrases so that another equal-length choice remains valid. The independent programs use only Rust, with midly for MIDI. Their outputs matched across the two compilers, including both scores and rendered previews. Floating-point rendering can differ across hosts.

| Score | MIDI SHA-256 | WAV SHA-256 |
|---|---|---|
| The Borrowed Step | `61661c001019ed6d769c624c8ed107f1a955bed70a29cb77becc10d3449d2803` | `0bacf5cf667a56d64dedb8dc1c6061147e10118e7f6b332d675778ccdeda110d` |
| Mirror pair | `2b544bf29c2a4c709b10e3cef3cee141834d26103cbae003cbb893f27d527ecf` | `a3f5d6c976e495120d059672d97f51ae99788a0eb0d3b0c9b3092f5db2f8c3ae` |

## Sensitivity of the score check

The coordinator ran three [negative controls](negative.rs) on temporary copies of the new score. They changed the oboe pitch at the borrowing, delayed the shared change by one tick while keeping the next onset fixed, and advanced the final cutoff by one tick. [All three were rejected](negative.txt). The original files remained intact.

To repeat, place `negative.rs` under `src/bin/` in the performance crate. Use a scratch working directory for the three generated files. With the input paths from the listening guide, run the commands below from the crate root in that scratch directory.

```console
cargo build --offline --release --bin performance
cargo run --offline --release --bin negative -- four_returns/walk.txt four_returns/Four-returns.mid The-Borrowed-Step.mid target/release/performance
```

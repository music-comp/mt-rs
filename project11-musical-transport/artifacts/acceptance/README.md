# Project11 · Repeating the local acceptance checks

29 December 2026 · aarch64-apple-darwin · [Assignments](assignment.md) · [Decision record](../../closing-report.md) · [CDC review](../../cdc-verification.md)

## Run the music from the new branch

From the local mt-rs root on `release/0.9.x` at `67ef6005697dac0a4a5a9799bc1169a7cf3ac3cc`, these commands use the existing UAT directory for this invocation only. The [reconstruction instructions](../uat-0.2.0/pair.md) and `docs/discrete-maths-development.md` in the source tree describe how to rebuild the staged input on another machine.

```console
cargo --config .worktrees/uat-discrete-maths-0.2.0/.cargo/config.toml tree --offline --locked -i music-comp-discrete-maths
cargo --config .worktrees/uat-discrete-maths-0.2.0/.cargo/config.toml run --offline --locked -p music-comp-mt --example borrowed_step -- --midi /tmp/project11.mid
```

The coordinator ran both commands, directing the MIDI to fresh scratch space. The tree showed one provider, then mt, then its CLI. The MIDI matched both extracted-package runs. No project or global Cargo configuration was installed. Offline replay assumes the dependencies are cached.

## Package identity

The local release branch and the tested UAT commit have tree `69c8cb774ca293674e3745f7695ed6bc7e27750d`. A live read of GitHub's `music-comp/discrete-maths` branch `release/0.2.x` matched the local revision and staged VCS record at `7d2507691a6cfa6af33d0adceab5d98521df3576`. The provider archive SHA-256 was `160cdd3df75d1ac5d15abd7423286b574124d866375ae324bc078a145d6b3dcd`. Its ancestry includes `7b48ba9f`. Both mt manifests retain 0.8.0 as a development placeholder. These results apply to the pins above, independently of the versions printed on installed binaries.

| Rehearsal archive SHA-256 | Stable 1.101.0 | Minimum 1.91.0 |
|---|---|---|
| mt | `4ed897d41a263a9d6393140f742e536c46df9e5de537ae374c92fa94b42e2b74` | `93ff3d852c10cea8458859759e4da6941c78fb911fb1b4ce0a6c360c91e562a2` |
| mt CLI | `d176b89538a1919793b1e5d64ca153f93a1d208793adece6b47f496272f4b84d` | `e296f4928bc865ea9aa4fcd087482b58683e803efbdf9636755ef7234555ae85` |

All four match the [prior UAT rehearsal](../../arc06-ask-for-the-bass/artifacts/replay.md). Different Cargo versions can produce different archive bytes. Both runs used the same staged provider. The temporary CLI lockfile loses the library’s registry source and checksum when the local library override takes effect. Preserve the raw archives for comparison.

## Package and compatibility checks

Follow the [verification chain](../../arc01-hear-a-symmetry/artifacts/replay.md#verification-chain) using separate fresh output directories and targets for each compiler. Use the merged workspace as the consumer, with the parent Cargo override outside it. The [Project10 tools](../../../project10-harmonics/arc03-comparison-and-pure-fifths/artifacts/) supply the probes and installed CLI checker. Run each of `musical_actions`, `registered_motion`, `voicing_space`, `harmonic_connection`, `harmonic_return` and `borrowed_step` with `cargo run --offline --locked --example NAME` in the extracted library.

| Check per compiler | Result |
|---|---|
| Workspace all features | 1,183 passes in debug and 1,183 in release |
| Library unit tests (`--lib`) | 109 without defaults, 114 with MIDI and 112 with serde |
| README external client | 34 doctests. The package rehearsal totals 2,735 executions per compiler, including repeats across profiles and features. |
| Harmonics compatibility | 736 independent comparison rows, 128 MIDI round trips, physical inputs, JSON, table, Markdown and errors. Two unused-function warnings in the historical external JSON checker. |
| Installed CLI | Nine cases matched on status, stdout and stderr against the prior Arc06 install. The coordinator repeated all nine against the accepted Project10 installations at `6f99e5e0` on both compilers. See [case sizes](cli.txt). The verifier retains its historical Arc02 label. |

The separate workspace matrix overlaps this rehearsal. Avoid adding those totals as a count of distinct tests. Stable `cargo llvm-cov` 0.9.4 on a fresh Git archive of the merged source reported **96.70%** workspace lines covered, 322 missed of 9,766. The only path exclusion is the externally staged dependency. Use the same parent override and run from the extracted workspace.

```console
cargo llvm-cov --workspace --all-features --locked --summary-only --fail-under-lines 90 --ignore-filename-regex 'music-comp-discrete-maths-0[.]2[.]0/'
```

## Independent musical checks

Follow the [Rust replay and listening guide](../../arc06-ask-for-the-bass/artifacts/README.md#reproduce-the-checks-and-previews) with the provider’s `examples/four_returns` fixtures and freshly generated consumer MIDI. Repeat the [three negative controls](../../arc06-ask-for-the-bass/artifacts/replay.md#sensitivity-of-the-score-check). Both compiler runs agreed byte for byte on the scores, decoded reports and rendered previews. Checks on the live checkout also reproduced the study MIDI.

| Music | Recorded result |
|---|---|
| Original *Four Returns* | All 49 ordered tuples match. Bass C3–D3–G3–A3–C4, 52 attacks, 52 paired releases, cutoff tick 32,640. |
| *The Borrowed Step* | 40 stops, 52 attacks and 52 paired releases. Cutoff tick 24,960. The three bass arrivals are C3, D3, D3. Only phrase two changes all four players together. |
| Error sensitivity | The decoder rejected an altered oboe note, a one-tick onset delay and a one-tick early release. |
| Route count | 30,988 shortest successor walks through 16 middle tuples, 15,494 distinct mirror pairs. No fixed route. |

The [performance reports and hashes](../../arc06-ask-for-the-bass/artifacts/replay.md) remain valid. The independent score check uses the original reference and physical voice motion. These tests establish event and rendering fidelity. They cannot establish what a listener hears as a resolution.

## Repeat the independent clients

[Sol’s client](journey.rs) uses the public mt API and has no score input. Run it in a fresh Rust binary crate with `music-comp-mt` as its only dependency, set to the absolute unpacked library path. Use the external Cargo configuration above. The [journey output](journey.txt) includes the two midpoint arrivals, the bass walk and the distinct distances for finite and registered goals.

[Luna’s setup](setup.rs) copies the six slice oracles and six composition clients from this planning tree. It replaces one machine-specific Arc04 walk filename in the temporary copy and [the runner](run.rs) supplies the catalogue argument. An initial invocation omitted that argument. The corrected full run passed with exact output on both compilers. The coordinator checked the catalogue and walk against provider fixtures and independently rebuilt all 13 clients together on stable. [All twelve archived outputs matched](replay.txt).

Use fresh, absolute paths in place of the capitals. PLAN is this Project11 directory. FIXTURES is `examples/four_returns` in the provider. LIBRARY is the extracted mt crate. Place SCRATCH below the external Cargo configuration. From this artifacts directory run

```console
rustc --edition 2024 setup.rs -o SCRATCH/setup
rustc --edition 2024 run.rs -o SCRATCH/run
SCRATCH/setup SCRATCH PLAN FIXTURES LIBRARY
cp journey.rs SCRATCH/client/src/bin/journey.rs
```

From `SCRATCH/client` with the default target directory run

```console
cargo +stable build --offline --release --bins
cargo +stable run --offline --locked --release --bin journey
SCRATCH/run SCRATCH SCRATCH/client/target stable
```

Repeat in a fresh directory with the second library, `+1.91.0` and output label `msrv`. If using an explicit Cargo target directory, give its path to the runner. Each program must exit successfully and exactly match its recorded stdout.

## Workspace matrix and archive audit

The [independent verifier’s results](matrix.txt) cover 22,540 test and doctest executions across the matrix. The verifier used a fresh Git archive of the merged tree, offline dependency resolution and a separate target directory per compiler. Run `cargo fmt --all -- --check`. Run `cargo test --locked` in debug and release for workspace defaults, workspace all features, and library-only no defaults, MIDI alone and serde alone. Run `cargo clippy --locked --all-targets` with warnings denied in those configurations and library all features. Deny rustdoc warnings for `cargo doc --workspace --no-deps --all-features --locked` and run the six examples. A supplemental check initially treated ordinary Cargo build targets as dependency paths. Restricting the path check to dependency declarations cleared that verifier error. The [archive comparison](provenance.txt) covers both package inputs, checked files, metadata, inverse dependency trees and original CLI lockfiles. The [stable](../../arc06-ask-for-the-bass/artifacts/stable-cli-lock-override.diff) and [minimum](../../arc06-ask-for-the-bass/artifacts/msrv-cli-lock-override.diff) compiler lockfile changes match Arc06.

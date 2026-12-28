# Arc02 close · The harmonics command

28 December 2026 · Local acceptance following [independent composition](cdc-verification.md). [Plan](arc-plan.md) · [Ledger](ledger.md) · [Retrospective](cdc-retrospective.md)

## Musical result

One ordered result feeds every renderer. The fundamental is partial 1 and the requested maximum is inclusive. Named A2 normally starts at 110 Hz, while at A4 = 415 it starts at 103.75 Hz. Raw 110 Hz stays fixed in either tuning. The third partial of the default A2 is 330 Hz, 1.96 cents sharp of E4. Its seventh is 770 Hz, 31.17 cents flat of G5. Filtering for MIDI range would have lost physical rows.

- [Slice01](slice01-comparison-and-midi/closing-report.md) at `9176363` introduced the musical comparison, shared registration, checked MIDI naming and optional serde representation. Its [independent review](slice01-comparison-and-midi/cdc-verification.md) covered four isolated feature combinations. All 128 registered MIDI names round-trip. The coordinator checked 65,536 consecutive physical and comparison rows against independent calculations.
- [Slice02](slice02-harmonics-command/closing-report.md) added command parsing, the three renderers, help, Quick Start and a pinned development recipe. Its [independent review](slice02-harmonics-command/cdc-verification.md) covers S1–S5. The command delegates once to the library. It neither derives pitches nor decides when to include MIDI.

## Composition evidence

- **A1** · Named and raw inputs agree at default A2. At 415 Hz, the selected A4 is exact while the independent conventional MIDI projection is G♯4, number 68, approximately −1.270625 cents. The [paired public client](artifacts/m-probe.rs) exercises comparison against the staged provider.
- **A2** · The [installed command checks and samples](slice02-harmonics-command/artifacts/README.md) cover table and Markdown layout, JSON v1, sign after rounding, signed register, Unicode, disabled and unavailable MIDI, malformed input, overflow, failed streams and broken pipes. Across six series the coordinator checked 12,288 JSON rows per compiler with direct 12-EDO calculations. The separate composition review ([reproduction guide](artifacts/README.md)) compared the installed representations to the model and checked independent pitch selections.
- **A3** · The development guide reproduced the pinned package and A2 table from a new pair of local clones. See the identities below. The command selected the staged mt-rs library, with one D2 provider in both metadata checks.
- **A4** · Stable 1.101.0 and Rust 1.91.0 passed formatting, Clippy and documentation with warnings denied, debug and release workspaces, README tests and the five library configurations. Ten established CLI fixtures including OTH identification, graph queries and export matched the released 0.8.0 binary byte for byte on each compiler. The package runner recorded 2,667 test executions in 33 suites per compiler before the full feature matrix. Stable workspace line coverage reached 96.83% against the 90% gate. A separate x86-64 rehearsal used the local Git copy of the provider at the same revision. It passed all 1,152 all-feature workspace executions and the command probe.

## Candidates and provenance

| Component | Branch | Commit | Tree |
|---|---|---|---|
| D2 · music-comp-discrete-maths 0.1.0 | `feature/acoustics` | `a9aa43126ba695fe7c2289e331c64f2a5840ec24` | `f706cf7a7ba8cec8add260b3ec794960b10f74a1` |
| M2 · music-comp-mt and music-comp-mt-cli 0.8.0 | `feature/harmonics` | `04e9fb758e9647a7d16e7024752ee60ddb503359` | `4638ae44a7f1f9c7077733bee95d4a70a31bb1f1` |

Both consumer builds use the **same extracted stable D2 archive**. The coordinator’s fresh clone of the provider also reproduced that archive byte for byte. The independently packaged 1.91.0 copies have different archive digests and matching extracted files. Each package’s VCS record identifies the owning commit.

| SHA-256 | Rust 1.101.0 | Rust 1.91.0 |
|---|---|---|
| discrete-maths | `0a151829f8f7e379aab3e77e82a54deb02dba4f2416867633e88c457dd7a9408` | `c8fb3dd0e9ad57fd3d649495de5f4f0246d0f33c1d4ed37439960bd57f70ffa6` |
| mt | `3be6d089274089c4322f7f7f7659fc26af4b431fd3973c2b0d3859c94f6421ba` | `31e5e840874c1eb959289e657bd413f2b6c860e2d0283366b72d5248997aa80d` |
| mt-cli | `8d8e07feb244cf4eead2cc6fecbcc70bdf6f8e4d81d0b604e6ed377284bd7238` | `82e3e0d108f5271e9376ffead6f1d5475997b6a0cfb65817238e3c3d7d286500` |

The Cargo override and lockfile refresh were confined to disposable workspaces. The package runner used `cargo package --allow-dirty --no-verify` for the staged consumer, checked source and README contents, then built the extracted packages for external Rust clients and installed command tests. Locked metadata and dependency trees for the workspace and staged installation identified one selected provider. Release versions, canonical lockfiles and the registry dependency are unchanged. Only the CLI now explicitly enables the library’s existing MIDI feature alongside serde. The feature-only CI file points to D2 for a future provider-first push. The released registry crate lacks the new operations.

## Scope and carry-forward

The Arc01 pushes and feature CI setup preceded this work. [Provider CI](https://github.com/music-comp/discrete-maths/actions/runs/52332336715) passed at `a5abb64`. [Consumer CI](https://github.com/music-comp/mt-rs/actions/runs/52334623385) at `bac5287` passed Linux, Rust 1.91.0, Windows, lint, documentation and coverage. The [original Intel job](https://github.com/music-comp/mt-rs/actions/runs/52332445980) could not acquire a runner. The feature-only fallback tests both Apple Silicon and x86-64 on macOS 26. Duncan authorised local progress while the hosted Mac job was retried. GitHub cancelled all three macOS 26 attempts before assignment, citing hosted runner capacity. The [last job](https://github.com/music-comp/mt-rs/actions/runs/52334623385/job/161881855501) never ran. The consumer workflow is red. Retry on the same push when capacity returns.

The coordinator separately ran all five suites on that exact pushed consumer commit locally for both architectures, using the feature CI provider pin. On each architecture the all-features workspace passed 1,137 tests, default library 1,041, MIDI 1,047, serde 1,063 and combined 1,069. This evidence covers the pushed Arc01 code. Planning has no CI. The pushed planning baselines `be9ee6f` and `2258d9d` were subsequently advanced by independent planning work. The Arc02 commits remain local.

Project10 remains open. M3’s replaceable comparison and the pure-fifths example are outstanding, followed by independent project acceptance at the harmonics checkpoint. Keep the project ledger open for the final pair. Neither Arc02 feature tip was pushed. No release branch, version, tag or publication changed.

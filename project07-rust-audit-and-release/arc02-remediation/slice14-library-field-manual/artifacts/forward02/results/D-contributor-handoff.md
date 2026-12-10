# D — Portable contributor handoff

The task used the supplied raw source at `/private/tmp/mt-rs-slice14-forward-02/repo`. It has no Git metadata and is a local 0.7.0 candidate, not a verified publication or an ordinary clone with history. Product and supplied parent bytes remain unchanged. The runnable optional-feature consumer is beneath the separate fixture at:

`/private/tmp/mt-rs-slice14-forward-02/results/provided-parent-workspace/scratch/feature-consumer`

## Find the public owner before changing an API

`crates/mt/src/lib.rs` exposes 14 public modules. The following paths are relative to the source root; each topic's guide supplies finer source and test anchors. The table maps maintenance owners, not tests executed by this exercise.

| Public module | Implementation owners under `crates/mt/src` | Public tests under `crates/mt/tests` |
| --- | --- | --- |
| note | `note/mod.rs`, `pitch.rs`, `pitch_symbol.rs`, `key_signature.rs` | `note/test_note.rs`, `test_pitch.rs`, `test_notes_trait.rs`, spelling/key-signature tests |
| interval | `interval/mod.rs`, `errors.rs` | `interval/test_between.rs`, `test_compound.rs`, `test_interval.rs` |
| chord | `chord/mod.rs`, `quality.rs`, `number.rs`, `errors.rs` | `chord/test_chord.rs`, `test_enharmonics.rs`, `test_identify.rs`, `test_regex.rs` |
| scale | `scale/mod.rs`, `mode.rs`, `scale_type.rs`, `errors.rs` | `scale/test_scale.rs`, `test_identify.rs`, `test_regex.rs`, additional/exotic scales |
| harmony | `harmony/diatonic.rs`, `common_tones.rs`, `compatibility.rs`, `pivot.rs` | `harmony/test_diatonic.rs`, `test_common_tones.rs`, `test_compatibility.rs`, `test_pivot.rs` |
| analysis | `analysis/roman.rs`, `secondary.rs` | `analysis/test_roman.rs`, `test_secondary.rs` |
| neo_riemannian | `neo_riemannian/mod.rs` | `neo_riemannian/test_nr.rs` |
| quintal | `quintal/types.rs`, `stack.rs`, `constructors.rs`, `fiber.rs`, `base_space.rs`, `distance.rs`, `geodesics.rs`, `modes.rs`, `orbit.rs`, other topical owners | `quintal/test_stack_contract.rs`, root/type/fiber/mode/orbit/distance/geodesic/centrality tests |
| quartal | `quartal/mod.rs`, `types.rs`, `constructors.rs`, `conversion.rs`, `voicing.rs`, topical views | `quartal/test_root_constructors.rs`, `test_quartal_quintal_identity.rs`, other quartal suites |
| set_class | `set_class/mod.rs`, `forte.rs` | `set_class/test_set_class.rs`, `normal_order_expected.json` |
| voice_leading | `voice_leading/mod.rs`, `min_l1.rs` | `voice_leading/test_voice_leading.rs`, `test_min_l1.rs` |
| harmonize | `harmonize/mod.rs`, `canonicalize.rs`, `candidates.rs`, `viterbi.rs`, `functional.rs` | `harmonize/test_harmonize.rs` |
| figured_bass | `figured_bass/mod.rs` | `figured_bass/test_figured_bass.rs` |
| counterpoint | `counterpoint/mod.rs` | `counterpoint/test_counterpoint.rs` |

`tests/tests.rs` wires topic directories into one integration binary. A topic file is not a separate `--test` target. `tests/coverage.rs` is a distinct integration target. Private helpers also have inline tests. CLI parsing/output/errors live in `crates/mt-cli/src/cli.rs` and `main.rs`, with `crates/mt-cli/tests/cli_tests.rs` plus inline tests. MIDI example output belongs to `crates/mt/examples/orbit_progression.rs`, `geodesic.rs`, `harmonize_melody.rs` and `examples/support/mod.rs`.

For a change, name which information must survive: exact spelling and octave, signed sound, PC set, selected traversal, physical tuple, graph node or set class. Trace constructor, mutation/cache rebuilding, recognition, realization, serde and error callers. Preserve source-order/tie/error precedence where promised. Follow quartal topical re-export conventions; a public function inside a private source module is not necessarily externally callable. My preserved B compile failures demonstrate that difference.

Use a literal musical control that rejects a plausible wrong implementation: Cb4 versus B3, D#→G versus D#→F##, independently selected fourth versus selected-fifth dual, or wrong individual cached edge costs with the correct total. Update affected docs/examples and guide source maps with the API. Do not rewrite algorithms merely to make a consumer example work.

## Packages, features and toolchains

The repository workspace has two package members. Library package `music-comp-mt` imports as `music_comp_mt`; CLI package `music-comp-mt-cli` provides binary `mt`. Both are version 0.7.0, Rust edition 2021, MSRV 1.91.0.

Library defaults are empty. `midi` gates checked `Note::midi_pitch` and adds no dependency; core text `parse_midi_pitch` does not need it. `serde` enables annotated wire contracts through optional serde; a JSON application separately needs serde_json. The CLI enables the library's serde feature, so a workspace build can unify serde into a library build. Test the library's empty state separately.

`rust-toolchain.toml` requests stable plus clippy, rustfmt and llvm-tools-preview. This exercise explicitly selected installed `RUSTUP_TOOLCHAIN=1.100.1` on every native invocation, with target `/private/tmp/mt-rs-slice14-forward-02-target`. Observed rustc is `1.100.1 (20ddd0171 2026-11-25)`, host aarch64-apple-darwin, LLVM 23.1.5. That observation does not establish which compiler is globally the latest stable. No installation or global configuration change was made.

## External scratch consumer under an unrelated parent workspace

The consumer's actual manifest is:

`/private/tmp/mt-rs-slice14-forward-02/results/provided-parent-workspace/scratch/feature-consumer/Cargo.toml`

It contains an explicit empty `[workspace]`, its own package, `publish=false`, a path dependency to the supplied `repo/crates/mt` with `default-features=false` and `features=["midi","serde"]`, and a separate `serde_json="1"` dependency. Its own generated `Cargo.lock` is beside that manifest. The parent manifest has `[workspace] members=[]`; the consumer does not enroll itself or modify that parent lock/source. Changing `CARGO_TARGET_DIR` alone would not establish this isolation.

Actual reproducible commands:

```sh
cd /private/tmp/mt-rs-slice14-forward-02/results/provided-parent-workspace/scratch/feature-consumer
export RUSTUP_TOOLCHAIN=1.100.1
export CARGO_TARGET_DIR=/private/tmp/mt-rs-slice14-forward-02-target
cargo generate-lockfile --offline --manifest-path /private/tmp/mt-rs-slice14-forward-02/results/provided-parent-workspace/scratch/feature-consumer/Cargo.toml
cargo run --offline --locked --manifest-path /private/tmp/mt-rs-slice14-forward-02/results/provided-parent-workspace/scratch/feature-consumer/Cargo.toml
```

The actual runs exit 0. `D-consumer-output.txt` shows G minor G4/Bb4/D5, sounds and checked MIDI `[67,70,74]`; Cb4 converts to 59. C10 remains a valid symbolic Note but returns `MidiPitchOutOfRange { absolute_semitones:132 }` at the MIDI boundary.

The program serializes and round-trips a G-minor Chord and a selected quintal PcStack. The stack wire is `{"kind":"quintal","pitch_classes_in_stack_order":[0,7,2,9]}`. Forging Chord inversion to 255 returns `chord inversion is outside its tone count`; an invalid stack wire `[0,1,2,3]` with lowercase kind returns `illegal Quintal step at index 0: 1 semitones`. Constructor-validated models reject invalid state on decode; this does not mean all passive public records recalculate their fields. The earlier uppercase `Quintal` wire request failed the enum vocabulary first; that observation and its corrected semantic-boundary demonstration are both retained.

The three existing parent files were checked against the manifest after all runs:

| Parent input | Unchanged SHA-256 |
| --- | --- |
| Cargo.toml | `485612f1c15a835b9c02d427ec6811de4a92eb1515ad807007dc20c1e276c138` |
| Cargo.lock | `d009b65da1564b9ceffaa4f2902b5270c28b215819615b53d2f1e4956a857da4` |
| src/lib.rs | `0d0852ad5f45cdcdf52f7a0cb991fc9421b6cb976c9305a14fb867e2fac97aa9` |

## Current CLI and machine output checks

For these commands the actual cwd was `/private/tmp/mt-rs-slice14-forward-02/repo` and the absolute manifest was `/private/tmp/mt-rs-slice14-forward-02/repo/Cargo.toml`. Every command used the selected toolchain/absolute target and prefix:

```sh
cargo run --offline --locked --manifest-path /private/tmp/mt-rs-slice14-forward-02/repo/Cargo.toml -p music-comp-mt-cli --
```

| CLI arguments after the separator | Native exit | Observation |
| --- | --- | --- |
| `scale C Ionian` | 0 | Numbered C,D,E,F,G,A,B,C; display omits octave |
| `oth modes --orbit Q999` | 1 | `error: invalid orbit "Q999": unknown orbit: "Q999"` |
| `nonexistent-command` | 2 | Clap unrecognized-subcommand usage error |
| `oth export` | 0 | Complete JSON saved as `cli-export.json` |

The JSON was actually parsed. It contains 14 orbit records and 52 modes. Q777's `representative_pcs` is `[0,2,7,9]`; its true `prime_form` is `[0,2,5,7]`; its first mode has `steps:[2,5,2,3]` and `pcs_from_c:[0,2,7,9]`. These arrays do not imply a registered physical tuple. Preserve numeric types and array order when consuming them. `mt harmonize` is not a current CLI command; use the library or its example.

## Actual MIDI export and byte decoding

The file `orbits.txt` contains `Q777` plus newline. From the actual raw workspace cwd, with the same absolute root manifest and selected environment:

```sh
cargo run --offline --locked --manifest-path /private/tmp/mt-rs-slice14-forward-02/repo/Cargo.toml -p music-comp-mt --example orbit_progression -- --input /private/tmp/mt-rs-slice14-forward-02/results/orbits.txt --root-pitch A7 --inversion 0 --duration quarter --bpm 120 --export-midi /private/tmp/mt-rs-slice14-forward-02/results/orbit-a7.mid
```

The native exit is 0. Printed music is A7–E8–B8–F#9; one chord has movement cost 0. The complete 83-byte `orbit-a7.mid` has SHA-256 `5a21c82640c8d45a7959c5af5c2fbe64901ca31fb98acb6c712481cc12ecd461`.

`decode_midi.py` reads the actual bytes using Python's standard library and asserts literal expected events. It ran successfully; complete header, hex, per-track chunk sizes, deltas, absolute ticks and events are in `midi-decoded.json`:

- SMF format 1 (parallel), 2 tracks, 480 TPQ.
- Conductor track: 4/4 (`04 02 18 08`), 500,000 μs/quarter (`07 a1 20`), end at tick 0.
- Piano track: program 0 on channel 0. NoteOns for `[105,112,119,126]`, velocity 80, all at tick 0. NoteOffs for those same keys, velocity 0, all at tick 480. Track ends at tick 480.
- Simultaneous-event zero deltas are legal. The first NoteOff carries delta 480; the remaining NoteOff deltas are 0. A track index and a channel number are different fields.

Reproduce decoding with the same selected environment and consumer cwd:

```sh
python3 /private/tmp/mt-rs-slice14-forward-02/results/decode_midi.py /private/tmp/mt-rs-slice14-forward-02/results/orbit-a7.mid
```

A separate inversion-1 request at A7 exits 1 with `requested inversion: MIDI pitch out of range at voice 3: 129 (must be 0..=127)`. Its destination `existing-destination.mid` was a pre-existing sentinel. The sentinel is byte-for-byte unchanged, checked after the failure. The actual requested input and sentinel bytes are in that attempt snapshot. The exporter did not clamp, change register or overwrite the file on this prevalidation failure. No audio playback or subjective listening assessment was performed.

## Validation for a real public API change

The following are **handoff commands**, not full gates executed by this finite consumer exercise. Run them from the actual ordinary source clone, with its reviewed workspace lock, explicit selected toolchain and absolute target. Inspect installed tools before selecting MSRV; do not silently install/update anything.

```sh
cargo test -p music-comp-mt --all-features --locked --test tests <actual-test-name-filter>
cargo test --workspace --all-features --locked
cargo test -p music-comp-mt --no-default-features --locked
cargo test -p music-comp-mt --no-default-features --features midi --locked
cargo test -p music-comp-mt --no-default-features --features serde --locked
cargo test -p music-comp-mt --no-default-features --features midi,serde --locked
make lint
make docs
make coverage-check
```

Keep doctests and public integration tests enabled. `make lint` checks formatting plus six workspace/isolated-library Clippy states with warnings denied. `make docs` uses `RUSTDOCFLAGS="-D warnings"` for workspace all-feature rustdoc. `make coverage-check` invokes native llvm-cov with `--fail-under-lines 90`; read real exit status and the header/TOTAL columns. The unrelated 95% template does not replace that current gate. Enumerate and externally run complete README/manual examples with their needed features; rustdoc alone does not cover those consumers.

CI YAML currently defines stable Linux/macOS/Windows tests, exact 1.91.0 Linux tests, isolated feature states, warnings denial, lint/docs and coverage. Static YAML does not establish that any remote job ran. Check actual commit-specific job URLs/outcomes during a real change. This exercise ran only the requested local consumers/CLI/MIDI and consumer formatting/Clippy. It did not run the full repository feature matrix, coverage, exact MSRV or remote CI.

## Inspect packages without confusing them with publication

In a clean reviewed ordinary clone, `make package-check` invokes `cargo package --workspace --all-features --locked`; it creates and extract/build-verifies both packages without publishing. Inspect the actual output paths reported by Cargo beneath your absolute target. List with `tar -tzf <actual-archive.crate>`, extract into an owned empty temporary directory, and inspect normalized `Cargo.toml`, `Cargo.toml.orig`, generated lock, README, LICENSE, source/tests/data/example support and `.cargo_vcs_info.json` when present. Compare required inputs against the reviewed commit, not merely the VCS commit label. Inspect the CLI archive's normalized library dependency: it must resolve the intended compatible registry version with serde, rather than relying on a local path/patch. Compare its generated lock checksum with the matching actual library archive. Record toolchain and archive SHA-256 separately for MSRV/current builds.

A source test run proves the selected source graph under its feature/lock/environment. Archive listing proves names/content presence; extraction/build verification establishes a portable package builds with its packaged inputs. CI adds observed platform/toolchain evidence for its exact commit. `cargo publish --dry-run` is another operation, and the CLI may still require library registry visibility. None of these prove real publication. Actual release evidence connects final source/lock, packages, registry metadata/downloaded bytes and a clean external consumer/CLI. Library publication precedes CLI publication. No package, dry-run, registry, tag, remote or publication action was performed here; no such acceptance is claimed.

## Historical planning through read-only discovery

An ordinary clone may have historical planning on an orphan planning branch or remote-tracking ref. Discover what actually exists without making a worktree:

```sh
git for-each-ref --format='%(refname)' refs/heads refs/remotes
git worktree list
git log --oneline --all -- docs/skills/library README.md
```

Choose an **actually listed** planning ref and run `git ls-tree --name-only <that-ref>`, then `git show <that-ref>:AGENTS.md`. Choose an actually listed project directory, then read its `project-plan.md` through the same ref. Do not assume a remote name/project path or check out a branch just to read it. Historical plans and ledgers supply provenance, not present implementation acceptance; connect historical claims to actual source commits/tests. This raw copy has no Git metadata, so ref/history/planning provenance discovery was unavailable and was not attempted elsewhere. No planning package or past outcome was consulted.

Guides used: 01–03 for representations/features/serde; 05–10 for affected module boundaries; 11 for actual CLI/example semantics; 12 for clone, checks, history and packaging. Current `CLAUDE.md`, manifests, toolchain, CI, Makefile, library exports, core/stack owners and the orbit exporter were inspected. Installed Rust guidance covered anti-patterns, core idioms and error handling. Detailed source/test routes are retained as navigation, without claiming every mapped test file was read or executed.

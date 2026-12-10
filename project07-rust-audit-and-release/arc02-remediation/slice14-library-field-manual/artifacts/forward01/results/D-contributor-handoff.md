# D — Portable contributor handoff

This handoff addresses an ordinary source clone. The exercise itself used a raw candidate with no Git metadata, did not check out historical planning, and did not publish, install, change global configuration or mutate the supplied source. Its consumer/CLI/MIDI observations are local evidence, not release acceptance.

## Find the API owner and its callers

The repository is a two-member workspace. Cargo package `music-comp-mt` imports as `music_comp_mt`; `music-comp-mt-cli` builds executable `mt`. Both manifests identify version 0.7.0, Rust edition 2021 and MSRV 1.91.0. The root manifest is not a third library.

All implementation paths below are relative to a normal clone; library modules are exported by `crates/mt/src/lib.rs`.

| Public module | Implementation owners under crates/mt/src | Public tests under crates/mt/tests |
| --- | --- | --- |
| note | `note/mod.rs`, `pitch.rs`, `pitch_symbol.rs`, `key_signature.rs`, `errors.rs` | `note/`, including enharmonic, notes-trait, pitch and key-signature tests |
| interval | `interval/mod.rs`, `errors.rs` | `interval/`, especially between/compound tests |
| chord | `chord/mod.rs`, quality/number/errors | `chord/`, construction, identification, regex, enharmonics |
| scale | `scale/mod.rs`, mode/scale_type/errors | `scale/`, construction, regex, identification and exotic scales |
| harmony | `harmony/` diatonic, common_tones, compatibility, pivot | `harmony/` |
| analysis | `analysis/roman.rs`, `secondary.rs` | `analysis/` |
| neo_riemannian | `neo_riemannian/mod.rs` | `neo_riemannian/test_nr.rs` |
| quintal | `quintal/` types/stack, constructors/fiber, graph/distance/geodesics, modes/orbit, functional/verification | `quintal/`; stack-contract tests discriminate selection/order/octave boundaries |
| quartal | `quartal/` constructors, conversion, types/voicing, topical narration/reexports | `quartal/`; root constructors, voicing and quartal/quintal identity |
| set_class | `set_class/mod.rs`, `forte.rs` | `set_class/test_set_class.rs` and independent normal-order fixture |
| voice_leading | `voice_leading/mod.rs`, `min_l1.rs` | `voice_leading/` generic and fixed-size tests |
| harmonize | `harmonize/mod.rs`, canonicalize/candidates/viterbi/functional | `harmonize/test_harmonize.rs` |
| figured_bass | `figured_bass/mod.rs` | `figured_bass/test_figured_bass.rs` |
| counterpoint | `counterpoint/mod.rs` | `counterpoint/test_counterpoint.rs` |

`crates/mt/tests/tests.rs` wires these topic folders into one integration target named `tests`; a nested source filename is not a separate `--test` name. `coverage.rs` is a second integration target and contains real callers. Inline unit tests protect private helpers and caches. CLI vocabulary/rendering lives in `crates/mt-cli/src/cli.rs`, process exit/output policy in `main.rs`, integration tests in `crates/mt-cli/tests/cli_tests.rs`. Six library examples include MIDI/export consumers, sharing `examples/support/mod.rs`.

Before changing an API, follow construction, getters/setters, recognition, symbolic production, finite MIDI conversion, serde, errors, reexports, examples/CLI and documentation. Decide which equality is promised: exact spelling, signed sound, PC set, ordered stack, physical tuple or graph vertex. Keep dependent caches private. Do not generalize a passive report's derived serde behavior to validated Chord/Scale/Harmonization models. Use literal distinguishing examples and independent expectations, preserving failed diagnostics as evidence. Reconcile public examples and migration notes with the final behavior.

## Features and external consumers actually exercised

The library has empty defaults, `midi=[]` for checked `Note::midi_pitch()`, and `serde=["dep:serde"]`. Core text `parse_midi_pitch` needs no feature. Serde does not add serde_json to a consumer; declare a format dependency separately. The CLI enables the library's serde feature, so workspace feature unification can hide an empty-default issue.

The runnable external workspace is `consumer/`, with its own Cargo.lock and path dependency to the supplied `crates/mt`. A/B/C ran empty defaults. `d_midi` ran with only the consumer's midi feature, `d_serde` only serde, and `d_features` both. These names are consumer forwarding features, not additional library features.

Observed MIDI optional conversion: C4 signed 60 → Ok(60); C10 signed 132 → `MidiPitchOutOfRange { absolute_semitones:132 }`. Symbolic construction remains valid; conversion does not clamp.

Observed serde set wire is `{"pcs":[0,2,7,9]}`; selected stack wire is `{"kind":"quintal","pitch_classes_in_stack_order":[0,7,2,9]}`. Both round trips succeed. A wire PC 12 rejects with `pitch class out of range: 12 (must be 0..=11)`. Forging a default Chord's inversion to 255 rejects `chord inversion is outside its tone count`; constructor inversion normalization is a different boundary. The full Chord wire and returned records remain in the raw attempts.

For a portable local consumer replace the supplied absolute dependency path with the contributor's actual clone path. A released consumer instead declares `music-comp-mt = { version="0.7", features=["midi","serde"] }` and `serde_json="1"`. The exercise did not establish registry visibility of 0.7.0.

## Current native checks and toolchains

The checked-in rust-toolchain requests stable plus clippy, rustfmt and llvm-tools-preview. This exercise selects exactly `RUSTUP_TOOLCHAIN=1.100.1` and the assigned absolute target on every native attempt. Observed rustc is `1.100.1 (20ddd0171 2026-11-25)`, host `aarch64-apple-darwin`, LLVM 23.1.5; Cargo is `1.100.1 (3acc79c0c 2026-11-05)`. That is the installed selected compiler, not a verified claim about the newest online stable. Exact 1.91.0 was not run; switching toolchains was outside this sample's custody rules.

For a normal clone, inspect the current manifest, Makefile and CI before running gates. Use a deliberately chosen target and installed tools; routine checks should not install tools or update locks. The relevant commands are:

```sh
cargo test --workspace --all-features --locked
cargo test -p music-comp-mt --no-default-features --locked
cargo test -p music-comp-mt --no-default-features --features midi --locked
cargo test -p music-comp-mt --no-default-features --features serde --locked
cargo test -p music-comp-mt --no-default-features --features midi,serde --locked
make lint
make docs
make coverage-check
```

For a focused topic, use a real combined target/filter, e.g. `cargo test -p music-comp-mt --all-features --locked --test tests harmonization_contract`. A filtered pass is narrower than complete validation. Preserve doctests: `--lib` alone is insufficient.

The inspected Makefile lint target checks formatting, workspace default/all-feature Clippy and four isolated library all-target states with warnings denied. Docs uses warnings-as-errors rustdoc. Coverage directly invokes `cargo llvm-cov --workspace --all-features --locked --summary-only --fail-under-lines 90`; it retains the native status. The separate 95% hardening asset is not the ordinary gate. The Makefile's build targets depend on cleanup, so do not blindly invoke `make check-all` in a shared target merely to get a larger checkmark.

Inspected CI defines lint/docs, stable all-feature plus isolated-feature tests on Linux/macOS/Windows, exact 1.91.0 on Linux, and coverage. YAML inspection does not prove jobs ran. In a real review, identify the actual commit and current job/run URLs/outcomes. This raw source has no commit metadata or remote-job evidence. This exercise ran the requested external consumers, a final consumer all-target check, CLI and MIDI checks; it did not run full repository tests, lint/docs/coverage, all README programs, exact-MSRV, remote CI or publication gates.

## CLI checks actually run

The CLI was built from the supplied workspace using `--offline --locked` and the external target, then invoked by its absolute binary path.

| Request | Native exit | Observed result |
| --- | ---: | --- |
| `--version` | 0 | `mt 0.7.0` |
| `scale C Ionian` | 0 | numbered C D E F G A B C |
| `chord C Major Seventh` | 0 | numbered C E G B |
| `oth modes --orbit Q777suffix` | 1 | invalid orbit; unknown `Q777SUFFIX` |
| `harmonize` | 2 | unrecognized subcommand; use the library/example for harmonization |
| `oth export` | 0 | complete parsed JSON: 14 orbits, 52 modes |
| `oth verify` | 0 | known informational Q777/Q877 collision `[2,2,3,5]`; explicitly says uniqueness did not pass; fiber-mode PASS |

JSON Q777 keeps `representative_pcs:[0,2,7,9]` distinct from true `prime_form:[0,2,5,7]`; first mode has `steps:[2,5,2,3]`, `pcs_from_c:[0,2,7,9]`. It is metadata, not MIDI. The full export is saved verbatim, then parsed into a concise inspection artifact. Empty stdout plus stderr in a failing domain request matters; check both streams and native exit. The recorder's own exit 0 means it saved evidence, not that the recorded command succeeded.

The CLI's direct stdout BrokenPipe policy and export/file errors are separate source contracts. They were read but no broken-pipe or filesystem-error injection was performed in this sample.

## MIDI export and decoded contents

`midi/orbits.txt` contains Q777. The actual `orbit_progression` example ran with root A7, inversion 0, quarter duration and BPM 120. It reported A7–E8–B8–F#9 and exported `midi/orbit-a7.mid`. The decoder is a reproducible standalone Python script with byte/event assertions.

Observed file: 83 bytes, SHA-256 `5a21c82640c8d45a7959c5af5c2fbe64901ca31fb98acb6c712481cc12ecd461`; header `4d546864000000060001000201e0`; SMF format 1, two tracks, 480 TPQ. Track 0 has 4/4 `[4,2,24,8]` encoded time-signature payload, tempo 500000 microseconds/quarter and EndOfTrack at tick 0. Track 1 has program 0/channel 0, NoteOns 105/112/119/126 at tick 0 with velocity 80, matching NoteOffs at tick 480 with velocity 0, then EndOfTrack at 480. Simultaneous events use legal zero deltas; the first NoteOff advances 480 ticks. Duration is 0.5 seconds. Complete decoded events and raw bytes are retained.

Repeating the request at inversion 1 returns native exit 1: `requested inversion: MIDI pitch out of range at voice 3: 129 (must be 0..=127)`. The requested invalid output remained absent, checked separately. This confirms the exercised finite failure precedes file creation. It does not prove rollback after a genuine filesystem write failure. No audible playback was performed.

## Packages and publication evidence

For clean, reviewed source in a normal clone, the inspected `make package-check` invokes `cargo package --workspace --all-features --locked`, verifying both packages together without publication. Do not substitute `--list` or `--no-verify` for actual extraction/build verification. An ordinary contributor can inspect produced archives with:

```sh
tar -tzf /absolute/target/package/music-comp-mt-0.7.0.crate
# Choose a new temporary directory for extraction.
tar -xzf /absolute/target/package/music-comp-mt-0.7.0.crate -C /absolute/temporary-directory
```

Inspect normalized Cargo.toml versus Cargo.toml.orig, generated Cargo.lock, license, README, implementation/test fixtures, example support/data and `.cargo_vcs_info.json` when present. CLI archive dependencies must be registry-shaped with compatible library version/serde; a local path/patch is not portable. Compare required archived bytes with reviewed source, not just a VCS metadata label. Match the CLI generated lock's library checksum with the actual matching library archive. Record toolchain-specific archive hashes separately.

A passing source test does not prove that packaged inputs exist or compile. Package extraction/build does not prove CI passed or a release was published. A `cargo publish --dry-run` is another distinct operation; the CLI may require the new library's registry visibility even when the leaf-library dry run succeeds. Real publication requires explicit authorization and actual registry/package/release identity evidence. Neither packaging nor dry runs nor publishing were performed here, so no archive acceptance or publication claim follows from this sample.

## Historical planning discovery without creating a worktree

In an ordinary clone, start read-only:

```sh
git for-each-ref --format='%(refname)' refs/heads refs/remotes
git worktree list
git log --oneline --all -- docs/skills/library README.md
```

Select an exact planning ref that actually appears, including a remote-tracking ref if no local planning branch exists. Use `git ls-tree --name-only "$planning_ref"`, then `git show "$planning_ref:AGENTS.md"`; select a project directory actually listed before reading its project-plan.md and ledgers via the same ref. Do not invent a remote name, path or ref, check out planning, or create a worktree merely to read history. Missing local history is a limitation, not proof plans never existed. This exercise has no `.git`, and historical records were outside its envelope, so these discovery commands were explained but not executed.

Historical plans preserve provenance; reconstruct actual historical implementation/acceptance claims from commits/tags and contemporaneous evidence. Current behavior still belongs to current source and reproducible checks. The source manual remains the reusable route into those owners.

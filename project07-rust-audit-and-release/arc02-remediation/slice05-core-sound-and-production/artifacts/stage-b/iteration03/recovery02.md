# CC-B post-compaction recovery02 — planned STOP

## Readback and boundary

After the second compaction, I reloaded the complete issued correction03 prompt (50 lines; SHA-256 `f5d5265b4a143041317b42a082ecfde6d6fb276965d1cf1ace9cb1968df98f7d`), the complete initial contract (93 lines; SHA-256 `2142900bbed813b8df7207e44e104e1cd343d8b2171c2bb205d8e293d86a4b4c`), all9 original ledger rows, and the actual full current slice plan (**64 lines, 16,917 bytes**, SHA-256 `8229c35244e107a669c35f02c3954e2891001e423e46b0774e720783cdbfda03`). The plan still has dated v1.9 status text that predates the current transfer and attempts; current Root messages govern. All original row statuses remain open and first-five fields unchanged. The correction03 compaction rule requires STOP and a new Root resume before further dependent source or native action.

I reloaded, in separate bounded calls, all four complete current owners for the next movement/counterpoint proof group:

| Owner | Loaded extent | Actual lines / bytes | SHA-256 |
|---|---:|---:|---|
| `crates/mt/src/voice_leading/mod.rs` | 1–107 | 107 / 2,978 | `2d8c61d41ae01522a027e7c437314c0d7d51f473a0caf14b16bcfe395139d5bc` |
| `crates/mt/tests/voice_leading/test_voice_leading.rs` | 1–99 | 99 / 3,307 | `b68a59dbfe531d80a050a42898cfe5da28d0cc852317ac6bd566d7082f087dc4` |
| `crates/mt/src/counterpoint/mod.rs` | 1–167 | 167 / 5,452 | `f165e7e0b1e0e0e64ca7a8bbf10ee13cf79d2bdceba17182ee0f543eafd383aa` |
| `crates/mt/tests/counterpoint/test_counterpoint.rs` | 1–118 | 118 / 4,045 | `fc3cfe00ee7bf432717d1fc995efdcf5a0d543e41bc6de600b57b90542f67402` |

The complete current production owner bodies delegate signed sound to `Note::absolute_semitones`; voice-leading returns original `from`/`to` Notes and the existing bounded movement totals, while counterpoint reduces the wide absolute difference modulo12 before narrowing to an interval class. Existing public widths, assignment/length behavior, and counterpoint rule semantics remain protected. The next public witnesses are zero movement for Cb4/B3=59, B#3/C4=60, B#4/C5=72 with original input spelling retained; and CF `[Cb4,C4]` against CP `[B3,G4]` with no `voice_crossing`, while preserving the existing genuine crossing negative. This does not certify whole counterpoint validity or change07/11 policy.

## Current source identity and exact intermediate delta

Source is `/Users/oubiwann/lab/music-comp/mt-rs/.worktrees/release-0.7.x`, branch `release/0.7.x`, HEAD `2e8cf1fac2c23f1ba7885dcd72727aa0a93a2df4`; Cargo.lock SHA-256 remains `bd95283d10270f39e6711b8757e9b982cfcc0b4626337aa0d661ecac6693bedd`. Git reports an empty staged diff. I recomputed the current byte-count/SHA-256 tuple for every path in Root’s 165-input intermediate pin: all 165 paths remain present; seven permitted integration-test files differ from that pin and are listed with both pinned/current tuples in `recovery02.json`. The three permitted production expression changes and thirteen earlier allowed integration changes remain the intermediate pin contents. No README, CLAUDE, lock, build configuration, API/schema or private-test path changed during recovery. Full current165 tuples, HEAD/branch/index and actual working-tree path list are in `recovery02.json`.

The seven current B deltas versus the 0e5500bc pin are `chord/test_chord.rs`, `interval/test_interval.rs`, `neo_riemannian/test_nr.rs`, `note/test_note.rs`, `note/test_notes_trait.rs`, `scale/test_additional_scales.rs`, and `set_class/test_set_class.rs`; all are within the already allowed B integration owners. This check does not accept source or claim a full diff review. Current `git diff HEAD` also includes the inherited A overlay, so the machine record compares directly against Root’s intermediate pin rather than treating A’s paths as new B edits.

## Actual native-attempt chronology

Six focused attempts exist under `native-attempts/`; each receipt retains exact argv, cwd, target, UTC, exit, and raw stdout/stderr paths and lengths. Attempt01 (`core_sound_contract_eight_literal_physical_interval_boundaries`) exited101 because the NR test owner had a mixed `Result<Chord>` / `Result<Vec<Chord>>` array; attempt02 reran that exact selector after the local type correction and passed1 test. Attempt03 of the broad selector exited101 on the incorrect direct Note/MIDI expectation that Cb0 was−1; the actual value is11. After correction, attempt04 passed9 selected tests, attempt05 passed14, and attempt06 passed **17 passed / 0 failed / 685 filtered**.

The latest exact selection is:

```text
cargo test -p music-comp-mt --all-features --locked --test tests core_sound_contract -- --nocapture
```

It used CWD `/Users/oubiwann/lab/music-comp/mt-rs/.worktrees/release-0.7.x` and `CARGO_TARGET_DIR=/Users/oubiwann/lab/music-comp/mt-rs/.worktrees/release-0.7.x/target`, started `2026-12-09T15:12:02.245146+00:00`, ended `2026-12-09T15:12:03.684973+00:00`, exit0. Raw stdout/stderr and receipt remain unmodified. Root separately clarified that the final reporting of any nine-test subset must give its exact selector/target; the 9/14 counts are historical attempts, not final-family proof. No final ten gate has run. There was no native command after attempt06 and no active build process started in this recovery.

## Remaining duties and STOP

The just-loaded movement/counterpoint group is the next coherent dependent edit, but must wait for Root’s renewed explicit resume after this recovery. Then reload any consequential owner lost in another compaction. Remaining original03 work includes finishing all interval/scale/chord/pitch/set-class/Notes/NR and movement/counterpoint boundary families; complete caller query dispositions and all old/new API classifications; actual CLI success/failure process witnesses; README, CLAUDE, and permitted crate rustdoc; every complete actual README Rust fence and public generic/dyn/NR/privacy/serde/CLI consumer; whole-source self-review against 0e5500bc; then all ten fresh final gates, final inventory/close and ownership hand-back. No expected test count, coverage result, or S01–S09 acceptance is claimed. The full conditional close/read requirements, 90% native line floor, all nine open criteria, exact three production expression allowance, and later06–14 ownership remain as issued.

This was read-only recovery work: no source, target, Git, index, external or native mutation occurred. Root owns source/build/target while paused and retains Git/index/external actions. Recovery01 and all six raw native attempts are preserved. I STOP here for Root’s review/resume.

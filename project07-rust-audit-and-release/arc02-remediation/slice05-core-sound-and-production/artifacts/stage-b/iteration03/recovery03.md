# Recovery 03 — post-compaction gate04 boundary

Observed 2026-12-09 15:54 UTC. This is the same issued correction03 assignment, not a new prompt, scope, refinement, or acceptance. After truncation during the gate04 output, Root directed a stop and read-only recovery. No source, test, docs, build-target, or Git/index mutation was made during recovery; no native command was started after gate04. Root retains source/build ownership until a separate explicit resume. No source/build process from my turn remains active.

## Full current contract reload

I reloaded the complete issued correction03 (`cc-prompt-iteration03.md`, 50 lines/13,145 bytes), immutable initial assignment (`cc-prompt.md`, 93 lines/31,848 bytes; issued `8c5ca983`, SHA-256 `2142900bbed813b8df7207e44e104e1cd343d8b2171c2bb205d8e293d86a4b4c`), the current actual `slice-plan.md` (66 lines/17,781 bytes; its v1.10 factual administration reflects the latest attempt chronology), and the complete original nine-row ledger (all rows S01–S09; only the original first five columns govern). The issue03 record is `988ea90`, prompt SHA-256 `f5d5265b4a143041317b42a082ecfde6d6fb276965d1cf1ace9cb1968df98f7d`. I also reloaded the current routing record’s B ownership, required-data, recovery, and close rules. Historical version-history text is not current authorization.

The governing implementation contract remains: exactly the initial B completion scope plus the three issue03 production-expression exceptions (two redundant u8 casts in `note/pitch.rs`; equivalent Chord inversion comparison in `chord/mod.rs`) and the triad inversion2/3 serde integration control. Keep all other production executable/API/schema/private-unit/dependency/lock/feature/build configuration protected. The B product allowance remains the 17 named library integration owners, CLI integration owner, README, CLAUDE, and affected production comments/rustdoc. Root retains Git/index, external actions, commits and all non-transferred ownership; only the absolute source `target` path may be used after resume.

Readback of the next-step gates: gate05 is the complete all-feature library `cargo test`; gates06–10 are lint, docs, 90% line coverage, and full debug/release `core_sound_contract` selectors. Their required argv are unchanged and are present in the issued prompt. Gate05 needs no new edit; the next relevant body reload will be performed before any later source edit. The actual Makefile scopes were fully read before the first native command in this same03 context. All10 gates are fresh and distinct; none of Root/A readiness or focused intermediate checks substitutes for them.

## Current API, failure, and ownership readback

- The value contract distinguishes spelling plus written octave from signed sounding semitone; PC operations remain register-free. MIDI is checked and returns typed range errors. Raw symbolic Note/Pitch/Interval values remain legal outside MIDI constraints.
- Physical Interval generation and `Notes::notes/format_notes` are fallible and preserve the owning Note/Scale/Chord error. `print_notes` must produce completely before the first write, and distinguish production from I/O errors. No partial vector or silent empty fallback is permitted.
- Chord/Scale core storage is private and accessed through named getters/setters. Chord PC order retains duplicates and inversion rotation; Scale traversal includes its terminal tonic. Invalid Scale compatibility fails before mutation. Public `DiatonicChord` is a passive context DTO: its `quality` is a public field, while its nested core `Chord` uses getters. Do not conflate the two.
- Strict dependent serde validates current canonical facts. Triad inversion2 is valid because it is less than three tones; wire inversion3 and 255 fail. This does not change constructor modulo behavior or raw symbolic wire policy.
- Preserve explicit parser-boundary `InvalidPitch -> InvalidRegex`; generic `From<NoteError>` remains nested and source-bearing. The earlier diatonic `Err -> empty` branch is unchanged baseline and not an authorized production edit.
- Later parser06, assignment07, normal-order08, harmony09, figured-bass10, counterpoint11 policy, CLI/examples12, package13, and field-manual/final README14 remain with their planned owners.

## Current source identity and delta

Read-only verification against Root’s recovery02 pin found HEAD `2e8cf1fac2c23f1ba7885dcd72727aa0a93a2df4`, branch `release/0.7.x`, all165 pinned source inputs enumerated, unchanged Cargo.lock SHA-256 `bd95283d10270f39e6711b8757e9b982cfcc0b4626337aa0d661ecac6693bedd`, and no staged paths. The nine current content deltas from Root progress tree `cf62e19c890c508efc3cca91f59c9b84a868eb1d13e84cb365bfbcb8a53668d3` are exactly: `CLAUDE.md`, `README.md`, `crates/mt-cli/tests/cli_tests.rs`, `crates/mt/src/lib.rs`, `crates/mt/src/scale/mod.rs`, `crates/mt/tests/chord/test_chord.rs`, `crates/mt/tests/counterpoint/test_counterpoint.rs`, `crates/mt/tests/coverage.rs`, `crates/mt/tests/voice_leading/test_voice_leading.rs`. They are B/docs changes only. All remaining inputs match the progress pin. `source-self-review.json` contains 165 current tuples; read-only comparison against the live source found all165 match. `recovery03.json` also records this actual current tuple population. Refresh query dispositions and the final self-review after any remaining source/doc edits. Cumulative boundary remains the original6f22 pin plus20 allowed B paths, the two named production expression paths, and two rustdoc-only paths; no unexpected path is reported by the preserved review.

## Actual final-gate chronology

- Gate01 first attempt `final-01-workspace-all-features`: exit101 on two stale `DiatonicChord.quality()` test calls (the DTO exposes `quality` as a field). Rerun01: exit101 on two old generic-conversion expectations; actual new `From<NoteError>` preserves nested `ScaleError::Note`/`ChordError::Note`. Both failed streams remain preserved.
- Gate01 rerun02 `cargo test --workspace --all-features --locked`: exit0 after those two test-only corrections; raw stdout/stderr and exact receipt remain preserved. Full result included crate doctests46/46.
- Gate02 `cargo test -p music-comp-mt --no-default-features --locked`: exit0, doctests46/46.
- Gate03 `cargo test -p music-comp-mt --no-default-features --features midi --locked`: exit0, doctests46/46.
- Gate04 `cargo test -p music-comp-mt --no-default-features --features serde --locked`: receipt confirms exit0, duration15.756s, UTC `2026-12-09T15:51:44.771328+00:00` to `15:52:00.527000+00:00`; stdout69,256 bytes, stderr441 bytes; doctests46/46. The output truncation in the model view did not truncate the saved logs or receipt.
- Gates05–10 have not run. All four isolated feature states and all ten total gates remain distinct required results.

Intermediate focused selectors, old A proof, README fence attempt01 failure, README fence attempt02 13/13, privacy consumer result, and CLI process evidence remain separately attributed in their existing receipts/artifacts. README/privacy and other external consumers preceded the latest relevant source/docs changes and must be rerun on final bytes. The current query disposition/self-review artifacts are not final until refreshed after all source edits.

## All nine row consequences and STOP

- **S01** remains open: preserve issued prompt/read chronology, current165 input inventory and separate transfers; correction03 recovery has been appended after the planned compaction boundary.
- **S02** remains open: retain independent sound/MIDI/extreme and debug/release proofs; no gate01–04 alone closes the full criterion.
- **S03** remains open: retain private solver/writer/custom-error and generic/dyn producer proofs plus actual caller policy; gates and final consumers remain.
- **S04** remains open: preserve canonical Chord state, spelling/order and low-register boundaries; strict serde inversion2/3/255 is now covered by required proof, not accepted yet.
- **S05** remains open: retain full270/46/224 scale matrix, atomic compatibility and ordered spellings through full final proof.
- **S06** remains open: strict Chord/Scale/PitchClassSet wire and external privacy proof must be fresh for final source bytes.
- **S07** remains open: complete old/new query dispositions, actual CLI processes, all13 Rust README fences and external generic/dyn/NR/serde/privacy consumers require final-current candidate identity.
- **S08** remains open: only gates01–04 exited0; gates05–10 plus fresh consumers and actual line-coverage floor remain outstanding.
- **S09** remains open: full self-review, refreshed source/query records, canonical closing artifacts/ledger last3 columns, ownership return and independent CDC review/retrospective remain outstanding.

I STOP here for Root’s separate resume. No source, test, documentation, target, native, Git, commit or external action is requested by this recovery record.

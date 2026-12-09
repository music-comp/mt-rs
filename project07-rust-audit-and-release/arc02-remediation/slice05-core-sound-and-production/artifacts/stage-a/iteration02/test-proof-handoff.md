# CC-A iteration02 private Note proof handoff — unaccepted

## Assignment, transfer, and outcome

This is the correction02 implementation/test proof under `cc-prompt-iteration02.md`, issued at planning `b78a863` (SHA-256 `11eeccf33c5c8afec085c5c72d0bb1595ab8f6ffb67fe0a84c2d71a6daef9694`). Root’s narrow source/test and target transfer is `artifacts/stage-a/root-iteration02-test-transfer.json`. It authorized one untouched-source no-default compile rejection, the prescribed cfg(test)-only changes in `crates/mt/src/note/mod.rs`, and exactly three fresh final test commands.

The expected baseline compile rejection occurred. I made only the assigned test-module import and proof additions. All three final validators passed on the first post-edit invocation. No failure, test weakening, retry, production edit, formatter, Make invocation, version command, dependency/lock change, or extra native gate occurred. This is doer-attested proof only; source and all nine ledger rows remain open/unaccepted.

## Untouched baseline attempt

- Exact argv: `cargo test -p music-comp-mt --lib --no-default-features --locked`
- CWD: `/Users/oubiwann/lab/music-comp/mt-rs/.worktrees/release-0.7.x`
- Target: `CARGO_TARGET_DIR=/Users/oubiwann/lab/music-comp/mt-rs/.worktrees/release-0.7.x/target`
- Start `2026-12-09T13:48:40.797185+00:00`; end `2026-12-09T13:48:41.704455+00:00`; actual Cargo exit 101.
- Actual diagnostics: nine `E0425 cannot find value C in this scope` compile errors in `note/mod.rs` at lines 330, 331, 334, 335, 338, 340, 345, 347, and 431; Cargo ended “could not compile `music-comp-mt` (lib test) due to 9 previous errors.” The test harness did not execute (zero selected/completed/passed/failed/ignored/filtered tests). These are the assigned test-only symbol errors caused by the MIDI-gated `PitchSymbol::*` import; no unrelated setup or production error appeared.
- Receipt `00-pristine-no-default-baseline.receipt.json`, SHA-256 `99f2f0f04c84f6c341a141d0505890fa286f85f89e866a8f6e7565cab7f7864b`. Raw stdout is empty, SHA-256 `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855`; raw stderr is 3,826 bytes, SHA-256 `60f97ae2ea4c5c2846df8df6dfaeedc2ddcb8fdaebcbfe00aedc80c6fb2645fc`.

This actual expected rejection preceded all source/test edits. Its full diagnostics are retained in the stderr log; no baseline retry or reconstructed output occurred.

## Exact test-only delta

The changed path is the existing `crates/mt/src/note/mod.rs` test module, whose `#[cfg(test)]` boundary remains at line 225. The import of `PitchSymbol::*` is now unconditional inside that test module; MIDI-specific test functions retain their own `#[cfg(feature = "midi")]` gates.

The existing `core_sound_contract_absolute_domain_and_spelling_solver_extremes` keeps its four original direct helper calls (C/12, C/3072, C/i32::MIN, C/i32::MAX) and now includes the six required independent cases:

- C accidental −5 with target `i32::MAX` returns `UnrepresentableNote` preserving that pitch and target.
- C accidental +4 with target `i32::MIN` returns `UnrepresentableNote` preserving that pitch and target.
- C accidental −128 at target −116 returns that spelling at octave 0.
- B accidental +127 at target 3210 returns that spelling at octave 255.
- C natural at target 0 returns `UnrepresentableNote` with target 0.
- C natural at target 3073 returns `UnrepresentableNote` with target 3073.

These expectations are literals and do not call the production helper to calculate expected values. The helper itself remains unchanged; it already performs subtraction/divisibility/octave solving in `i64`.

The existing writer test and controls remain. I added a private `Notes<Error = io::Error>` producer returning `PermissionDenied` with exact message `note production io failure`. Its `write_notes_to` assertion borrows the outer `Production` variant, checks zero writer calls and empty bytes, checks `source()` downcasts to an `io::Error` with the same kind/message, and uses `ptr::eq` to prove the source is the same contained error. Existing `TestNoteFailure` production, successful `IoNotes` bytes/write count, and writer-side `BrokenPipe` `Io` checks are retained.

I reconstructed the pinned pre-edit Note module in memory from Root’s `HEAD` plus its iteration01 overlay patch and then applied only the exact allowed test import ungating, six solver assertions, custom producer, and writer assertions. The reconstructed bytes exactly equal the live file. This confirms no other test assertion or production byte changed. The protected production prefix before `#[cfg(test)]` remains exactly 6,776 bytes with SHA-256 `453c54fe17ccc8d73c82e442dcf3ba634f9e3ada8fd435983c6e94846f8cc6f6`.

## Three fresh final validators and populations

All child processes used the CWD and absolute target above; receipts contain exact argv, observed UTC start/end, process exit, raw log paths/byte counts/SHA-256, and actual test names/populations.

| Command | Actual process result | Receipt and raw streams |
| --- | --- | --- |
| `cargo test -p music-comp-mt --lib --all-features --locked` | Start `2026-12-09T13:50:33.737583+00:00`, end `2026-12-09T13:50:35.383930+00:00`, exit 0. 89 selected/completed/passed; 0 failed, ignored, measured, or filtered. Receipt contains all 89 observed test-name lines. | `01-final-debug-all-features-lib.receipt.json` SHA-256 `a03c60b1f09954b9954d40b37f290b84f631d806021a77339f711e6a66ca5996`; stdout `96d1882549d8103d062d80b12fcd21a340a9d750692099c52fcf011535501c15`; stderr `2de8a4ba3f10f34ee42f15df221373c21b3b2987dba81d83c608301c067d651e`. |
| `cargo test -p music-comp-mt --lib --no-default-features --locked` | Start `2026-12-09T13:50:50.447537+00:00`, end `2026-12-09T13:50:51.838989+00:00`, exit 0. 81 selected/completed/passed; 0 failed, ignored, measured, or filtered. Receipt contains all 81 observed test-name lines. | `02-final-debug-no-default-lib.receipt.json` SHA-256 `c09ccce1cb1c4aba27e3481cc3935ff3ed06726e8c15e8bd132289b1b29383b0`; stdout `73474eec27271cc757093b4c4c230ba674f933047b861687899d3094564e1646`; stderr `4ca920dc8359c4a36ec7bc6b6cfe915e8f08af29463bf8a02648ad7776f1ab96`. |
| `cargo test -p music-comp-mt --lib --all-features --locked --release core_sound_contract -- --nocapture` | Start `2026-12-09T13:51:08.400414+00:00`, end `2026-12-09T13:51:10.247886+00:00`, exit 0. 12 selected/completed/passed; 0 failed/ignored/measured; 77 filtered. The receipt lists all 12 names, including the solver and writer controls. | `03-final-release-core-sound-contract.receipt.json` SHA-256 `f39f6872091d16d29899f5c307c597dd3b11541682fea98b4afeeb7187a36413`; stdout `e32912f06e7770a170a32be35d5b9f8634115f0d8963431d2d5238112fd51af2`; stderr `5639c18a845c9eee26957eda6bfda39a98984743a69d04ec44061eee3ac837f7`. |

The release selector’s 12 observed tests are the existing complete private families: counterpoint wide-difference reduction; interval physical sound/zero/bounds and raw interval extremes; Chord spelling/inversion/PC order and dependent wire; Note absolute domain/spelling solver, extreme text/accidentals, and writer production/source; PitchClassSet raw arithmetic and wire; Scale matrix/views/atomic pattern and dependent wire. No count was prefilled from earlier runs. Every saved raw stream’s byte count and SHA-256 was rechecked against its JSON receipt.

## Source, index, lock, and remaining work

After the commands, all 165 tracked paths still match Root’s source population; the only expected tuple mismatch against the original 832 pin is `crates/mt/src/note/mod.rs`, changed by this authorized test-only delta. The other 164 source inputs match exactly. The source path population equals `git ls-files`; the current changed path set remains exactly Root’s 19 pre-existing A paths, with no staged or untracked path. HEAD remains `2e8cf1fac2c23f1ba7885dcd72727aa0a93a2df4`, branch `release/0.7.x`; Cargo.lock remains SHA-256 `bd95283d10270f39e6711b8757e9b982cfcc0b4626337aa0d661ecac6693bedd`. Current Note module is 18,085 bytes, SHA-256 `8894766e5b895813ac8e4529f895a49d09d95436bf7e571f25c63cfd231d8653`; its production prefix identity remains as above.

Correction01’s three results/receipts and all original A records retain their original actor, source identity and chronology. No workspace CHECK, integration TEST, README fence, lint/docs, release-profile broad suite, coverage, or B/public gate was run in iteration02. The original A overlay remains unaccepted; every S01–S09 row and B/final independent review remain open.

The iteration02 directory’s CC-created files are `cc-intake.md`, the baseline receipt and two raw streams, three final receipts and six raw streams, and this `test-proof-handoff.md`. CDC’s `intake-check.json` is retained under its own attribution and was not edited. No binary was copied into planning artifacts.

All four Cargo child processes have ended. I explicitly return the transferred Note test-only source scope and exclusive absolute target/build ownership to Root. Root still owns all other source, Git/index and external actions; B remains held for its separately governed intake/transfer.

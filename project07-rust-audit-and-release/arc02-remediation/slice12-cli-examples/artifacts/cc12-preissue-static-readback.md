# CC12 static readback of Root-prepared initial12 packet

Status: static feedback only. Formal12 remains unissued; candidate11 is not accepted Source11. No implementation, native run, target, Git, or acceptance work was performed.

## Packet identity and loaded extent

Read all three Root-preparation artifacts in full:

- `/tmp/mt-rs-slice12-root-final-preparation/cc-prompt.md` — SHA-256 `771f5a08c31cc35a9220946ef445b8b9dfe75d0669d229c2d1527f3676e4c104` (188 lines).
- `/tmp/mt-rs-slice12-root-final-preparation/slice-plan.md` — SHA-256 `34552db0dae87a4d9c0bd1390ef664432c50fa349b3fc1d1b2a08e5801ae8e5b` (160 lines).
- `/tmp/mt-rs-slice12-root-final-preparation/ledger.md` — SHA-256 `abfcc928206c0c98608cfe13635eb750289e92ff74a2f55670a70ca7514993a2` (19 lines).

Loaded current immutable-source sections needed for this comparison: candidate11 `harmonize/mod.rs` 1–583 (retained earlier in this turn); `harmonize/functional.rs` 1–142; `voice_leading/min_l1.rs` 1–56; `set_class/mod.rs` 1–18, 31–106, 124–129, 152–158; `mt-cli/src/cli.rs` parser 248–255, `run_oth_modes` 304–365, and its existing opening test 847–858. Loaded canonical published `arc02-remediation/cli-examples-package-design.md` lines 130–145. Earlier CC12 intake plus correction remains the source for the other protected spans; I did not reread all 29 files in this comparison. Root's plan records a separate identity census: 22 unchanged files, three serde-only changes, and four substantive changed public-contract bodies.

## Coherence findings

The API promotion is internally consistent with the current candidate bodies and the recovered CC12 extents. `min_voiced_chord_l1(&VoicedChord, &VoicedChord) -> u32` is the checked edge metric. `Harmonization::new(Vec<VoicedChord>) -> Result<Self, HarmonizationError>` validates and builds the public result; its getters are `chords() -> &[VoicedChord]`, `per_step_movements() -> &[u32]`, and `total_movement() -> u64`. The complete public façade separates factory `HarmonizationError` from orchestration `HarmonizeError`, whose conversions preserve underlying Quintal/Quartal/Harmonization errors. This supports the packet's widened checked summation and typed source-chain policies without any private DP dependency. The current set-class spans also include the full normal/prime-form implementations, Forte lookup and `zero_based` dependency; the corrected spans do not stop in serde or inside `prime_form`.

The supplied-Orbit correction is necessary and bounded. Candidate11 `run_oth_modes` returns the opening-filter result before parsing `orbit_filter`, so an invalid combined request currently bypasses the exact parser. The published design and packet's validate-once-before-selection rule close that hole while preserving opening-only precedence for valid combined filters. The existing opening test checks for `opening:` lines, but the opening branch emits rows without that marker; its loop can therefore pass without checking any row. Replacing it with the specified eight independent literal opening-1 rows is a concrete repair. The planned positive valid-combined equivalence and negative prefix/suffix/empty combined-filter process cases exercise both ordering paths; no grammar or scope expansion is implied.

The packet's application-before-stdout contract is compatible with its typed error and MIDI boundaries: complete domain/result work and text/MIDI validation/encoding precede requested path write; successful path confirmation precedes a single stdout write/flush. Thus only a direct output BrokenPipe can be quiet status 0, while prior application/file/encoding failures remain typed status 1 even with closed stdout; valid file export completes before a later stdout EPIPE. The finite raw-before-narrowing MIDI checks and typed midly Vec-writer error fit this ordering. Expected widened out-of-range placement remains the sole skip (`Ok(None)`); genuine checked root/cycle/construction errors propagate. The helper contract does not authorize adding lint/warning allows to satisfy these cases; preserve the packet's no-new-allow restriction.

No contradiction or missing binding contract surfaced in this bounded comparison. The new plan's corrected spans align with the retained correction. Candidate11 and this preparation are not evidence of accepted11, native execution, implementation readiness transfer, or formal12 issuance.

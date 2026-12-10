# CC07 import-warning refinement: static preparation

Status: **preparation only**. The refinement remains unissued and unexecuted. No live Source/planning body was read. No Source, planning, Git, index, ref, native, compiler, Cargo, or target action was performed.

## Read scope and provenance

I read the unissued `/tmp/mt-rs07-warning-refinement-draft.md` in full. It is a draft, not authority to act. Its actual issue must supply the post-08 accepted source identity, current source inventory/tree/lock, and exclusive custody.

All project text below came through read-only immutable Git object reads:

- Source: `4871c6b139049f1cfab44511aa5a909f176bfcb1`.
- Planning: `d93e7ed060bff4c318446731c99cb2179aae7877` (the supplied `d93e7ed` prefix).

Planning text read in full: original07 `slice-plan.md` (84 lines), `ledger.md` (15), initial `cc-prompt.md` (166), `cc-prompt-iteration01.md` (31), `cdc-verification.md` (121), and `cdc-retrospective.md` (30). Also read the complete `core-design.md` §8 and its 16-line “Core follow-through: isolated import warning and A04 composition” appendix (lines 213–228), plus the full 19-line public composition `Cargo.toml` and 105-line `src/main.rs` template. The larger core-design remainder is not needed for this bounded import follow-through.

Immutable raw-warning evidence read: original07 C1 `gate-02.stderr` and `gate-03.stderr`; both identify the same unused `VoiceMovement` import at `crates/mt/tests/voice_leading/test_voice_leading.rs:4:68`. The verification record documents those test gates exited successfully. The warning was therefore visible in default/MIDI test runs; the workspace lint configuration can mask it by unifying serde.

Source text read at the immutable source commit:

- Entire `crates/mt/tests/voice_leading/test_voice_leading.rs`: all 682 lines, in four bounded ranges (1–170, 171–340, 341–510, 511–682).
- Entire `crates/mt/src/voice_leading/mod.rs` (151 lines), `crates/mt/src/voice_leading/min_l1.rs` (58), `crates/mt/tests/voice_leading/test_min_l1.rs` (full file), root `Cargo.toml` (3), `crates/mt/Cargo.toml` (31), `crates/mt-cli/Cargo.toml` (full file), and root `Makefile` (full file).

## Cause and exact proposed repair

The test-owner’s unconditional grouped import includes `VoiceMovement`, but its only uses are two type annotations inside the `#[cfg(feature = "serde")]` test at the end of the module. This creates an unused import under configurations without serde. It is a test import boundary cleanup, not an algorithm, public API, or Slice08 defect.

After formal issue and full custody transfer, the exact one-file change is:

1. Remove `VoiceMovement` from the existing unconditional `use theory::voice_leading::{...};` group.
2. Add the module-level conditional import:
   ```rust
   #[cfg(feature = "serde")]
   use theory::voice_leading::VoiceMovement;
   ```

Preserve all remaining bytes and test bodies in that file. No allow/ignore, new test, formatting churn, other file, dependency/config/lock edit, or change to the four-path accepted08 product is authorized by this preparation. The original07 allowance is the fifth input, this single existing test file.

## Required execution proof at the later issued baseline

1. Before editing, run the exact scoped warning-denial baseline:
   `cargo clippy -p music-comp-mt --no-default-features --all-targets --locked -- -D warnings`.
   Record the full argv, cwd, toolchain, stdout/stderr, and exit. It must fail on the actual unused-import warning. A setup or unrelated failure does not establish the finding; stop if it does not reproduce cleanly.
2. Make only the two import-line edits above.
3. Run `cargo fmt --all -- --check`.
4. Run isolated library Clippy, each with `--all-targets --locked -- -D warnings`, for:
   - `--no-default-features`
   - `--no-default-features --features midi`
   - `--no-default-features --features serde`
   - `--all-features`

Use the actual later-issued paths, accepted08 source/lock, environment, and target custody. Record exact argv/cwd/exit and complete warning streams. Do not infer isolated feature success from workspace lint.

Refresh the two original07 lexical projections against the full current tracked Rust/Markdown source-path population and record complete path/line/source rows, exact commands, cwd, exit, denominator, and any errors. The query patterns are:

- `minimal_movement|VoiceLeading|VoiceMovement|min_voiced_chord_l1`
- `total_distance|\.semitones|voice_leading|positional|PERMS`

Classify each current match exactly once under the existing original07 taxonomy. The prior counts (93/11 and 80/14 in the C2 record) are historical: moving the import changes line numbers and current results must be derived, not copied. The JSON fixture is part of the complete source inventory but not the Rust/Markdown query denominator. Do not introduce a new query framework.

## Preservation and evidence limits

Keep all earlier prompts, failed history, C1/C2 records, and source provenance intact. The original07 record says independently reproduced S01–S07 were retained at their original identity/date through WV05 when the C2 correction changed records only and source/contracts stayed unchanged. This proposed import repair changes the compiler-lint state. It requires fresh baseline and post-change Clippy evidence; it does not by itself alter runtime behavior or the public composition contract. At the later review, assess unaffected prior runtime evidence against its exact original identity and current applicability; independent CDC decides retention. Do not relabel doer-attested evidence as independent.

The import fix is not independent Slice08 runtime proof and not A04 composition acceptance. The composition consumer template is a distinct public-consumer proof. The planning appendix records Root’s five passing author-QA composition runs as author QA only; they do not replace a future independent CDC gate.

## Still unproved; required before any edit

This note does not establish the currently accepted/integrated08 Source commit, exact current tree/input inventory and lock, issue identifier/prompt, exclusive live-source and target custody, current toolchain, exact post-08 query rows, or whether the baseline still reproduces. These facts must come from Root’s later formal issue and current promoted Source facts. The draft must not be treated as issued, and this preparation does not claim refinement02 issued, executed, reviewed, or accepted. Original07 remains at 1/5 until that future process actually occurs.

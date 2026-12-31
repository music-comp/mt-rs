# Arc01 independent composition check

No blocking composition defect found at `a1f49957bfe28f40a1404d5abdafc0efb839fd08`.

Both increments work together through the public API from one fresh downstream Rust client. Spelling, signed registered sound, checked narrowing to `Note` and checked MIDI conversion remain distinguishable in the same workflow. This is a technical composition review. Slice02's individual CDC review, ledger reconciliation and Duncan's acceptance remain separate.

## Revision and package

Read-only source head was `a1f49957bfe28f40a1404d5abdafc0efb839fd08` and planning head was `23f53e7df495a2561f9179c7098c0524e00b432c`. Read both AGENTS.md files, the arc plan and ledger, both increment contracts, Slice01's findings and independent review, the current note contracts, tests, example and scoped Tonal records.

The extracted `target/package/music-comp-mt-0.9.0/.cargo_vcs_info.json` records the same full source SHA. Direct `cmp` checks confirmed its `src/note/mod.rs`, `src/note/pitch.rs` and `examples/one_key_two_names.rs` match the live source exactly. The source was clean. Existing untracked planning outputs were observed and left untouched.

The coordinator preserved the [independent client](src/main.rs), [portable manifest](Cargo.toml), lockfile and [default](default.txt) and [MIDI](midi.txt) results here. The only direct dependency is the extracted package. The [boundary comparison](../findings.md) and [slice review](../../cdc-verification.md) record the later reconciliation.

## Row results

| Row | Composition result |
|---|---|
| A01-01 | Pass. B3, Cb4 and C♭4 retain their different tokens and written octaves while sharing sound 59. Parsed Cb and C♭ have equal structural spelling. B#3, B♯3 and C4 give 60. |
| A01-02 | Pass. B#2 gives class 0 and sound 48, while B#3 and C4 give class 0 and sound 60. The same public comparison exposes the register distinction. |
| A01-03 | Pass. C-1 and G9 give MIDI 0 and 127. Cb-1 and G#9 remain valid registered notes at -1 and 128 and return `MidiPitchOutOfRange`. Malformed text returns `InvalidPitch`. Textual conversion works without the midi feature. The feature-enabled run also checked `Note::midi_pitch` wherever a Note can be constructed. |
| A01-04 | Pass. A single complete parse supplies the preserved pitch token and signed octave. Existing Pitch parsing and `u8::try_from(registered.octave).map(...)` preserve spelling and explicitly reject -1, 256 and the signed parser extremes as Note octaves. C32768 and C-32769 fail the parser. No narrowing cast or second full-note parser is needed. |
| A01-05 | Pass within the touched composition. Sound construction uses PeriodicScale and integration, decomposition uses cyclic translation, and narrowing uses checked standard conversion. The independent client contains literal musical fixtures and no mathematical reference implementation. One registry discrete-maths 0.2.0 resolved with checksum `76b42580c97314ec6650fa9f227e53b4877abc92eb74ec38fdcc379320a8aa2c`. |
| A01-06 | Pass for local package replay. The extracted example runs without extra features and matches Slice02's recorded lesson byte for byte. The fresh client reproduces the opening, B#2 variation and boundary distinctions without any planning dependency. The example-index source link resolves locally. Existing packaged README URLs target the release branch and do not establish publication of this new lesson. |
| A01-07 | Technical composition passes on one revision. The original spelling comparison and later boundary comparison retain the same public contracts. Arc02 can receive B3/F4 and C♭4/F4 with exact spellings, written registers and sounds 59/65. This check does not close the row before Slice02 review and root reconciliation. |
| A01-08 | The opening evidence has the requested row coverage and an appropriately limited claim. The client independently confirmed MIDI 61 as C♯4 and an explicitly direction-selected Db4 at the same sound. The boundary results here extend the concrete N01/N06–08/N16 evidence. Root and CC still own preserving and linking that update in the canonical records. No full Tonal parity is established. |

The crucial cross-check is C-1 versus G#9. C-1 fits MIDI while failing Note's written octave range. G#9 fits Note while failing MIDI. A single ordered workflow demonstrates both outcomes without conflating syntax, written representation and sound eligibility. The public contracts at `crates/mt/src/note/mod.rs:96`, `:143`, `:161` and `:189` support that distinction. The checked client uses those contracts directly.

## Executed evidence

Ran from `/private/tmp/mt13-kickoff.Bcc4cT/composition` on Rust 1.95.0. Initialized its lockfile offline, then all runs were offline and locked.

```text
cargo generate-lockfile --offline
cargo run --offline --locked --quiet --target-dir target/default > default.txt
cargo run --offline --locked --quiet --features midi --target-dir target/midi > midi.txt
cargo run --offline --locked --quiet --target-dir target/default --example packaged_lesson > packaged-lesson.txt
cargo tree --offline --locked -i music-comp-discrete-maths
```

All five commands exited zero. Both client runs passed 15 literal valid-note cases, structural and sound comparisons, malformed and overflow cases, and the sharp/flat MIDI-61 variation. The midi run additionally checked the feature-gated object conversion against the textual conversion for every representable Note. The packaged lesson output exactly matched `slice02-find-the-boundary/artifacts/lesson.txt` by `diff -u` with exit zero.

## Tonal scope and limits

Slice01's table covers N01–02, N06–12, N16–17, U01 and L01. It distinguishes typed parsing from dynamic guards, name preservation from normalization, pitch-class equivalence from requested respelling, and direction-based flat spelling from a dedicated MIDI formatter. N09's sharp default differs from Tonal's flat default. The Db4 result requires the caller to select descending spelling and combine it with the recovered octave. Integer signatures establish no decimal or rounding policy.

N10 and N17 describe existing harmonic-analysis reports and explicitly defer general frequency conversion, tuning and rounding parity to acoustics. N12 and U01 leave list sorting and spelling-sensitive duplicate policy unresolved. N11 leaves requested-destination enharmonic respelling unresolved. Those limitations are correctly recorded and do not require extra implementation in Arc01. This check did not execute Tonal or independently validate the acoustics claims.

No full feature/toolchain matrix, workspace suite, release comparison or provider-suite rerun was performed here. The individual reviewers and root own those checks. The source and planning trees were read-only throughout. There was no general mathematics reimplementation, delegation, external action, Git mutation, release authorization or acceptance on Duncan's behalf.

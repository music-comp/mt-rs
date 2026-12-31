# Slice02 · Find the boundary

[Arc](../arc-plan.md) · [Ledger](ledger.md) · [Assignment](cc-prompt.md) · [Mathematics](../../mathematics.md)

Prepared 31 December 2026. Hold issuance until root records Slice01 acceptance. Source starts at `fccdcf6dacb94017c33e1d7a1eec2c31d039a610` on `feature/one-key-two-names`. CC works in `/private/tmp/mt13-kickoff.Bcc4cT/cc02` with private planning. Root owns live integration, Git indexes, commits and external actions. CDC independently reviews the integrated candidate.

Extend the existing lesson so a caller can distinguish a valid spelling, registered sound, checked MIDI eligibility and representability as `Note`. Existing parsing and checked integer conversion suffice. Add no public API, parser, dependency, spelling policy or interval change.

## Binding behavior

| Input | Registered octave | Sound | MIDI | Narrowing written octave to Note |
|---|---|---|---|---|
| B♯2 | 2 | 48 | 48 | succeeds |
| B♯3 | 3 | 60 | 60 | succeeds |
| C4 | 4 | 60 | 60 | succeeds |
| C-1 | -1 | 0 | 0 | fails |
| G9 | 9 | 127 | 127 | succeeds |
| Cb-1 | -1 | -1 | MidiPitchOutOfRange with -1 | fails |
| G#9 | 9 | 128 | MidiPitchOutOfRange with 128 | succeeds |
| C256 | 256 | 3084 | MidiPitchOutOfRange with 3084 | fails |

`C32768` and `C-32769` return `InvalidPitch` from the signed parser. H4 remains malformed. Keep the valid extreme parser regressions. Negative sound does not mean malformed syntax, and a valid `Note` need not fit MIDI.

Use `parse_registered_note` once for each complete input. Parse its preserved name with the existing `Pitch` parser. Apply `u8::try_from(registered.octave).map(|octave| Note::new(pitch, octave))`. Handle its conversion failure explicitly. Never use a narrowing cast or reparse the full input to obtain a `Note`. Use existing `parse_midi_pitch` for textual MIDI checks and feature-gated `Note::midi_pitch` for representable notes. Preserve error categories and feature availability. All mathematical calculations remain provider-owned. Expected values above are literal musical fixtures.

Extend `crates/mt/examples/one_key_two_names.rs` and `crates/mt/tests/one_key_two_names.rs`. Preserve the complete opening comparison. Add a prediction about B♯2 versus C4, reveal the same class with different sound, then show range and narrowing failures with clear labels. Clarify relevant rustdoc and the existing `docs/examples.md` entry only where necessary. Do not duplicate the lesson or revise unrelated syntax, tuning or sorting. The E𝄫 glyph observation belongs to Arc03 and is not a parser commission.

Use `artifacts/findings.md` for intake, provider continuity, N01/N06–08/N16 boundary updates and deferred Tonal contracts. Use `artifacts/results.txt` for commands and results. Write the closing report after execution. These files and this slice ledger are the private planning mutation scope. Preserve issued prompts. Root bubbles findings to A01-02–07 and the existing comparison row. Arc02 receives B3/F4 and C♭4/F4 with checked spelling, register and sound. Independent arc composition and Duncan's acceptance remain open.

The source-grounded design reuses the verified Slice01 parser, error types, feature gates and provider. Checked narrowing makes the failure visible without a new conversion API. Literal tests distinguish register loss from MIDI loss. Native Cargo tests and package replay provide proportionate proof.

Current assignment is `cc-prompt.md`, prepared for root issue after Slice01 reconciliation. No earlier Slice02 assignment exists.

# Slice02 findings

## Intake and contract

Source `fccdcf6dacb94017c33e1d7a1eec2c31d039a610` and planning `23f53e7df495a2561f9179c7098c0524e00b432c` were clean. Read both AGENTS files, the complete assignment, slice plan and ledger, Arc01 plan and ledger, mathematics register and Slice01 CDC verification. Read the integrated note definitions, example and public tests. Read the teaching study’s first page and project delivery section. Applied Rust guidance AP-09, AP-25, DC-05 and DC-09 and testing’s Proportionate Proof.

`RegisteredNote` preserves the entered pitch token, signed written octave and signed sound coordinate. The parser accepts i16 octaves and stores them as i32. `Pitch` supplies the class. `parse_midi_pitch` checks sound against MIDI bounds. The checked conversion of the written octave to u8 determines whether `Note` can represent the spelling. `Note::midi_pitch` is available with midi enabled and checks sound independently. These limits produce different results for C-1 and G#9. The example uses the existing public parser and `u8::try_from` with an explicit failure branch. No conversion API is needed for the task.

The example and tests use literal musical answers. The integrated M1 operations remain `PeriodicScale::shift`, `integrate`, `differences` and `translate_with_carry`. No general arithmetic was added. Source and fresh package client resolve registry `music-comp-discrete-maths 0.2.0`, checksum `76b42580c97314ec6650fa9f227e53b4877abc92eb74ec38fdcc379320a8aa2c`, provider tag `8aa82260acb8352100c041dd85f25df7531a9b37`.

## Boundary comparison

Reference is the preserved [Tonal 6.20.2 inventory](../../../../project12-harmony-and-coverage/arc01-compare-release-paths/slice01-assess-0.9.0/artifacts/tonal-functions.md). The [Slice01 findings](../../slice01-read-and-compare/artifacts/findings.md) retain the opening dispositions. Results here use default features at `fccdcf6d` plus the Slice02 example and test changes.

| Reference | Public route and literal result | Disposition |
|---|---|---|
| N01 · note, tokenizeNote, stepToLetter, accToAlt, altToAcc, chroma, height | `parse_registered_note` and `Pitch::try_parse` retain B♯, octave 2, B with alteration 1, class 0 and sound 48. C-1 has sound 0 and C256 has sound 3084. | Partial. Typed fields expose the musical information. Full token and glyph conversion policies remain separate. |
| N06 · midi | `parse_midi_pitch` gives 0 for C-1 and 127 for G9. | Equivalent for these valid text inputs. Object use requires a representable `Note` and the midi feature. |
| N07 · get, name, names, pitchClass, chroma, accidentals, octave | B♯3 retains token B♯, octave 3, class 0 and sound 60. B♯2 retains octave 2 and sound 48. | Partial. Catalogue enumeration and normalisation remain unverified. |
| N08 · midi | C4 gives 60. C and H4 return `InvalidPitch`. C-1 gives 0, while Cb-1 gives `MidiPitchOutOfRange` with −1. | Equivalent musical values for these examples, with explicit Rust errors. |
| N16 · isMidi, toMidi, chroma, midiToNoteName | `parse_midi_pitch` rejects G#9 with sound 128 and C256 with sound 3084. `u8::try_from` rejects written octaves −1 and 256. G#9 fits `Note` and fails MIDI. | Partial. Numeric formatting and direction were checked in Slice01. Decimal policy remains unverified. |
| N09, N11 | MIDI 61 sharp and descending flat spelling remain covered by Slice01. B♯2 and C4 share class 0 at different sounds. | Partial. Requested-destination respelling remains unverified. |
| N10, N17 | Existing harmonic comparison reports nearest grid values with a supplied reference pitch. | Partial. Continuous MIDI, rounding and tuning policies remain acoustics work. |
| N12, U01, L01 | Existing typed parsing retains tokens. Equal sound can accompany distinct spelling. | Sorting and duplicate policy remain unverified. Legacy name guards retain Slice01’s typed boundary. |

The signed parser accepts C32767 and C-32768 with sounds 393216 and −393204. C32768 and C-32769 return `InvalidPitch`. H4 fails for its letter. The E𝄫 glyph issue remains with Arc03 and does not alter accepted Ebb or E♭♭ input. No Tonal parity claim is made.

## Handoff

The complete lesson composes both increments. Arc02 receives B3/F4 and C♭4/F4 with sounds 59 and 65 and their distinct written endpoints. Interval inversion remains Arc02 work. Independent integrated review and Duncan’s arc decision remain open.

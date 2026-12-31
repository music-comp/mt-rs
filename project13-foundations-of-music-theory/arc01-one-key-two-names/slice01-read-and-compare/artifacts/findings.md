# Slice01 findings

## Intake

Source `80f6dccbbdc43b445b83660a1fa51fca8f7210b9` was clean. Planning `5f020a0e2ef3ba149acda7f66870cd828bb7fcd9` contained the installed kickoff packet. Read both AGENTS files, the complete assignment, slice and arc plans and ledgers, readiness and mathematics register. Read project outcome, roadmap and delivery, the teaching study’s first page and textbook guidance, the selected Tonal rows and comparison guidance. Read the note and pitch definitions, register tests, public note tests, package manifest and both documentation guides. The provider definitions and named Rust and testing guidance informed the implementation. The harmonic comparison and periodic tuning sources apply to N10 and N17. Future interval, signed narrowing and timing work remains outside this slice.

`note/mod.rs` distinguishes the u8 written octave in `Note` from the i16 parser octave stored as i32 in `RegisteredNote`. The latter retains the trimmed input’s pitch token. `note/pitch.rs` stores a letter and i8 alteration, displays ASCII accidentals and accepts complete tokens without trimming. `Note` display omits the octave. Parsing rejects malformed text with `InvalidPitch` and checks MIDI range separately. Equal pitch classes do not imply equal spelling or equal registered sound.

M1 uses a cached singleton `CyclicSet` and `PeriodicScale::shift` for written C, then `integrate` for the natural and altered sound. `translate_with_carry` decomposes sound, and `integrate` applies the octave origin. The spelling solver uses `differences` and preserves its `UnrepresentableNote` target. Pitch normalization uses the existing transpose wrapper. Token steps use checked provider integration and i8 conversion. The exhaustive register test consumes the same provider and is correlated evidence. Literal public examples provide separate musical targets. Fixed bounds justify the internal invariant checks. Caller input still returns the established errors.

The locked registry provider is `music-comp-discrete-maths 0.2.0`, tag revision `8aa82260acb8352100c041dd85f25df7531a9b37`, checksum `76b42580c97314ec6650fa9f227e53b4877abc92eb74ec38fdcc379320a8aa2c`. No dependency or public API changes. CDC review and root integration remain separate.

## Tonal 6.20.2 comparison

Reference rows are in [the pinned inventory](../../../../project12-harmony-and-coverage/arc01-compare-release-paths/slice01-assess-0.9.0/artifacts/tonal-functions.md). Results below use candidate base `80f6dccb` with the Slice01 working changes. Public calls use default features unless stated. Literal checks are in `one_key_two_names` and the existing note tests. No JavaScript was run.

| ID | Reference task and input | Rust route and observed result | Disposition |
|---|---|---|---|
| N01 | note, tokenizeNote, stepToLetter, accToAlt, altToAcc, chroma, height with C♭4 | `parse_registered_note`, `Pitch::try_parse`, fields and `as_u8` give C♭, 4, C/−1, 11, 59. `NoteLetter::from_index` maps letter indices and `Pitch` display uses ASCII. Tokenization and formatting are split across public types. | Partial, no standalone token tuple or general glyph conversion contract. |
| N02 | isNamedPitch, isPitch with C and H4 | `Pitch::try_parse("C")` succeeds, `parse_registered_note("H4")` returns `InvalidPitch`. | Partial, typed Rust input replaces dynamic object guards. |
| N06 | midi C4 | `parse_midi_pitch("C4")` gives 60. | Equivalent for text example. Object input requires `Note::new` and `midi_pitch` with midi enabled. |
| N07 | get, name, names, pitchClass, chroma, accidentals, octave with B♯3 | `parse_registered_note` and parsed `Pitch` give token B♯, letter B, alteration 1, octave 3, class 0 and sound 60. | Partial. Name enumeration and Tonal normalization are unverified. |
| N08 | midi C4 and C | `parse_midi_pitch` gives 60 and `InvalidPitch`. | Equivalent musical answer with explicit error for missing register. |
| N09 | fromMidi, fromMidiSharps with 61 | `midi_name(61)` gives C♯4. `Pitch::from_u8_with_direction(61, Direction::Descending)` gives Db. Combining it with the parsed octave yields Db4 at 61. | Partial. Sharp default differs from Tonal’s flat default. Client supplies direction and octave formatting. Fractional input is outside the integer signature. |
| N10 | freq, fromFreq, fromFreqSharps | `HarmonicAnalysis::from_note("A4", options)` uses the reference grid. `from_frequency` compares raw Hz and returns nearest labelled notes. | Partial. These analysis reports do not provide general reverse spelling APIs or Tonal rounding policies. Route tuning to acoustics. |
| N11 | simplify, enharmonic with B and C♭, B3 and C♭4 | `Pitch::is_enharmonic_to` is true. Registered sound values both equal 59. `midi_name(59)` gives B3. | Partial. Canonical naming loses spelling. Requested-destination respelling remains unverified. |
| N12 | ascending, descending, sortedNames, sortedUniqNames with B3, Cb4, C♭4 | Registered sound keys all equal 59 while tokens differ. | Partial. No matching public list sorting and spelling-sensitive duplicate policy identified. Leave policy to later design. |
| N16 | isMidi, toMidi, chroma, midiToNoteName with 61 | `midi_name(61)` succeeds as C♯4, `parse_midi_pitch("C♯4")` gives 61 and `Pitch::as_u8` gives 1. `midi_name` checks range. | Partial. Numeric validation is exposed through the checked formatter. Decimal policy remains unverified. |
| N17 | freqToMidi, midiToFreq at supplied A4 | `HarmonicAnalysis` accepts `HarmonicOptions::reference_pitch`, reports nearest grid frequency, deviation and optional conventional MIDI projection. | Partial. No general continuous MIDI conversion established. Tuning and rounding remain acoustics work. |
| U01 | sortedNoteNames, sortedUniqNoteNames with repeated Cb4 and C♭4 | `RegisteredNote` retains distinct names and equal sound. | Partial. No public spelling-sensitive list policy identified. |
| L01 | legacy isNamed | `Pitch::try_parse` checks pitch tokens, `parse_registered_note` checks complete notes. | Legacy. Same typed boundary as N02. |

These are scoped observations. They do not establish full Tonal parity. No new sorting, tuning or respelling implementation was added.

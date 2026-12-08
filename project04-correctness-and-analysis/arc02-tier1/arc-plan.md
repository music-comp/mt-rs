# Tier1 enhancements

Status: historical-reconstructed-unverified.



## Historical capability and source

Original authority: `docs/design/06-final/0001-music-theory-library-comprehensive-audit-fix-and-enhancement-plan.md`. Resolve preserved bytes via the migration manifest.

## Part II: Consumer Audit — Calculations & MCP Tools

### What Calculations Are Needed (to prevent hallucinations)

| # | Calculation | Current Status | Priority |
|---|------------|---------------|----------|
| 1 | Notes in a named chord | EXISTS: `Chord::new().notes()` | -- |
| 2 | Notes in a named scale | EXISTS: `Scale::new().notes()` | -- |
| 3 | Interval from semitone count | EXISTS: `Interval::from_semitone()` | -- |
| 4 | Transpose note by interval | EXISTS: `Interval::second_note_from()` | -- |
| 5 | **Interval between two notes** | MISSING | Tier 1 |
| 6 | **Diatonic chords of a key** | MISSING | Tier 1 |
| 7 | **Roman numeral analysis** | MISSING | Tier 1 |
| 8 | **Scale identification from notes** | MISSING | Tier 1 |
| 9 | **Chord identification (improved)** | PARTIAL (no inversion detection) | Tier 1 |
| 10 | **Enharmonic equivalence API** | IMPLICIT (as_u8 comparison) | Tier 1 |
| 11 | **Common tones between chords** | MISSING | Tier 2 |
| 12 | **Voice-leading distance** | MISSING | Tier 2 |
| 13 | **Chord-scale compatibility** | MISSING | Tier 2 |
| 14 | **Pivot chord finding** | MISSING | Tier 2 |
| 15 | **Neo-Riemannian transforms** | MISSING | Tier 3 |
| 16 | **Pitch-class set operations** | MISSING | Tier 3 |

### MCP Tools to Add (calling the library as dependency)

#### Tier 1 — Essential for basic correctness

**`get_scale_notes`** — Generate notes of a named scale

- Params: `{ tonic: string, mode: string, direction?: "ascending"|"descending" }`
- Returns: `{ notes: string[], intervals: string[], scale_type: string }`
- Library: `Scale::from_regex() -> .notes()`

**`get_chord_notes`** — Generate notes of a named chord

- Params: `{ root: string, quality: string, number?: string, inversion?: number }`
- Returns: `{ notes: string[], quality: string, intervals: string[] }`
- Library: `Chord::from_regex() -> .notes()`

**`get_interval`** — Calculate interval between two notes (**NEW library function**)

- Params: `{ from: string, to: string }`
- Returns: `{ semitones: number, quality: string, number: string }`
- Library: NEW `Interval::between(Pitch, Pitch) -> Interval`

**`transpose`** — Transpose note(s) by interval (**NEW library function**)

- Params: `{ notes: string[], interval: string, direction: "up"|"down" }`
- Returns: `{ original: string[], transposed: string[] }`
- Library: NEW `Pitch::transpose(Interval, Direction) -> Pitch`

**`get_diatonic_chords`** — Chords built on each scale degree (**NEW module**)

- Params: `{ tonic: string, mode: string, chord_type?: "triad"|"seventh" }`
- Returns: `{ chords: [{ degree: number, roman: string, root: string, quality: string, notes: string[] }] }`
- Library: NEW `harmony::diatonic_chords(&Scale, Number) -> Vec<DiatonicChord>`

**`identify_chord`** — Identify chord from notes (improved)

- Params: `{ notes: string[] }`
- Returns: `{ matches: [{ root: string, quality: string, inversion: number }] }`
- Library: Enhanced `Chord::identify(&[Pitch]) -> Vec<ChordMatch>`

**`identify_scale`** — Find scales containing given notes (**NEW library function**)

- Params: `{ notes: string[] }`
- Returns: `{ matches: [{ tonic: string, mode: string }] }`
- Library: NEW `Scale::identify(&[Pitch]) -> Vec<(Pitch, Mode)>`

**`check_enharmonic`** — Check enharmonic equivalence

- Params: `{ note_a: string, note_b: string }`
- Returns: `{ equivalent: bool, spellings: string[] }`
- Library: NEW `Pitch::is_enharmonic_to(&Pitch) -> bool`

**`analyze_roman_numerals`** — Label progression with Roman numerals (**NEW module**)

- Params: `{ key_tonic: string, key_mode: string, chords: string[] }`
- Returns: `{ analysis: [{ chord: string, roman: string, function: string }] }`
- Library: NEW `analysis::roman_numeral(&Scale, &Chord) -> RomanNumeral`

#### Tier 2 — Important for comprehensive theory

**`get_common_tones`** — Notes shared between two chords/scales

- Library: NEW `harmony::common_tones(&[Pitch], &[Pitch]) -> Vec<Pitch>`

**`get_voice_leading`** — Minimal voice-leading between two chords

- Library: NEW `voice_leading::minimal_movement(&[Note], &[Note]) -> VoiceLeading`

**`get_chord_scale_compatibility`** — Scales compatible with a chord

- Library: Reuses `Scale::identify` logic

**`find_pivot_chords`** — Common chords between two keys

- Library: NEW `harmony::pivot_chords(&Scale, &Scale) -> Vec<PivotChord>`

#### Tier 3 — Advanced/specialized

**`neo_riemannian_transform`** — P, R, L operations on triads

- Library: NEW `neo_riemannian` module

**`set_class_operations`** — Prime form, Forte number, T_n, I_n, interval vector

- Library: NEW `set_class` module

### Infrastructure: Serde Serialization

Add `serde` feature flag; derive `Serialize`/`Deserialize` on all public types. This is the bridge between the library and the MCP server. Must be done before any MCP tool work.

---

## Slice decomposition

- [Pitch Utilities — `is_enharmonic_to()` and `letter_distance()`](slice01-pitch-utilities-is-enharmonic-to-and-letter-distance/slice-plan.md) — extracted original scope; acceptance unknown.
- [Letter-Aware `Interval::between()`](slice02-letter-aware-interval-between/slice-plan.md) — extracted original scope; acceptance unknown.
- [`Scale::identify()` — Find Scales from Notes](slice03-scale-identify-find-scales-from-notes/slice-plan.md) — extracted original scope; acceptance unknown.
- [Enhanced `Chord::identify()` with Inversions](slice04-enhanced-chord-identify-with-inversions/slice-plan.md) — extracted original scope; acceptance unknown.
- [`harmony` Module — Diatonic Chord Generation](slice05-harmony-module-diatonic-chord-generation/slice-plan.md) — extracted original scope; acceptance unknown.
- [`analysis` Module — Roman Numeral Labeling](slice06-analysis-module-roman-numeral-labeling/slice-plan.md) — extracted original scope; acceptance unknown.
- [Serde Serialization Feature](slice07-serde-serialization-feature/slice-plan.md) — extracted original scope; acceptance unknown.
- [`Pitch::transpose()` — Basic Transposition](slice08-pitch-transpose-basic-transposition/slice-plan.md) — extracted original scope; acceptance unknown.

## Dependencies and verification

The original phase/task sequence and dependencies govern the reconstruction. Numeric directory order is a stable migration identifier; no historical branch or acceptance boundary is inferred from it. Source design has priority over implementation details; conflicts and known spec deviations remain in the preserved source. Composition has not been independently reconstructed.

## Version history

- 2026-12-08 v1.0 — Historical source grouping; no newly commissioned implementation.

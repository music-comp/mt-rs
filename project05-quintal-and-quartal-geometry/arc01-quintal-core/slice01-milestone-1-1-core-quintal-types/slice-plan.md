# Milestone 1.1: Core Quintal Types

Status: historical-reconstructed-unverified. Reconstructed on 2026-12-08 from surviving source at `12dc43f2648333edff2a89a9b57052ee8cd56202`. This is a historical planning record, not a new execution assignment.

## Source authority and preserved evidence

- `docs/dev/quintal/0004-milestone-1.1-core-quintal-types.md` → [`historical-primary`](artifacts/originals/docs/dev/quintal/0004-milestone-1.1-core-quintal-types.md); SHA-256 `a0fd843a94f707b0da0eb002f54f497418dfd15a6205b654f9839bcdd69ff1b0`.
- `docs/dev/quintal/0001-phase-1-quintal-fiber-bundle-core-types-enumeration.md` → [`historical-primary`](artifacts/originals/docs/dev/quintal/0001-phase-1-quintal-fiber-bundle-core-types-enumeration.md); SHA-256 `a7def5ffa95417cac2c366fe4c47f3418567255f19ef0c89dc0c128a94cc7921`.
- `docs/design/06-final/0005-quintal-fiber-bundle-implementation-project-plan.md` → [`historical-primary`](artifacts/originals/docs/design/06-final/0005-quintal-fiber-bundle-implementation-project-plan.md); SHA-256 `51375b56ff802f62f7ac5626b07dcea5cfc3c2fa818abfcea074defe5aa64e22`.

Original references, source metadata and historical instructions remain unchanged in the original. Extracts below retain the source wording; this wrapper supplies migration context only. No `cc-prompt.md` is fabricated.

## Historical scope and method

Original source: `docs/dev/quintal/0004-milestone-1.1-core-quintal-types.md`.

# Milestone 1.1: Core Quintal Types

## Detailed Plan

New module `mt/src/quintal/` with foundational types for the quintal fiber bundle project.

### Files to create

- `mt/src/quintal/mod.rs` — Module root, re-exports (~30 lines)
- `mt/src/quintal/error.rs` — `QuintalError` enum (~40 lines)
- `mt/src/quintal/types.rs` — `PcChord`, `VoicedChord`, `IntervalStructure`, `FiberClass` (~220 lines)

### Files to modify

- `mt/src/lib.rs` — add `pub mod quintal;`
- `mt/tests/tests.rs` — add `mod quintal;`

### Types

**`QuintalError`** (`error.rs`):

```rust
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum QuintalError {
    PitchClassOutOfRange(u8),
    DuplicatePitchClasses,
    WrongCardinality(usize),
    NotAscending,
}
```

Display + Error impls. Follow `ChordError` pattern from `mt/src/chord/mod.rs`.

**`IntervalStructure`** (`types.rs`) — newtype `(u8, u8, u8)`:

- Derives: `Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord` + serde cfg_attr
- `new(a, b, c) -> Self`
- `is_legal() -> bool` — each component in {6, 7, 8}
- `intervals() -> [u8; 3]`

**`PcChord`** (`types.rs`) — `{ pcs: [u8; 4] }` (sorted ascending, 0-11, unique):

- Derives: `Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord` + serde cfg_attr
- `new(pcs: [u8; 4]) -> Result<Self, QuintalError>` — validates range, uniqueness, sorts
- `from_unsorted(pcs: &[u8]) -> Result<Self, QuintalError>` — validates cardinality, range, uniqueness, sorts
- `interval_structure() -> Option<IntervalStructure>` — finds valid quintal ordering
- `is_legal() -> bool` — any permutation produces 3 intervals all in {6,7,8}
- `pcs() -> [u8; 4]` — accessor

**`VoicedChord`** (`types.rs`) — `{ pitches: [u8; 4] }` (strictly ascending MIDI):

- Same derives as PcChord
- `new(pitches: [u8; 4]) -> Result<Self, QuintalError>` — validates p[0]<p[1]<p[2]<p[3]
- `interval_structure() -> IntervalStructure` — direct: (p[1]-p[0], p[2]-p[1], p[3]-p[2])
- `to_pc_chord() -> PcChord` — each pitch mod 12, sort, construct (projection pi: E->B)

**`FiberClass`** (`types.rs`) — `enum { ClassA, ClassB }`:

- Derives: `Debug, Clone, Copy, PartialEq, Eq, Hash` + serde cfg_attr
- Stub for now; classification logic added in Phase 3

### Test file

- `mt/tests/quintal/mod.rs` — submodule declarations
- `mt/tests/quintal/test_types.rs` — (~200 lines)

### Test cases

| Test | Description | Expected |
|------|-------------|----------|
| `test_pc_chord_new_valid` | `PcChord::new([0, 2, 7, 9])` | Ok, pcs = [0,2,7,9] |
| `test_pc_chord_new_out_of_range` | `PcChord::new([0, 2, 7, 13])` | Err(PitchClassOutOfRange(13)) |
| `test_pc_chord_new_duplicates` | `PcChord::new([0, 2, 7, 7])` | Err(DuplicatePitchClasses) |
| `test_pc_chord_from_unsorted` | `PcChord::from_unsorted(&[9, 0, 7, 2])` | Ok, pcs = [0,2,7,9] |
| `test_interval_structure_cgda` | `PcChord::new([0,2,7,9]).interval_structure()` | Some(IntervalStructure(7,7,7)) |
| `test_is_legal_cgda` | `PcChord::new([0,2,7,9]).is_legal()` | true |
| `test_is_legal_chromatic` | `PcChord::new([0,1,2,3]).is_legal()` | false |
| `test_interval_structure_is_legal` | `IntervalStructure::new(7,7,7).is_legal()` | true |
| `test_interval_structure_not_legal` | `IntervalStructure::new(5,7,7).is_legal()` | false |
| `test_voiced_chord_valid` | `VoicedChord::new([48, 55, 62, 69])` | Ok (C3-G3-D4-A4) |
| `test_voiced_chord_not_ascending` | `VoicedChord::new([55, 48, 62, 69])` | Err(NotAscending) |
| `test_voiced_to_pc_chord` | `VoicedChord::new([48,55,62,69]).to_pc_chord()` | PcChord [0,2,7,9] |
| `test_voiced_interval_structure` | `VoicedChord::new([48,55,62,69]).interval_structure()` | IntervalStructure(7,7,7) |
| `test_saddle_chord` | `PcChord::new([0,2,6,8]).interval_structure()` | Some(IntervalStructure(6,8,6)) |
| `test_saddle_is_legal` | `PcChord::new([0,2,6,8]).is_legal()` | true |

### Existing modules to read for patterns

- `mt/src/chord/mod.rs` — Chord struct, ChordError pattern, constructor style
- `mt/src/interval/mod.rs` — Number/Quality enums, from_semitone(), derives
- `mt/src/note/pitch.rs` — Pitch representation, as_u8(), from_u8()
- `mt/src/set_class/mod.rs` — PitchClassSet, transpose/invert operations
- `mt/src/neo_riemannian/mod.rs` — NROperation enum, NRError pattern

## Concept Cards

### Pitch and Pitch Class (The Complete Musician)

**Quick Definition:** A pitch is a specific musical tone at a particular frequency and register; a pitch class groups together all pitches sharing the same letter name across all octaves.

**Core Definition:** Pitch refers to the relative highness or lowness of sound, generated by a vibrating body. The speed of regularly recurring vibrations (the frequency) determines the pitch. Pitch class refers to all pitches with the same letter name regardless of octave. There are 12 pitch classes in the chromatic system. Pitches at a distance of one or more octaves share the same pitch class and letter name.

---

### Pitch Class (Introduction to Post-Tonal Theory)

**Quick Definition:** A pitch class is a group of pitches related by octave and enharmonic equivalence, all sharing the same (or enharmonically equivalent) letter name.

**Core Definition:** A pitch class is a collection of pitches related by octave and enharmonic equivalence. There are exactly twelve pitch classes in the equal-tempered system, represented by integers 0 through 11. A pitch class is an abstraction and cannot be adequately notated on musical staves; it is "not a single thing; it is a class of things: namely, pitches one or more octaves apart." Pitch classes reside in circular pitch-class space (mod 12), not linear pitch space.

---

### Pitch vs Pitch Class (Open Music Theory)

**Quick Definition:** A pitch is a discrete tone at a specific frequency and octave (e.g., C4), while a pitch class is the group of all pitches related by octave equivalence and enharmonic equivalence (e.g., all Cs, B-sharps, and D-double-flats across all octaves), represented in set theory by integers 0-11 where C=0.

**Core Definition:** In set theory, "class" means "group." Pitch class abstracts away octave and spelling information. The twelve pitch classes are represented with integer notation (0-11, where C=0), visualized on a clock face. This distinction is fundamental to all set-theory operations (Tn, In, etc.).

---

### Set Class (A Geometry of Music)

**Quick Definition:** A set class groups together all chords related by any combination of the five OPTIC symmetries -- including both transposition and inversion -- so that major and minor triads, for instance, belong to the same set class.

**Core Definition:** A set class is an equivalence class formed by all five OPTIC symmetry operations: O, P, T, I, and C. Members share the same sequence of arc lengths on the pitch-class circle, though the sequence may proceed clockwise or counterclockwise. Central to twentieth-century music theory, where composers treated inversionally related chords as equivalent.

---

### Transposition Symmetry (A Geometry of Music)

**Quick Definition:** The T (Transposition) symmetry groups together musical objects that can be transformed into one another by moving all notes in the same direction by the same amount, defining "chord type."

**Core Definition:** Adding T to the OPC symmetries (which define chords) yields OPTC, which defines "chord types" or transpositional set classes. Two chords belong to the same type if one can be rotated into the other in pitch-class space, meaning they share the same sequence of arc-length distances between adjacent notes.

---

### Inversion Symmetry (A Geometry of Music)

**Quick Definition:** The I (Inversion) symmetry groups together musical objects that can be transformed into one another by turning pitch space "upside down," defining the additional equivalence that distinguishes set classes from chord types.

**Core Definition:** Adding I to the OPTC symmetries yields OPTIC, which defines set classes. Inversionally related chords share the same sequence of arc lengths on the pitch-class circle (though potentially in opposite directions). Major and minor triads both divide the circle into arcs of 4, 3, and 5 semitones, just read in opposite directions.

---

### Quartal Harmony (Twentieth-Century Harmony)

**Quick Definition:** A harmonic system in which chords are built by superimposing intervals of the fourth, creating a distinctly twentieth-century sound that stems from both triadic ornamentation and medieval polyphony.

**Core Definition:** Chords by fourths are built by superimposing intervals of the fourth. In other spacings, most of the chord members must be placed a fourth apart to preserve the distinctive quartal sound. This rootless harmony places the burden of key verification upon the most active melodic line. Any member can function as root (like diminished seventh, augmented triad).

---

### Four-Note Quartal Chords (Twentieth-Century Harmony)

**Quick Definition:** Quartal structures of four stacked fourths, more resonant than three-note types due to the consonant tenth between outer voices, extremely useful in their three inverted forms, and capable of resolving smoothly to tertian chords.

**Core Definition:** P4+P4+P4 spans a minor tenth (consonant outer interval). Four-note chords by fourths are extremely useful in their three inverted forms because of the variety of intervals they contain. Moving through inversions of the same chord produces real harmonic movement without root change.

---

### Quartal Voice Leading (Twentieth-Century Harmony)

**Quick Definition:** Principles governing melodic movement in quartal harmony: any chord tone may skip a fourth or seventh if others remain stationary; any three-note quartal chord may progress diatonically, chromatically, or by skip if one voice moves with strong melodic purpose.

**Core Definition:** Quartal voice leading is fundamentally more flexible than tertian voice leading because of the rootless, ambiguous nature of quartal chords. Without traditional root-movement gravity, voices move more freely as long as melodic logic is maintained. The guiding principle is melodic purpose rather than specific interval restrictions.

---

## Mathematical Context

**Z12 (integers mod 12):** Pitch classes are elements of the cyclic group Z12 = {0,1,...,11} under addition mod 12. This models octave equivalence: C=0, C#=1, ..., B=11.

**Pitch-class set:** An unordered subset of Z12. A 4-element pc set is a subset {a,b,c,d} with |{a,b,c,d}| = 4. Two pc sets are the same if they contain the same elements regardless of ordering.

**Interval structure:** For a pc set, the interval structure is the 3-tuple of consecutive intervals in a specific ordering of the 4 pitch classes. The [6,8] constraint requires each component to be in {6, 7, 8}.

**CRITICAL: interval structure != sorted gaps.** For {0,2,7,9} (C,D,G,A), sorted gaps are (2,5,2), but the quintal interval structure is (7,7,7) from the ordering 0->7->2->9 (C->G->D->A). Implementation must search all 24 permutations of the 4 pitch classes to find one where all 3 forward intervals (mod 12) are in {6,7,8}. Use a const array of all 24 permutations of [0,1,2,3].

**T/I group (Z12 x| Z2):** The semidirect product of transposition and inversion. Order 24. Partitions the 228 legal chords into 14 orbits.

## Implementation Instructions

1. Read CLAUDE.md for project conventions
2. Read SKILL.md and linked Rust guides (especially 01-core-idioms, 05-type-design, 11-anti-patterns)
3. Read existing similar modules for patterns: `mt/src/chord/mod.rs`, `mt/src/set_class/mod.rs`, `mt/src/neo_riemannian/mod.rs`
4. Create the module files specified in the plan
5. Implement all types and functions
6. Write all specified tests
7. Run `cargo test` -- fix any failures
8. Run `cargo clippy` -- fix any warnings
9. Run `cargo fmt` -- ensure formatting

## Verification Values

The following values MUST be reproduced exactly by your implementation:

- `PcChord::new([0,2,7,9]).interval_structure()` == `Some(IntervalStructure(7,7,7))`
- `PcChord::new([0,2,6,8]).interval_structure()` == `Some(IntervalStructure(6,8,6))`
- `PcChord::new([0,2,7,9]).is_legal()` == true
- `PcChord::new([0,1,2,3]).is_legal()` == false
- `VoicedChord::new([48,55,62,69]).interval_structure()` == `IntervalStructure(7,7,7)`
- `VoicedChord::new([48,55,62,69]).to_pc_chord()` == `PcChord { pcs: [0,2,7,9] }`
- `IntervalStructure::new(7,7,7).is_legal()` == true
- `IntervalStructure::new(5,7,7).is_legal()` == false
- All 27 combinations of {6,7,8}^3 are legal; all others are not


## Verification and exit interpretation

The source acceptance criteria, commands and expected values above retain their historical meaning. This migration checks extraction and byte preservation; it does not rerun or independently accept historical implementation. Historical acceptance is unknown unless an attributed record says otherwise. See `ledger.md`.

## Version history

- 2026-12-08 v1.0 — Faithful historical extraction under the Operator’s migration override.

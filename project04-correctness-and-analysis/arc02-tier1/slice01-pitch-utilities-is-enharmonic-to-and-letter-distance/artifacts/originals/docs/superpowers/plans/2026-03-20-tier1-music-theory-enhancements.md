# Tier 1 Music Theory Library Enhancements

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Add the 8 essential computational features that prevent music theory hallucinations: interval calculation between notes, enharmonic equivalence, transposition, scale identification, improved chord identification, diatonic chord generation, Roman numeral analysis, and serde serialization.

**Architecture:** Each feature is a small, focused addition to the existing module structure. New modules (`harmony`, `analysis`) follow the same pattern as existing modules (mod.rs + submodules + errors.rs). All features build on the existing `Pitch`, `Interval`, `Scale`, and `Chord` types. TDD throughout — write failing test, implement, verify, commit.

**Tech Stack:** Rust (edition 2021), existing deps (strum, regex, clap). New optional dep: serde + serde_json behind `serde` feature flag.

---

## File Structure

### New files to create:
```
src/harmony/mod.rs          — Module root, re-exports
src/harmony/diatonic.rs     — Diatonic chord generation
src/analysis/mod.rs         — Module root, re-exports
src/analysis/roman.rs       — Roman numeral analysis
tests/harmony/mod.rs        — Harmony test module
tests/harmony/test_diatonic.rs
tests/analysis/mod.rs       — Analysis test module
tests/analysis/test_roman.rs
tests/note/test_enharmonic.rs   — Enharmonic equivalence tests
tests/interval/test_between.rs  — Interval::between tests
tests/scale/test_identify.rs    — Scale identification tests
tests/chord/test_identify.rs    — Chord identification tests
```

### Existing files to modify:
```
src/lib.rs                  — Add pub mod harmony, pub mod analysis
src/note/pitch.rs           — Add is_enharmonic_to(), letter_distance(), transpose()
src/interval/interval.rs    — Add Interval::between()
src/scale/scale.rs          — Add Scale::identify()
src/chord/chord.rs          — Add Chord::identify()
src/note.rs                 — Re-export new methods
src/interval.rs             — Re-export new items
tests/tests.rs              — Add mod harmony, mod analysis, new test modules
Cargo.toml                  — Add serde optional dependency
```

---

## Task 1: Pitch Utilities — `is_enharmonic_to()` and `letter_distance()`

**Files:**
- Modify: `src/note/pitch.rs`
- Create: `tests/note/test_enharmonic.rs`
- Modify: `tests/tests.rs` (add test module)

These are the foundation for `Interval::between()`.

- [ ] **Step 1: Write failing tests for enharmonic equivalence**

```rust
// tests/note/test_enharmonic.rs
extern crate rust_music_theory as theory;
use theory::note::{NoteLetter, Pitch};

#[cfg(test)]
mod enharmonic_tests {
    use super::*;

    #[test]
    fn test_enharmonic_equivalence() {
        let cs = Pitch::new(NoteLetter::C, 1);
        let db = Pitch::new(NoteLetter::D, -1);
        assert!(cs.is_enharmonic_to(&db));
        assert!(db.is_enharmonic_to(&cs));
    }

    #[test]
    fn test_not_enharmonic() {
        let c = Pitch::new(NoteLetter::C, 0);
        let d = Pitch::new(NoteLetter::D, 0);
        assert!(!c.is_enharmonic_to(&d));
    }

    #[test]
    fn test_same_pitch_is_enharmonic() {
        let c = Pitch::new(NoteLetter::C, 0);
        assert!(c.is_enharmonic_to(&c));
    }

    #[test]
    fn test_letter_distance_ascending() {
        // C to E = 2 letter steps (C->D->E)
        assert_eq!(NoteLetter::C.distance_to(NoteLetter::E), 2);
        // C to G = 4 letter steps
        assert_eq!(NoteLetter::C.distance_to(NoteLetter::G), 4);
        // B to D = 2 letter steps (B->C->D, wrapping)
        assert_eq!(NoteLetter::B.distance_to(NoteLetter::D), 2);
        // F to B = 3 letter steps
        assert_eq!(NoteLetter::F.distance_to(NoteLetter::B), 3);
    }

    #[test]
    fn test_letter_distance_unison() {
        assert_eq!(NoteLetter::C.distance_to(NoteLetter::C), 0);
    }
}
```

- [ ] **Step 2: Register test module**

Add to `tests/tests.rs`:
```rust
mod note {
    // ... existing modules ...
    mod test_enharmonic;
}
```

- [ ] **Step 3: Run tests to verify they fail**

Run: `cargo test test_enharmonic -- --no-capture`
Expected: FAIL — `is_enharmonic_to` and `distance_to` don't exist.

- [ ] **Step 4: Implement `is_enharmonic_to` and `letter_distance`**

In `src/note/pitch.rs`, add to the `NoteLetter` impl block:
```rust
impl NoteLetter {
    /// Number of letter steps from self to other (ascending, 0-6).
    /// C.distance_to(E) = 2, B.distance_to(D) = 2 (wrapping).
    pub fn distance_to(self, other: NoteLetter) -> u8 {
        let from = self as u8;
        let to = other as u8;
        (to + 7 - from) % 7
    }
}
```

**IMPORTANT:** `NoteLetter` does NOT have `#[repr(u8)]`, so `as u8` won't compile. Add `#[repr(u8)]` to the enum definition in `src/note/pitch.rs` line 14:
```rust
#[derive(Debug, Copy, Clone, PartialEq, Eq, EnumIter, Hash)]
#[repr(u8)]
pub enum NoteLetter {
    C = 0, D = 1, E = 2, F = 3, G = 4, A = 5, B = 6,
}
```

In `src/note/pitch.rs`, add to the `Pitch` impl block:
```rust
impl Pitch {
    /// Returns true if two pitches sound the same (same semitone value).
    pub fn is_enharmonic_to(&self, other: &Pitch) -> bool {
        self.as_u8() == other.as_u8()
    }
}
```

- [ ] **Step 5: Run tests to verify they pass**

Run: `cargo test test_enharmonic -v`
Expected: All 5 tests PASS.

- [ ] **Step 6: Commit**

```bash
git add src/note/pitch.rs tests/note/test_enharmonic.rs tests/tests.rs
git commit -m "feat: add Pitch::is_enharmonic_to() and NoteLetter::distance_to()"
```

---

## Task 2: Letter-Aware `Interval::between()`

**Files:**
- Modify: `src/interval/interval.rs`
- Create: `tests/interval/test_between.rs`
- Modify: `tests/tests.rs`

This is the single most important missing function. It calculates the interval between two pitches using both letter distance (for interval number) and semitone distance (for quality).

- [ ] **Step 1: Write failing tests**

```rust
// tests/interval/test_between.rs
extern crate rust_music_theory as theory;
use theory::interval::{Interval, Quality, Number};
use theory::note::{NoteLetter, Pitch};

#[cfg(test)]
mod between_tests {
    use super::*;

    #[test]
    fn test_perfect_unison() {
        let c = Pitch::new(NoteLetter::C, 0);
        let interval = Interval::between(&c, &c).unwrap();
        assert_eq!(interval.quality, Quality::Perfect);
        assert_eq!(interval.number, Number::Unison);
        assert_eq!(interval.semitone_count, 0);
    }

    #[test]
    fn test_major_third() {
        let c = Pitch::new(NoteLetter::C, 0);
        let e = Pitch::new(NoteLetter::E, 0);
        let interval = Interval::between(&c, &e).unwrap();
        assert_eq!(interval.quality, Quality::Major);
        assert_eq!(interval.number, Number::Third);
        assert_eq!(interval.semitone_count, 4);
    }

    #[test]
    fn test_minor_third() {
        let c = Pitch::new(NoteLetter::C, 0);
        let eb = Pitch::new(NoteLetter::E, -1);
        let interval = Interval::between(&c, &eb).unwrap();
        assert_eq!(interval.quality, Quality::Minor);
        assert_eq!(interval.number, Number::Third);
        assert_eq!(interval.semitone_count, 3);
    }

    #[test]
    fn test_augmented_fourth_vs_diminished_fifth() {
        // F to B = augmented fourth (6 semitones, 3 letter steps = 4th)
        let f = Pitch::new(NoteLetter::F, 0);
        let b = Pitch::new(NoteLetter::B, 0);
        let interval = Interval::between(&f, &b).unwrap();
        assert_eq!(interval.quality, Quality::Augmented);
        assert_eq!(interval.number, Number::Fourth);

        // F to Cb = diminished fifth (6 semitones, 4 letter steps = 5th)
        let cb = Pitch::new(NoteLetter::C, -1);
        let interval2 = Interval::between(&f, &cb).unwrap();
        assert_eq!(interval2.quality, Quality::Diminished);
        assert_eq!(interval2.number, Number::Fifth);
    }

    #[test]
    fn test_perfect_fifth() {
        let c = Pitch::new(NoteLetter::C, 0);
        let g = Pitch::new(NoteLetter::G, 0);
        let interval = Interval::between(&c, &g).unwrap();
        assert_eq!(interval.quality, Quality::Perfect);
        assert_eq!(interval.number, Number::Fifth);
        assert_eq!(interval.semitone_count, 7);
    }

    #[test]
    fn test_minor_second() {
        let e = Pitch::new(NoteLetter::E, 0);
        let f = Pitch::new(NoteLetter::F, 0);
        let interval = Interval::between(&e, &f).unwrap();
        assert_eq!(interval.quality, Quality::Minor);
        assert_eq!(interval.number, Number::Second);
        assert_eq!(interval.semitone_count, 1);
    }

    #[test]
    fn test_sharp_to_flat_interval() {
        // F# to Bb = diminished fourth (4 semitones, 3 letter steps = 4th)
        let fs = Pitch::new(NoteLetter::F, 1);
        let bb = Pitch::new(NoteLetter::B, -1);
        let interval = Interval::between(&fs, &bb).unwrap();
        assert_eq!(interval.number, Number::Fourth);
        assert_eq!(interval.semitone_count, 4);
        assert_eq!(interval.quality, Quality::Diminished);
    }

    #[test]
    fn test_octave() {
        // C to C (same letter) with 12 semitones apart is not representable
        // as between() works within one octave — it wraps to unison.
        let c = Pitch::new(NoteLetter::C, 0);
        let interval = Interval::between(&c, &c).unwrap();
        assert_eq!(interval.number, Number::Unison);
    }
}
```

- [ ] **Step 2: Register test module**

Add to `tests/tests.rs` interval section:
```rust
mod interval {
    // ... existing ...
    mod test_between;
}
```

- [ ] **Step 3: Run tests to verify they fail**

Run: `cargo test test_between -- --no-capture`
Expected: FAIL — `Interval::between` doesn't exist.

- [ ] **Step 4: Implement `Interval::between()`**

In `src/interval/interval.rs`, add:

```rust
impl Interval {
    /// Calculate the interval between two pitches, using letter names to
    /// determine the interval number and semitone distance for quality.
    ///
    /// This distinguishes augmented 4th (F→B) from diminished 5th (F→Cb)
    /// even though both span 6 semitones.
    pub fn between(from: &Pitch, to: &Pitch) -> Result<Self, IntervalError> {
        let letter_dist = from.letter.distance_to(to.letter);
        let semitone_dist = (to.as_u8() + 12 - from.as_u8()) % 12;

        let number = match letter_dist {
            0 => Number::Unison,
            1 => Number::Second,
            2 => Number::Third,
            3 => Number::Fourth,
            4 => Number::Fifth,
            5 => Number::Sixth,
            6 => Number::Seventh,
            _ => return Err(IntervalError::InvalidInterval),
        };

        // Expected semitone count for the "natural" version of each interval number
        let natural_semitones: u8 = match number {
            Number::Unison => 0,
            Number::Second => 2,  // major
            Number::Third => 4,   // major
            Number::Fourth => 5,  // perfect
            Number::Fifth => 7,   // perfect
            Number::Sixth => 9,   // major
            Number::Seventh => 11, // major
            Number::Octave => 12,
        };

        let is_perfect_kind = matches!(
            number,
            Number::Unison | Number::Fourth | Number::Fifth | Number::Octave
        );

        let diff = semitone_dist as i8 - natural_semitones as i8;

        let quality = if is_perfect_kind {
            match diff {
                0 => Quality::Perfect,
                1 | -11 => Quality::Augmented,
                -1 | 11 => Quality::Diminished,
                _ => return Err(IntervalError::InvalidInterval),
            }
        } else {
            // Major/minor intervals
            match diff {
                0 => Quality::Major,
                -1 | 11 => Quality::Minor,
                1 | -11 => Quality::Augmented,
                -2 | 10 => Quality::Diminished,
                _ => return Err(IntervalError::InvalidInterval),
            }
        };

        let step = match semitone_dist {
            1 => Some(Step::Half),
            2 => Some(Step::Whole),
            6 => Some(Step::Tritone),
            _ => None,
        };

        Ok(Interval {
            semitone_count: semitone_dist,
            quality,
            number,
            step,
        })
    }
}
```

- [ ] **Step 5: Run tests to verify they pass**

Run: `cargo test test_between -v`
Expected: All 8 tests PASS.

- [ ] **Step 6: Run full test suite**

Run: `cargo test`
Expected: 122+ tests pass (114 existing + 5 enharmonic + 8 between).

- [ ] **Step 7: Commit**

```bash
git add src/interval/interval.rs tests/interval/test_between.rs tests/tests.rs
git commit -m "feat: add letter-aware Interval::between() for correct interval identification"
```

---

## Task 3: `Scale::identify()` — Find Scales from Notes

**Files:**
- Modify: `src/scale/scale.rs`
- Create: `tests/scale/test_identify.rs`
- Modify: `tests/tests.rs`

- [ ] **Step 1: Write failing tests**

```rust
// tests/scale/test_identify.rs
extern crate rust_music_theory as theory;
use theory::note::{NoteLetter, Pitch, PitchSymbol::*};
use theory::scale::Mode;

#[cfg(test)]
mod identify_tests {
    use super::*;
    use theory::scale::Scale;

    #[test]
    fn test_identify_c_major() {
        let notes = vec![C, D, E, F, G, A, B]
            .into_iter()
            .map(Pitch::from)
            .collect::<Vec<_>>();
        let matches = Scale::identify(&notes);
        assert!(matches.iter().any(|(p, m)| p.letter == NoteLetter::C && *m == Mode::Ionian));
    }

    #[test]
    fn test_identify_d_dorian() {
        let notes = vec![D, E, F, G, A, B, C]
            .into_iter()
            .map(Pitch::from)
            .collect::<Vec<_>>();
        let matches = Scale::identify(&notes);
        assert!(matches.iter().any(|(p, m)| p.letter == NoteLetter::D && *m == Mode::Dorian));
        // D Dorian has the same notes as C Ionian
        assert!(matches.iter().any(|(p, m)| p.letter == NoteLetter::C && *m == Mode::Ionian));
    }

    #[test]
    fn test_identify_g_major_from_subset() {
        // Pentatonic subset of G major
        let notes = vec![G, A, B, D, E]
            .into_iter()
            .map(Pitch::from)
            .collect::<Vec<_>>();
        let matches = Scale::identify(&notes);
        // Should match G major pentatonic
        assert!(matches.iter().any(|(p, m)|
            p.letter == NoteLetter::G && *m == Mode::PentatonicMajor
        ));
    }

    #[test]
    fn test_identify_empty_returns_empty() {
        let matches = Scale::identify(&[]);
        assert!(matches.is_empty());
    }
}
```

- [ ] **Step 2: Register test module**

Add to `tests/tests.rs` scale section: `mod test_identify;`

- [ ] **Step 3: Run tests to verify they fail**

Run: `cargo test identify_tests -- --no-capture`
Expected: FAIL — `Scale::identify` doesn't exist.

- [ ] **Step 4: Implement `Scale::identify()`**

In `src/scale/scale.rs`, add:

```rust
impl Scale {
    /// Find all scales whose pitch-class set contains the given pitches.
    /// Returns (tonic, mode) pairs sorted by closeness of fit.
    pub fn identify(pitches: &[Pitch]) -> Vec<(Pitch, Mode)> {
        use strum::IntoEnumIterator;

        if pitches.is_empty() {
            return vec![];
        }

        let input_pcs: std::collections::HashSet<u8> = pitches.iter()
            .map(|p| p.as_u8())
            .collect();

        let mut matches = Vec::new();

        // Try all 12 chromatic tonics × all modes
        for semitone in 0..12u8 {
            let tonic = Pitch::from_u8(semitone);
            for mode in Mode::iter() {
                let scale_type = ScaleType::from_mode(mode);
                if let Ok(scale) = Scale::new(
                    scale_type, tonic, 4, Some(mode), Direction::Ascending,
                ) {
                    let scale_pcs: std::collections::HashSet<u8> = scale.notes()
                        .iter()
                        .map(|n| n.pitch.as_u8())
                        .collect();

                    if input_pcs.is_subset(&scale_pcs) {
                        matches.push((tonic, mode, scale_pcs.len()));
                    }
                }
            }
        }

        // Sort: exact matches first (smallest scale that contains all notes),
        // then by scale size
        matches.sort_by_key(|(_, _, size)| *size);
        matches.into_iter().map(|(p, m, _)| (p, m)).collect()
    }
}
```

Note: This requires `Mode` to implement `IntoEnumIterator` from `strum`. Check if `Mode` already derives `EnumIter` — if not, add `#[derive(EnumIter)]` and `use strum::IntoEnumIterator` in the mode.rs file.

- [ ] **Step 5: Run tests to verify they pass**

Run: `cargo test identify_tests -v`
Expected: All 4 tests PASS.

- [ ] **Step 6: Commit**

```bash
git add src/scale/scale.rs src/scale/mode.rs tests/scale/test_identify.rs tests/tests.rs
git commit -m "feat: add Scale::identify() to find scales from a set of pitches"
```

---

## Task 4: Enhanced `Chord::identify()` with Inversions

**Files:**
- Modify: `src/chord/chord.rs`
- Create: `tests/chord/test_identify.rs`
- Modify: `tests/tests.rs`

- [ ] **Step 1: Write failing tests**

```rust
// tests/chord/test_identify.rs
extern crate rust_music_theory as theory;
use theory::chord::{Chord, Quality, Number};
use theory::note::{NoteLetter, Pitch, PitchSymbol::*};

#[cfg(test)]
mod identify_tests {
    use super::*;

    #[test]
    fn test_identify_root_position() {
        let notes: Vec<Pitch> = vec![C, E, G].into_iter().map(Pitch::from).collect();
        let matches = Chord::identify(&notes);
        assert!(!matches.is_empty());
        let first = &matches[0];
        assert_eq!(first.root.letter, NoteLetter::C);
        assert_eq!(first.quality, Quality::Major);
        assert_eq!(first.number, Number::Triad);
        assert_eq!(first.inversion, 0);
    }

    #[test]
    fn test_identify_first_inversion() {
        // E G C = C major first inversion
        let notes: Vec<Pitch> = vec![E, G, C].into_iter().map(Pitch::from).collect();
        let matches = Chord::identify(&notes);
        assert!(matches.iter().any(|c|
            c.root.letter == NoteLetter::C
            && c.quality == Quality::Major
            && c.inversion == 1
        ));
    }

    #[test]
    fn test_identify_minor_chord() {
        let notes: Vec<Pitch> = vec![A, C, E].into_iter().map(Pitch::from).collect();
        let matches = Chord::identify(&notes);
        assert!(matches.iter().any(|c|
            c.root.letter == NoteLetter::A
            && c.quality == Quality::Minor
        ));
    }

    #[test]
    fn test_identify_seventh_chord() {
        let notes: Vec<Pitch> = vec![G, B, D, F].into_iter().map(Pitch::from).collect();
        let matches = Chord::identify(&notes);
        assert!(matches.iter().any(|c|
            c.root.letter == NoteLetter::G
            && c.quality == Quality::Dominant
            && c.number == Number::Seventh
        ));
    }

    #[test]
    fn test_identify_empty_returns_empty() {
        let matches = Chord::identify(&[]);
        assert!(matches.is_empty());
    }
}
```

- [ ] **Step 2: Register test module and run to verify failure**

- [ ] **Step 3: Implement `Chord::identify()`**

In `src/chord/chord.rs`, add:

```rust
impl Chord {
    /// Identify possible chords from an unordered set of pitches.
    /// Tries all rotations to detect inversions.
    /// Returns a Vec of Chord structs with root, quality, number, and inversion.
    pub fn identify(pitches: &[Pitch]) -> Vec<Chord> {
        if pitches.len() < 2 {
            return vec![];
        }

        // Sort by semitone value so input ordering doesn't matter
        let mut sorted: Vec<Pitch> = pitches.to_vec();
        sorted.sort_by_key(|p| p.as_u8());

        let mut results = Vec::new();
        let n = sorted.len();

        // Try each pitch as the potential root (rotation = inversion)
        for rotation in 0..n {
            let mut rotated: Vec<Pitch> = Vec::with_capacity(n);
            for i in 0..n {
                rotated.push(sorted[(rotation + i) % n]);
            }

            // Calculate intervals between adjacent notes
            let intervals: Vec<u8> = rotated.windows(2)
                .map(|pair| {
                    let from = pair[0].as_u8();
                    let to = pair[1].as_u8();
                    if to > from { to - from } else { to + 12 - from }
                })
                .collect();

            if let Ok(chord) = Self::from_interval(rotated[0], &intervals) {
                let mut chord = chord;
                chord.inversion = rotation as u8;
                results.push(chord);
            }
        }

        results
    }
}
```

- [ ] **Step 4: Run tests to verify they pass**

Run: `cargo test identify_tests -v`
Expected: All 5 tests PASS.

- [ ] **Step 5: Commit**

```bash
git add src/chord/chord.rs tests/chord/test_identify.rs tests/tests.rs
git commit -m "feat: add Chord::identify() with inversion detection"
```

---

## Task 5: `harmony` Module — Diatonic Chord Generation

**Files:**
- Create: `src/harmony/mod.rs`
- Create: `src/harmony/diatonic.rs`
- Modify: `src/lib.rs` (add `pub mod harmony`)
- Create: `tests/harmony/mod.rs`
- Create: `tests/harmony/test_diatonic.rs`
- Modify: `tests/tests.rs`

- [ ] **Step 1: Write failing tests**

```rust
// tests/harmony/test_diatonic.rs
extern crate rust_music_theory as theory;
use theory::chord::{Quality, Number};
use theory::harmony::DiatonicChord;
use theory::note::{NoteLetter, Pitch, PitchSymbol::*};
use theory::scale::Mode;

#[cfg(test)]
mod diatonic_tests {
    use super::*;
    use theory::harmony;

    #[test]
    fn test_c_major_diatonic_triads() {
        let tonic = Pitch::from(C);
        let chords = harmony::diatonic_triads(tonic, Mode::Ionian);

        assert_eq!(chords.len(), 7);
        // I = C major
        assert_eq!(chords[0].degree, 1);
        assert_eq!(chords[0].quality, Quality::Major);
        assert_eq!(chords[0].root.letter, NoteLetter::C);
        // ii = D minor
        assert_eq!(chords[1].degree, 2);
        assert_eq!(chords[1].quality, Quality::Minor);
        // iii = E minor
        assert_eq!(chords[2].quality, Quality::Minor);
        // IV = F major
        assert_eq!(chords[3].quality, Quality::Major);
        // V = G major
        assert_eq!(chords[4].quality, Quality::Major);
        // vi = A minor
        assert_eq!(chords[5].quality, Quality::Minor);
        // vii° = B diminished
        assert_eq!(chords[6].quality, Quality::Diminished);
    }

    #[test]
    fn test_g_major_diatonic_triads() {
        let tonic = Pitch::from(G);
        let chords = harmony::diatonic_triads(tonic, Mode::Ionian);

        assert_eq!(chords.len(), 7);
        assert_eq!(chords[0].root.letter, NoteLetter::G);
        assert_eq!(chords[0].quality, Quality::Major);
        // V = D major
        assert_eq!(chords[4].root.letter, NoteLetter::D);
        assert_eq!(chords[4].quality, Quality::Major);
    }

    #[test]
    fn test_a_minor_diatonic_triads() {
        let tonic = Pitch::from(A);
        let chords = harmony::diatonic_triads(tonic, Mode::Aeolian);

        assert_eq!(chords.len(), 7);
        // i = A minor
        assert_eq!(chords[0].quality, Quality::Minor);
        // III = C major
        assert_eq!(chords[2].quality, Quality::Major);
        assert_eq!(chords[2].root.letter, NoteLetter::C);
    }
}
```

- [ ] **Step 2: Create module structure**

`src/harmony/mod.rs`:
```rust
mod diatonic;
pub use diatonic::{diatonic_triads, diatonic_sevenths, DiatonicChord};
```

`src/lib.rs` — add: `pub mod harmony;`

`tests/tests.rs` — add: `mod harmony;`
`tests/harmony/mod.rs`: `mod test_diatonic;`

- [ ] **Step 3: Run tests to verify they fail**

- [ ] **Step 4: Implement diatonic chord generation**

`src/harmony/diatonic.rs`:
```rust
use crate::chord::{Chord, Quality, Number};
use crate::note::{Notes, Pitch};
use crate::scale::{Direction, Mode, Scale, ScaleType};

/// A chord built on a scale degree with its Roman numeral context.
#[derive(Debug, Clone, PartialEq)]
pub struct DiatonicChord {
    /// Scale degree (1-7).
    pub degree: u8,
    /// Root pitch of the chord.
    pub root: Pitch,
    /// Chord quality (determined by stacking thirds from the scale).
    pub quality: Quality,
    /// Chord number (Triad or Seventh).
    pub number: Number,
    /// The chord itself.
    pub chord: Chord,
}

/// Generate diatonic triads for each degree of the given scale.
pub fn diatonic_triads(tonic: Pitch, mode: Mode) -> Vec<DiatonicChord> {
    build_diatonic_chords(tonic, mode, false)
}

/// Generate diatonic seventh chords for each degree of the given scale.
pub fn diatonic_sevenths(tonic: Pitch, mode: Mode) -> Vec<DiatonicChord> {
    build_diatonic_chords(tonic, mode, true)
}

fn build_diatonic_chords(tonic: Pitch, mode: Mode, sevenths: bool) -> Vec<DiatonicChord> {
    // Only 7-note (diatonic) scales support third-stacking
    if !mode.is_diatonic() {
        return vec![];
    }
    let scale_type = ScaleType::from_mode(mode);
    let scale = match Scale::new(scale_type, tonic, 4, Some(mode), Direction::Ascending) {
        Ok(s) => s,
        Err(_) => return vec![],
    };

    let scale_notes = scale.notes();
    // scale_notes includes octave duplicate at end; use only degrees 0..n-1
    let degree_count = scale_notes.len() - 1;
    let pitch_classes: Vec<u8> = scale_notes.iter()
        .take(degree_count)
        .map(|n| n.pitch.as_u8())
        .collect();

    let mut chords = Vec::new();

    for degree_idx in 0..degree_count {
        let root = scale_notes[degree_idx].pitch;

        // Stack thirds: root, 3rd (skip one), 5th (skip two), [7th (skip three)]
        let third_pc = pitch_classes[(degree_idx + 2) % degree_count];
        let fifth_pc = pitch_classes[(degree_idx + 4) % degree_count];

        let third_interval = (third_pc + 12 - root.as_u8()) % 12;
        let fifth_interval = (fifth_pc + 12 - root.as_u8()) % 12;

        let (quality, number) = if sevenths {
            let seventh_pc = pitch_classes[(degree_idx + 6) % degree_count];
            let seventh_interval = (seventh_pc + 12 - root.as_u8()) % 12;
            classify_seventh(third_interval, fifth_interval, seventh_interval)
        } else {
            (classify_triad(third_interval, fifth_interval), Number::Triad)
        };

        let chord = Chord::new(root, quality, number);
        chords.push(DiatonicChord {
            degree: (degree_idx + 1) as u8,
            root,
            quality,
            number,
            chord,
        });
    }

    chords
}

fn classify_triad(third: u8, fifth: u8) -> Quality {
    match (third, fifth) {
        (4, 7) => Quality::Major,
        (3, 7) => Quality::Minor,
        (3, 6) => Quality::Diminished,
        (4, 8) => Quality::Augmented,
        _ => Quality::Major, // fallback
    }
}

fn classify_seventh(third: u8, fifth: u8, seventh: u8) -> (Quality, Number) {
    match (third, fifth, seventh) {
        (4, 7, 11) => (Quality::Major, Number::MajorSeventh),
        (3, 7, 10) => (Quality::Minor, Number::Seventh),
        (4, 7, 10) => (Quality::Dominant, Number::Seventh),
        (3, 6, 10) => (Quality::HalfDiminished, Number::Seventh),
        (3, 6, 9)  => (Quality::Diminished, Number::Seventh),
        (4, 8, 11) => (Quality::Augmented, Number::MajorSeventh),
        (3, 7, 11) => (Quality::Minor, Number::MajorSeventh),
        _ => (Quality::Major, Number::Seventh), // fallback
    }
}
```

- [ ] **Step 5: Run tests to verify they pass**

Run: `cargo test diatonic_tests -v`
Expected: All 3 tests PASS.

- [ ] **Step 6: Commit**

```bash
git add src/harmony/ src/lib.rs tests/harmony/ tests/tests.rs
git commit -m "feat: add harmony module with diatonic chord generation"
```

---

## Task 6: `analysis` Module — Roman Numeral Labeling

**Files:**
- Create: `src/analysis/mod.rs`
- Create: `src/analysis/roman.rs`
- Modify: `src/lib.rs` (add `pub mod analysis`)
- Create: `tests/analysis/mod.rs`
- Create: `tests/analysis/test_roman.rs`
- Modify: `tests/tests.rs`

- [ ] **Step 1: Write failing tests**

```rust
// tests/analysis/test_roman.rs
extern crate rust_music_theory as theory;
use theory::analysis::{roman_numeral, RomanNumeral};
use theory::chord::{Chord, Quality, Number};
use theory::note::{NoteLetter, Pitch, PitchSymbol::*};
use theory::scale::Mode;

#[cfg(test)]
mod roman_tests {
    use super::*;

    #[test]
    fn test_tonic_in_major() {
        let key_tonic = Pitch::from(C);
        let chord = Chord::new(Pitch::from(C), Quality::Major, Number::Triad);
        let rn = roman_numeral(key_tonic, Mode::Ionian, &chord).unwrap();
        assert_eq!(rn.degree, 1);
        assert_eq!(rn.label, "I");
    }

    #[test]
    fn test_v_chord() {
        let key_tonic = Pitch::from(C);
        let chord = Chord::new(Pitch::from(G), Quality::Major, Number::Triad);
        let rn = roman_numeral(key_tonic, Mode::Ionian, &chord).unwrap();
        assert_eq!(rn.degree, 5);
        assert_eq!(rn.label, "V");
    }

    #[test]
    fn test_minor_chord_lowercase() {
        let key_tonic = Pitch::from(C);
        let chord = Chord::new(Pitch::from(A), Quality::Minor, Number::Triad);
        let rn = roman_numeral(key_tonic, Mode::Ionian, &chord).unwrap();
        assert_eq!(rn.degree, 6);
        assert_eq!(rn.label, "vi");
    }

    #[test]
    fn test_diminished_chord() {
        let key_tonic = Pitch::from(C);
        let chord = Chord::new(Pitch::from(B), Quality::Diminished, Number::Triad);
        let rn = roman_numeral(key_tonic, Mode::Ionian, &chord).unwrap();
        assert_eq!(rn.degree, 7);
        assert_eq!(rn.label, "vii°");
    }

    #[test]
    fn test_dominant_seventh() {
        let key_tonic = Pitch::from(C);
        let chord = Chord::new(Pitch::from(G), Quality::Dominant, Number::Seventh);
        let rn = roman_numeral(key_tonic, Mode::Ionian, &chord).unwrap();
        assert_eq!(rn.label, "V7");
    }

    #[test]
    fn test_non_diatonic_returns_none() {
        let key_tonic = Pitch::from(C);
        // F# major is not diatonic to C major
        let chord = Chord::new(Pitch::new(NoteLetter::F, 1), Quality::Major, Number::Triad);
        let rn = roman_numeral(key_tonic, Mode::Ionian, &chord);
        assert!(rn.is_none());
    }
}
```

- [ ] **Step 2: Create module structure**

`src/analysis/mod.rs`:
```rust
mod roman;
pub use roman::{roman_numeral, RomanNumeral};
```

- [ ] **Step 3: Run tests to verify they fail**

- [ ] **Step 4: Implement Roman numeral analysis**

`src/analysis/roman.rs`:
```rust
use crate::chord::{Chord, Quality, Number};
use crate::harmony;
use crate::note::Pitch;
use crate::scale::Mode;

/// A Roman numeral analysis result.
#[derive(Debug, Clone, PartialEq)]
pub struct RomanNumeral {
    /// Scale degree (1-7).
    pub degree: u8,
    /// Roman numeral label (e.g., "I", "vi", "V7", "vii°").
    pub label: String,
    /// The chord quality.
    pub quality: Quality,
    /// The chord number.
    pub number: Number,
}

const ROMAN_UPPER: [&str; 7] = ["I", "II", "III", "IV", "V", "VI", "VII"];
const ROMAN_LOWER: [&str; 7] = ["i", "ii", "iii", "iv", "v", "vi", "vii"];

/// Analyze a chord in the context of a key, returning its Roman numeral.
/// Returns None if the chord root is not a diatonic scale degree.
pub fn roman_numeral(
    key_tonic: Pitch,
    key_mode: Mode,
    chord: &Chord,
) -> Option<RomanNumeral> {
    let diatonic = harmony::diatonic_triads(key_tonic, key_mode);

    // Find which scale degree the chord root matches
    let degree_match = diatonic.iter().find(|dc| {
        dc.root.as_u8() == chord.root.as_u8()
    })?;

    let degree = degree_match.degree;
    let idx = (degree - 1) as usize;

    let base = match chord.quality {
        Quality::Major | Quality::Dominant | Quality::Augmented => ROMAN_UPPER[idx],
        Quality::Minor | Quality::Diminished | Quality::HalfDiminished => ROMAN_LOWER[idx],
        Quality::Suspended2 | Quality::Suspended4 => ROMAN_UPPER[idx],
    };

    let suffix = match (&chord.quality, &chord.number) {
        (Quality::Diminished, Number::Triad) => "°",
        (Quality::Diminished, Number::Seventh) => "°7",
        (Quality::HalfDiminished, Number::Seventh) => "ø7",
        (Quality::Augmented, Number::Triad) => "+",
        (Quality::Augmented, Number::Seventh) => "+7",
        (_, Number::Seventh) => "7",
        (_, Number::MajorSeventh) => "Δ7",
        (_, Number::Ninth) => "9",
        (_, Number::Eleventh) => "11",
        (_, Number::Thirteenth) => "13",
        _ => "",
    };

    let label = format!("{}{}", base, suffix);

    Some(RomanNumeral {
        degree,
        label,
        quality: chord.quality,
        number: chord.number,
    })
}
```

- [ ] **Step 5: Run tests to verify they pass**

Run: `cargo test roman_tests -v`
Expected: All 6 tests PASS.

- [ ] **Step 6: Commit**

```bash
git add src/analysis/ src/lib.rs tests/analysis/ tests/tests.rs
git commit -m "feat: add analysis module with Roman numeral labeling"
```

---

## Task 7: Serde Serialization Feature

**Files:**
- Modify: `Cargo.toml`
- Modify: `src/note/pitch.rs` (derive Serialize/Deserialize on NoteLetter, Pitch)
- Modify: `src/note/note.rs` (derive on Note)
- Modify: `src/note/pitch_symbol.rs` (derive on PitchSymbol)
- Modify: `src/note/key_signature.rs` (derive on KeySignature)
- Modify: `src/interval/interval.rs` (derive on Quality, Number, Step, Interval)
- Modify: `src/chord/chord.rs` (derive on Chord)
- Modify: `src/chord/quality.rs` (derive on Quality)
- Modify: `src/chord/number.rs` (derive on Number)
- Modify: `src/scale/scale.rs` (derive on Scale, Direction)
- Modify: `src/scale/mode.rs` (derive on Mode)
- Modify: `src/scale/scale_type.rs` (derive on ScaleType)
- Modify: `src/harmony/diatonic.rs` (derive on DiatonicChord)
- Modify: `src/analysis/roman.rs` (derive on RomanNumeral)

- [ ] **Step 1: Add serde dependency to Cargo.toml**

```toml
[features]
default = []
midi = []
serde = ["dep:serde"]

[dependencies]
serde = { version = "1", features = ["derive"], optional = true }

[dev-dependencies]
serde_json = "1"
```

- [ ] **Step 2: Add conditional derives to all public types**

Use `#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]` on every public struct and enum. Apply to:

- `NoteLetter`, `Pitch`, `Note`, `PitchSymbol`, `KeySignature`
- `interval::Quality`, `interval::Number`, `interval::Step`, `Interval`
- `chord::Quality`, `chord::Number`, `Chord`
- `Scale`, `ScaleType`, `Mode`, `Direction`
- `DiatonicChord`, `RomanNumeral`

- [ ] **Step 3: Verify it compiles without feature**

Run: `cargo build`
Expected: Compiles (serde not activated).

- [ ] **Step 4: Verify it compiles with feature**

Run: `cargo build --features serde`
Expected: Compiles with serde derives.

- [ ] **Step 5: Add a round-trip test and verify**

Add to an appropriate test file (e.g., `tests/note/test_pitch.rs`):
```rust
#[test]
#[cfg(feature = "serde")]
fn test_pitch_serde_round_trip() {
    let pitch = Pitch::new(NoteLetter::C, 1);
    let json = serde_json::to_string(&pitch).unwrap();
    let deserialized: Pitch = serde_json::from_str(&json).unwrap();
    assert_eq!(pitch, deserialized);
}
```

Run: `cargo test --features serde`
Expected: All existing tests still pass, plus serde round-trip test.

- [ ] **Step 6: Commit**

```bash
git add Cargo.toml src/
git commit -m "feat: add serde feature flag for JSON serialization of all public types"
```

---

## Task 8: `Pitch::transpose()` — Basic Transposition

**Files:**
- Modify: `src/note/pitch.rs`
- Modify: `src/note/note.rs`
- Add tests to existing test files

- [ ] **Step 1: Write failing tests**

Add to `tests/note/test_enharmonic.rs`:
```rust
    #[test]
    fn test_transpose_up_major_third() {
        let c = Pitch::new(NoteLetter::C, 0);
        let interval = Interval::from_semitone(4).unwrap(); // Major third
        let result = c.transpose_up(&interval);
        assert_eq!(result.as_u8(), 4); // E
    }

    #[test]
    fn test_transpose_down_perfect_fifth() {
        let g = Pitch::new(NoteLetter::G, 0);
        let interval = Interval::from_semitone(7).unwrap(); // Perfect fifth
        let result = g.transpose_down(&interval);
        assert_eq!(result.as_u8(), 0); // C
    }
```

- [ ] **Step 2: Implement `transpose_up` and `transpose_down`**

In `src/note/pitch.rs`:
```rust
impl Pitch {
    /// Transpose this pitch up by the given interval.
    pub fn transpose_up(&self, interval: &Interval) -> Pitch {
        Pitch::from_u8((self.as_u8() + interval.semitone_count) % 12)
    }

    /// Transpose this pitch down by the given interval.
    pub fn transpose_down(&self, interval: &Interval) -> Pitch {
        Pitch::from_u8((self.as_u8() + 12 - interval.semitone_count) % 12)
    }
}
```

- [ ] **Step 3: Run tests, verify pass, commit**

```bash
git commit -m "feat: add Pitch::transpose_up() and transpose_down()"
```

---

## Verification

After all tasks are complete:

1. `cargo test` — all tests pass (expected: ~140+ tests)
2. `cargo test --features serde` — serde round-trip works
3. `cargo test --features midi` — MIDI tests still pass
4. `cargo clippy` — clean (4 expected module_inception warnings only)
5. Spot-check against MCP server:
   - `Interval::between(F, B)` returns augmented 4th
   - `Scale::identify([C,D,E,F#,G,A,B])` returns C Lydian and G Ionian
   - `harmony::diatonic_triads(C, Ionian)` returns I-ii-iii-IV-V-vi-vii°
   - `roman_numeral(C, Ionian, G major)` returns "V"

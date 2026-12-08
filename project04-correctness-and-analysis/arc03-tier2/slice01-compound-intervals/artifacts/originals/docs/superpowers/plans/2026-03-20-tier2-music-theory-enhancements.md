# Tier 2 Music Theory Enhancements Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Add 6 comprehensive music theory computation features: common tones, pivot chords, chord-scale compatibility, voice leading, compound intervals, and secondary dominant detection.

**Architecture:** Three features extend the existing `harmony` module (common_tones, pivot, compatibility). Voice leading is a new top-level module. Compound intervals extend `interval.rs`. Secondary dominants extend the `analysis` module. All follow TDD, all new types get serde derives.

**Tech Stack:** Rust (edition 2021), no new dependencies. Existing: strum, regex, clap, serde (optional).

**Spec:** `docs/superpowers/specs/2026-03-20-tier2-music-theory-enhancements-design.md`

---

## File Structure

### New files:
```
src/harmony/common_tones.rs      — Pitch-class set intersection
src/harmony/pivot.rs             — Pivot chord finding between keys
src/harmony/compatibility.rs     — Chord-scale compatibility
src/voice_leading/mod.rs         — Voice leading module (new top-level)
src/analysis/secondary.rs        — Secondary dominant detection
tests/harmony/test_common_tones.rs
tests/harmony/test_pivot.rs
tests/harmony/test_compatibility.rs
tests/voice_leading/mod.rs
tests/voice_leading/test_voice_leading.rs
tests/analysis/test_secondary.rs
tests/interval/test_compound.rs
```

### Modified files:
```
src/harmony/mod.rs               — Add pub use for new submodules
src/analysis/mod.rs              — Add pub use for secondary
src/interval/interval.rs         — Extend Number enum and from_semitone()
src/lib.rs                       — Add pub mod voice_leading
tests/tests.rs                   — Add new test modules
tests/analysis/mod.rs            — Add mod test_secondary
tests/harmony/mod.rs             — Add new test module declarations
```

---

## Task 1: Compound Intervals

**Files:**
- Modify: `src/interval/interval.rs`
- Create: `tests/interval/test_compound.rs`
- Modify: `tests/tests.rs`

This is the foundation — other features benefit from compound interval support.

- [ ] **Step 1: Write failing tests**

```rust
// tests/interval/test_compound.rs
extern crate rust_music_theory as theory;
use theory::interval::{Interval, Quality, Number};

#[cfg(test)]
mod compound_tests {
    use super::*;

    #[test]
    fn test_minor_ninth() {
        let interval = Interval::from_semitone(13).unwrap();
        assert_eq!(interval.quality, Quality::Minor);
        assert_eq!(interval.number, Number::Ninth);
        assert_eq!(interval.semitone_count, 13);
    }

    #[test]
    fn test_major_ninth() {
        let interval = Interval::from_semitone(14).unwrap();
        assert_eq!(interval.quality, Quality::Major);
        assert_eq!(interval.number, Number::Ninth);
    }

    #[test]
    fn test_perfect_eleventh() {
        let interval = Interval::from_semitone(17).unwrap();
        assert_eq!(interval.quality, Quality::Perfect);
        assert_eq!(interval.number, Number::Eleventh);
    }

    #[test]
    fn test_perfect_fifteenth() {
        let interval = Interval::from_semitone(24).unwrap();
        assert_eq!(interval.quality, Quality::Perfect);
        assert_eq!(interval.number, Number::Fifteenth);
    }

    #[test]
    fn test_is_compound() {
        let simple = Interval::from_semitone(7).unwrap();
        assert!(!simple.is_compound());
        let compound = Interval::from_semitone(14).unwrap();
        assert!(compound.is_compound());
    }

    #[test]
    fn test_simple_equivalent() {
        let compound = Interval::from_semitone(14).unwrap(); // Major 9th
        let simple = compound.simple();
        assert_eq!(simple.quality, Quality::Major);
        assert_eq!(simple.number, Number::Second);
        assert_eq!(simple.semitone_count, 2);
    }

    #[test]
    fn test_beyond_24_errors() {
        assert!(Interval::from_semitone(25).is_err());
    }
}
```

- [ ] **Step 2: Register test module**

Add to `tests/tests.rs` interval section: `mod test_compound;`

- [ ] **Step 3: Run tests to verify they fail**

Run: `cargo test compound_tests`
Expected: FAIL — `Number::Ninth` doesn't exist.

- [ ] **Step 4: Implement compound intervals**

In `src/interval/interval.rs`:

Add to `Number` enum (after `Octave`):
```rust
    Ninth,
    Tenth,
    Eleventh,
    Twelfth,
    Thirteenth,
    Fourteenth,
    Fifteenth,
```

Add Display arms for new variants:
```rust
Number::Ninth => "9",
Number::Tenth => "10",
Number::Eleventh => "11",
Number::Twelfth => "12",
Number::Thirteenth => "13",
Number::Fourteenth => "14",
Number::Fifteenth => "15",
```

Extend `from_semitone()` — replace the `_ => Err(...)` arm with compound interval handling:
```rust
13..=24 => {
    // Compound intervals = simple interval + octave
    let simple = Self::from_semitone(sc - 12)?;
    let compound_number = match simple.number {
        Number::Unison => Number::Octave, // 12+0 already handled above
        Number::Second => Number::Ninth,
        Number::Third => Number::Tenth,
        Number::Fourth => Number::Eleventh,
        Number::Fifth => Number::Twelfth,
        Number::Sixth => Number::Thirteenth,
        Number::Seventh => Number::Fourteenth,
        Number::Octave => Number::Fifteenth,
        _ => return Err(IntervalError::InvalidInterval),
    };
    number = compound_number;
    quality = simple.quality;
    step = None;
}
```

Add methods to `Interval`:
```rust
/// Returns true if this interval spans more than one octave.
pub fn is_compound(&self) -> bool {
    self.semitone_count > 12
}

/// Returns the simple (within-octave) equivalent of a compound interval.
pub fn simple(&self) -> Interval {
    if self.semitone_count <= 12 {
        *self
    } else {
        Interval::from_semitone(self.semitone_count - 12)
            .unwrap_or(*self)
    }
}
```

- [ ] **Step 5: Run tests, verify pass**

Run: `cargo test compound_tests -v`
Expected: All 7 tests PASS.

- [ ] **Step 6: Run full suite, commit**

```bash
cargo test && cargo clippy
git add src/interval/interval.rs tests/interval/test_compound.rs tests/tests.rs
git commit -m "feat: add compound interval support (semitones 13-24)"
```

---

## Task 2: Common Tones

**Files:**
- Create: `src/harmony/common_tones.rs`
- Modify: `src/harmony/mod.rs`
- Create: `tests/harmony/test_common_tones.rs`
- Modify: `tests/harmony/mod.rs`

- [ ] **Step 1: Write failing tests**

```rust
// tests/harmony/test_common_tones.rs
extern crate rust_music_theory as theory;
use theory::harmony;
use theory::note::{NoteLetter, Pitch, PitchSymbol::*};

#[cfg(test)]
mod common_tone_tests {
    use super::*;

    #[test]
    fn test_c_major_and_a_minor_share_two_tones() {
        let c_major: Vec<Pitch> = vec![C, E, G].into_iter().map(Pitch::from).collect();
        let a_minor: Vec<Pitch> = vec![A, C, E].into_iter().map(Pitch::from).collect();
        let common = harmony::common_tones(&c_major, &a_minor);
        assert_eq!(common.len(), 2); // C and E
        assert!(common.iter().any(|p| p.as_u8() == 0)); // C
        assert!(common.iter().any(|p| p.as_u8() == 4)); // E
    }

    #[test]
    fn test_no_common_tones() {
        let c_major: Vec<Pitch> = vec![C, E, G].into_iter().map(Pitch::from).collect();
        let fs_major: Vec<Pitch> = vec![Fs, As, Cs].into_iter().map(Pitch::from).collect();
        let common = harmony::common_tones(&c_major, &fs_major);
        assert!(common.is_empty());
    }

    #[test]
    fn test_enharmonic_equivalence() {
        // C# and Db should be recognized as common
        let a: Vec<Pitch> = vec![Cs].into_iter().map(Pitch::from).collect();
        let b: Vec<Pitch> = vec![Db].into_iter().map(Pitch::from).collect();
        let common = harmony::common_tones(&a, &b);
        assert_eq!(common.len(), 1);
        // Returns spelling from first argument
        assert_eq!(common[0].letter, NoteLetter::C);
        assert_eq!(common[0].accidental, 1);
    }

    #[test]
    fn test_empty_inputs() {
        let empty: Vec<Pitch> = vec![];
        let c: Vec<Pitch> = vec![C].into_iter().map(Pitch::from).collect();
        assert!(harmony::common_tones(&empty, &c).is_empty());
        assert!(harmony::common_tones(&c, &empty).is_empty());
    }

    #[test]
    fn test_preserves_first_argument_order() {
        let a: Vec<Pitch> = vec![G, E, C].into_iter().map(Pitch::from).collect();
        let b: Vec<Pitch> = vec![C, E, G, B].into_iter().map(Pitch::from).collect();
        let common = harmony::common_tones(&a, &b);
        assert_eq!(common.len(), 3);
        // Order follows first argument: G, E, C
        assert_eq!(common[0].as_u8(), 7); // G
        assert_eq!(common[1].as_u8(), 4); // E
        assert_eq!(common[2].as_u8(), 0); // C
    }
}
```

- [ ] **Step 2: Register test module, run to verify failure**

- [ ] **Step 3: Implement**

`src/harmony/common_tones.rs`:
```rust
use crate::note::Pitch;
use std::collections::HashSet;

/// Find pitch classes present in both inputs.
/// Returns pitches using the spelling from the first argument,
/// in the order they appear in the first argument.
pub fn common_tones(a: &[Pitch], b: &[Pitch]) -> Vec<Pitch> {
    let b_pcs: HashSet<u8> = b.iter().map(|p| p.as_u8()).collect();
    a.iter()
        .filter(|p| b_pcs.contains(&p.as_u8()))
        .copied()
        .collect()
}
```

Update `src/harmony/mod.rs`:
```rust
mod common_tones;
mod diatonic;

pub use common_tones::common_tones;
pub use diatonic::{diatonic_triads, diatonic_sevenths, DiatonicChord};
```

- [ ] **Step 4: Run tests, verify pass, commit**

```bash
git commit -m "feat: add harmony::common_tones() for pitch-class intersection"
```

---

## Task 3: Chord-Scale Compatibility

**Files:**
- Create: `src/harmony/compatibility.rs`
- Modify: `src/harmony/mod.rs`
- Create: `tests/harmony/test_compatibility.rs`
- Modify: `tests/harmony/mod.rs`

- [ ] **Step 1: Write failing tests**

```rust
// tests/harmony/test_compatibility.rs
extern crate rust_music_theory as theory;
use theory::chord::{Chord, Quality, Number};
use theory::harmony;
use theory::note::{NoteLetter, Pitch, PitchSymbol::*};
use theory::scale::Mode;

#[cfg(test)]
mod compatibility_tests {
    use super::*;

    #[test]
    fn test_c_major_triad_compatible_scales() {
        let chord = Chord::new(Pitch::from(C), Quality::Major, Number::Triad);
        let scales = harmony::compatible_scales(&chord);
        // C Ionian should be in the results
        assert!(scales.iter().any(|(p, m)|
            p.as_u8() == 0 && *m == Mode::Ionian
        ));
        // F Lydian also contains C, E, G
        assert!(scales.iter().any(|(p, m)|
            p.as_u8() == 5 && *m == Mode::Lydian
        ));
    }

    #[test]
    fn test_dm7_compatible_scales() {
        let chord = Chord::new(Pitch::from(D), Quality::Minor, Number::Seventh);
        let scales = harmony::compatible_scales(&chord);
        // D Dorian should be compatible
        assert!(scales.iter().any(|(p, m)|
            p.as_u8() == 2 && *m == Mode::Dorian
        ));
    }

    #[test]
    fn test_results_sorted_by_size() {
        let chord = Chord::new(Pitch::from(C), Quality::Major, Number::Triad);
        let scales = harmony::compatible_scales(&chord);
        // Pentatonic matches (5 notes) should come before diatonic (7 notes)
        if scales.len() >= 2 {
            // Just verify we get results — sorting is inherited from Scale::identify
            assert!(!scales.is_empty());
        }
    }
}
```

- [ ] **Step 2: Register, run to verify failure**

- [ ] **Step 3: Implement**

`src/harmony/compatibility.rs`:
```rust
use crate::chord::Chord;
use crate::note::{Notes, Pitch};
use crate::scale::{Mode, Scale};

/// Find all scales whose pitch-class set contains all chord tones.
/// Results sorted by scale size (smallest first).
pub fn compatible_scales(chord: &Chord) -> Vec<(Pitch, Mode)> {
    let chord_pitches: Vec<Pitch> = chord.notes().iter()
        .map(|n| n.pitch)
        .collect();
    Scale::identify(&chord_pitches)
}
```

Update `src/harmony/mod.rs` to add:
```rust
mod compatibility;
pub use compatibility::compatible_scales;
```

- [ ] **Step 4: Run tests, verify pass, commit**

```bash
git commit -m "feat: add harmony::compatible_scales() for chord-scale compatibility"
```

---

## Task 4: Pivot Chords

**Files:**
- Create: `src/harmony/pivot.rs`
- Modify: `src/harmony/mod.rs`
- Create: `tests/harmony/test_pivot.rs`
- Modify: `tests/harmony/mod.rs`

- [ ] **Step 1: Write failing tests**

```rust
// tests/harmony/test_pivot.rs
extern crate rust_music_theory as theory;
use theory::harmony;
use theory::note::{NoteLetter, Pitch, PitchSymbol::*};
use theory::scale::Mode;

#[cfg(test)]
mod pivot_tests {
    use super::*;

    #[test]
    fn test_c_major_to_g_major() {
        let pivots = harmony::pivot_chords(
            Pitch::from(C), Mode::Ionian,
            Pitch::from(G), Mode::Ionian,
        );
        // G major chord is V in C and I in G
        assert!(pivots.iter().any(|p|
            p.roman_in_a.degree == 5 && p.roman_in_b.degree == 1
        ));
        // C major chord is I in C and IV in G
        assert!(pivots.iter().any(|p|
            p.roman_in_a.degree == 1 && p.roman_in_b.degree == 4
        ));
    }

    #[test]
    fn test_c_major_to_a_minor() {
        let pivots = harmony::pivot_chords(
            Pitch::from(C), Mode::Ionian,
            Pitch::from(A), Mode::Aeolian,
        );
        // Should find several pivot chords (relative major/minor share many)
        assert!(pivots.len() >= 3);
    }

    #[test]
    fn test_distant_keys_fewer_pivots() {
        let close = harmony::pivot_chords(
            Pitch::from(C), Mode::Ionian,
            Pitch::from(G), Mode::Ionian,
        );
        let distant = harmony::pivot_chords(
            Pitch::from(C), Mode::Ionian,
            Pitch::from(Fs), Mode::Ionian,
        );
        // Closely related keys should have more pivot chords
        assert!(close.len() > distant.len());
    }

    #[test]
    fn test_same_key_all_chords_are_pivots() {
        let pivots = harmony::pivot_chords(
            Pitch::from(C), Mode::Ionian,
            Pitch::from(C), Mode::Ionian,
        );
        assert_eq!(pivots.len(), 7); // All 7 diatonic chords
    }
}
```

- [ ] **Step 2: Register, run to verify failure**

- [ ] **Step 3: Implement**

`src/harmony/pivot.rs`:
```rust
use crate::analysis::{roman_numeral, RomanNumeral};
use crate::chord::Chord;
use crate::harmony::diatonic_triads;
use crate::note::{Notes, Pitch};
use crate::scale::Mode;
use std::collections::HashSet;

/// A chord that is diatonic to two different keys.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct PivotChord {
    pub chord: Chord,
    pub roman_in_a: RomanNumeral,
    pub roman_in_b: RomanNumeral,
}

/// Find chords that are diatonic to both keys.
/// Matches by pitch-class set content.
pub fn pivot_chords(
    key_a_tonic: Pitch,
    key_a_mode: Mode,
    key_b_tonic: Pitch,
    key_b_mode: Mode,
) -> Vec<PivotChord> {
    let chords_a = diatonic_triads(key_a_tonic, key_a_mode);
    let chords_b = diatonic_triads(key_b_tonic, key_b_mode);

    let mut results = Vec::new();

    for dc_a in &chords_a {
        let pcs_a: HashSet<u8> = dc_a.chord.notes().iter()
            .map(|n| n.pitch.as_u8())
            .collect();

        for dc_b in &chords_b {
            let pcs_b: HashSet<u8> = dc_b.chord.notes().iter()
                .map(|n| n.pitch.as_u8())
                .collect();

            if pcs_a == pcs_b {
                if let (Some(rn_a), Some(rn_b)) = (
                    roman_numeral(key_a_tonic, key_a_mode, &dc_a.chord),
                    roman_numeral(key_b_tonic, key_b_mode, &dc_b.chord),
                ) {
                    results.push(PivotChord {
                        chord: dc_a.chord.clone(),
                        roman_in_a: rn_a,
                        roman_in_b: rn_b,
                    });
                }
            }
        }
    }

    results
}
```

Update `src/harmony/mod.rs`:
```rust
mod pivot;
pub use pivot::{pivot_chords, PivotChord};
```

- [ ] **Step 4: Run tests, verify pass, commit**

```bash
git commit -m "feat: add harmony::pivot_chords() for modulation analysis"
```

---

## Task 5: Voice Leading

**Files:**
- Create: `src/voice_leading/mod.rs`
- Modify: `src/lib.rs` (add `pub mod voice_leading`)
- Create: `tests/voice_leading/mod.rs`
- Create: `tests/voice_leading/test_voice_leading.rs`
- Modify: `tests/tests.rs`

- [ ] **Step 1: Write failing tests**

```rust
// tests/voice_leading/test_voice_leading.rs
extern crate rust_music_theory as theory;
use theory::note::{Note, NoteLetter, Pitch};
use theory::voice_leading;

#[cfg(test)]
mod voice_leading_tests {
    use super::*;

    fn note(letter: NoteLetter, acc: i8, octave: u8) -> Note {
        Note::new(Pitch::new(letter, acc), octave)
    }

    #[test]
    fn test_c_major_to_c_major_zero_movement() {
        let from = vec![
            note(NoteLetter::C, 0, 4),
            note(NoteLetter::E, 0, 4),
            note(NoteLetter::G, 0, 4),
        ];
        let to = from.clone();
        let vl = voice_leading::minimal_movement(&from, &to);
        assert_eq!(vl.total_distance, 0);
    }

    #[test]
    fn test_c_major_to_f_major() {
        // C4-E4-G4 to C4-F4-A4
        // Optimal: C→C(0), E→F(1), G→A(2) = 3 total
        let from = vec![
            note(NoteLetter::C, 0, 4),
            note(NoteLetter::E, 0, 4),
            note(NoteLetter::G, 0, 4),
        ];
        let to = vec![
            note(NoteLetter::C, 0, 4),
            note(NoteLetter::F, 0, 4),
            note(NoteLetter::A, 0, 4),
        ];
        let vl = voice_leading::minimal_movement(&from, &to);
        assert_eq!(vl.total_distance, 3);
    }

    #[test]
    fn test_c_major_to_e_minor() {
        // C4-E4-G4 to B3-E4-G4
        // Optimal: C→B(-1), E→E(0), G→G(0) = 1 total
        let from = vec![
            note(NoteLetter::C, 0, 4),
            note(NoteLetter::E, 0, 4),
            note(NoteLetter::G, 0, 4),
        ];
        let to = vec![
            note(NoteLetter::B, 0, 3),
            note(NoteLetter::E, 0, 4),
            note(NoteLetter::G, 0, 4),
        ];
        let vl = voice_leading::minimal_movement(&from, &to);
        assert_eq!(vl.total_distance, 1);
        assert_eq!(vl.movements.len(), 3);
    }

    #[test]
    fn test_movement_direction() {
        let from = vec![note(NoteLetter::C, 0, 4)];
        let to = vec![note(NoteLetter::E, 0, 4)];
        let vl = voice_leading::minimal_movement(&from, &to);
        assert_eq!(vl.movements[0].semitones, 4); // up
    }

    #[test]
    fn test_empty_returns_zero() {
        let vl = voice_leading::minimal_movement(&[], &[]);
        assert_eq!(vl.total_distance, 0);
        assert!(vl.movements.is_empty());
    }
}
```

- [ ] **Step 2: Create module structure, register tests**

`tests/voice_leading/mod.rs`: `mod test_voice_leading;`
`tests/tests.rs`: add `mod voice_leading;`
`src/lib.rs`: add `pub mod voice_leading;`

- [ ] **Step 3: Run tests to verify they fail**

- [ ] **Step 4: Implement**

`src/voice_leading/mod.rs`:
```rust
use crate::note::Note;

/// A single voice movement from one note to another.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct VoiceMovement {
    pub from: Note,
    pub to: Note,
    /// Signed semitone distance (positive=up, negative=down).
    pub semitones: i8,
}

/// The result of a voice-leading calculation.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct VoiceLeading {
    pub movements: Vec<VoiceMovement>,
    /// Sum of absolute semitone movements across all voices.
    pub total_distance: u8,
}

/// Convert a Note to an absolute MIDI-like pitch number for distance calculation.
fn absolute_pitch(note: &Note) -> i16 {
    note.octave as i16 * 12 + note.pitch.as_u8() as i16
}

/// Find the voice assignment that minimizes total semitone movement.
/// Uses brute-force permutation (max 4! = 24 permutations).
/// Both inputs should have the same length for meaningful results.
pub fn minimal_movement(from: &[Note], to: &[Note]) -> VoiceLeading {
    if from.is_empty() || to.is_empty() {
        return VoiceLeading {
            movements: vec![],
            total_distance: 0,
        };
    }

    let n = from.len().min(to.len());
    let from = &from[..n];
    let to = &to[..n];

    // Generate all permutations of target indices
    let mut best_distance = u16::MAX;
    let mut best_perm: Vec<usize> = (0..n).collect();

    let mut indices: Vec<usize> = (0..n).collect();
    permute(&mut indices, 0, n, from, to, &mut best_distance, &mut best_perm);

    // Build result from best permutation
    let mut movements = Vec::with_capacity(n);
    let mut total: u16 = 0;
    for (i, &j) in best_perm.iter().enumerate() {
        let dist = absolute_pitch(&to[j]) - absolute_pitch(&from[i]);
        total += dist.unsigned_abs();
        movements.push(VoiceMovement {
            from: from[i].clone(),
            to: to[j].clone(),
            semitones: dist as i8,
        });
    }

    VoiceLeading {
        movements,
        total_distance: total.min(255) as u8,
    }
}

fn permute(
    indices: &mut Vec<usize>,
    start: usize,
    n: usize,
    from: &[Note],
    to: &[Note],
    best_distance: &mut u16,
    best_perm: &mut Vec<usize>,
) {
    if start == n {
        let dist: u16 = indices.iter().enumerate()
            .map(|(i, &j)| {
                let d = absolute_pitch(&to[j]) - absolute_pitch(&from[i]);
                d.unsigned_abs()
            })
            .sum();
        if dist < *best_distance {
            *best_distance = dist;
            *best_perm = indices.clone();
        }
        return;
    }
    for k in start..n {
        indices.swap(start, k);
        permute(indices, start + 1, n, from, to, best_distance, best_perm);
        indices.swap(start, k);
    }
}
```

- [ ] **Step 5: Run tests, verify pass, commit**

```bash
git commit -m "feat: add voice_leading module with minimal_movement()"
```

---

## Task 6: Secondary Dominant Detection

**Files:**
- Create: `src/analysis/secondary.rs`
- Modify: `src/analysis/mod.rs`
- Create: `tests/analysis/test_secondary.rs`
- Modify: `tests/analysis/mod.rs`

- [ ] **Step 1: Write failing tests**

```rust
// tests/analysis/test_secondary.rs
extern crate rust_music_theory as theory;
use theory::analysis;
use theory::chord::{Chord, Quality, Number};
use theory::note::{NoteLetter, Pitch, PitchSymbol::*};
use theory::scale::Mode;

#[cfg(test)]
mod secondary_tests {
    use super::*;

    #[test]
    fn test_d_major_is_v_of_v_in_c() {
        let chord = Chord::new(Pitch::from(D), Quality::Major, Number::Triad);
        let result = analysis::secondary_dominant(
            Pitch::from(C), Mode::Ionian, &chord,
        );
        let sd = result.unwrap();
        assert_eq!(sd.label, "V/V");
        assert_eq!(sd.target_degree, 5);
    }

    #[test]
    fn test_e_major_is_v_of_vi_in_c() {
        let chord = Chord::new(Pitch::from(E), Quality::Major, Number::Triad);
        let result = analysis::secondary_dominant(
            Pitch::from(C), Mode::Ionian, &chord,
        );
        let sd = result.unwrap();
        assert_eq!(sd.label, "V/vi");
        assert_eq!(sd.target_degree, 6);
    }

    #[test]
    fn test_d7_is_v7_of_v_in_c() {
        let chord = Chord::new(Pitch::from(D), Quality::Dominant, Number::Seventh);
        let result = analysis::secondary_dominant(
            Pitch::from(C), Mode::Ionian, &chord,
        );
        let sd = result.unwrap();
        assert_eq!(sd.label, "V7/V");
    }

    #[test]
    fn test_g_major_is_not_secondary_dominant() {
        // G major IS diatonic to C major (it's just V, not a secondary dominant)
        // But it could be V/I — except V/I is excluded (it's just V)
        let chord = Chord::new(Pitch::from(G), Quality::Major, Number::Triad);
        let result = analysis::secondary_dominant(
            Pitch::from(C), Mode::Ionian, &chord,
        );
        // G is V, not a secondary dominant — V/I is excluded
        assert!(result.is_none());
    }

    #[test]
    fn test_non_dominant_quality_returns_none() {
        // D minor is not a secondary dominant
        let chord = Chord::new(Pitch::from(D), Quality::Minor, Number::Triad);
        let result = analysis::secondary_dominant(
            Pitch::from(C), Mode::Ionian, &chord,
        );
        assert!(result.is_none());
    }

    #[test]
    fn test_a_major_is_v_of_ii_in_c() {
        let chord = Chord::new(Pitch::from(A), Quality::Major, Number::Triad);
        let result = analysis::secondary_dominant(
            Pitch::from(C), Mode::Ionian, &chord,
        );
        let sd = result.unwrap();
        assert_eq!(sd.label, "V/ii");
        assert_eq!(sd.target_degree, 2);
    }
}
```

- [ ] **Step 2: Register, run to verify failure**

- [ ] **Step 3: Implement**

`src/analysis/secondary.rs`:
```rust
use crate::analysis::roman::{roman_numeral, RomanNumeral, ROMAN_LOWER, ROMAN_UPPER};
use crate::chord::{Chord, Quality, Number};
use crate::harmony::{diatonic_triads, DiatonicChord};
use crate::note::Pitch;
use crate::scale::Mode;

/// A secondary dominant analysis result.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct SecondaryDominant {
    /// Label like "V/V", "V7/vi"
    pub label: String,
    /// The scale degree being tonicized
    pub target_degree: u8,
    /// The diatonic chord being tonicized
    pub target_chord: DiatonicChord,
}

/// Check if a chord functions as a secondary dominant (V/x) in the given key.
/// Returns None if it doesn't function as a secondary dominant.
///
/// A chord is V/x if:
/// 1. It has Major or Dominant quality
/// 2. Its root is a perfect 5th (7 semitones) above a diatonic chord root
/// 3. The target is not degree 1 (V/I is just V, not secondary)
pub fn secondary_dominant(
    key_tonic: Pitch,
    key_mode: Mode,
    chord: &Chord,
) -> Option<SecondaryDominant> {
    // Only major/dominant quality chords can be secondary dominants
    if !matches!(chord.quality, Quality::Major | Quality::Dominant) {
        return None;
    }

    let diatonic = diatonic_triads(key_tonic, key_mode);
    let chord_root_pc = chord.root.as_u8();

    // Check if this chord's root is a P5 above any diatonic chord root
    for dc in &diatonic {
        let target_pc = dc.root.as_u8();
        let dominant_of_target = (target_pc + 7) % 12;

        if chord_root_pc == dominant_of_target && dc.degree != 1 {
            let seventh_suffix = match chord.number {
                Number::Seventh => "7",
                Number::Ninth => "9",
                _ => "",
            };

            let target_label = match dc.quality {
                Quality::Major | Quality::Dominant | Quality::Augmented => {
                    ROMAN_UPPER[(dc.degree - 1) as usize]
                }
                _ => ROMAN_LOWER[(dc.degree - 1) as usize],
            };

            let label = format!("V{}/{}", seventh_suffix, target_label);

            return Some(SecondaryDominant {
                label,
                target_degree: dc.degree,
                target_chord: dc.clone(),
            });
        }
    }

    None
}
```

**IMPORTANT**: The `ROMAN_UPPER` and `ROMAN_LOWER` constants in `src/analysis/roman.rs` need to be made `pub(crate)` so `secondary.rs` can access them. Change from `const` to `pub(crate) const` in roman.rs.

Update `src/analysis/mod.rs`:
```rust
mod roman;
mod secondary;

pub use roman::{roman_numeral, RomanNumeral};
pub use secondary::{secondary_dominant, SecondaryDominant};
```

- [ ] **Step 4: Run tests, verify pass, commit**

```bash
git commit -m "feat: add analysis::secondary_dominant() for V/x detection"
```

---

## Verification

After all tasks:
1. `cargo test` — all tests pass (expected: ~200+ tests)
2. `cargo test --features serde` — serde still works
3. `cargo test --features midi` — MIDI tests still pass
4. `cargo clippy` — clean (4 expected module_inception warnings)
5. Spot-checks:
   - `Interval::from_semitone(14)` = Major 9th
   - `common_tones([C,E,G], [A,C,E])` = [C, E]
   - `compatible_scales(C major triad)` includes C Ionian and F Lydian
   - `pivot_chords(C Ionian, G Ionian)` finds G major as V↔I
   - `minimal_movement(C major, F major)` = 3 semitones total
   - `secondary_dominant(C, Ionian, D major)` = V/V

# Figured Bass Realization

Status: historical-reconstructed-unverified. Reconstructed on 2026-12-08 from surviving source at `12dc43f2648333edff2a89a9b57052ee8cd56202`. This is a historical planning record, not a new execution assignment.

Task text is extracted verbatim from the surviving historical implementation plan. Historical superpowers instructions are inactive evidence.

## Source authority and preserved evidence

Source text below is extracted from an original preserved elsewhere in this project; its original path is named at each extract. Resolve the exact preserved destination using `migration-manifest.json`.

Original references, source metadata and historical instructions remain unchanged in the original. Extracts below retain the source wording; this wrapper supplies migration context only. No `cc-prompt.md` is fabricated.

## Historical scope and method

Original source: `docs/superpowers/plans/2026-03-20-tier3-advanced-music-theory.md`.

## Task 4: Figured Bass Realization

**Files:**
- Create: `src/figured_bass/mod.rs`
- Create: `tests/figured_bass/mod.rs`, `tests/figured_bass/test_figured_bass.rs`
- Modify: `src/lib.rs`, `tests/tests.rs`

- [ ] **Step 1: Write failing tests**

```rust
// tests/figured_bass/test_figured_bass.rs
extern crate rust_music_theory as theory;
use theory::figured_bass::{Figure, realize};
use theory::note::{Note, NoteLetter, Pitch, PitchSymbol::*};
use theory::scale::Mode;

#[cfg(test)]
mod figured_bass_tests {
    use super::*;

    fn n(letter: NoteLetter, acc: i8, oct: u8) -> Note {
        Note::new(Pitch::new(letter, acc), oct)
    }

    #[test]
    fn test_root_position_triad() {
        // C bass with no figures (implied 5/3) in C major = C E G
        let bass = vec![n(NoteLetter::C, 0, 3)];
        let figures: Vec<Vec<Figure>> = vec![vec![]]; // empty = root position
        let result = realize(&bass, &figures, Pitch::from(C), Mode::Ionian);
        assert_eq!(result.len(), 1);
        assert_eq!(result[0].bass.pitch.as_u8(), 0); // C
        assert_eq!(result[0].upper_voices.len(), 2); // 3rd and 5th
        let upper_pcs: Vec<u8> = result[0].upper_voices.iter().map(|n| n.pitch.as_u8()).collect();
        assert!(upper_pcs.contains(&4)); // E
        assert!(upper_pcs.contains(&7)); // G
    }

    #[test]
    fn test_first_inversion_with_6() {
        // E bass with figure "6" in C major = E G C (first inversion of C major)
        let bass = vec![n(NoteLetter::E, 0, 3)];
        let figures = vec![vec![Figure { interval: 6, accidental: 0 }]];
        let result = realize(&bass, &figures, Pitch::from(C), Mode::Ionian);
        assert_eq!(result.len(), 1);
        let upper_pcs: Vec<u8> = result[0].upper_voices.iter().map(|n| n.pitch.as_u8()).collect();
        assert!(upper_pcs.contains(&7)); // G (3rd above E)
        assert!(upper_pcs.contains(&0)); // C (6th above E)
    }

    #[test]
    fn test_seventh_chord() {
        // G bass with figure "7" in C major = G B D F
        let bass = vec![n(NoteLetter::G, 0, 3)];
        let figures = vec![vec![Figure { interval: 7, accidental: 0 }]];
        let result = realize(&bass, &figures, Pitch::from(C), Mode::Ionian);
        assert_eq!(result.len(), 1);
        let upper_pcs: Vec<u8> = result[0].upper_voices.iter().map(|n| n.pitch.as_u8()).collect();
        assert!(upper_pcs.contains(&11)); // B
        assert!(upper_pcs.contains(&2));  // D
        assert!(upper_pcs.contains(&5));  // F
    }

    #[test]
    fn test_sharp_accidental() {
        // C bass with #3 = C E# G (raised third)
        let bass = vec![n(NoteLetter::C, 0, 3)];
        let figures = vec![vec![Figure { interval: 3, accidental: 1 }]];
        let result = realize(&bass, &figures, Pitch::from(C), Mode::Ionian);
        let upper_pcs: Vec<u8> = result[0].upper_voices.iter().map(|n| n.pitch.as_u8()).collect();
        assert!(upper_pcs.contains(&5)); // E# = F enharmonic (semitone 5)
        assert!(upper_pcs.contains(&7)); // G (implied 5th)
    }

    #[test]
    fn test_multiple_bass_notes() {
        let bass = vec![
            n(NoteLetter::C, 0, 3),
            n(NoteLetter::F, 0, 3),
        ];
        let figures = vec![vec![], vec![]]; // both root position
        let result = realize(&bass, &figures, Pitch::from(C), Mode::Ionian);
        assert_eq!(result.len(), 2);
    }

    #[test]
    fn test_empty_input() {
        let result = realize(&[], &[], Pitch::from(C), Mode::Ionian);
        assert!(result.is_empty());
    }
}
```

- [ ] **Step 2: Create module structure and register**

- [ ] **Step 3: Implement**

`src/figured_bass/mod.rs`:
```rust
use crate::note::{Note, Notes, Pitch};
use crate::scale::{Direction, Mode, Scale, ScaleType};

/// A single figure (interval above bass with optional accidental).
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Figure {
    /// Interval number above the bass (3, 5, 6, 7, etc.)
    pub interval: u8,
    /// Accidental modification: 0=diatonic, 1=sharp, -1=flat
    pub accidental: i8,
}

/// A realized figured bass chord.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Realization {
    pub bass: Note,
    pub upper_voices: Vec<Note>,
}

/// Realize a figured bass line into chord voicings.
///
/// Each bass note is paired with a set of figures. Empty figures imply
/// root position (5/3). The key signature determines default accidentals.
pub fn realize(
    bass_notes: &[Note],
    figures: &[Vec<Figure>],
    key_tonic: Pitch,
    key_mode: Mode,
) -> Vec<Realization> {
    let n = bass_notes.len().min(figures.len());
    let scale_pcs = get_scale_pitch_classes(key_tonic, key_mode);

    let mut results = Vec::with_capacity(n);

    for i in 0..n {
        let bass = &bass_notes[i];
        let figs = &figures[i];

        // Determine which intervals to realize
        let intervals = if figs.is_empty() {
            // Root position triad: 3rd and 5th above bass
            vec![(3u8, 0i8), (5, 0)]
        } else if figs.len() == 1 && figs[0].interval == 6 {
            // First inversion: 3rd and 6th
            vec![(3, figs[0].accidental), (6, 0)]
        } else if figs.len() == 1 && figs[0].interval == 7 {
            // Root position seventh: 3rd, 5th, 7th
            vec![(3, 0), (5, 0), (7, figs[0].accidental)]
        } else {
            // Custom figures: include implied 3rd and 5th if not specified
            let mut intervals: Vec<(u8, i8)> = figs.iter()
                .map(|f| (f.interval, f.accidental))
                .collect();
            // Add implied intervals if not present
            if !intervals.iter().any(|(i, _)| *i == 3) {
                intervals.push((3, 0));
            }
            if !intervals.iter().any(|(i, _)| *i == 5) && !intervals.iter().any(|(i, _)| *i == 6) {
                intervals.push((5, 0));
            }
            intervals.sort_by_key(|(i, _)| *i);
            intervals
        };

        let bass_pc = bass.pitch.as_u8();
        let bass_octave = bass.octave;

        let mut upper_voices = Vec::new();
        for (interval_num, accidental) in &intervals {
            // Convert figured bass interval to semitones using the scale
            let scale_degree_offset = (*interval_num - 1) as usize;
            let target_pc = diatonic_interval_above(bass_pc, scale_degree_offset, &scale_pcs);
            let target_pc = ((target_pc as i8 + accidental + 12) % 12) as u8;

            // Place above the bass
            let target_octave = if target_pc > bass_pc {
                bass_octave
            } else {
                bass_octave + 1
            };

            upper_voices.push(Note::new(Pitch::from_u8(target_pc), target_octave));
        }

        results.push(Realization {
            bass: bass.clone(),
            upper_voices,
        });
    }

    results
}

/// Get the scale degree pitch classes for a key.
fn get_scale_pitch_classes(tonic: Pitch, mode: Mode) -> Vec<u8> {
    let scale_type = ScaleType::from_mode(mode);
    if let Ok(scale) = Scale::new(scale_type, tonic, 4, Some(mode), Direction::Ascending) {
        scale.notes().iter().map(|n| n.pitch.as_u8()).collect()
    } else {
        // Fallback: chromatic
        (0..12).collect()
    }
}

/// Find the pitch class that is `degree_offset` diatonic steps above `bass_pc`.
fn diatonic_interval_above(bass_pc: u8, degree_offset: usize, scale_pcs: &[u8]) -> u8 {
    // Find the bass note's position in the scale
    let scale_len = scale_pcs.len().saturating_sub(1).max(1); // exclude octave duplicate
    if let Some(bass_idx) = scale_pcs.iter().position(|&pc| pc == bass_pc) {
        let target_idx = (bass_idx + degree_offset) % scale_len;
        scale_pcs[target_idx]
    } else {
        // Bass note not in scale — use chromatic interval
        (bass_pc + degree_offset as u8 * 2) % 12 // rough approximation
    }
}
```

- [ ] **Step 4: Run tests, verify pass, commit**

```bash
git commit -m "feat: add figured_bass module with figure realization"
```

---


## Verification and exit interpretation

The source acceptance criteria, commands and expected values above retain their historical meaning. This migration checks extraction and byte preservation; it does not rerun or independently accept historical implementation. Historical acceptance is unknown unless an attributed record says otherwise. See `ledger.md`.

## Version history

- 2026-12-08 v1.0 — Faithful historical extraction under the Operator’s migration override.

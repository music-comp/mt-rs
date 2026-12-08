# Voice Leading

Status: historical-reconstructed-unverified. Reconstructed on 2026-12-08 from surviving source at `12dc43f2648333edff2a89a9b57052ee8cd56202`. This is a historical planning record, not a new execution assignment.

Task text is extracted verbatim from the surviving historical implementation plan. Historical superpowers instructions are inactive evidence.

## Source authority and preserved evidence

Source text below is extracted from an original preserved elsewhere in this project; its original path is named at each extract. Resolve the exact preserved destination using `migration-manifest.json`.

Original references, source metadata and historical instructions remain unchanged in the original. Extracts below retain the source wording; this wrapper supplies migration context only. No `cc-prompt.md` is fabricated.

## Historical scope and method

Original source: `docs/superpowers/plans/2026-03-20-tier2-music-theory-enhancements.md`.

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


## Verification and exit interpretation

The source acceptance criteria, commands and expected values above retain their historical meaning. This migration checks extraction and byte preservation; it does not rerun or independently accept historical implementation. Historical acceptance is unknown unless an attributed record says otherwise. See `ledger.md`.

## Version history

- 2026-12-08 v1.0 — Faithful historical extraction under the Operator’s migration override.

# Chord-Scale Compatibility

Status: historical-reconstructed-unverified. Reconstructed on 2026-12-08 from surviving source at `12dc43f2648333edff2a89a9b57052ee8cd56202`. This is a historical planning record, not a new execution assignment.

Task text is extracted verbatim from the surviving historical implementation plan. Historical superpowers instructions are inactive evidence.

## Source authority and preserved evidence

Source text below is extracted from an original preserved elsewhere in this project; its original path is named at each extract. Resolve the exact preserved destination using `migration-manifest.json`.

Original references, source metadata and historical instructions remain unchanged in the original. Extracts below retain the source wording; this wrapper supplies migration context only. No `cc-prompt.md` is fabricated.

## Historical scope and method

Original source: `docs/superpowers/plans/2026-03-20-tier2-music-theory-enhancements.md`.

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


## Verification and exit interpretation

The source acceptance criteria, commands and expected values above retain their historical meaning. This migration checks extraction and byte preservation; it does not rerun or independently accept historical implementation. Historical acceptance is unknown unless an attributed record says otherwise. See `ledger.md`.

## Version history

- 2026-12-08 v1.0 — Faithful historical extraction under the Operator’s migration override.

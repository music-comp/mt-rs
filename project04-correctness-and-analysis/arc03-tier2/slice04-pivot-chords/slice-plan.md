# Pivot Chords

Status: historical-reconstructed-unverified. Reconstructed on 2026-12-08 from surviving source at `12dc43f2648333edff2a89a9b57052ee8cd56202`. This is a historical planning record, not a new execution assignment.

Task text is extracted verbatim from the surviving historical implementation plan. Historical superpowers instructions are inactive evidence.

## Source authority and preserved evidence

Source text below is extracted from an original preserved elsewhere in this project; its original path is named at each extract. Resolve the exact preserved destination using `migration-manifest.json`.

Original references, source metadata and historical instructions remain unchanged in the original. Extracts below retain the source wording; this wrapper supplies migration context only. No `cc-prompt.md` is fabricated.

## Historical scope and method

Original source: `docs/superpowers/plans/2026-03-20-tier2-music-theory-enhancements.md`.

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


## Verification and exit interpretation

The source acceptance criteria, commands and expected values above retain their historical meaning. This migration checks extraction and byte preservation; it does not rerun or independently accept historical implementation. Historical acceptance is unknown unless an attributed record says otherwise. See `ledger.md`.

## Version history

- 2026-12-08 v1.0 — Faithful historical extraction under the Operator’s migration override.

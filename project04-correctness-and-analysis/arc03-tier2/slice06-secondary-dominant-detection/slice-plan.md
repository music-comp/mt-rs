# Secondary Dominant Detection

Status: historical-reconstructed-unverified. Reconstructed on 2026-12-08 from surviving source at `12dc43f2648333edff2a89a9b57052ee8cd56202`. This is a historical planning record, not a new execution assignment.

Task text is extracted verbatim from the surviving historical implementation plan. Historical superpowers instructions are inactive evidence.

## Source authority and preserved evidence

Source text below is extracted from an original preserved elsewhere in this project; its original path is named at each extract. Resolve the exact preserved destination using `migration-manifest.json`.

Original references, source metadata and historical instructions remain unchanged in the original. Extracts below retain the source wording; this wrapper supplies migration context only. No `cc-prompt.md` is fabricated.

## Historical scope and method

Original source: `docs/superpowers/plans/2026-03-20-tier2-music-theory-enhancements.md`.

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


## Verification and exit interpretation

The source acceptance criteria, commands and expected values above retain their historical meaning. This migration checks extraction and byte preservation; it does not rerun or independently accept historical implementation. Historical acceptance is unknown unless an attributed record says otherwise. See `ledger.md`.

## Version history

- 2026-12-08 v1.0 — Faithful historical extraction under the Operator’s migration override.

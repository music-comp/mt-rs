# `analysis` Module — Roman Numeral Labeling

Status: historical-reconstructed-unverified. Reconstructed on 2026-12-08 from surviving source at `12dc43f2648333edff2a89a9b57052ee8cd56202`. This is a historical planning record, not a new execution assignment.

Task text is extracted verbatim from the surviving historical implementation plan. Historical superpowers instructions are inactive evidence.

## Source authority and preserved evidence

Source text below is extracted from an original preserved elsewhere in this project; its original path is named at each extract. Resolve the exact preserved destination using `migration-manifest.json`.

Original references, source metadata and historical instructions remain unchanged in the original. Extracts below retain the source wording; this wrapper supplies migration context only. No `cc-prompt.md` is fabricated.

## Historical scope and method

Original source: `docs/superpowers/plans/2026-03-20-tier1-music-theory-enhancements.md`.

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


## Verification and exit interpretation

The source acceptance criteria, commands and expected values above retain their historical meaning. This migration checks extraction and byte preservation; it does not rerun or independently accept historical implementation. Historical acceptance is unknown unless an attributed record says otherwise. See `ledger.md`.

## Version history

- 2026-12-08 v1.0 — Faithful historical extraction under the Operator’s migration override.

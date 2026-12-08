# `harmony` Module — Diatonic Chord Generation

Status: historical-reconstructed-unverified. Reconstructed on 2026-12-08 from surviving source at `12dc43f2648333edff2a89a9b57052ee8cd56202`. This is a historical planning record, not a new execution assignment.

Task text is extracted verbatim from the surviving historical implementation plan. Historical superpowers instructions are inactive evidence.

## Source authority and preserved evidence

Source text below is extracted from an original preserved elsewhere in this project; its original path is named at each extract. Resolve the exact preserved destination using `migration-manifest.json`.

Original references, source metadata and historical instructions remain unchanged in the original. Extracts below retain the source wording; this wrapper supplies migration context only. No `cc-prompt.md` is fabricated.

## Historical scope and method

Original source: `docs/superpowers/plans/2026-03-20-tier1-music-theory-enhancements.md`.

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


## Verification and exit interpretation

The source acceptance criteria, commands and expected values above retain their historical meaning. This migration checks extraction and byte preservation; it does not rerun or independently accept historical implementation. Historical acceptance is unknown unless an attributed record says otherwise. See `ledger.md`.

## Version history

- 2026-12-08 v1.0 — Faithful historical extraction under the Operator’s migration override.

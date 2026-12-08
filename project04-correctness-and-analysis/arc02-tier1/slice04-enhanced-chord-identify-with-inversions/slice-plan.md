# Enhanced `Chord::identify()` with Inversions

Status: historical-reconstructed-unverified. Reconstructed on 2026-12-08 from surviving source at `12dc43f2648333edff2a89a9b57052ee8cd56202`. This is a historical planning record, not a new execution assignment.

Task text is extracted verbatim from the surviving historical implementation plan. Historical superpowers instructions are inactive evidence.

## Source authority and preserved evidence

Source text below is extracted from an original preserved elsewhere in this project; its original path is named at each extract. Resolve the exact preserved destination using `migration-manifest.json`.

Original references, source metadata and historical instructions remain unchanged in the original. Extracts below retain the source wording; this wrapper supplies migration context only. No `cc-prompt.md` is fabricated.

## Historical scope and method

Original source: `docs/superpowers/plans/2026-03-20-tier1-music-theory-enhancements.md`.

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


## Verification and exit interpretation

The source acceptance criteria, commands and expected values above retain their historical meaning. This migration checks extraction and byte preservation; it does not rerun or independently accept historical implementation. Historical acceptance is unknown unless an attributed record says otherwise. See `ledger.md`.

## Version history

- 2026-12-08 v1.0 — Faithful historical extraction under the Operator’s migration override.

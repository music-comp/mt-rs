# Letter-Aware `Interval::between()`

Status: historical-reconstructed-unverified. Reconstructed on 2026-12-08 from surviving source at `12dc43f2648333edff2a89a9b57052ee8cd56202`. This is a historical planning record, not a new execution assignment.

Task text is extracted verbatim from the surviving historical implementation plan. Historical superpowers instructions are inactive evidence.

## Source authority and preserved evidence

Source text below is extracted from an original preserved elsewhere in this project; its original path is named at each extract. Resolve the exact preserved destination using `migration-manifest.json`.

Original references, source metadata and historical instructions remain unchanged in the original. Extracts below retain the source wording; this wrapper supplies migration context only. No `cc-prompt.md` is fabricated.

## Historical scope and method

Original source: `docs/superpowers/plans/2026-03-20-tier1-music-theory-enhancements.md`.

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


## Verification and exit interpretation

The source acceptance criteria, commands and expected values above retain their historical meaning. This migration checks extraction and byte preservation; it does not rerun or independently accept historical implementation. Historical acceptance is unknown unless an attributed record says otherwise. See `ledger.md`.

## Version history

- 2026-12-08 v1.0 — Faithful historical extraction under the Operator’s migration override.

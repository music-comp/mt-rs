# Compound Intervals

Status: historical-reconstructed-unverified. Reconstructed on 2026-12-08 from surviving source at `12dc43f2648333edff2a89a9b57052ee8cd56202`. This is a historical planning record, not a new execution assignment.

Task text is extracted verbatim from the surviving historical implementation plan. Historical superpowers instructions are inactive evidence.

## Source authority and preserved evidence

- `docs/superpowers/plans/2026-03-20-tier2-music-theory-enhancements.md` → [`historical-primary`](artifacts/originals/docs/superpowers/plans/2026-03-20-tier2-music-theory-enhancements.md); SHA-256 `2688f4a85db77e49dd9c4a5553ee9e16eeb431757f914f07042718033c968390`.
- `docs/design/06-final/0003-tier-2-music-theory-enhancements-design-spec.md` → [`historical-primary`](artifacts/originals/docs/design/06-final/0003-tier-2-music-theory-enhancements-design-spec.md); SHA-256 `708f4821c7bfd3382177d7cbd8db739381cb56bdad22d181385b28be9f10443f`.
- `docs/superpowers/specs/2026-03-20-tier2-music-theory-enhancements-design.md` → [`superseded-preserved`](artifacts/originals/docs/superpowers/specs/2026-03-20-tier2-music-theory-enhancements-design.md); SHA-256 `a6f6bcccb73e87d1b6b8bf6aee2cbd0c52c9524044777ba470b941d10d7c95fb`.

Original references, source metadata and historical instructions remain unchanged in the original. Extracts below retain the source wording; this wrapper supplies migration context only. No `cc-prompt.md` is fabricated.

## Historical scope and method

Original source: `docs/superpowers/plans/2026-03-20-tier2-music-theory-enhancements.md`.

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


## Verification and exit interpretation

The source acceptance criteria, commands and expected values above retain their historical meaning. This migration checks extraction and byte preservation; it does not rerun or independently accept historical implementation. Historical acceptance is unknown unless an attributed record says otherwise. See `ledger.md`.

## Version history

- 2026-12-08 v1.0 — Faithful historical extraction under the Operator’s migration override.

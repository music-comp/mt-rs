# Pitch Utilities — `is_enharmonic_to()` and `letter_distance()`

Status: historical-reconstructed-unverified. Reconstructed on 2026-12-08 from surviving source at `12dc43f2648333edff2a89a9b57052ee8cd56202`. This is a historical planning record, not a new execution assignment.

Task text is extracted verbatim from the surviving historical implementation plan. Historical superpowers instructions are inactive evidence.

## Source authority and preserved evidence

- `docs/superpowers/plans/2026-03-20-tier1-music-theory-enhancements.md` → [`historical-primary`](artifacts/originals/docs/superpowers/plans/2026-03-20-tier1-music-theory-enhancements.md); SHA-256 `a39b1c870cf63dd3ab4bbbbfdddab47a4552b292b8b52fcfb7f3904d13e52490`.

Original references, source metadata and historical instructions remain unchanged in the original. Extracts below retain the source wording; this wrapper supplies migration context only. No `cc-prompt.md` is fabricated.

## Historical scope and method

Original source: `docs/superpowers/plans/2026-03-20-tier1-music-theory-enhancements.md`.

## Task 1: Pitch Utilities — `is_enharmonic_to()` and `letter_distance()`

**Files:**
- Modify: `src/note/pitch.rs`
- Create: `tests/note/test_enharmonic.rs`
- Modify: `tests/tests.rs` (add test module)

These are the foundation for `Interval::between()`.

- [ ] **Step 1: Write failing tests for enharmonic equivalence**

```rust
// tests/note/test_enharmonic.rs
extern crate rust_music_theory as theory;
use theory::note::{NoteLetter, Pitch};

#[cfg(test)]
mod enharmonic_tests {
    use super::*;

    #[test]
    fn test_enharmonic_equivalence() {
        let cs = Pitch::new(NoteLetter::C, 1);
        let db = Pitch::new(NoteLetter::D, -1);
        assert!(cs.is_enharmonic_to(&db));
        assert!(db.is_enharmonic_to(&cs));
    }

    #[test]
    fn test_not_enharmonic() {
        let c = Pitch::new(NoteLetter::C, 0);
        let d = Pitch::new(NoteLetter::D, 0);
        assert!(!c.is_enharmonic_to(&d));
    }

    #[test]
    fn test_same_pitch_is_enharmonic() {
        let c = Pitch::new(NoteLetter::C, 0);
        assert!(c.is_enharmonic_to(&c));
    }

    #[test]
    fn test_letter_distance_ascending() {
        // C to E = 2 letter steps (C->D->E)
        assert_eq!(NoteLetter::C.distance_to(NoteLetter::E), 2);
        // C to G = 4 letter steps
        assert_eq!(NoteLetter::C.distance_to(NoteLetter::G), 4);
        // B to D = 2 letter steps (B->C->D, wrapping)
        assert_eq!(NoteLetter::B.distance_to(NoteLetter::D), 2);
        // F to B = 3 letter steps
        assert_eq!(NoteLetter::F.distance_to(NoteLetter::B), 3);
    }

    #[test]
    fn test_letter_distance_unison() {
        assert_eq!(NoteLetter::C.distance_to(NoteLetter::C), 0);
    }
}
```

- [ ] **Step 2: Register test module**

Add to `tests/tests.rs`:
```rust
mod note {
    // ... existing modules ...
    mod test_enharmonic;
}
```

- [ ] **Step 3: Run tests to verify they fail**

Run: `cargo test test_enharmonic -- --no-capture`
Expected: FAIL — `is_enharmonic_to` and `distance_to` don't exist.

- [ ] **Step 4: Implement `is_enharmonic_to` and `letter_distance`**

In `src/note/pitch.rs`, add to the `NoteLetter` impl block:
```rust
impl NoteLetter {
    /// Number of letter steps from self to other (ascending, 0-6).
    /// C.distance_to(E) = 2, B.distance_to(D) = 2 (wrapping).
    pub fn distance_to(self, other: NoteLetter) -> u8 {
        let from = self as u8;
        let to = other as u8;
        (to + 7 - from) % 7
    }
}
```

**IMPORTANT:** `NoteLetter` does NOT have `#[repr(u8)]`, so `as u8` won't compile. Add `#[repr(u8)]` to the enum definition in `src/note/pitch.rs` line 14:
```rust
#[derive(Debug, Copy, Clone, PartialEq, Eq, EnumIter, Hash)]
#[repr(u8)]
pub enum NoteLetter {
    C = 0, D = 1, E = 2, F = 3, G = 4, A = 5, B = 6,
}
```

In `src/note/pitch.rs`, add to the `Pitch` impl block:
```rust
impl Pitch {
    /// Returns true if two pitches sound the same (same semitone value).
    pub fn is_enharmonic_to(&self, other: &Pitch) -> bool {
        self.as_u8() == other.as_u8()
    }
}
```

- [ ] **Step 5: Run tests to verify they pass**

Run: `cargo test test_enharmonic -v`
Expected: All 5 tests PASS.

- [ ] **Step 6: Commit**

```bash
git add src/note/pitch.rs tests/note/test_enharmonic.rs tests/tests.rs
git commit -m "feat: add Pitch::is_enharmonic_to() and NoteLetter::distance_to()"
```

---


## Verification and exit interpretation

The source acceptance criteria, commands and expected values above retain their historical meaning. This migration checks extraction and byte preservation; it does not rerun or independently accept historical implementation. Historical acceptance is unknown unless an attributed record says otherwise. See `ledger.md`.

## Version history

- 2026-12-08 v1.0 — Faithful historical extraction under the Operator’s migration override.

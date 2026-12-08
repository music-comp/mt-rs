# `Pitch::transpose()` — Basic Transposition

Status: historical-reconstructed-unverified. Reconstructed on 2026-12-08 from surviving source at `12dc43f2648333edff2a89a9b57052ee8cd56202`. This is a historical planning record, not a new execution assignment.

Task text is extracted verbatim from the surviving historical implementation plan. Historical superpowers instructions are inactive evidence.

## Source authority and preserved evidence

Source text below is extracted from an original preserved elsewhere in this project; its original path is named at each extract. Resolve the exact preserved destination using `migration-manifest.json`.

Original references, source metadata and historical instructions remain unchanged in the original. Extracts below retain the source wording; this wrapper supplies migration context only. No `cc-prompt.md` is fabricated.

## Historical scope and method

Original source: `docs/superpowers/plans/2026-03-20-tier1-music-theory-enhancements.md`.

## Task 8: `Pitch::transpose()` — Basic Transposition

**Files:**
- Modify: `src/note/pitch.rs`
- Modify: `src/note/note.rs`
- Add tests to existing test files

- [ ] **Step 1: Write failing tests**

Add to `tests/note/test_enharmonic.rs`:
```rust
    #[test]
    fn test_transpose_up_major_third() {
        let c = Pitch::new(NoteLetter::C, 0);
        let interval = Interval::from_semitone(4).unwrap(); // Major third
        let result = c.transpose_up(&interval);
        assert_eq!(result.as_u8(), 4); // E
    }

    #[test]
    fn test_transpose_down_perfect_fifth() {
        let g = Pitch::new(NoteLetter::G, 0);
        let interval = Interval::from_semitone(7).unwrap(); // Perfect fifth
        let result = g.transpose_down(&interval);
        assert_eq!(result.as_u8(), 0); // C
    }
```

- [ ] **Step 2: Implement `transpose_up` and `transpose_down`**

In `src/note/pitch.rs`:
```rust
impl Pitch {
    /// Transpose this pitch up by the given interval.
    pub fn transpose_up(&self, interval: &Interval) -> Pitch {
        Pitch::from_u8((self.as_u8() + interval.semitone_count) % 12)
    }

    /// Transpose this pitch down by the given interval.
    pub fn transpose_down(&self, interval: &Interval) -> Pitch {
        Pitch::from_u8((self.as_u8() + 12 - interval.semitone_count) % 12)
    }
}
```

- [ ] **Step 3: Run tests, verify pass, commit**

```bash
git commit -m "feat: add Pitch::transpose_up() and transpose_down()"
```

---


## Verification and exit interpretation

The source acceptance criteria, commands and expected values above retain their historical meaning. This migration checks extraction and byte preservation; it does not rerun or independently accept historical implementation. Historical acceptance is unknown unless an attributed record says otherwise. See `ledger.md`.

## Version history

- 2026-12-08 v1.0 — Faithful historical extraction under the Operator’s migration override.

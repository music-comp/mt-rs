# Common Tones

Status: historical-reconstructed-unverified. Reconstructed on 2026-12-08 from surviving source at `12dc43f2648333edff2a89a9b57052ee8cd56202`. This is a historical planning record, not a new execution assignment.

Task text is extracted verbatim from the surviving historical implementation plan. Historical superpowers instructions are inactive evidence.

## Source authority and preserved evidence

Source text below is extracted from an original preserved elsewhere in this project; its original path is named at each extract. Resolve the exact preserved destination using `migration-manifest.json`.

Original references, source metadata and historical instructions remain unchanged in the original. Extracts below retain the source wording; this wrapper supplies migration context only. No `cc-prompt.md` is fabricated.

## Historical scope and method

Original source: `docs/superpowers/plans/2026-03-20-tier2-music-theory-enhancements.md`.

## Task 2: Common Tones

**Files:**
- Create: `src/harmony/common_tones.rs`
- Modify: `src/harmony/mod.rs`
- Create: `tests/harmony/test_common_tones.rs`
- Modify: `tests/harmony/mod.rs`

- [ ] **Step 1: Write failing tests**

```rust
// tests/harmony/test_common_tones.rs
extern crate rust_music_theory as theory;
use theory::harmony;
use theory::note::{NoteLetter, Pitch, PitchSymbol::*};

#[cfg(test)]
mod common_tone_tests {
    use super::*;

    #[test]
    fn test_c_major_and_a_minor_share_two_tones() {
        let c_major: Vec<Pitch> = vec![C, E, G].into_iter().map(Pitch::from).collect();
        let a_minor: Vec<Pitch> = vec![A, C, E].into_iter().map(Pitch::from).collect();
        let common = harmony::common_tones(&c_major, &a_minor);
        assert_eq!(common.len(), 2); // C and E
        assert!(common.iter().any(|p| p.as_u8() == 0)); // C
        assert!(common.iter().any(|p| p.as_u8() == 4)); // E
    }

    #[test]
    fn test_no_common_tones() {
        let c_major: Vec<Pitch> = vec![C, E, G].into_iter().map(Pitch::from).collect();
        let fs_major: Vec<Pitch> = vec![Fs, As, Cs].into_iter().map(Pitch::from).collect();
        let common = harmony::common_tones(&c_major, &fs_major);
        assert!(common.is_empty());
    }

    #[test]
    fn test_enharmonic_equivalence() {
        // C# and Db should be recognized as common
        let a: Vec<Pitch> = vec![Cs].into_iter().map(Pitch::from).collect();
        let b: Vec<Pitch> = vec![Db].into_iter().map(Pitch::from).collect();
        let common = harmony::common_tones(&a, &b);
        assert_eq!(common.len(), 1);
        // Returns spelling from first argument
        assert_eq!(common[0].letter, NoteLetter::C);
        assert_eq!(common[0].accidental, 1);
    }

    #[test]
    fn test_empty_inputs() {
        let empty: Vec<Pitch> = vec![];
        let c: Vec<Pitch> = vec![C].into_iter().map(Pitch::from).collect();
        assert!(harmony::common_tones(&empty, &c).is_empty());
        assert!(harmony::common_tones(&c, &empty).is_empty());
    }

    #[test]
    fn test_preserves_first_argument_order() {
        let a: Vec<Pitch> = vec![G, E, C].into_iter().map(Pitch::from).collect();
        let b: Vec<Pitch> = vec![C, E, G, B].into_iter().map(Pitch::from).collect();
        let common = harmony::common_tones(&a, &b);
        assert_eq!(common.len(), 3);
        // Order follows first argument: G, E, C
        assert_eq!(common[0].as_u8(), 7); // G
        assert_eq!(common[1].as_u8(), 4); // E
        assert_eq!(common[2].as_u8(), 0); // C
    }
}
```

- [ ] **Step 2: Register test module, run to verify failure**

- [ ] **Step 3: Implement**

`src/harmony/common_tones.rs`:
```rust
use crate::note::Pitch;
use std::collections::HashSet;

/// Find pitch classes present in both inputs.
/// Returns pitches using the spelling from the first argument,
/// in the order they appear in the first argument.
pub fn common_tones(a: &[Pitch], b: &[Pitch]) -> Vec<Pitch> {
    let b_pcs: HashSet<u8> = b.iter().map(|p| p.as_u8()).collect();
    a.iter()
        .filter(|p| b_pcs.contains(&p.as_u8()))
        .copied()
        .collect()
}
```

Update `src/harmony/mod.rs`:
```rust
mod common_tones;
mod diatonic;

pub use common_tones::common_tones;
pub use diatonic::{diatonic_triads, diatonic_sevenths, DiatonicChord};
```

- [ ] **Step 4: Run tests, verify pass, commit**

```bash
git commit -m "feat: add harmony::common_tones() for pitch-class intersection"
```

---


## Verification and exit interpretation

The source acceptance criteria, commands and expected values above retain their historical meaning. This migration checks extraction and byte preservation; it does not rerun or independently accept historical implementation. Historical acceptance is unknown unless an attributed record says otherwise. See `ledger.md`.

## Version history

- 2026-12-08 v1.0 — Faithful historical extraction under the Operator’s migration override.

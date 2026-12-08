# Neo-Riemannian Transformations

Status: historical-reconstructed-unverified. Reconstructed on 2026-12-08 from surviving source at `12dc43f2648333edff2a89a9b57052ee8cd56202`. This is a historical planning record, not a new execution assignment.

Task text is extracted verbatim from the surviving historical implementation plan. Historical superpowers instructions are inactive evidence.

## Source authority and preserved evidence

- `docs/superpowers/plans/2026-03-20-tier3-advanced-music-theory.md` → [`historical-primary`](artifacts/originals/docs/superpowers/plans/2026-03-20-tier3-advanced-music-theory.md); SHA-256 `908e947fbaa308af3b8f73370fd47f16547a53bb215cd92db84d1693269f5540`.
- `docs/design/06-final/0004-tier-3-advanced-music-theory-design-spec.md` → [`historical-primary`](artifacts/originals/docs/design/06-final/0004-tier-3-advanced-music-theory-design-spec.md); SHA-256 `9da6a05090ca7a47fe56d895998eaf58b0acb5e761a35748494ec3883edbe86f`.
- `docs/superpowers/specs/2026-03-20-tier3-advanced-music-theory-design.md` → [`superseded-preserved`](artifacts/originals/docs/superpowers/specs/2026-03-20-tier3-advanced-music-theory-design.md); SHA-256 `f15fd6a55d2cbf81932c199507a614d22e5bcfb6a700710cb10f0981be59c2d7`.

Original references, source metadata and historical instructions remain unchanged in the original. Extracts below retain the source wording; this wrapper supplies migration context only. No `cc-prompt.md` is fabricated.

## Historical scope and method

Original source: `docs/superpowers/plans/2026-03-20-tier3-advanced-music-theory.md`.

## Task 1: Neo-Riemannian Transformations

**Files:**
- Create: `src/neo_riemannian/mod.rs`
- Create: `tests/neo_riemannian/mod.rs`, `tests/neo_riemannian/test_nr.rs`
- Modify: `src/lib.rs`, `tests/tests.rs`

- [ ] **Step 1: Write failing tests**

```rust
// tests/neo_riemannian/test_nr.rs
extern crate rust_music_theory as theory;
use theory::chord::{Chord, Quality, Number};
use theory::neo_riemannian::{transform, transform_chain, NROperation};
use theory::note::{NoteLetter, Pitch, PitchSymbol::*};

#[cfg(test)]
mod nr_tests {
    use super::*;

    #[test]
    fn test_p_major_to_minor() {
        // P on C major → C minor (E→Eb)
        let c_major = Chord::new(Pitch::from(C), Quality::Major, Number::Triad);
        let result = transform(&c_major, NROperation::P).unwrap();
        assert_eq!(result.quality, Quality::Minor);
        assert_eq!(result.root.as_u8(), 0); // still C
    }

    #[test]
    fn test_p_minor_to_major() {
        // P on C minor → C major (Eb→E)
        let c_minor = Chord::new(Pitch::from(C), Quality::Minor, Number::Triad);
        let result = transform(&c_minor, NROperation::P).unwrap();
        assert_eq!(result.quality, Quality::Major);
        assert_eq!(result.root.as_u8(), 0);
    }

    #[test]
    fn test_r_major_to_minor() {
        // R on C major → A minor (move 5th G down to A... actually:
        // R on major: the note NOT in the minor third moves down a whole tone
        // C major {C,E,G}: the fifth G moves → A. Result: A minor {A,C,E}
        let c_major = Chord::new(Pitch::from(C), Quality::Major, Number::Triad);
        let result = transform(&c_major, NROperation::R).unwrap();
        assert_eq!(result.quality, Quality::Minor);
        assert_eq!(result.root.as_u8(), 9); // A
    }

    #[test]
    fn test_r_minor_to_major() {
        // R on A minor → C major
        let a_minor = Chord::new(Pitch::from(A), Quality::Minor, Number::Triad);
        let result = transform(&a_minor, NROperation::R).unwrap();
        assert_eq!(result.quality, Quality::Major);
        assert_eq!(result.root.as_u8(), 0); // C
    }

    #[test]
    fn test_l_major_to_minor() {
        // L on C major → E minor (root C moves down to B)
        // C major {C,E,G} → {B,E,G} = E minor
        let c_major = Chord::new(Pitch::from(C), Quality::Major, Number::Triad);
        let result = transform(&c_major, NROperation::L).unwrap();
        assert_eq!(result.quality, Quality::Minor);
        assert_eq!(result.root.as_u8(), 4); // E
    }

    #[test]
    fn test_l_minor_to_major() {
        // L on E minor → C major (5th B moves up to C)
        let e_minor = Chord::new(Pitch::from(E), Quality::Minor, Number::Triad);
        let result = transform(&e_minor, NROperation::L).unwrap();
        assert_eq!(result.quality, Quality::Major);
        assert_eq!(result.root.as_u8(), 0); // C
    }

    #[test]
    fn test_p_is_involution() {
        // P applied twice returns the original
        let chord = Chord::new(Pitch::from(C), Quality::Major, Number::Triad);
        let result = transform(&transform(&chord, NROperation::P).unwrap(), NROperation::P).unwrap();
        assert_eq!(result.root.as_u8(), chord.root.as_u8());
        assert_eq!(result.quality, chord.quality);
    }

    #[test]
    fn test_chain_prl() {
        // PRL applied to C major
        let chord = Chord::new(Pitch::from(C), Quality::Major, Number::Triad);
        let chain = transform_chain(&chord, &[NROperation::P, NROperation::R, NROperation::L]).unwrap();
        assert_eq!(chain.len(), 4); // original + 3 transforms
        assert_eq!(chain[0].root.as_u8(), 0); // C major
    }

    #[test]
    fn test_non_triad_returns_error() {
        let chord = Chord::new(Pitch::from(C), Quality::Major, Number::Seventh);
        assert!(transform(&chord, NROperation::P).is_err());
    }
}
```

- [ ] **Step 2: Create module structure and register**

`tests/neo_riemannian/mod.rs`: `mod test_nr;`
`src/lib.rs`: add `pub mod neo_riemannian;`
`tests/tests.rs`: add `mod neo_riemannian;`

- [ ] **Step 3: Implement**

`src/neo_riemannian/mod.rs`:
```rust
use crate::chord::{Chord, Quality, Number};
use crate::note::Pitch;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum NROperation { P, R, L }

#[derive(Debug)]
pub struct NRError(pub String);

impl std::fmt::Display for NRError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// Apply a single neo-Riemannian transformation to a major or minor triad.
pub fn transform(chord: &Chord, op: NROperation) -> Result<Chord, NRError> {
    if chord.number != Number::Triad
        || !matches!(chord.quality, Quality::Major | Quality::Minor)
    {
        return Err(NRError("Neo-Riemannian operations only apply to major/minor triads".into()));
    }

    let root_pc = chord.root.as_u8();
    let (new_root_pc, new_quality) = match (chord.quality, op) {
        // P (Parallel): same root, flip quality
        (Quality::Major, NROperation::P) => (root_pc, Quality::Minor),
        (Quality::Minor, NROperation::P) => (root_pc, Quality::Major),

        // R (Relative): major→relative minor, minor→relative major
        // Major: root stays, 5th moves down whole tone → new root is (root+9)%12
        (Quality::Major, NROperation::R) => ((root_pc + 9) % 12, Quality::Minor),
        // Minor: root moves up whole tone → new root is (root+3)%12
        (Quality::Minor, NROperation::R) => ((root_pc + 3) % 12, Quality::Major),

        // L (Leading-tone exchange):
        // Major: root moves down semitone → new root is 3rd of result = (root+4)%12
        (Quality::Major, NROperation::L) => ((root_pc + 4) % 12, Quality::Minor),
        // Minor: 5th moves up semitone → new root is (root+8)%12... no.
        // E minor {4,7,11} → L → {4,7,0} = C major, root=0=(4+8)%12
        (Quality::Minor, NROperation::L) => ((root_pc + 8) % 12, Quality::Major),

        _ => unreachable!(),
    };

    let new_root = Pitch::from_u8(new_root_pc);
    Ok(Chord::new(new_root, new_quality, Number::Triad))
}

/// Apply a chain of neo-Riemannian transformations, returning each intermediate chord.
/// The first element is the input chord, followed by each transformation result.
pub fn transform_chain(chord: &Chord, ops: &[NROperation]) -> Result<Vec<Chord>, NRError> {
    let mut results = vec![chord.clone()];
    let mut current = chord.clone();
    for &op in ops {
        current = transform(&current, op)?;
        results.push(current.clone());
    }
    Ok(results)
}
```

- [ ] **Step 4: Run tests, verify pass, commit**

```bash
git commit -m "feat: add neo_riemannian module with P/R/L transformations"
```

---


## Verification and exit interpretation

The source acceptance criteria, commands and expected values above retain their historical meaning. This migration checks extraction and byte preservation; it does not rerun or independently accept historical implementation. Historical acceptance is unknown unless an attributed record says otherwise. See `ledger.md`.

## Version history

- 2026-12-08 v1.0 — Faithful historical extraction under the Operator’s migration override.

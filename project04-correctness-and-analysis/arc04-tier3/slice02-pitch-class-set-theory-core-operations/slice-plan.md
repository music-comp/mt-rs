# Pitch-Class Set Theory — Core Operations

Status: historical-reconstructed-unverified. Reconstructed on 2026-12-08 from surviving source at `12dc43f2648333edff2a89a9b57052ee8cd56202`. This is a historical planning record, not a new execution assignment.

Task text is extracted verbatim from the surviving historical implementation plan. Historical superpowers instructions are inactive evidence.

## Source authority and preserved evidence

Source text below is extracted from an original preserved elsewhere in this project; its original path is named at each extract. Resolve the exact preserved destination using `migration-manifest.json`.

Original references, source metadata and historical instructions remain unchanged in the original. Extracts below retain the source wording; this wrapper supplies migration context only. No `cc-prompt.md` is fabricated.

## Historical scope and method

Original source: `docs/superpowers/plans/2026-03-20-tier3-advanced-music-theory.md`.

## Task 2: Pitch-Class Set Theory — Core Operations

**Files:**
- Create: `src/set_class/mod.rs`
- Create: `tests/set_class/mod.rs`, `tests/set_class/test_set_class.rs`
- Modify: `src/lib.rs`, `tests/tests.rs`

- [ ] **Step 1: Write failing tests**

```rust
// tests/set_class/test_set_class.rs
extern crate rust_music_theory as theory;
use theory::set_class::PitchClassSet;

#[cfg(test)]
mod set_class_tests {
    use super::*;

    #[test]
    fn test_create_from_slice() {
        let pcs = PitchClassSet::new(&[0, 4, 7]);
        assert_eq!(pcs.len(), 3);
        assert!(pcs.contains(0));
        assert!(pcs.contains(4));
        assert!(pcs.contains(7));
    }

    #[test]
    fn test_transpose() {
        // {0,4,7} transposed by 2 = {2,6,9}
        let pcs = PitchClassSet::new(&[0, 4, 7]);
        let t2 = pcs.transpose(2);
        assert!(t2.contains(2));
        assert!(t2.contains(6));
        assert!(t2.contains(9));
    }

    #[test]
    fn test_invert() {
        // I_0 of {0,4,7} = {0,8,5} = {0,5,8}
        let pcs = PitchClassSet::new(&[0, 4, 7]);
        let i0 = pcs.invert(0);
        assert!(i0.contains(0));
        assert!(i0.contains(5));
        assert!(i0.contains(8));
    }

    #[test]
    fn test_normal_form_major_triad() {
        // {0,4,7} normal form = [0,4,7] (already most compact)
        let pcs = PitchClassSet::new(&[0, 4, 7]);
        assert_eq!(pcs.normal_form(), vec![0, 4, 7]);
    }

    #[test]
    fn test_normal_form_reorders() {
        // {7,0,4} should normalize to [0,4,7]
        let pcs = PitchClassSet::new(&[7, 0, 4]);
        assert_eq!(pcs.normal_form(), vec![0, 4, 7]);
    }

    #[test]
    fn test_prime_form_major_triad() {
        // Major triad {0,4,7} prime form = [0,3,7]
        // (inversion {0,5,8} normal form [0,5,8] → rotated [0,3,7] is more compact)
        let pcs = PitchClassSet::new(&[0, 4, 7]);
        assert_eq!(pcs.prime_form(), vec![0, 3, 7]);
    }

    #[test]
    fn test_prime_form_minor_triad() {
        // Minor triad {0,3,7} prime form = [0,3,7]
        let pcs = PitchClassSet::new(&[0, 3, 7]);
        assert_eq!(pcs.prime_form(), vec![0, 3, 7]);
    }

    #[test]
    fn test_interval_vector_major_triad() {
        // Major triad {0,4,7}: ic1=0, ic2=0, ic3=1, ic4=1, ic5=1, ic6=0
        let pcs = PitchClassSet::new(&[0, 4, 7]);
        assert_eq!(pcs.interval_vector(), [0, 0, 1, 1, 1, 0]);
    }

    #[test]
    fn test_interval_vector_chromatic_trichord() {
        // {0,1,2}: ic1=2, ic2=1, ic3=0, ic4=0, ic5=0, ic6=0
        let pcs = PitchClassSet::new(&[0, 1, 2]);
        assert_eq!(pcs.interval_vector(), [2, 1, 0, 0, 0, 0]);
    }

    #[test]
    fn test_forte_number_major_triad() {
        let pcs = PitchClassSet::new(&[0, 4, 7]);
        assert_eq!(pcs.forte_number(), Some("3-11".to_string()));
    }

    #[test]
    fn test_forte_number_diminished_triad() {
        // {0,3,6} = 3-10
        let pcs = PitchClassSet::new(&[0, 3, 6]);
        assert_eq!(pcs.forte_number(), Some("3-10".to_string()));
    }

    #[test]
    fn test_forte_number_augmented_triad() {
        // {0,4,8} = 3-12
        let pcs = PitchClassSet::new(&[0, 4, 8]);
        assert_eq!(pcs.forte_number(), Some("3-12".to_string()));
    }

    #[test]
    fn test_wraps_mod_12() {
        let pcs = PitchClassSet::new(&[13, 16, 19]); // same as {1,4,7}
        assert_eq!(pcs.len(), 3);
        assert!(pcs.contains(1));
        assert!(pcs.contains(4));
        assert!(pcs.contains(7));
    }
}
```

- [ ] **Step 2: Create module structure and register**

- [ ] **Step 3: Implement PitchClassSet core operations**

`src/set_class/mod.rs`:
```rust
mod forte;

use std::collections::BTreeSet;

/// An unordered set of pitch classes (integers mod 12).
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct PitchClassSet {
    pcs: BTreeSet<u8>,
}

impl PitchClassSet {
    /// Create from a slice of pitch values (reduced mod 12).
    pub fn new(pitches: &[u8]) -> Self {
        PitchClassSet {
            pcs: pitches.iter().map(|&p| p % 12).collect(),
        }
    }

    pub fn len(&self) -> usize { self.pcs.len() }
    pub fn is_empty(&self) -> bool { self.pcs.is_empty() }
    pub fn contains(&self, pc: u8) -> bool { self.pcs.contains(&(pc % 12)) }

    /// T_n: transpose all pitch classes by n.
    pub fn transpose(&self, n: u8) -> Self {
        PitchClassSet {
            pcs: self.pcs.iter().map(|&pc| (pc + n) % 12).collect(),
        }
    }

    /// I_n: invert then transpose. Each pc becomes (n - pc) mod 12.
    pub fn invert(&self, n: u8) -> Self {
        PitchClassSet {
            pcs: self.pcs.iter().map(|&pc| (n + 12 - pc) % 12).collect(),
        }
    }

    /// Most compact ascending arrangement of the pitch classes.
    pub fn normal_form(&self) -> Vec<u8> {
        if self.pcs.is_empty() { return vec![]; }
        let sorted: Vec<u8> = self.pcs.iter().copied().collect();
        let n = sorted.len();
        let mut best = sorted.clone();
        let mut best_span = (sorted[n - 1] + 12 - sorted[0]) % 12;

        for rotation in 1..n {
            let mut rotated = Vec::with_capacity(n);
            for i in 0..n {
                rotated.push(sorted[(rotation + i) % n]);
            }
            let span = (rotated[n - 1] + 12 - rotated[0]) % 12;
            if span < best_span || (span == best_span && rotated < best) {
                best = rotated;
                best_span = span;
            }
        }
        best
    }

    /// Lexicographically smallest normal form across all transpositions and inversions.
    pub fn prime_form(&self) -> Vec<u8> {
        if self.pcs.is_empty() { return vec![]; }
        let mut best: Option<Vec<u8>> = None;

        // Try all T_n
        for n in 0..12u8 {
            let nf = self.transpose(n).normal_form();
            let zeroed = zero_based(&nf);
            if best.is_none() || zeroed < *best.as_ref().unwrap() {
                best = Some(zeroed);
            }
        }
        // Try all I_n
        for n in 0..12u8 {
            let nf = self.invert(n).normal_form();
            let zeroed = zero_based(&nf);
            if zeroed < *best.as_ref().unwrap() {
                best = Some(zeroed);
            }
        }

        best.unwrap_or_default()
    }

    /// Count of each interval class (ic1 through ic6).
    pub fn interval_vector(&self) -> [u8; 6] {
        let pcs: Vec<u8> = self.pcs.iter().copied().collect();
        let mut iv = [0u8; 6];
        for i in 0..pcs.len() {
            for j in (i + 1)..pcs.len() {
                let diff = (pcs[j] + 12 - pcs[i]) % 12;
                let ic = if diff > 6 { 12 - diff } else { diff };
                if ic >= 1 && ic <= 6 {
                    iv[(ic - 1) as usize] += 1;
                }
            }
        }
        iv
    }

    /// Look up the Forte number for this set class (e.g., "3-11").
    pub fn forte_number(&self) -> Option<String> {
        let pf = self.prime_form();
        forte::lookup(&pf)
    }
}

fn zero_based(nf: &[u8]) -> Vec<u8> {
    if nf.is_empty() { return vec![]; }
    let base = nf[0];
    nf.iter().map(|&pc| (pc + 12 - base) % 12).collect()
}
```

- [ ] **Step 4: Implement Forte table**

`src/set_class/forte.rs`: A static lookup of prime forms to Forte numbers. Only trichords through hexachords (the most commonly used). The full 224-entry table covers cardinalities 3-9, but we'll include 3-6 for now (most practical).

```rust
/// Look up the Forte number for a given prime form.
pub fn lookup(prime_form: &[u8]) -> Option<String> {
    let card = prime_form.len();
    let table: &[(&[u8], &str)] = match card {
        3 => &TRICHORDS,
        4 => &TETRACHORDS,
        5 => &PENTACHORDS,
        6 => &HEXACHORDS,
        _ => return None,
    };
    for &(pf, name) in table {
        if pf == prime_form {
            return Some(name.to_string());
        }
    }
    None
}

static TRICHORDS: [(&[u8], &str); 12] = [
    (&[0, 1, 2], "3-1"),
    (&[0, 1, 3], "3-2"),
    (&[0, 1, 4], "3-3"),
    (&[0, 1, 5], "3-4"),
    (&[0, 1, 6], "3-5"),
    (&[0, 2, 4], "3-6"),
    (&[0, 2, 5], "3-7"),
    (&[0, 2, 6], "3-8"),
    (&[0, 2, 7], "3-9"),
    (&[0, 3, 6], "3-10"),
    (&[0, 3, 7], "3-11"),
    (&[0, 4, 8], "3-12"),
];

static TETRACHORDS: [(&[u8], &str); 29] = [
    (&[0, 1, 2, 3], "4-1"),
    (&[0, 1, 2, 4], "4-2"),
    (&[0, 1, 3, 4], "4-3"),
    (&[0, 1, 2, 5], "4-4"),
    (&[0, 1, 2, 6], "4-5"),
    (&[0, 1, 2, 7], "4-6"),
    (&[0, 1, 4, 5], "4-7"),
    (&[0, 1, 5, 6], "4-8"),
    (&[0, 1, 6, 7], "4-9"),
    (&[0, 2, 3, 5], "4-10"),
    (&[0, 1, 3, 5], "4-11"),
    (&[0, 2, 3, 6], "4-12"),
    (&[0, 1, 3, 6], "4-13"),
    (&[0, 2, 3, 7], "4-14"),
    (&[0, 1, 4, 6], "4-z15"),
    (&[0, 1, 5, 7], "4-16"),
    (&[0, 3, 4, 7], "4-17"),
    (&[0, 1, 4, 7], "4-18"),
    (&[0, 1, 4, 8], "4-19"),
    (&[0, 1, 5, 8], "4-20"),
    (&[0, 2, 4, 6], "4-21"),
    (&[0, 2, 4, 7], "4-22"),
    (&[0, 2, 5, 7], "4-23"),
    (&[0, 2, 4, 8], "4-24"),
    (&[0, 2, 6, 8], "4-25"),
    (&[0, 3, 5, 8], "4-26"),
    (&[0, 2, 5, 8], "4-27"),
    (&[0, 3, 6, 9], "4-28"),
    (&[0, 1, 3, 7], "4-z29"),
];

// Pentachords and hexachords can be added later for completeness.
// For now, return None for cardinalities 5-6.
static PENTACHORDS: [(&[u8], &str); 0] = [];
static HEXACHORDS: [(&[u8], &str); 0] = [];
```

Note: The pentachord and hexachord tables can be populated in a follow-up. The trichord and tetrachord tables cover the most commonly referenced set classes.

- [ ] **Step 5: Run tests, verify pass, commit**

```bash
git commit -m "feat: add set_class module with PitchClassSet, Forte numbers, interval vectors"
```

---


## Verification and exit interpretation

The source acceptance criteria, commands and expected values above retain their historical meaning. This migration checks extraction and byte preservation; it does not rerun or independently accept historical implementation. Historical acceptance is unknown unless an attributed record says otherwise. See `ledger.md`.

## Version history

- 2026-12-08 v1.0 — Faithful historical extraction under the Operator’s migration override.

# Tier 3 Advanced Music Theory Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Add 4 advanced music theory modules: neo-Riemannian transformations, pitch-class set theory, first-species counterpoint, and figured bass realization.

**Architecture:** Each feature is a new top-level module following existing patterns. Neo-Riemannian operates on triads via pitch-class arithmetic. Set theory provides a `PitchClassSet` type with algebraic operations and a Forte number lookup table. Counterpoint checks melodic lines against first-species rules. Figured bass parses interval figures and generates voicings using key-signature-aware interval stacking.

**Tech Stack:** Rust (edition 2021), no new dependencies.

**Spec:** `docs/superpowers/specs/2026-03-20-tier3-advanced-music-theory-design.md`

---

## File Structure

### New files:
```
src/neo_riemannian/mod.rs           — P, R, L operations + chain
src/set_class/mod.rs                — PitchClassSet type + operations
src/set_class/forte.rs              — Forte number lookup table (224 entries)
src/counterpoint/mod.rs             — First-species rule checking
src/figured_bass/mod.rs             — Figure parsing + realization
tests/neo_riemannian/mod.rs
tests/neo_riemannian/test_nr.rs
tests/set_class/mod.rs
tests/set_class/test_set_class.rs
tests/counterpoint/mod.rs
tests/counterpoint/test_counterpoint.rs
tests/figured_bass/mod.rs
tests/figured_bass/test_figured_bass.rs
```

### Modified files:
```
src/lib.rs          — Add 4 new pub mod declarations
tests/tests.rs      — Add 4 new mod declarations
```

---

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

## Task 3: First-Species Counterpoint

**Files:**
- Create: `src/counterpoint/mod.rs`
- Create: `tests/counterpoint/mod.rs`, `tests/counterpoint/test_counterpoint.rs`
- Modify: `src/lib.rs`, `tests/tests.rs`

- [ ] **Step 1: Write failing tests**

```rust
// tests/counterpoint/test_counterpoint.rs
extern crate rust_music_theory as theory;
use theory::counterpoint::{check_first_species, Violation};
use theory::note::{Note, NoteLetter, Pitch};

#[cfg(test)]
mod counterpoint_tests {
    use super::*;

    fn n(letter: NoteLetter, acc: i8, oct: u8) -> Note {
        Note::new(Pitch::new(letter, acc), oct)
    }

    #[test]
    fn test_valid_counterpoint() {
        // Simple valid first-species: C-F melody against C-A counterpoint
        // Vertical intervals: octave (C4-C5), 6th (D4-B4), 3rd (E4-G4),
        // 5th (F4-C5) — all consonant, no parallels, starts/ends on P consonance
        let cf = vec![
            n(NoteLetter::C, 0, 4),
            n(NoteLetter::D, 0, 4),
            n(NoteLetter::E, 0, 4),
            n(NoteLetter::F, 0, 4),
        ];
        let cp = vec![
            n(NoteLetter::C, 0, 5),
            n(NoteLetter::B, 0, 4),
            n(NoteLetter::G, 0, 4),
            n(NoteLetter::C, 0, 5),
        ];
        let result = check_first_species(&cf, &cp);
        assert!(result.valid, "Expected valid counterpoint, got violations: {:?}", result.violations);
    }

    #[test]
    fn test_parallel_fifths_detected() {
        // C→D in bass, G→A in upper = two consecutive perfect 5ths
        let cf = vec![
            n(NoteLetter::C, 0, 4),
            n(NoteLetter::D, 0, 4),
        ];
        let cp = vec![
            n(NoteLetter::G, 0, 4),
            n(NoteLetter::A, 0, 4),
        ];
        let result = check_first_species(&cf, &cp);
        assert!(!result.valid);
        assert!(result.violations.iter().any(|v| v.rule == "parallel_perfect"));
    }

    #[test]
    fn test_parallel_octaves_detected() {
        let cf = vec![
            n(NoteLetter::C, 0, 4),
            n(NoteLetter::D, 0, 4),
        ];
        let cp = vec![
            n(NoteLetter::C, 0, 5),
            n(NoteLetter::D, 0, 5),
        ];
        let result = check_first_species(&cf, &cp);
        assert!(!result.valid);
        assert!(result.violations.iter().any(|v| v.rule == "parallel_perfect"));
    }

    #[test]
    fn test_dissonant_interval_detected() {
        // C and Db = minor 2nd (dissonant)
        let cf = vec![n(NoteLetter::C, 0, 4)];
        let cp = vec![n(NoteLetter::D, -1, 4)];
        let result = check_first_species(&cf, &cp);
        assert!(!result.valid);
        assert!(result.violations.iter().any(|v| v.rule == "dissonance"));
    }

    #[test]
    fn test_must_start_on_perfect_consonance() {
        // Starting on a 3rd (C-E) violates first-species opening rule
        let cf = vec![
            n(NoteLetter::C, 0, 4),
            n(NoteLetter::D, 0, 4),
        ];
        let cp = vec![
            n(NoteLetter::E, 0, 4),
            n(NoteLetter::D, 0, 5),
        ];
        let result = check_first_species(&cf, &cp);
        assert!(result.violations.iter().any(|v| v.rule == "opening"));
    }

    #[test]
    fn test_must_end_on_perfect_consonance() {
        let cf = vec![
            n(NoteLetter::C, 0, 4),
            n(NoteLetter::D, 0, 4),
        ];
        let cp = vec![
            n(NoteLetter::C, 0, 5),
            n(NoteLetter::F, 0, 4),   // ends on 3rd (D-F) — not perfect
        ];
        let result = check_first_species(&cf, &cp);
        assert!(result.violations.iter().any(|v| v.rule == "closing"));
    }

    #[test]
    fn test_voice_crossing_detected() {
        // Upper voice goes below lower voice
        let cf = vec![
            n(NoteLetter::E, 0, 4),
            n(NoteLetter::E, 0, 4),
        ];
        let cp = vec![
            n(NoteLetter::G, 0, 4),   // above
            n(NoteLetter::D, 0, 4),   // below! crossing
        ];
        let result = check_first_species(&cf, &cp);
        assert!(result.violations.iter().any(|v| v.rule == "voice_crossing"));
    }

    #[test]
    fn test_empty_inputs() {
        let result = check_first_species(&[], &[]);
        assert!(result.valid);
    }
}
```

- [ ] **Step 2: Create module structure and register**

- [ ] **Step 3: Implement**

`src/counterpoint/mod.rs`:
```rust
use crate::note::Note;

#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Violation {
    pub position: usize,
    pub rule: &'static str,
    pub description: String,
}

#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct CounterpointResult {
    pub valid: bool,
    pub violations: Vec<Violation>,
}

fn absolute_pitch(note: &Note) -> i16 {
    note.octave as i16 * 12 + note.pitch.as_u8() as i16
}

fn interval_class(a: &Note, b: &Note) -> u8 {
    let diff = (absolute_pitch(b) - absolute_pitch(a)).unsigned_abs() as u8;
    diff % 12
}

fn is_consonant(ic: u8) -> bool {
    matches!(ic, 0 | 3 | 4 | 5 | 7 | 8 | 9) // P1, m3, M3, P4(?), P5, m6, M6
    // Note: P4 (5) is treated as consonant in upper voices in first species
}

fn is_perfect_consonance(ic: u8) -> bool {
    matches!(ic, 0 | 5 | 7) // unison, P4, P5
    // Also octave (0 after mod 12)
}

/// Check two voices against first-species counterpoint rules.
pub fn check_first_species(cantus_firmus: &[Note], counterpoint: &[Note]) -> CounterpointResult {
    let n = cantus_firmus.len().min(counterpoint.len());
    if n == 0 {
        return CounterpointResult { valid: true, violations: vec![] };
    }

    let mut violations = Vec::new();

    // Check each vertical interval
    for i in 0..n {
        let ic = interval_class(&cantus_firmus[i], &counterpoint[i]);

        // Rule: consonance
        if !is_consonant(ic) {
            violations.push(Violation {
                position: i,
                rule: "dissonance",
                description: format!("Dissonant interval (ic {}) at position {}", ic, i),
            });
        }

        // Rule: voice crossing (counterpoint should be above cantus firmus)
        if i > 0 && absolute_pitch(&counterpoint[i]) < absolute_pitch(&cantus_firmus[i])
            && absolute_pitch(&counterpoint[0]) >= absolute_pitch(&cantus_firmus[0])
        {
            violations.push(Violation {
                position: i,
                rule: "voice_crossing",
                description: format!("Voice crossing at position {}", i),
            });
        }
    }

    // Rule: opening must be perfect consonance
    if n >= 1 {
        let first_ic = interval_class(&cantus_firmus[0], &counterpoint[0]);
        if !is_perfect_consonance(first_ic) {
            violations.push(Violation {
                position: 0,
                rule: "opening",
                description: format!("Opening interval (ic {}) must be a perfect consonance", first_ic),
            });
        }
    }

    // Rule: closing must be perfect consonance
    if n >= 2 {
        let last_ic = interval_class(&cantus_firmus[n - 1], &counterpoint[n - 1]);
        if !is_perfect_consonance(last_ic) {
            violations.push(Violation {
                position: n - 1,
                rule: "closing",
                description: format!("Closing interval (ic {}) must be a perfect consonance", last_ic),
            });
        }
    }

    // Rule: no parallel perfect consonances
    for i in 1..n {
        let prev_ic = interval_class(&cantus_firmus[i - 1], &counterpoint[i - 1]);
        let curr_ic = interval_class(&cantus_firmus[i], &counterpoint[i]);

        if is_perfect_consonance(prev_ic) && prev_ic == curr_ic && prev_ic != 0 {
            // Same perfect interval in succession = parallel perfects
            violations.push(Violation {
                position: i,
                rule: "parallel_perfect",
                description: format!("Parallel perfect consonance (ic {}) at positions {}-{}", curr_ic, i - 1, i),
            });
        }

        // Also catch parallel octaves (both 0 mod 12)
        if prev_ic == 0 && curr_ic == 0 {
            violations.push(Violation {
                position: i,
                rule: "parallel_perfect",
                description: format!("Parallel unisons/octaves at positions {}-{}", i - 1, i),
            });
        }
    }

    CounterpointResult {
        valid: violations.is_empty(),
        violations,
    }
}
```

- [ ] **Step 4: Run tests, verify pass, commit**

```bash
git commit -m "feat: add counterpoint module with first-species rule checking"
```

---

## Task 4: Figured Bass Realization

**Files:**
- Create: `src/figured_bass/mod.rs`
- Create: `tests/figured_bass/mod.rs`, `tests/figured_bass/test_figured_bass.rs`
- Modify: `src/lib.rs`, `tests/tests.rs`

- [ ] **Step 1: Write failing tests**

```rust
// tests/figured_bass/test_figured_bass.rs
extern crate rust_music_theory as theory;
use theory::figured_bass::{Figure, realize};
use theory::note::{Note, NoteLetter, Pitch, PitchSymbol::*};
use theory::scale::Mode;

#[cfg(test)]
mod figured_bass_tests {
    use super::*;

    fn n(letter: NoteLetter, acc: i8, oct: u8) -> Note {
        Note::new(Pitch::new(letter, acc), oct)
    }

    #[test]
    fn test_root_position_triad() {
        // C bass with no figures (implied 5/3) in C major = C E G
        let bass = vec![n(NoteLetter::C, 0, 3)];
        let figures: Vec<Vec<Figure>> = vec![vec![]]; // empty = root position
        let result = realize(&bass, &figures, Pitch::from(C), Mode::Ionian);
        assert_eq!(result.len(), 1);
        assert_eq!(result[0].bass.pitch.as_u8(), 0); // C
        assert_eq!(result[0].upper_voices.len(), 2); // 3rd and 5th
        let upper_pcs: Vec<u8> = result[0].upper_voices.iter().map(|n| n.pitch.as_u8()).collect();
        assert!(upper_pcs.contains(&4)); // E
        assert!(upper_pcs.contains(&7)); // G
    }

    #[test]
    fn test_first_inversion_with_6() {
        // E bass with figure "6" in C major = E G C (first inversion of C major)
        let bass = vec![n(NoteLetter::E, 0, 3)];
        let figures = vec![vec![Figure { interval: 6, accidental: 0 }]];
        let result = realize(&bass, &figures, Pitch::from(C), Mode::Ionian);
        assert_eq!(result.len(), 1);
        let upper_pcs: Vec<u8> = result[0].upper_voices.iter().map(|n| n.pitch.as_u8()).collect();
        assert!(upper_pcs.contains(&7)); // G (3rd above E)
        assert!(upper_pcs.contains(&0)); // C (6th above E)
    }

    #[test]
    fn test_seventh_chord() {
        // G bass with figure "7" in C major = G B D F
        let bass = vec![n(NoteLetter::G, 0, 3)];
        let figures = vec![vec![Figure { interval: 7, accidental: 0 }]];
        let result = realize(&bass, &figures, Pitch::from(C), Mode::Ionian);
        assert_eq!(result.len(), 1);
        let upper_pcs: Vec<u8> = result[0].upper_voices.iter().map(|n| n.pitch.as_u8()).collect();
        assert!(upper_pcs.contains(&11)); // B
        assert!(upper_pcs.contains(&2));  // D
        assert!(upper_pcs.contains(&5));  // F
    }

    #[test]
    fn test_sharp_accidental() {
        // C bass with #3 = C E# G (raised third)
        let bass = vec![n(NoteLetter::C, 0, 3)];
        let figures = vec![vec![Figure { interval: 3, accidental: 1 }]];
        let result = realize(&bass, &figures, Pitch::from(C), Mode::Ionian);
        let upper_pcs: Vec<u8> = result[0].upper_voices.iter().map(|n| n.pitch.as_u8()).collect();
        assert!(upper_pcs.contains(&5)); // E# = F enharmonic (semitone 5)
        assert!(upper_pcs.contains(&7)); // G (implied 5th)
    }

    #[test]
    fn test_multiple_bass_notes() {
        let bass = vec![
            n(NoteLetter::C, 0, 3),
            n(NoteLetter::F, 0, 3),
        ];
        let figures = vec![vec![], vec![]]; // both root position
        let result = realize(&bass, &figures, Pitch::from(C), Mode::Ionian);
        assert_eq!(result.len(), 2);
    }

    #[test]
    fn test_empty_input() {
        let result = realize(&[], &[], Pitch::from(C), Mode::Ionian);
        assert!(result.is_empty());
    }
}
```

- [ ] **Step 2: Create module structure and register**

- [ ] **Step 3: Implement**

`src/figured_bass/mod.rs`:
```rust
use crate::note::{Note, Notes, Pitch};
use crate::scale::{Direction, Mode, Scale, ScaleType};

/// A single figure (interval above bass with optional accidental).
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Figure {
    /// Interval number above the bass (3, 5, 6, 7, etc.)
    pub interval: u8,
    /// Accidental modification: 0=diatonic, 1=sharp, -1=flat
    pub accidental: i8,
}

/// A realized figured bass chord.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Realization {
    pub bass: Note,
    pub upper_voices: Vec<Note>,
}

/// Realize a figured bass line into chord voicings.
///
/// Each bass note is paired with a set of figures. Empty figures imply
/// root position (5/3). The key signature determines default accidentals.
pub fn realize(
    bass_notes: &[Note],
    figures: &[Vec<Figure>],
    key_tonic: Pitch,
    key_mode: Mode,
) -> Vec<Realization> {
    let n = bass_notes.len().min(figures.len());
    let scale_pcs = get_scale_pitch_classes(key_tonic, key_mode);

    let mut results = Vec::with_capacity(n);

    for i in 0..n {
        let bass = &bass_notes[i];
        let figs = &figures[i];

        // Determine which intervals to realize
        let intervals = if figs.is_empty() {
            // Root position triad: 3rd and 5th above bass
            vec![(3u8, 0i8), (5, 0)]
        } else if figs.len() == 1 && figs[0].interval == 6 {
            // First inversion: 3rd and 6th
            vec![(3, figs[0].accidental), (6, 0)]
        } else if figs.len() == 1 && figs[0].interval == 7 {
            // Root position seventh: 3rd, 5th, 7th
            vec![(3, 0), (5, 0), (7, figs[0].accidental)]
        } else {
            // Custom figures: include implied 3rd and 5th if not specified
            let mut intervals: Vec<(u8, i8)> = figs.iter()
                .map(|f| (f.interval, f.accidental))
                .collect();
            // Add implied intervals if not present
            if !intervals.iter().any(|(i, _)| *i == 3) {
                intervals.push((3, 0));
            }
            if !intervals.iter().any(|(i, _)| *i == 5) && !intervals.iter().any(|(i, _)| *i == 6) {
                intervals.push((5, 0));
            }
            intervals.sort_by_key(|(i, _)| *i);
            intervals
        };

        let bass_pc = bass.pitch.as_u8();
        let bass_octave = bass.octave;

        let mut upper_voices = Vec::new();
        for (interval_num, accidental) in &intervals {
            // Convert figured bass interval to semitones using the scale
            let scale_degree_offset = (*interval_num - 1) as usize;
            let target_pc = diatonic_interval_above(bass_pc, scale_degree_offset, &scale_pcs);
            let target_pc = ((target_pc as i8 + accidental + 12) % 12) as u8;

            // Place above the bass
            let target_octave = if target_pc > bass_pc {
                bass_octave
            } else {
                bass_octave + 1
            };

            upper_voices.push(Note::new(Pitch::from_u8(target_pc), target_octave));
        }

        results.push(Realization {
            bass: bass.clone(),
            upper_voices,
        });
    }

    results
}

/// Get the scale degree pitch classes for a key.
fn get_scale_pitch_classes(tonic: Pitch, mode: Mode) -> Vec<u8> {
    let scale_type = ScaleType::from_mode(mode);
    if let Ok(scale) = Scale::new(scale_type, tonic, 4, Some(mode), Direction::Ascending) {
        scale.notes().iter().map(|n| n.pitch.as_u8()).collect()
    } else {
        // Fallback: chromatic
        (0..12).collect()
    }
}

/// Find the pitch class that is `degree_offset` diatonic steps above `bass_pc`.
fn diatonic_interval_above(bass_pc: u8, degree_offset: usize, scale_pcs: &[u8]) -> u8 {
    // Find the bass note's position in the scale
    let scale_len = scale_pcs.len().saturating_sub(1).max(1); // exclude octave duplicate
    if let Some(bass_idx) = scale_pcs.iter().position(|&pc| pc == bass_pc) {
        let target_idx = (bass_idx + degree_offset) % scale_len;
        scale_pcs[target_idx]
    } else {
        // Bass note not in scale — use chromatic interval
        (bass_pc + degree_offset as u8 * 2) % 12 // rough approximation
    }
}
```

- [ ] **Step 4: Run tests, verify pass, commit**

```bash
git commit -m "feat: add figured_bass module with figure realization"
```

---

## Verification

After all tasks:
1. `cargo test` — all tests pass (expected: ~240+ tests)
2. `cargo test --features serde` — serde still works
3. `cargo clippy` — clean
4. Spot-checks:
   - `transform(C major, P)` → C minor
   - `PitchClassSet::new(&[0,4,7]).forte_number()` → "3-11"
   - `check_first_species` catches parallel fifths
   - `realize` produces root position triad from empty figures

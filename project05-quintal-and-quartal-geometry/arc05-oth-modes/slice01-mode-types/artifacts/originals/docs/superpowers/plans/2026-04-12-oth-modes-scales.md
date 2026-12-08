# OTH Modes, Scales & Modal Families Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Implement OTH mode analysis — step sequences, cyclic rotations, modal families, parent-scale identification, fiber-mode verification, quartal-native computation, and CLI subcommands for all 14 orbits.

**Architecture:** New `modes.rs` files in both `quintal/` and `quartal/` modules. Quintal is canonical; quartal delegates. Types use private fields with accessors, `[u8; 4]` fixed arrays, structured error types, and conditional serde. Parent-scale analysis builds on existing `ScaleType` + `set_class` infrastructure. CLI adds an `Oth` subcommand tree.

**Tech Stack:** Rust (no new dependencies), clap derive (CLI), optional serde feature, existing `PcChord`/`Orbit`/`VoicedChord`/`PitchClassSet` types.

**Spec:** `workbench/cc_prompt_oth_modes.md` (quality-audited)

---

## File Map

### New files
| File | Responsibility |
|------|---------------|
| `crates/mt/src/quintal/modes.rs` | Core types (`OthMode`, `StepVocabularyCluster`, `OrbitModes`, `ParentScale`, `ModeError`), all computation functions, verification functions, parent-scale analysis |
| `crates/mt/src/quartal/modes.rs` | Quartal-native wrappers (`quartal_orbit_modes`), delegates to quintal |
| `crates/mt/tests/quintal/test_modes.rs` | All quintal mode tests |
| `crates/mt/tests/quartal/test_modes.rs` | Quartal-native mode tests |

### Modified files
| File | Change |
|------|--------|
| `crates/mt/src/quintal/mod.rs` | Add `mod modes;` + re-exports |
| `crates/mt/src/quartal/mod.rs` | Add `mod modes;` + re-exports |
| `crates/mt/tests/quintal/mod.rs` | Add `mod test_modes;` |
| `crates/mt/tests/quartal/mod.rs` | Add `mod test_modes;` |
| `crates/mt/src/scale/scale_type.rs` | Add `Octatonic` variant (if needed for parent-scale analysis) |
| `crates/mt-cli/src/cli.rs` | Add `Oth` command variant + handler |
| `crates/mt-cli/Cargo.toml` | Add `serde` + `serde_json` for JSON export |

### Reference files (read-only)
| File | Why |
|------|-----|
| `crates/mt/src/quintal/orbit.rs` | `Orbit` enum (14 variants), `classify_orbit()`, `orbit_representative()`, `Orbit::all()`, `Orbit::size()`, `Orbit::degree()` |
| `crates/mt/src/quintal/types.rs` | `PcChord` (`.pcs()` returns `[u8; 4]`), `VoicedChord`, `IntervalStructure` |
| `crates/mt/src/quintal/fiber.rs` | `chord_scale()`, `ChordScale` (`.pcs`, `.steps`), `inversion_cycle()`, `t1()`, `t_minus1()` |
| `crates/mt/src/quintal/error.rs` | `QuintalError` pattern (manual `impl Display + Error`) |
| `crates/mt/src/quartal/orbit.rs` | `QuartalOrbit` enum, `to_quintal()`, `from_quintal()` |
| `crates/mt/src/quartal/voicing.rs` | `t_quartal()` (wraps `t_minus1`), `quartal_inversion_cycle()` already exists |
| `crates/mt/src/set_class/mod.rs` | `PitchClassSet::forte_number()` → `Option<String>` |
| `crates/mt/src/scale/scale_type.rs` | `ScaleType` variants: Diatonic, MelodicMinor, HarmonicMinor, PentatonicMajor, PentatonicMinor, Blues, Chromatic, WholeTone |

---

## Task 1: ModeError type and module skeleton

**Files:**
- Create: `crates/mt/src/quintal/modes.rs`
- Modify: `crates/mt/src/quintal/mod.rs`

- [ ] **Step 1: Create `modes.rs` with ModeError enum**

```rust
// crates/mt/src/quintal/modes.rs

use std::error;
use std::fmt;

use super::Orbit;

/// An error arising from OTH mode computation or verification.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ModeError {
    /// The fiber-mode connection failed for a specific orbit and rotation.
    FiberModeMismatch {
        orbit: Orbit,
        rotation: u8,
        expected: [u8; 4],
        actual: [u8; 4],
    },
    /// Two distinct orbits share the same step-size multiset.
    MultisetCollision {
        a: Orbit,
        b: Orbit,
        multiset: [u8; 4],
    },
    /// Step sequence does not sum to 12.
    InvalidStepSum {
        orbit: Orbit,
        steps: [u8; 4],
        sum: u8,
    },
}

impl fmt::Display for ModeError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            ModeError::FiberModeMismatch { orbit, rotation, expected, actual } => {
                write!(
                    f,
                    "fiber-mode mismatch for {} rotation {}: expected {:?}, got {:?}",
                    orbit, rotation, expected, actual
                )
            }
            ModeError::MultisetCollision { a, b, multiset } => {
                write!(f, "multiset collision between {} and {}: {:?}", a, b, multiset)
            }
            ModeError::InvalidStepSum { orbit, steps, sum } => {
                write!(
                    f,
                    "step sequence {:?} for {} sums to {} (expected 12)",
                    steps, orbit, sum
                )
            }
        }
    }
}

impl error::Error for ModeError {}
```

- [ ] **Step 2: Wire module into `quintal/mod.rs`**

Add after the existing `mod` declarations (after `mod fiber;`):
```rust
mod modes;
```

Add to the `pub use` section:
```rust
pub use modes::ModeError;
```

- [ ] **Step 3: Verify it compiles**

Run: `cargo build -p music-comp-mt 2>&1 | head -5`
Expected: Compiles successfully (ModeError is defined but not yet used — that's fine).

- [ ] **Step 4: Commit**

```bash
git add crates/mt/src/quintal/modes.rs crates/mt/src/quintal/mod.rs
git commit -m "feat(quintal): add ModeError type and modes module skeleton"
```

---

## Task 2: OthMode type with constructor and accessors

**Files:**
- Modify: `crates/mt/src/quintal/modes.rs`
- Create: `crates/mt/tests/quintal/test_modes.rs`
- Modify: `crates/mt/tests/quintal/mod.rs`

- [ ] **Step 1: Write failing test for OthMode**

Create `crates/mt/tests/quintal/test_modes.rs`:
```rust
extern crate music_comp_mt as theory;

use theory::quintal::{Orbit, OthMode};

// --- OthMode construction and accessors ---

#[test]
fn test_oth_mode_new_and_accessors() {
    let mode = OthMode::new(Orbit::Q777, 0, [2, 5, 2, 3], [0, 2, 7, 9]);
    assert_eq!(mode.orbit(), Orbit::Q777);
    assert_eq!(mode.rotation(), 0);
    assert_eq!(mode.steps(), [2, 5, 2, 3]);
    assert_eq!(mode.pcs_from_c(), [0, 2, 7, 9]);
    assert_eq!(mode.opening_interval(), 2, "opening_interval should be steps[0]");
}

#[test]
fn test_oth_mode_opening_interval_derived_from_steps() {
    let mode = OthMode::new(Orbit::Q686, 1, [4, 2, 4, 2], [0, 4, 6, 10]);
    assert_eq!(mode.opening_interval(), 4);
}

#[test]
fn test_oth_mode_is_copy() {
    let mode = OthMode::new(Orbit::Q777, 0, [2, 5, 2, 3], [0, 2, 7, 9]);
    let copy = mode; // Copy
    assert_eq!(mode, copy); // both still usable
}
```

Add to `crates/mt/tests/quintal/mod.rs`:
```rust
mod test_modes;
```

- [ ] **Step 2: Run test to verify it fails**

Run: `cargo test -p music-comp-mt --test tests quintal::test_modes -- 2>&1 | tail -5`
Expected: FAIL — `OthMode` not exported.

- [ ] **Step 3: Implement OthMode in `modes.rs`**

Add to `crates/mt/src/quintal/modes.rs` (after ModeError):

```rust
/// A mode of an OTH orbit: a cyclic rotation of the chord-scale step sequence.
///
/// `rotation` is 0-3, indicating which PC of the representative chord-scale
/// is treated as the starting note. The `opening_interval` is derived from
/// `steps[0]` and is not independently settable.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct OthMode {
    orbit: Orbit,
    rotation: u8,
    steps: [u8; 4],
    pcs_from_c: [u8; 4],
}

impl OthMode {
    /// Create a new OTH mode.
    pub fn new(orbit: Orbit, rotation: u8, steps: [u8; 4], pcs_from_c: [u8; 4]) -> Self {
        Self { orbit, rotation, steps, pcs_from_c }
    }

    pub fn orbit(&self) -> Orbit {
        self.orbit
    }

    pub fn rotation(&self) -> u8 {
        self.rotation
    }

    pub fn steps(&self) -> [u8; 4] {
        self.steps
    }

    pub fn pcs_from_c(&self) -> [u8; 4] {
        self.pcs_from_c
    }

    /// Opening interval (first step) — derived, not stored.
    pub fn opening_interval(&self) -> u8 {
        self.steps[0]
    }
}

impl fmt::Display for OthMode {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(
            f,
            "{} M{} {:?}",
            self.orbit,
            self.rotation + 1,
            self.steps
        )
    }
}
```

Add to `quintal/mod.rs` re-exports:
```rust
pub use modes::{ModeError, OthMode};
```

- [ ] **Step 4: Run test to verify it passes**

Run: `cargo test -p music-comp-mt --test tests quintal::test_modes -- 2>&1 | tail -5`
Expected: 3 tests PASS.

- [ ] **Step 5: Commit**

```bash
git add crates/mt/src/quintal/modes.rs crates/mt/src/quintal/mod.rs \
       crates/mt/tests/quintal/test_modes.rs crates/mt/tests/quintal/mod.rs
git commit -m "feat(quintal): add OthMode type with constructor and accessors"
```

---

## Task 3: StepVocabularyCluster enum

**Files:**
- Modify: `crates/mt/src/quintal/modes.rs`
- Modify: `crates/mt/tests/quintal/test_modes.rs`

- [ ] **Step 1: Write failing test**

Add to `test_modes.rs`:
```rust
use theory::quintal::StepVocabularyCluster;

// --- StepVocabularyCluster ---

#[test]
fn test_step_vocabulary_cluster_display() {
    assert_eq!(
        format!("{}", StepVocabularyCluster::NoSemitoneNoTritone),
        "No Semitone, No Tritone"
    );
    assert_eq!(
        format!("{}", StepVocabularyCluster::ContainsSemitone),
        "Contains Semitone"
    );
    assert_eq!(
        format!("{}", StepVocabularyCluster::EvenStepsOnly),
        "Even Steps Only"
    );
    assert_eq!(
        format!("{}", StepVocabularyCluster::ContainsTritoneStep),
        "Contains Tritone Step"
    );
}

#[test]
fn test_step_vocabulary_cluster_is_copy_and_ord() {
    let a = StepVocabularyCluster::NoSemitoneNoTritone;
    let b = a; // Copy
    assert_eq!(a, b);
    // Ord — just verify it compiles
    let mut v = vec![
        StepVocabularyCluster::ContainsTritoneStep,
        StepVocabularyCluster::NoSemitoneNoTritone,
    ];
    v.sort();
}
```

- [ ] **Step 2: Run test to verify it fails**

Run: `cargo test -p music-comp-mt --test tests quintal::test_modes::test_step_vocabulary 2>&1 | tail -5`
Expected: FAIL — `StepVocabularyCluster` not found.

- [ ] **Step 3: Implement StepVocabularyCluster**

Add to `modes.rs`:

```rust
/// Provisional step-vocabulary cluster for an orbit.
///
/// IMPORTANT: These clusters are descriptive groupings based on which step sizes
/// appear in the orbit's step-size multiset. They are NOT proven theoretical
/// categories. The only established scalar relationship is:
///   - Summit [7,7,7] → pentatonic major
///
/// All other cluster assignments are observations awaiting formal justification.
/// The classification rules are purely mechanical (based on step-size membership)
/// and do not account for harmonic connections between orbits in B.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[non_exhaustive]
pub enum StepVocabularyCluster {
    /// Steps from {2, 3, 4, 5}, no semitone (1) or tritone step (6).
    NoSemitoneNoTritone,
    /// Step vocabulary includes 1 (semitone) but not 6 (tritone step).
    ContainsSemitone,
    /// Step vocabulary ⊆ {2, 4} — all steps are even, no semitones.
    EvenStepsOnly,
    /// Step vocabulary includes 6 (tritone step).
    ContainsTritoneStep,
}

impl fmt::Display for StepVocabularyCluster {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            StepVocabularyCluster::NoSemitoneNoTritone => write!(f, "No Semitone, No Tritone"),
            StepVocabularyCluster::ContainsSemitone => write!(f, "Contains Semitone"),
            StepVocabularyCluster::EvenStepsOnly => write!(f, "Even Steps Only"),
            StepVocabularyCluster::ContainsTritoneStep => write!(f, "Contains Tritone Step"),
        }
    }
}
```

Add to `quintal/mod.rs`:
```rust
pub use modes::{ModeError, OthMode, StepVocabularyCluster};
```

- [ ] **Step 4: Run test to verify it passes**

Run: `cargo test -p music-comp-mt --test tests quintal::test_modes -- 2>&1 | tail -5`
Expected: All tests PASS.

- [ ] **Step 5: Commit**

```bash
git add crates/mt/src/quintal/modes.rs crates/mt/src/quintal/mod.rs \
       crates/mt/tests/quintal/test_modes.rs
git commit -m "feat(quintal): add StepVocabularyCluster enum with Display"
```

---

## Task 4: orbit_step_sequence and step_size_multiset

**Files:**
- Modify: `crates/mt/src/quintal/modes.rs`
- Modify: `crates/mt/tests/quintal/test_modes.rs`

- [ ] **Step 1: Write failing tests**

Add to `test_modes.rs`:
```rust
use theory::quintal::{orbit_step_sequence, step_size_multiset};

// --- orbit_step_sequence ---

#[test]
fn test_orbit_step_sequence_summit() {
    // Summit [7,7,7] representative {0, 2, 7, 9}
    assert_eq!(orbit_step_sequence(&Orbit::Q777), [2, 5, 2, 3]);
}

#[test]
fn test_orbit_step_sequence_crossroads() {
    // Crossroads [6,8,6] representative {0, 2, 6, 8}
    assert_eq!(orbit_step_sequence(&Orbit::Q686), [2, 4, 2, 4]);
}

#[test]
fn test_orbit_step_sequence_narrows() {
    // Narrows [6,7,6] representative {0, 1, 6, 7}
    assert_eq!(orbit_step_sequence(&Orbit::Q676), [1, 5, 1, 5]);
}

#[test]
fn test_all_orbit_step_sequences_sum_to_12() {
    for orbit in Orbit::all() {
        let steps = orbit_step_sequence(orbit);
        let sum: u8 = steps.iter().sum();
        assert_eq!(sum, 12, "steps {:?} for {} sum to {} instead of 12", steps, orbit, sum);
    }
}

// --- step_size_multiset ---

#[test]
fn test_step_size_multiset_sorts() {
    assert_eq!(step_size_multiset(&[2, 5, 2, 3]), [2, 2, 3, 5]);
}

#[test]
fn test_step_size_multiset_symmetric() {
    // Crossroads: [2, 4, 2, 4] → sorted [2, 2, 4, 4]
    assert_eq!(step_size_multiset(&[2, 4, 2, 4]), [2, 2, 4, 4]);
}
```

- [ ] **Step 2: Run test to verify it fails**

Run: `cargo test -p music-comp-mt --test tests quintal::test_modes::test_orbit_step 2>&1 | tail -5`
Expected: FAIL — functions not found.

- [ ] **Step 3: Implement the functions**

Add to `modes.rs`:

```rust
use super::{Orbit, PcChord};

/// Compute the chord-scale step sequence for an orbit from its representative PcChord.
/// Works entirely in pitch-class space — no VoicedChord needed.
pub fn orbit_step_sequence(orbit: &Orbit) -> [u8; 4] {
    let repr = orbit.representative();
    pc_chord_step_sequence(&repr)
}

/// Compute step sequence from any PcChord (4 PCs in ascending order).
pub fn pc_chord_step_sequence(chord: &PcChord) -> [u8; 4] {
    let pcs = chord.pcs();
    let mut steps = [0u8; 4];
    for i in 0..3 {
        steps[i] = pcs[i + 1] - pcs[i];
    }
    steps[3] = pcs[0] + 12 - pcs[3];
    steps
}

/// Compute the step-size multiset for a step sequence (sorted, rotation-invariant).
pub fn step_size_multiset(steps: &[u8; 4]) -> [u8; 4] {
    let mut sorted = *steps;
    sorted.sort();
    sorted
}
```

**NOTE:** `orbit.representative()` returns `PcChord` — check that `Orbit` has this method. Looking at the exploration results: `orbit.rs` has `orbit_representative()` as a free function, and also `Orbit` has a `.representative()` method (from the orbit.rs code). Verify the exact API and use whichever is available. If it's the free function `orbit_representative(orbit)`, use that instead.

Add to `quintal/mod.rs`:
```rust
pub use modes::{orbit_step_sequence, step_size_multiset};
```

- [ ] **Step 4: Run test to verify it passes**

Run: `cargo test -p music-comp-mt --test tests quintal::test_modes -- 2>&1 | tail -5`
Expected: All tests PASS.

- [ ] **Step 5: Commit**

```bash
git add crates/mt/src/quintal/modes.rs crates/mt/src/quintal/mod.rs \
       crates/mt/tests/quintal/test_modes.rs
git commit -m "feat(quintal): add orbit_step_sequence and step_size_multiset"
```

---

## Task 5: orbit_modes — mode enumeration with deduplication

**Files:**
- Modify: `crates/mt/src/quintal/modes.rs`
- Modify: `crates/mt/tests/quintal/test_modes.rs`

- [ ] **Step 1: Write failing tests**

Add to `test_modes.rs`:
```rust
use theory::quintal::orbit_modes;

// --- orbit_modes ---

#[test]
fn test_orbit_modes_summit_has_4_modes() {
    let om = orbit_modes(&Orbit::Q777);
    assert_eq!(om.distinct_count(), 4);
    assert_eq!(om.modes().len(), 4);
}

#[test]
fn test_orbit_modes_crossroads_has_2_modes() {
    // T₆-symmetric orbit: only 2 distinct modes
    let om = orbit_modes(&Orbit::Q686);
    assert_eq!(om.distinct_count(), 2);
}

#[test]
fn test_orbit_modes_narrows_has_2_modes() {
    // T₆-symmetric orbit: only 2 distinct modes
    let om = orbit_modes(&Orbit::Q676);
    assert_eq!(om.distinct_count(), 2);
}

#[test]
fn test_orbit_modes_summit_first_mode_steps() {
    let om = orbit_modes(&Orbit::Q777);
    let m1 = &om.modes()[0];
    assert_eq!(m1.steps(), [2, 5, 2, 3]);
    assert_eq!(m1.pcs_from_c(), [0, 2, 7, 9]);
    assert_eq!(m1.rotation(), 0);
}

#[test]
fn test_all_modes_pcs_start_with_zero() {
    for orbit in Orbit::all() {
        let om = orbit_modes(orbit);
        for mode in om.modes() {
            assert_eq!(
                mode.pcs_from_c()[0], 0,
                "mode {} rotation {} pcs_from_c should start with 0",
                orbit, mode.rotation()
            );
        }
    }
}

#[test]
fn test_all_mode_steps_sum_to_12() {
    for orbit in Orbit::all() {
        let om = orbit_modes(orbit);
        for mode in om.modes() {
            let sum: u8 = mode.steps().iter().sum();
            assert_eq!(sum, 12, "{} mode {} steps {:?} sum to {}", orbit, mode.rotation(), mode.steps(), sum);
        }
    }
}

#[test]
fn test_total_distinct_modes_is_48() {
    let total: u32 = Orbit::all()
        .iter()
        .map(|o| orbit_modes(o).distinct_count() as u32)
        .sum();
    assert_eq!(total, 48);
}
```

- [ ] **Step 2: Run test to verify it fails**

Run: `cargo test -p music-comp-mt --test tests quintal::test_modes::test_orbit_modes 2>&1 | tail -5`
Expected: FAIL — `orbit_modes` not found, `OrbitModes` not exported.

- [ ] **Step 3: Implement OrbitModes type and orbit_modes function**

First, add the `OrbitModes` struct to `modes.rs`:

```rust
use crate::set_class::PitchClassSet;
use crate::scale::ScaleType;

/// Complete mode data for one orbit.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct OrbitModes {
    orbit: Orbit,
    step_size_multiset: [u8; 4],
    step_cluster: StepVocabularyCluster,
    modes: Vec<OthMode>,
    parent_scales: Vec<ParentScale>,
}

impl OrbitModes {
    pub fn orbit(&self) -> Orbit {
        self.orbit
    }

    /// Forte number computed on demand via existing set_class infrastructure.
    pub fn forte_number(&self) -> Option<String> {
        let repr = self.orbit.representative();
        let pcs_set = PitchClassSet::new(&repr.pcs());
        pcs_set.forte_number()
    }

    pub fn step_size_multiset(&self) -> [u8; 4] {
        self.step_size_multiset
    }

    pub fn step_cluster(&self) -> StepVocabularyCluster {
        self.step_cluster
    }

    pub fn modes(&self) -> &[OthMode] {
        &self.modes
    }

    /// Number of distinct modes: 2 for T₆-symmetric orbits, 4 otherwise.
    pub fn distinct_count(&self) -> u8 {
        self.modes.len() as u8
    }

    pub fn parent_scales(&self) -> &[ParentScale] {
        &self.parent_scales
    }
}
```

Add `ParentScale` as a placeholder (full implementation in Task 9):

```rust
/// A traditional scale that contains this orbit's PC set.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct ParentScale {
    scale_type: ScaleType,
    root: u8,
    cardinality: u8,
    pcs: Vec<u8>,
    coverage_num: u8,
    coverage_den: u8,
}

impl ParentScale {
    pub fn new(scale_type: ScaleType, root: u8, pcs: Vec<u8>) -> Self {
        let cardinality = pcs.len() as u8;
        Self {
            scale_type,
            root,
            cardinality,
            pcs,
            coverage_num: 4,
            coverage_den: cardinality,
        }
    }

    pub fn scale_type(&self) -> ScaleType { self.scale_type }
    pub fn root(&self) -> u8 { self.root }
    pub fn cardinality(&self) -> u8 { self.cardinality }
    pub fn pcs(&self) -> &[u8] { &self.pcs }
    pub fn coverage(&self) -> f32 { self.coverage_num as f32 / self.coverage_den as f32 }
    pub fn coverage_ratio(&self) -> (u8, u8) { (self.coverage_num, self.coverage_den) }
}
```

Now implement `orbit_modes`:

```rust
/// Compute all distinct modes for an orbit.
pub fn orbit_modes(orbit: &Orbit) -> OrbitModes {
    let base_steps = orbit_step_sequence(orbit);
    let multiset = step_size_multiset(&base_steps);
    let cluster = step_vocabulary_cluster_from_multiset(&multiset);

    let mut modes = Vec::with_capacity(4);
    let mut seen_steps: Vec<[u8; 4]> = Vec::with_capacity(4);

    for rot in 0..4u8 {
        let steps = rotate_steps(&base_steps, rot as usize);
        if seen_steps.contains(&steps) {
            continue; // Deduplicate T₆-symmetric modes
        }
        seen_steps.push(steps);

        // Compute pcs_from_c by cumulative sum from 0
        let mut pcs = [0u8; 4];
        for i in 1..4 {
            pcs[i] = pcs[i - 1] + steps[i - 1];
        }

        modes.push(OthMode::new(*orbit, rot, steps, pcs));
    }

    OrbitModes {
        orbit: *orbit,
        step_size_multiset: multiset,
        step_cluster: cluster,
        modes,
        parent_scales: Vec::new(), // Populated later by parent_scales()
    }
}

/// Rotate a step sequence by `n` positions to the left.
fn rotate_steps(steps: &[u8; 4], n: usize) -> [u8; 4] {
    let n = n % 4;
    let mut result = [0u8; 4];
    for i in 0..4 {
        result[i] = steps[(i + n) % 4];
    }
    result
}

/// Internal: classify cluster from a sorted multiset.
fn step_vocabulary_cluster_from_multiset(multiset: &[u8; 4]) -> StepVocabularyCluster {
    let has_semitone = multiset.contains(&1);
    let has_tritone_step = multiset.contains(&6);
    let all_even = multiset.iter().all(|&s| s % 2 == 0);

    if has_tritone_step {
        StepVocabularyCluster::ContainsTritoneStep
    } else if all_even {
        StepVocabularyCluster::EvenStepsOnly
    } else if has_semitone {
        StepVocabularyCluster::ContainsSemitone
    } else {
        StepVocabularyCluster::NoSemitoneNoTritone
    }
}
```

Update `quintal/mod.rs` re-exports:
```rust
pub use modes::{ModeError, OthMode, StepVocabularyCluster, OrbitModes, ParentScale};
pub use modes::{orbit_step_sequence, step_size_multiset, orbit_modes};
```

- [ ] **Step 4: Run test to verify it passes**

Run: `cargo test -p music-comp-mt --test tests quintal::test_modes -- 2>&1 | tail -10`
Expected: All tests PASS (including the 48 total modes assertion).

- [ ] **Step 5: Commit**

```bash
git add crates/mt/src/quintal/modes.rs crates/mt/src/quintal/mod.rs \
       crates/mt/tests/quintal/test_modes.rs
git commit -m "feat(quintal): add OrbitModes, ParentScale types and orbit_modes function"
```

---

## Task 6: step_vocabulary_cluster and cluster classification tests

**Files:**
- Modify: `crates/mt/src/quintal/modes.rs`
- Modify: `crates/mt/tests/quintal/test_modes.rs`

- [ ] **Step 1: Write failing tests**

Add to `test_modes.rs`:
```rust
use theory::quintal::step_vocabulary_cluster;

// --- step_vocabulary_cluster ---

#[test]
fn test_cluster_no_semitone_no_tritone() {
    // Summit [7,7,7], Plateau [7,8,7], Plateau [7,7,8], Upper Slope [6,8,7]
    assert_eq!(step_vocabulary_cluster(&Orbit::Q777), StepVocabularyCluster::NoSemitoneNoTritone);
    assert_eq!(step_vocabulary_cluster(&Orbit::Q787), StepVocabularyCluster::NoSemitoneNoTritone);
    assert_eq!(step_vocabulary_cluster(&Orbit::Q776), StepVocabularyCluster::NoSemitoneNoTritone);
    assert_eq!(step_vocabulary_cluster(&Orbit::Q867), StepVocabularyCluster::NoSemitoneNoTritone);
}

#[test]
fn test_cluster_contains_semitone() {
    // Upper Slope [6,7,7], Valley [8,7,8], Precipice [7,8,8],
    // Lower Slope [6,7,8], Lower Slope [7,6,8]
    assert_eq!(step_vocabulary_cluster(&Orbit::Q877), StepVocabularyCluster::ContainsSemitone);
    assert_eq!(step_vocabulary_cluster(&Orbit::Q878), StepVocabularyCluster::ContainsSemitone);
    assert_eq!(step_vocabulary_cluster(&Orbit::Q788), StepVocabularyCluster::ContainsSemitone);
    assert_eq!(step_vocabulary_cluster(&Orbit::Q876), StepVocabularyCluster::ContainsSemitone);
    assert_eq!(step_vocabulary_cluster(&Orbit::Q786), StepVocabularyCluster::ContainsSemitone);
}

#[test]
fn test_cluster_even_steps_only() {
    // Crossroads [6,8,6], Valley [8,6,8], Precipice [6,8,8]
    assert_eq!(step_vocabulary_cluster(&Orbit::Q686), StepVocabularyCluster::EvenStepsOnly);
    assert_eq!(step_vocabulary_cluster(&Orbit::Q868), StepVocabularyCluster::EvenStepsOnly);
    assert_eq!(step_vocabulary_cluster(&Orbit::Q688), StepVocabularyCluster::EvenStepsOnly);
}

#[test]
fn test_cluster_contains_tritone_step() {
    // Valley [7,6,7], Narrows [6,7,6]
    assert_eq!(step_vocabulary_cluster(&Orbit::Q767), StepVocabularyCluster::ContainsTritoneStep);
    assert_eq!(step_vocabulary_cluster(&Orbit::Q676), StepVocabularyCluster::ContainsTritoneStep);
}

#[test]
fn test_upper_slope_687_no_semitone_no_tritone_edge_case() {
    // Upper Slope [6,8,7] step multiset is {2,3,3,4} — no 1 or 6, not ⊆ {2,4}
    // Mechanical rule assigns it to NoSemitoneNoTritone
    let om = orbit_modes(&Orbit::Q867);
    assert_eq!(om.step_size_multiset(), [2, 3, 3, 4]);
    assert_eq!(om.step_cluster(), StepVocabularyCluster::NoSemitoneNoTritone);
}
```

- [ ] **Step 2: Run test to verify it fails**

Run: `cargo test -p music-comp-mt --test tests quintal::test_modes::test_cluster 2>&1 | tail -5`
Expected: FAIL — `step_vocabulary_cluster` not exported.

- [ ] **Step 3: Implement the public function**

Add to `modes.rs`:

```rust
/// Assign a step-vocabulary cluster to an orbit based on its step-size multiset.
///
/// This is a PROVISIONAL classification — see StepVocabularyCluster docs.
/// Rules (applied in order — first match wins):
/// 1. If step vocabulary includes 6 → ContainsTritoneStep
/// 2. If step vocabulary ⊆ {2, 4} → EvenStepsOnly
/// 3. If step vocabulary includes 1 → ContainsSemitone
/// 4. Otherwise → NoSemitoneNoTritone
pub fn step_vocabulary_cluster(orbit: &Orbit) -> StepVocabularyCluster {
    let steps = orbit_step_sequence(orbit);
    let multiset = step_size_multiset(&steps);
    step_vocabulary_cluster_from_multiset(&multiset)
}
```

Add to re-exports in `quintal/mod.rs`:
```rust
pub use modes::step_vocabulary_cluster;
```

- [ ] **Step 4: Run test to verify it passes**

Run: `cargo test -p music-comp-mt --test tests quintal::test_modes -- 2>&1 | tail -10`
Expected: All tests PASS.

**IMPORTANT:** If any cluster assignments don't match the expected values from the spec, investigate by printing the step sequences. The orbit-to-interval-structure mapping must be correct. Cross-reference with `Orbit::representative()` → `PcChord::pcs()` to verify the step computation.

- [ ] **Step 5: Commit**

```bash
git add crates/mt/src/quintal/modes.rs crates/mt/src/quintal/mod.rs \
       crates/mt/tests/quintal/test_modes.rs
git commit -m "feat(quintal): add step_vocabulary_cluster with full cluster classification"
```

---

## Task 7: all_modes, modes_by_opening_interval, modes_in_cluster

**Files:**
- Modify: `crates/mt/src/quintal/modes.rs`
- Modify: `crates/mt/tests/quintal/test_modes.rs`

- [ ] **Step 1: Write failing tests**

Add to `test_modes.rs`:
```rust
use theory::quintal::{all_modes, modes_by_opening_interval, modes_in_cluster};

// --- all_modes ---

#[test]
fn test_all_modes_returns_14_orbits() {
    let all = all_modes();
    assert_eq!(all.len(), 14);
}

#[test]
fn test_all_modes_48_total() {
    let all = all_modes();
    let total: usize = all.iter().map(|om| om.modes().len()).sum();
    assert_eq!(total, 48);
}

// --- modes_by_opening_interval ---

#[test]
fn test_modes_by_opening_interval_all_have_correct_interval() {
    let semitone_modes = modes_by_opening_interval(1);
    for mode in &semitone_modes {
        assert_eq!(mode.opening_interval(), 1);
    }
    assert!(!semitone_modes.is_empty(), "should have modes with opening interval 1");
}

// --- modes_in_cluster ---

#[test]
fn test_modes_in_cluster_even_steps_only() {
    let even = modes_in_cluster(StepVocabularyCluster::EvenStepsOnly);
    assert_eq!(even.len(), 3, "3 orbits in EvenStepsOnly cluster");
    for om in &even {
        assert_eq!(om.step_cluster(), StepVocabularyCluster::EvenStepsOnly);
    }
}
```

- [ ] **Step 2: Run test to verify it fails**

Run: `cargo test -p music-comp-mt --test tests quintal::test_modes::test_all_modes 2>&1 | tail -5`
Expected: FAIL — functions not found.

- [ ] **Step 3: Implement the functions**

Add to `modes.rs`:

```rust
/// Get all modes across all 14 orbits.
pub fn all_modes() -> Vec<OrbitModes> {
    Orbit::all().iter().map(|o| orbit_modes(o)).collect()
}

/// Get all modes with a given opening interval size.
/// Returns owned OthMode values (OthMode is Copy).
pub fn modes_by_opening_interval(interval: u8) -> Vec<OthMode> {
    let mut result = Vec::new();
    for orbit in Orbit::all() {
        let om = orbit_modes(orbit);
        for mode in om.modes() {
            if mode.opening_interval() == interval {
                result.push(*mode);
            }
        }
    }
    result
}

/// Get all orbits in a given step-vocabulary cluster.
pub fn modes_in_cluster(cluster: StepVocabularyCluster) -> Vec<OrbitModes> {
    all_modes()
        .into_iter()
        .filter(|om| om.step_cluster() == cluster)
        .collect()
}
```

Add to `quintal/mod.rs`:
```rust
pub use modes::{all_modes, modes_by_opening_interval, modes_in_cluster};
```

- [ ] **Step 4: Run test to verify it passes**

Run: `cargo test -p music-comp-mt --test tests quintal::test_modes -- 2>&1 | tail -10`
Expected: All tests PASS.

- [ ] **Step 5: Commit**

```bash
git add crates/mt/src/quintal/modes.rs crates/mt/src/quintal/mod.rs \
       crates/mt/tests/quintal/test_modes.rs
git commit -m "feat(quintal): add all_modes, modes_by_opening_interval, modes_in_cluster"
```

---

## Task 8: Verification functions

**Files:**
- Modify: `crates/mt/src/quintal/modes.rs`
- Modify: `crates/mt/tests/quintal/test_modes.rs`

- [ ] **Step 1: Write failing tests**

Add to `test_modes.rs`:
```rust
use theory::quintal::{verify_multiset_uniqueness, verify_fiber_mode_connection};

// --- verify_multiset_uniqueness ---

#[test]
fn test_verify_multiset_uniqueness_passes() {
    assert!(verify_multiset_uniqueness().is_ok());
}

// --- verify_fiber_mode_connection ---

#[test]
fn test_verify_fiber_mode_connection_passes() {
    assert!(verify_fiber_mode_connection().is_ok());
}
```

- [ ] **Step 2: Run test to verify it fails**

Run: `cargo test -p music-comp-mt --test tests quintal::test_modes::test_verify 2>&1 | tail -5`
Expected: FAIL — functions not found.

- [ ] **Step 3: Implement verify_multiset_uniqueness**

Add to `modes.rs`:

```rust
/// Verify that no two distinct orbits share the same step-size multiset.
pub fn verify_multiset_uniqueness() -> Result<(), ModeError> {
    let orbits = Orbit::all();
    for i in 0..orbits.len() {
        for j in (i + 1)..orbits.len() {
            let mi = orbit_step_sequence(&orbits[i]);
            let mj = orbit_step_sequence(&orbits[j]);
            let si = step_size_multiset(&mi);
            let sj = step_size_multiset(&mj);
            if si == sj {
                return Err(ModeError::MultisetCollision {
                    a: orbits[i],
                    b: orbits[j],
                    multiset: si,
                });
            }
        }
    }
    Ok(())
}
```

- [ ] **Step 4: Implement verify_fiber_mode_connection**

This function verifies that applying `t1` k times to a voiced chord produces a step sequence equal to the k-th cyclic rotation of the orbit's base step sequence.

```rust
use super::{VoicedChord, chord_scale, t1};

/// Verify that mode rotation is the PC-level projection of the t₁ fiber action.
pub fn verify_fiber_mode_connection() -> Result<(), ModeError> {
    for orbit in Orbit::all() {
        let base_steps = orbit_step_sequence(orbit);
        // Create a VoicedChord from the orbit representative in a reference register.
        // Place the representative PCs starting around MIDI 48 (C3).
        let repr = orbit.representative();
        let pcs = repr.pcs();
        let pitches: [u8; 4] = [
            48 + pcs[0],
            48 + pcs[1],
            48 + pcs[2],
            48 + pcs[3],
        ];
        let voiced = VoicedChord::new(pitches).expect("valid voiced chord from representative");

        let mut current = voiced;
        for rot in 0..4u8 {
            let cs = chord_scale(&current);
            let expected = rotate_steps(&base_steps, rot as usize);
            if cs.steps != expected {
                return Err(ModeError::FiberModeMismatch {
                    orbit: *orbit,
                    rotation: rot,
                    expected,
                    actual: cs.steps,
                });
            }
            current = t1(&current);
        }
    }
    Ok(())
}
```

**NOTE:** `ChordScale` has public fields `.pcs` and `.steps` (both `[u8; 4]`). Verify this from the existing `fiber.rs` definition. If the fields are private, use the appropriate accessor.

Add to `quintal/mod.rs`:
```rust
pub use modes::{verify_multiset_uniqueness, verify_fiber_mode_connection};
```

- [ ] **Step 5: Run test to verify it passes**

Run: `cargo test -p music-comp-mt --test tests quintal::test_modes::test_verify 2>&1 | tail -5`
Expected: Both tests PASS.

If `verify_fiber_mode_connection` fails, debug by printing the orbit, rotation, expected vs actual steps. The issue is likely in how the representative is voiced or how `chord_scale` computes steps.

- [ ] **Step 6: Commit**

```bash
git add crates/mt/src/quintal/modes.rs crates/mt/src/quintal/mod.rs \
       crates/mt/tests/quintal/test_modes.rs
git commit -m "feat(quintal): add verify_multiset_uniqueness and verify_fiber_mode_connection"
```

---

## Task 9: Parent-scale analysis

**Files:**
- Modify: `crates/mt/src/quintal/modes.rs`
- Possibly modify: `crates/mt/src/scale/scale_type.rs` (add Octatonic if needed)
- Modify: `crates/mt/tests/quintal/test_modes.rs`

- [ ] **Step 1: Check existing ScaleType variants**

Run: `grep -n 'enum ScaleType' -A 20 crates/mt/src/scale/scale_type.rs`

The existing variants are: Diatonic, MelodicMinor, HarmonicMinor, PentatonicMajor, PentatonicMinor, Blues, Chromatic, WholeTone.

We may need to add `Octatonic` for diminished scale coverage. Check if the spec requires Messiaen modes — if so, that may be deferred or added as a separate ScaleType variant.

- [ ] **Step 2: Add Octatonic to ScaleType if missing**

If `Octatonic` is not present in `ScaleType`, add it:

```rust
// In scale_type.rs, add to the enum:
    Octatonic,
```

Verify existing tests still pass: `cargo test -p music-comp-mt 2>&1 | tail -5`

- [ ] **Step 3: Write failing tests for parent_scales**

Add to `test_modes.rs`:
```rust
use theory::quintal::parent_scales;

// --- parent_scales ---

#[test]
fn test_parent_scales_summit_includes_pentatonic() {
    // Summit {0,2,7,9} ⊂ C major pentatonic {0,2,4,7,9}
    let scales = parent_scales(&[0, 2, 7, 9]);
    let pentatonic = scales.iter().find(|s| s.scale_type() == ScaleType::PentatonicMajor && s.root() == 0);
    assert!(pentatonic.is_some(), "Summit should be subset of C major pentatonic");
    let p = pentatonic.unwrap();
    assert_eq!(p.coverage_ratio(), (4, 5));
}

#[test]
fn test_parent_scales_crossroads_includes_whole_tone() {
    // Crossroads {0,2,6,8} ⊂ whole-tone {0,2,4,6,8,10}
    let scales = parent_scales(&[0, 2, 6, 8]);
    let wt = scales.iter().find(|s| s.scale_type() == ScaleType::WholeTone);
    assert!(wt.is_some(), "Crossroads should be subset of whole-tone scale");
    let w = wt.unwrap();
    assert_eq!(w.coverage_ratio(), (4, 6));
}

#[test]
fn test_parent_scales_sorted_by_coverage_desc() {
    let scales = parent_scales(&[0, 2, 7, 9]);
    for pair in scales.windows(2) {
        assert!(
            pair[0].coverage() >= pair[1].coverage(),
            "parent scales should be sorted by coverage descending"
        );
    }
}
```

- [ ] **Step 4: Implement parent_scales**

Add to `modes.rs`:

```rust
use crate::scale::{Scale, ScaleType};
use crate::note::{Note, Pitch};

/// Identify all traditional scales that contain the given 4-PC set as a subset.
///
/// Generates all transpositions of each scale type, checks subset containment,
/// and returns results sorted by coverage (descending).
pub fn parent_scales(pcs: &[u8; 4]) -> Vec<ParentScale> {
    let target: std::collections::BTreeSet<u8> = pcs.iter().copied().collect();
    let mut results = Vec::new();

    // Scale types to check with their PC interval patterns from root
    let scale_types_and_intervals: Vec<(ScaleType, Vec<u8>)> = vec![
        (ScaleType::PentatonicMajor, vec![0, 2, 4, 7, 9]),
        (ScaleType::PentatonicMinor, vec![0, 3, 5, 7, 10]),
        (ScaleType::Diatonic, vec![0, 2, 4, 5, 7, 9, 11]),        // Ionian
        (ScaleType::MelodicMinor, vec![0, 2, 3, 5, 7, 9, 11]),
        (ScaleType::HarmonicMinor, vec![0, 2, 3, 5, 7, 8, 11]),
        (ScaleType::WholeTone, vec![0, 2, 4, 6, 8, 10]),
        (ScaleType::Blues, vec![0, 3, 5, 6, 7, 10]),
        // Add Octatonic if added to ScaleType:
        // (ScaleType::Octatonic, vec![0, 1, 3, 4, 6, 7, 9, 10]),  // half-whole
        // (ScaleType::Octatonic, vec![0, 2, 3, 5, 6, 8, 9, 11]),  // whole-half
    ];

    // Also check diatonic modes (Dorian, Phrygian, etc.) by rotating the Ionian intervals
    // This is handled by transposing all 12 roots × each scale pattern

    for (scale_type, base_intervals) in &scale_types_and_intervals {
        for root in 0..12u8 {
            let scale_pcs: std::collections::BTreeSet<u8> = base_intervals
                .iter()
                .map(|&iv| (root + iv) % 12)
                .collect();

            if target.is_subset(&scale_pcs) {
                let pcs_vec: Vec<u8> = scale_pcs.into_iter().collect();
                results.push(ParentScale::new(*scale_type, root, pcs_vec));
            }
        }
    }

    // Sort by coverage descending, then by scale_type + root for stability
    results.sort_by(|a, b| {
        b.coverage()
            .partial_cmp(&a.coverage())
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| a.scale_type().cmp(&b.scale_type()))
            .then_with(|| a.root().cmp(&b.root()))
    });

    // Deduplicate (same scale_type + root can't appear twice, but just in case)
    results.dedup_by(|a, b| a.scale_type() == b.scale_type() && a.root() == b.root());

    results
}

/// Compute parent scales for all 14 orbits.
pub fn all_parent_scales() -> Vec<(Orbit, Vec<ParentScale>)> {
    Orbit::all()
        .iter()
        .map(|orbit| {
            let repr = orbit.representative();
            (*orbit, parent_scales(&repr.pcs()))
        })
        .collect()
}
```

**NOTE:** The `ScaleType` enum needs `Ord` for the sort to work. Check if it derives `Ord`. If not, add `PartialOrd, Ord` to its derive list, or sort by a different key. The existing `ScaleType` derives `Display, Debug, Clone, Copy, EnumIter, PartialEq, Eq, Hash` — may need to add `PartialOrd, Ord`.

Add to `quintal/mod.rs`:
```rust
pub use modes::{parent_scales, all_parent_scales};
```

- [ ] **Step 5: Run tests**

Run: `cargo test -p music-comp-mt --test tests quintal::test_modes -- 2>&1 | tail -10`
Expected: All PASS.

- [ ] **Step 6: Commit**

```bash
git add crates/mt/src/quintal/modes.rs crates/mt/src/quintal/mod.rs \
       crates/mt/src/scale/scale_type.rs crates/mt/tests/quintal/test_modes.rs
git commit -m "feat(quintal): add parent_scales analysis with pentatonic and whole-tone detection"
```

---

## Task 10: Quartal-native modes

**Files:**
- Create: `crates/mt/src/quartal/modes.rs`
- Modify: `crates/mt/src/quartal/mod.rs`
- Create: `crates/mt/tests/quartal/test_modes.rs`
- Modify: `crates/mt/tests/quartal/mod.rs`

- [ ] **Step 1: Write failing tests**

Create `crates/mt/tests/quartal/test_modes.rs`:
```rust
extern crate music_comp_mt as theory;

use theory::quartal::{quartal_orbit_modes, QuartalOrbit};
use theory::quintal::{orbit_modes, Orbit};

// --- quartal_orbit_modes produces same modes as quintal ---

#[test]
fn test_quartal_modes_match_quintal_for_summit() {
    let quintal = orbit_modes(&Orbit::Q777);
    let quartal = quartal_orbit_modes(&QuartalOrbit::Q555);
    assert_eq!(quintal.modes(), quartal.modes());
}

#[test]
fn test_quartal_modes_match_quintal_for_all_orbits() {
    for q_orbit in QuartalOrbit::all() {
        let quintal = orbit_modes(&q_orbit.to_quintal());
        let quartal = quartal_orbit_modes(q_orbit);
        assert_eq!(
            quintal.modes(),
            quartal.modes(),
            "quartal {} should produce same modes as quintal {}",
            q_orbit,
            q_orbit.to_quintal()
        );
    }
}

#[test]
fn test_quartal_modes_distinct_count_matches() {
    for q_orbit in QuartalOrbit::all() {
        let quintal = orbit_modes(&q_orbit.to_quintal());
        let quartal = quartal_orbit_modes(q_orbit);
        assert_eq!(quintal.distinct_count(), quartal.distinct_count());
    }
}
```

Add to `crates/mt/tests/quartal/mod.rs`:
```rust
mod test_modes;
```

- [ ] **Step 2: Run test to verify it fails**

Run: `cargo test -p music-comp-mt --test tests quartal::test_modes 2>&1 | tail -5`
Expected: FAIL — `quartal_orbit_modes` not found.

- [ ] **Step 3: Implement quartal/modes.rs**

Create `crates/mt/src/quartal/modes.rs`:

```rust
//! Quartal-native mode computation.
//!
//! Modes depend on pitch-class sets, not stacking direction, so quartal modes
//! are identical to quintal modes. This module provides a quartal-native API
//! that accepts QuartalOrbit and delegates to quintal::modes.

use super::QuartalOrbit;
use crate::quintal::modes::{orbit_modes, OrbitModes};

/// Compute modes for a quartal orbit, natively.
///
/// Returns the same modes as the quintal computation (because modes depend
/// on the PC set, not the stacking direction), but the API is quartal-native.
pub fn quartal_orbit_modes(orbit: &QuartalOrbit) -> OrbitModes {
    orbit_modes(&orbit.to_quintal())
}
```

Wire into `quartal/mod.rs`:
```rust
mod modes;
pub use modes::quartal_orbit_modes;
```

- [ ] **Step 4: Run test to verify it passes**

Run: `cargo test -p music-comp-mt --test tests quartal::test_modes 2>&1 | tail -5`
Expected: All tests PASS.

- [ ] **Step 5: Commit**

```bash
git add crates/mt/src/quartal/modes.rs crates/mt/src/quartal/mod.rs \
       crates/mt/tests/quartal/test_modes.rs crates/mt/tests/quartal/mod.rs
git commit -m "feat(quartal): add quartal-native mode computation delegating to quintal"
```

---

## Task 11: CLI subcommands — `mt oth modes`, `mt oth orbits`, `mt oth verify`

**Files:**
- Modify: `crates/mt-cli/src/cli.rs`

- [ ] **Step 1: Read the existing CLI structure**

Read `crates/mt-cli/src/cli.rs` to understand how `Commands`, `run()`, `run_scale()`, `run_chord()` are structured. The existing pattern uses clap `Subcommand` derive.

- [ ] **Step 2: Add the Oth command variant**

Add to the `Commands` enum:
```rust
    /// OTH (Open Tone Harmony) mode and scale analysis
    Oth {
        #[command(subcommand)]
        action: OthAction,
    },
```

Add the `OthAction` enum:
```rust
#[derive(Subcommand)]
pub enum OthAction {
    /// List all OTH modes (48 distinct modes across 14 orbits)
    Modes {
        /// Filter by orbit (e.g., Q777)
        #[arg(long)]
        orbit: Option<String>,
        /// Filter by step-vocabulary cluster
        #[arg(long)]
        cluster: Option<String>,
        /// Filter by opening interval
        #[arg(long)]
        opening: Option<u8>,
        /// Output as JSON
        #[arg(long)]
        json: bool,
    },
    /// Summary of all 14 orbits with step-size multisets
    Orbits {
        /// Filter by cluster
        #[arg(long)]
        cluster: Option<String>,
    },
    /// Parent scale analysis for orbits
    ParentScales {
        /// Filter by orbit
        #[arg(long)]
        orbit: Option<String>,
    },
    /// Run all verification checks
    Verify,
    /// Full JSON export
    Export,
}
```

- [ ] **Step 3: Implement `run_oth()` function**

```rust
use music_comp_mt::quintal::{
    all_modes, modes_by_opening_interval, modes_in_cluster, orbit_modes,
    step_vocabulary_cluster, verify_fiber_mode_connection, verify_multiset_uniqueness,
    all_parent_scales, Orbit, StepVocabularyCluster,
};

fn run_oth(action: OthAction) -> Result<String, CliError> {
    match action {
        OthAction::Modes { orbit, cluster, opening, json } => {
            run_oth_modes(orbit, cluster, opening, json)
        }
        OthAction::Orbits { cluster } => run_oth_orbits(cluster),
        OthAction::ParentScales { orbit } => run_oth_parent_scales(orbit),
        OthAction::Verify => run_oth_verify(),
        OthAction::Export => run_oth_export(),
    }
}
```

Implement each sub-handler. For `run_oth_modes` (non-JSON), format output as:

```
OTH Modes: 48 distinct modes across 14 orbits

Cluster: No Semitone, No Tritone — (4 orbits, provisional grouping)
  Q777 (4-23) — steps {2,3,5}: 4 modes
    M1  [2,5,2,3]  {0,2,7,9}    opening: 2
    M2  [5,2,3,2]  {0,5,7,10}   opening: 5
    ...
```

For `run_oth_verify`:
```rust
fn run_oth_verify() -> Result<String, CliError> {
    let mut output = String::new();
    match verify_multiset_uniqueness() {
        Ok(()) => output.push_str("✓ Multiset uniqueness: PASS\n"),
        Err(e) => output.push_str(&format!("✗ Multiset uniqueness: FAIL — {}\n", e)),
    }
    match verify_fiber_mode_connection() {
        Ok(()) => output.push_str("✓ Fiber-mode connection: PASS\n"),
        Err(e) => output.push_str(&format!("✗ Fiber-mode connection: FAIL — {}\n", e)),
    }
    Ok(output)
}
```

Add the `Oth` arm to the main `run()` match:
```rust
Commands::Oth { action } => run_oth(action),
```

- [ ] **Step 4: Build and test CLI**

Run: `cargo build -p music-comp-mt-cli 2>&1 | tail -5`
Then: `cargo run -p music-comp-mt-cli -- oth verify`
Expected: Both checks PASS.

Run: `cargo run -p music-comp-mt-cli -- oth modes --orbit Q777`
Expected: Shows 4 modes for Summit.

- [ ] **Step 5: Commit**

```bash
git add crates/mt-cli/src/cli.rs
git commit -m "feat(cli): add 'mt oth' subcommands for modes, orbits, verify"
```

---

## Task 12: CLI JSON export

**Files:**
- Modify: `crates/mt-cli/Cargo.toml`
- Modify: `crates/mt-cli/src/cli.rs`

- [ ] **Step 1: Add serde + serde_json dependencies**

In `crates/mt-cli/Cargo.toml`, add:
```toml
[dependencies]
music-comp-mt = { version = "0.5", path = "../mt", features = ["serde"] }
clap = { version = "4", features = ["derive"] }
serde = { version = "1", features = ["derive"] }
serde_json = "1"
```

- [ ] **Step 2: Implement `run_oth_export()`**

This produces the full JSON structure from the spec. Create serde-compatible output structs:

```rust
use serde::Serialize;

#[derive(Serialize)]
struct ExportMeta {
    total_modes: u32,
    total_orbits: u32,
    generated_by: String,
    version: String,
}

#[derive(Serialize)]
struct ExportMode {
    rotation: u8,
    steps: [u8; 4],
    pcs_from_c: [u8; 4],
    spelled_from_c: Vec<String>,
    opening_interval: u8,
}

#[derive(Serialize)]
struct ExportParentScale {
    scale_type: String,
    root: u8,
    pcs: Vec<u8>,
    coverage_ratio: (u8, u8),
}

#[derive(Serialize)]
struct ExportOrbit {
    quintal_label: String,
    quartal_label: String,
    forte: String,
    prime_form: Vec<u8>,
    degree: usize,
    orbit_size: usize,
    step_size_multiset: [u8; 4],
    step_cluster: String,
    step_cluster_note: String,
    parent_scales: Vec<ExportParentScale>,
    modes: Vec<ExportMode>,
}

#[derive(Serialize)]
struct ExportCluster {
    id: String,
    label: String,
    description: String,
    provisional_note: String,
    orbits: Vec<ExportOrbit>,
}

#[derive(Serialize)]
struct ExportRoot {
    meta: ExportMeta,
    clusters: Vec<ExportCluster>,
}
```

Build the export by iterating `all_modes()`, grouping by cluster, and serializing. Use `serde_json::to_string_pretty()`.

For `spelled_from_c`, map each PC to a note name: 0→C, 1→C♯, 2→D, 3→D♯, 4→E, 5→F, 6→F♯, 7→G, 8→G♯, 9→A, 10→A♯, 11→B. Use the existing `Pitch` infrastructure if available, or a simple static lookup.

- [ ] **Step 3: Test the export**

Run: `cargo run -p music-comp-mt-cli -- oth export | python3 -m json.tool | head -20`
Expected: Valid, pretty-printed JSON.

Run: `cargo run -p music-comp-mt-cli -- oth export | python3 -c "import json,sys; d=json.load(sys.stdin); print(f'orbits: {sum(len(c[\"orbits\"]) for c in d[\"clusters\"])}'); print(f'modes: {sum(len(o[\"modes\"]) for c in d[\"clusters\"] for o in c[\"orbits\"])}')" `
Expected: `orbits: 14` and `modes: 48`.

- [ ] **Step 4: Commit**

```bash
git add crates/mt-cli/Cargo.toml crates/mt-cli/src/cli.rs
git commit -m "feat(cli): add 'mt oth export' with full JSON output"
```

---

## Task 13: Full test suite and lint pass

**Files:**
- Modify: `crates/mt/tests/quintal/test_modes.rs` (add any missing tests)
- Run: full test suite, clippy, fmt

- [ ] **Step 1: Add JSON roundtrip test**

Add to `test_modes.rs` (requires `serde_json` dev-dependency — already in `Cargo.toml`):
```rust
#[cfg(feature = "serde")]
mod serde_tests {
    use super::*;
    use theory::quintal::all_modes;

    #[test]
    fn test_orbit_modes_serde_roundtrip() {
        let modes = all_modes();
        let json = serde_json::to_string(&modes).expect("serialize");
        let deser: Vec<theory::quintal::OrbitModes> =
            serde_json::from_str(&json).expect("deserialize");
        assert_eq!(modes.len(), deser.len());
    }
}
```

- [ ] **Step 2: Run full test suite**

Run: `make test`
Expected: All tests pass (existing + new).

- [ ] **Step 3: Run lint**

Run: `make lint`
Expected: Clean (except the 4 known `module_inception` warnings from CLAUDE.md).

Fix any clippy warnings or fmt issues.

- [ ] **Step 4: Run coverage check**

Run: `make coverage-check`
Expected: Coverage remains ≥ 96%.

- [ ] **Step 5: Commit any fixups**

```bash
git add -A
git commit -m "test: complete OTH modes test suite, fix lint issues"
```

---

## Task 14: Integration — wire re-exports and update docs

**Files:**
- Verify: `crates/mt/src/quintal/mod.rs` — all re-exports present
- Verify: `crates/mt/src/quartal/mod.rs` — all re-exports present

- [ ] **Step 1: Verify final re-exports in quintal/mod.rs**

Ensure these are all present:
```rust
pub use modes::{ModeError, OthMode, StepVocabularyCluster, OrbitModes, ParentScale};
pub use modes::{orbit_modes, orbit_step_sequence, step_vocabulary_cluster, all_modes};
pub use modes::{modes_by_opening_interval, modes_in_cluster, parent_scales, all_parent_scales};
pub use modes::{step_size_multiset, verify_multiset_uniqueness, verify_fiber_mode_connection};
```

- [ ] **Step 2: Verify final re-exports in quartal/mod.rs**

Ensure:
```rust
pub use modes::quartal_orbit_modes;
pub use crate::quintal::modes::{ModeError, OthMode, StepVocabularyCluster, OrbitModes, ParentScale};
```

- [ ] **Step 3: Run full verification**

```bash
cargo run -p music-comp-mt-cli -- oth verify
cargo run -p music-comp-mt-cli -- oth modes 2>&1 | head -20
cargo run -p music-comp-mt-cli -- oth export > /dev/null && echo "JSON export OK"
make test
make lint
```

Expected: All pass.

- [ ] **Step 4: Final commit**

```bash
git add -A
git commit -m "feat: complete OTH modes module with CLI, tests, and verification"
```

---

## Verification Checklist

Before creating a PR, verify all items from the spec:

1. `make test` passes (all existing + new tests)
2. `make lint` passes (clippy + fmt)
3. `make coverage-check` shows no decrease from 96%+
4. `mt oth modes` produces correct output
5. `mt oth export` produces valid JSON that roundtrips through serde
6. `mt oth verify` passes all checks
7. All 48 distinct modes are enumerated correctly
8. Step-vocabulary cluster assignments match the expected classification
9. Parent scale analysis identifies pentatonic and whole-tone connections
10. Fiber-mode connection verified for all 14 orbits
11. Quartal-native mode computation produces results identical to quintal
12. All struct fields are private with accessor methods
13. All types have correct derive stacks matching codebase patterns
14. All types have `#[cfg_attr(feature = "serde", ...)]`
15. Error types use `ModeError`, not `String` or tuples

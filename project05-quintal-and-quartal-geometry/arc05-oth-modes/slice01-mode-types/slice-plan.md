# Mode types and classification

Status: historical-reconstructed-unverified. Reconstructed on 2026-12-08 from surviving source at `12dc43f2648333edff2a89a9b57052ee8cd56202`. This is a historical planning record, not a new execution assignment.

## Source authority and preserved evidence

- `docs/superpowers/plans/2026-04-12-oth-modes-scales.md` → [`historical-primary`](artifacts/originals/docs/superpowers/plans/2026-04-12-oth-modes-scales.md); SHA-256 `a443047d77f275ca310918802edd619e692c0b0b2d2540f1be03def057f3cf09`.
- `workbench/cc_prompt_oth_modes.md` → [`historical-prompt-evidence`](artifacts/originals/workbench/cc_prompt_oth_modes.md); SHA-256 `1dd4f57063ebf5474dc5a8f8305f1f44ac7877916c34767bc5ad621538140ed0`.
- `workbench/oth-func-inventory.md` → [`historical-api-inventory`](artifacts/originals/workbench/oth-func-inventory.md); SHA-256 `2a9dce6d196f8a4141ab940cf03b80329d001054409607b6f6318f9385821551`.
- `workbench/0.5.1-release-notes.md` → [`historical-release-draft`](artifacts/originals/workbench/0.5.1-release-notes.md); SHA-256 `582ec9a4a7f426ba214c74036afccf8b991c76003a7d388fd4b9790caec59655`.

Original references, source metadata and historical instructions remain unchanged in the original. Extracts below retain the source wording; this wrapper supplies migration context only. No `cc-prompt.md` is fabricated.

## Historical scope and method

Original source: `docs/superpowers/plans/2026-04-12-oth-modes-scales.md`.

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

Original source: `docs/superpowers/plans/2026-04-12-oth-modes-scales.md`.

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

Original source: `docs/superpowers/plans/2026-04-12-oth-modes-scales.md`.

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

Original source: `docs/superpowers/plans/2026-04-12-oth-modes-scales.md`.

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

Original source: `docs/superpowers/plans/2026-04-12-oth-modes-scales.md`.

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

Original source: `docs/superpowers/plans/2026-04-12-oth-modes-scales.md`.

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


## Verification and exit interpretation

The source acceptance criteria, commands and expected values above retain their historical meaning. This migration checks extraction and byte preservation; it does not rerun or independently accept historical implementation. Historical acceptance is unknown unless an attributed record says otherwise. See `ledger.md`.

## Version history

- 2026-12-08 v1.0 — Faithful historical extraction under the Operator’s migration override.

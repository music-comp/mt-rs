# Claude Code Task: OTH Modes, Scales & Modal Families Module

## Repository

- **Remote**: `git@github.com:music-comp/mt-rs.git`
- **Local path**: `~/lab/music-comp/mt-rs`
- **Branch**: Create a new branch `feature/oth-modes-scales` from `main`

Read `CLAUDE.md` at the repo root before starting — it contains project conventions, testing patterns, and CI requirements.

---

## Context: What This Is For

Open Tone Harmony (OTH) defines a metric space B of 228 four-note pitch-class sets whose consecutive stacking intervals are drawn from {6, 7, 8} semitones (diminished fifth, perfect fifth, augmented fifth). These 228 chords classify into 14 T/I orbits. Each orbit's pitch-class set, ordered chromatically within one octave, produces a **step sequence** — the semitone distances between consecutive pitch classes (including the wrap-around back to the octave). For example, the Summit orbit [7,7,7] has representative {C, D, G, A} = {0, 2, 7, 9}, step sequence [2, 5, 2, 3].

This module implements:

1. **Step sequences** and their cyclic rotations ("modes") for all 14 orbits
2. **Modal family classification** based on step-size vocabulary
3. **Parent-scale identification** — which traditional scales contain each orbit's PC set
4. **The fiber-mode connection** — proving that mode rotation is the PC-level projection of the ℤ₄ fiber action (Tymoczko's interscalar transposition t₁)
5. **Quartal-native mode computation** — modes computed directly from quartal interval structures, not via quintal-then-dual
6. **CLI subcommands** for generating all mode/scale data as structured output
7. **Comprehensive JSON export** for downstream reference documents

---

## Phase 1: Understand What Already Exists

Before writing any code, read and understand these existing modules:

### Must-read source files

```
crates/mt/src/quintal/types.rs      # PcChord, VoicedChord, IntervalStructure
crates/mt/src/quintal/orbit.rs      # Orbit enum, classify_orbit(), orbit representatives
crates/mt/src/quintal/fiber.rs      # chord_scale(), ChordScale, inversion_cycle(), t1(), l1_distance()
crates/mt/src/quintal/base_space.rs # BaseSpace::new(), the 228-chord enumeration
crates/mt/src/quartal/types.rs      # QuartalIntervalStructure, quartal types
crates/mt/src/quartal/orbit.rs      # QuartalOrbit enum, to_quintal()/from_quintal()
crates/mt/src/quartal/voicing.rs    # quartal_inversion_cycle(), quartal_l1_distances()
crates/mt/src/quartal/conversion.rs # quintal_to_quartal_structure(), interval complement
crates/mt/src/scale/mod.rs          # Scale, ScaleType — traditional scale infrastructure
crates/mt/src/scale/scale_type.rs   # ScaleType enum — list of traditional scale types
crates/mt/src/scale/mode.rs         # Mode enum — traditional modes (Ionian, Dorian, etc.)
crates/mt/src/set_class/mod.rs      # PitchClassSet, prime_form(), forte_number()
crates/mt/src/set_class/forte.rs    # Forte number lookup table
```

### Must-read test files

```
crates/mt/tests/quintal/test_fiber.rs  # How chord_scale and inversion_cycle are tested
crates/mt/tests/quintal/test_orbit.rs  # How orbit classification is tested
crates/mt/tests/quartal/                # All quartal tests — understand the dual pattern
```

### Key existing types and functions you'll build on

From `quintal/fiber.rs`:
- `ChordScale { pcs: [u8; 4], steps: [u8; 4] }` — the ordered PC set and its step sequence
- `chord_scale(voiced: &VoicedChord) -> ChordScale` — computes chord scale from a voiced chord
- `inversion_cycle(voiced: &VoicedChord) -> [VoicedChord; 4]` — the four Tymoczko inversions
- `t1(voiced: &VoicedChord) -> VoicedChord` — one step of interscalar transposition (ascending)

From `quintal/orbit.rs`:
- `Orbit` enum with 14 variants (Q777, Q787, Q778, Q677, Q687, Q767, Q686, Q676, Q878, Q868, Q788, Q688, Q678, Q768)
- `classify_orbit(chord: &PcChord) -> Option<Orbit>`
- `orbit_representative(orbit: &Orbit) -> PcChord`

From `quintal/types.rs`:
- `PcChord` — four pitch classes mod 12, stored in ascending chromatic order
- `IntervalStructure(u8, u8, u8)` — the three stacking intervals

---

## Phase 2: New Module — `crates/mt/src/quintal/modes.rs`

### 2.1 Core Types

**Codebase consistency requirements** (from `quintal/types.rs`, `quintal/orbit.rs` patterns):
- All public types use private fields with accessor methods (TD-17, AP-06)
- Derive stack: `Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord` where field types permit (TD-04)
- All public types carry `#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]`
- Constructors follow `fn new()` pattern (ID-09, API-15)
- No `thiserror` — manual `impl Display + Error` (matches `QuintalError` pattern)
- `Display` impl required for user-facing types (TD-14)

```rust
/// A mode of an OTH orbit: a cyclic rotation of the chord-scale step sequence.
///
/// `rotation` is 0-3, indicating which PC of the representative chord-scale
/// is treated as the starting note. The `opening_interval` is derived from
/// `steps[0]` and is not independently settable.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct OthMode {
    /// Which orbit this mode belongs to
    orbit: Orbit,
    /// Rotation index (0 = starts on first PC of chord-scale, 1 = second, etc.)
    rotation: u8,
    /// The step sequence for this rotation (always sums to 12)
    steps: [u8; 4],
    /// The pitch classes transposed so the mode starts on C (pc 0)
    pcs_from_c: [u8; 4],
}

impl OthMode {
    /// Create a new OTH mode from its orbit, rotation index, step sequence,
    /// and pitch classes transposed to start on C.
    pub fn new(orbit: Orbit, rotation: u8, steps: [u8; 4], pcs_from_c: [u8; 4]) -> Self {
        Self { orbit, rotation, steps, pcs_from_c }
    }

    pub fn orbit(&self) -> Orbit { self.orbit }
    pub fn rotation(&self) -> u8 { self.rotation }
    pub fn steps(&self) -> [u8; 4] { self.steps }
    pub fn pcs_from_c(&self) -> [u8; 4] { self.pcs_from_c }
    /// Opening interval (first step) — derived from steps[0].
    pub fn opening_interval(&self) -> u8 { self.steps[0] }
}

impl fmt::Display for OthMode {
    // Format: "Q777 M1 [2,5,2,3] C D G A"
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { ... }
}
```

**Rationale for changes:**
- `opening_interval` removed as stored field — it's always `steps[0]`, so storing it violates DRY and creates an invariant that could become inconsistent (AP-06). Computed via accessor instead.
- `Copy` added: all fields are `u8`, `[u8; 4]`, `Orbit` (all `Copy`).
- `PartialOrd, Ord` added: all fields support it; enables sorting mode collections.

```rust
/// Provisional step-vocabulary cluster for an orbit.
///
/// IMPORTANT: These clusters are descriptive groupings based on which step sizes
/// appear in the orbit's step-size multiset. They are NOT proven theoretical
/// categories. The only established scalar relationship is:
///   - Summit [7,7,7] → pentatonic major (add one more stacked fifth to get the 5th note)
///
/// All other cluster assignments are observations awaiting formal justification
/// through the theory (likely via the advanced mathematics framework). The cluster
/// labels are useful for exploration and provisional reference, but should not be
/// cited as theorems or treated as load-bearing theoretical claims.
///
/// The classification rules are purely mechanical (based on step-size membership)
/// and do not account for harmonic connections between orbits in B.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[non_exhaustive]
pub enum StepVocabularyCluster {
    /// Steps from {2, 3, 4, 5}, no semitone (1) or tritone step (6).
    /// The Summit's pentatonic connection is the only proven scalar relationship.
    NoSemitoneNoTritone,
    /// Step vocabulary includes 1 (semitone) but not 6 (tritone step)
    ContainsSemitone,
    /// Step vocabulary ⊆ {2, 4} — all steps are even, no semitones
    EvenStepsOnly,
    /// Step vocabulary includes 6 (tritone step)
    ContainsTritoneStep,
}

impl fmt::Display for StepVocabularyCluster {
    // Format: human-readable label for CLI output
    // e.g. NoSemitoneNoTritone → "No Semitone, No Tritone"
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { ... }
}
```

**Rationale for changes:**
- `#[non_exhaustive]` added: the spec itself calls these "provisional" — future clusters may be added (ID-01).
- `PartialOrd, Ord` added: enables sorted output by cluster.
- Typo fixed: `NoSemitonNoTritone` → `NoSemitoneNoTritone`.
- `Display` impl added: needed for CLI output (TD-14).

```rust
/// Complete mode data for one orbit.
///
/// NOTE: This type cannot derive `Copy` because it contains `Vec` fields.
/// It derives `PartialEq, Eq` for testing equality.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct OrbitModes {
    orbit: Orbit,
    step_size_multiset: [u8; 4],            // sorted, rotation-invariant (AP-62: fixed size)
    step_cluster: StepVocabularyCluster,     // provisional — see enum docs
    modes: Vec<OthMode>,                     // 2 or 4 entries (distinct modes only)
    parent_scales: Vec<ParentScale>,
}

impl OrbitModes {
    pub fn orbit(&self) -> Orbit { self.orbit }
    /// Forte number computed on demand from the orbit's representative PC set,
    /// using the existing `set_class::forte_number()` infrastructure (AP-30: avoid
    /// stringly-typed duplication of existing functionality).
    pub fn forte_number(&self) -> String {
        // delegate to set_class module — do NOT store as String field
        ...
    }
    pub fn step_size_multiset(&self) -> [u8; 4] { self.step_size_multiset }
    pub fn step_cluster(&self) -> StepVocabularyCluster { self.step_cluster }
    pub fn modes(&self) -> &[OthMode] { &self.modes }
    /// Number of distinct modes: 2 for T₆-symmetric orbits, 4 otherwise.
    /// Derived from `modes.len()` — no separate stored field needed.
    pub fn distinct_count(&self) -> u8 { self.modes.len() as u8 }
    pub fn parent_scales(&self) -> &[ParentScale] { &self.parent_scales }
}
```

**Rationale for changes:**
- `forte_number` field removed: computed on demand via existing `set_class` infrastructure (AP-30, TD-25 — avoid stringly-typed duplication).
- `distinct_count` field removed: always equals `modes.len()`, so storing it creates a consistency invariant (AP-06). Derived via accessor.
- `step_size_multiset` changed from `Vec<u8>` to `[u8; 4]`: OTH chords are always 4-note, so the multiset is always exactly 4 elements (AP-62).
- Private fields with accessors (TD-17).
- `Hash` removed: `Vec` fields make `Hash` derivation less useful and it would require all contained types to impl `Hash`.

```rust
/// A traditional scale that contains this orbit's PC set.
///
/// Uses structured types instead of stringly-typed `name` field (AP-30, AP-53).
/// Coverage stored as exact integer ratio to avoid f32 imprecision (TD-25).
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct ParentScale {
    scale_type: ScaleType,    // existing enum from crate::scale
    root: u8,                 // pitch class of root (0-11)
    cardinality: u8,          // 5, 6, 7, 8
    pcs: Vec<u8>,             // the full scale's pitch classes
    coverage_num: u8,         // numerator of coverage ratio (always 4 for OTH)
    coverage_den: u8,         // denominator = cardinality
}

impl ParentScale {
    /// Create a new parent scale. Coverage is computed as `4 / cardinality`.
    pub fn new(scale_type: ScaleType, root: u8, pcs: Vec<u8>) -> Self {
        let cardinality = pcs.len() as u8;
        Self { scale_type, root, cardinality, pcs, coverage_num: 4, coverage_den: cardinality }
    }

    pub fn scale_type(&self) -> ScaleType { self.scale_type }
    pub fn root(&self) -> u8 { self.root }
    pub fn cardinality(&self) -> u8 { self.cardinality }
    pub fn pcs(&self) -> &[u8] { &self.pcs }
    /// Coverage as a float ratio (e.g. 4/5 = 0.8). For display only.
    pub fn coverage(&self) -> f32 { self.coverage_num as f32 / self.coverage_den as f32 }
    /// Coverage as exact integer ratio (numerator, denominator).
    pub fn coverage_ratio(&self) -> (u8, u8) { (self.coverage_num, self.coverage_den) }
    /// Human-readable display name, e.g. "C major pentatonic".
    pub fn display_name(&self) -> String {
        // Construct from scale_type + root pitch class
        ...
    }
}
```

**Rationale for changes:**
- `name: String` replaced with `scale_type: ScaleType` + `root: u8` (AP-30, AP-53, API-08): the name is derivable from structured data, and the existing `ScaleType` enum already represents scale types. If some scale types (whole-tone, octatonic, etc.) aren't in `ScaleType` yet, extend the enum as already planned in Section 2.3.
- `coverage: f32` replaced with `coverage_num: u8` + `coverage_den: u8` (TD-25): exact integer ratio avoids f32 imprecision. Also enables `Eq` derivation on the struct. A `coverage()` accessor still returns `f32` for display convenience.
- `display_name()` method provides the human-readable string when needed for output.

### 2.1.1 Error Types

**Required** (AP-61, API-22/23/24): Public functions must return specific error types, never `String` or unstructured tuples. Follows the `QuintalError` pattern in `quintal/error.rs` — manual `impl Display + Error`, no `thiserror`.

```rust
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
                write!(f, "fiber-mode mismatch for {} rotation {}: expected {:?}, got {:?}",
                       orbit, rotation, expected, actual)
            }
            ModeError::MultisetCollision { a, b, multiset } => {
                write!(f, "multiset collision between {} and {}: {:?}", a, b, multiset)
            }
            ModeError::InvalidStepSum { orbit, steps, sum } => {
                write!(f, "step sequence {:?} for {} sums to {} (expected 12)",
                       steps, orbit, sum)
            }
        }
    }
}

impl error::Error for ModeError {}
```

**Rationale:** Structured error variants enable pattern matching in tests (`assert!(matches!(err, ModeError::FiberModeMismatch { .. }))`), carry all diagnostic context, and follow the exact pattern used by `QuintalError` and `QuartalError` in the existing codebase.

### 2.2 Core Functions

**Signature conventions** (from codebase patterns):
- Return owned types, not references to local data (API-02)
- `OthMode` is `Copy`, so return `Vec<OthMode>` not `Vec<&OthMode>` (Issue 9)
- Fixed-size results use arrays, not `Vec` (AP-62)
- Error returns use `ModeError`, not `String` or tuples (AP-61, API-22)

```rust
/// Compute the chord-scale step sequence for an orbit from its representative PcChord.
/// This works entirely in pitch-class space — no VoicedChord needed.
///
/// Algorithm:
/// 1. Get the orbit representative PcChord (4 pitch classes in ascending chromatic order)
/// 2. Compute step[i] = (pc[i+1] - pc[i]) mod 12, with step[3] = (pc[0] + 12 - pc[3])
/// 3. Verify steps sum to 12
pub fn orbit_step_sequence(orbit: &Orbit) -> [u8; 4]

/// Compute all distinct modes for an orbit.
///
/// Algorithm:
/// 1. Get the step sequence from orbit_step_sequence()
/// 2. Generate all 4 cyclic rotations of the step sequence
/// 3. For each rotation, compute the pcs_from_c by cumulative summing from 0
/// 4. Deduplicate: if rotation k has the same step sequence as rotation j < k,
///    it's a duplicate (this happens for T₆-symmetric orbits: Crossroads, Narrows)
/// 5. Return only distinct modes
pub fn orbit_modes(orbit: &Orbit) -> OrbitModes

/// Assign a step-vocabulary cluster to an orbit based on its step-size multiset.
///
/// This is a PROVISIONAL classification — a mechanical grouping based on which
/// step sizes appear. It is NOT a proven theoretical result. The only established
/// scalar relationship is Summit [7,7,7] → pentatonic major.
///
/// Rules (applied in order — first match wins):
/// 1. If step vocabulary includes 6 → ContainsTritoneStep
/// 2. If step vocabulary ⊆ {2, 4} → EvenStepsOnly
/// 3. If step vocabulary includes 1 → ContainsSemitone
/// 4. Otherwise → NoSemitoneNoTritone
///
/// Notable edge case: Upper Slope [6,8,7] has steps {2, 3, 3, 4}. No 1 or 6,
/// not ⊆ {2,4}, so it falls to NoSemitoneNoTritone. This is correct by the
/// mechanical rule — its step vocabulary genuinely lacks semitones and tritone
/// steps. Whether this tells us something deep about its scalar nature is an
/// open question for the theory.
pub fn step_vocabulary_cluster(orbit: &Orbit) -> StepVocabularyCluster

/// Get all modes across all 14 orbits, organized by modal family.
/// NOTE: This allocates (OrbitModes contains Vec fields and cannot be static).
pub fn all_modes() -> Vec<OrbitModes>

/// Get all modes with a given opening interval size.
/// Returns owned OthMode values (OthMode is Copy, data set is small).
/// (API-02: return owned types, not references to locally-constructed data)
pub fn modes_by_opening_interval(interval: u8) -> Vec<OthMode>

/// Get all orbits in a given step-vocabulary cluster.
/// Returns owned OrbitModes values.
pub fn modes_in_cluster(cluster: StepVocabularyCluster) -> Vec<OrbitModes>

/// Compute the step-size multiset for a step sequence (sorted, rotation-invariant).
/// Returns a fixed-size array — OTH chords are always 4-note (AP-62).
pub fn step_size_multiset(steps: &[u8; 4]) -> [u8; 4]

/// Verify that no two distinct orbits share the same step-size multiset.
/// Returns Ok(()) if all multisets are unique, Err with structured ModeError if not.
/// (AP-61: use structured error types, not tuples or String)
pub fn verify_multiset_uniqueness() -> Result<(), ModeError>
```

### 2.3 Parent-Scale Analysis

```rust
/// Identify all traditional scales (from a fixed library) that contain the
/// given pitch-class set as a subset.
///
/// Scale library should include at minimum:
/// - Major pentatonic (all 12 transpositions)
/// - Minor pentatonic (all 12 transpositions)
/// - Diatonic modes: Ionian, Dorian, Phrygian, Lydian, Mixolydian, Aeolian, Locrian (all 12 × 7 = 84)
/// - Melodic minor modes (all 12 × 7 = 84)
/// - Harmonic minor modes (all 12 × 7 = 84)
/// - Whole-tone scale (2 transpositions)
/// - Octatonic / diminished scale (3 transpositions × 2 modes = 6)
/// - Blues scale (12 transpositions)
/// - Messiaen modes of limited transposition (modes 2-7, various transpositions)
///
/// For each match, compute the coverage ratio (4 / scale_cardinality) as an
/// exact integer ratio stored in ParentScale (see Section 2.1).
/// Return results sorted by coverage (highest first), then by scale_type + root.
///
/// IMPORTANT: Use the existing Scale infrastructure in crates/mt/src/scale/
/// where possible. You may need to extend ScaleType to include some of these
/// scale types if they're not already there. Check what exists first.
pub fn parent_scales(pcs: &[u8; 4]) -> Vec<ParentScale>

/// Compute parent scales for all 14 orbits and return a summary.
pub fn all_parent_scales() -> Vec<(Orbit, Vec<ParentScale>)>
```

### 2.4 Fiber-Mode Connection (Verification)

```rust
/// Verify that mode rotation k of an orbit's step sequence is exactly the
/// projection of the t₁ᵏ fiber action onto the pitch-class level.
///
/// Specifically: for each orbit, take a voiced representative in some
/// reference register (e.g., starting at C3 = MIDI 48). Apply t₁ k times.
/// Extract the pitch classes of the result. Order them chromatically.
/// Compute the step sequence. It should equal the k-th rotation of the
/// root step sequence.
///
/// This function verifies this for ALL 14 orbits and ALL 4 rotations.
/// Returns Ok(()) if all pass, Err with structured ModeError if any fail.
/// (AP-61: use ModeError::FiberModeMismatch, not String)
pub fn verify_fiber_mode_connection() -> Result<(), ModeError>
```

---

## Phase 3: Quartal-Native Mode Computation — `crates/mt/src/quartal/modes.rs`

The quartal module currently computes everything by converting to quintal and back. For modes, we want **direct quartal computation** — reading the chord top-to-bottom as stacked fourths rather than bottom-to-top as stacked fifths.

### 3.1 The Key Insight

A quintal chord C–G–D–A read bottom-to-top has stacking intervals (7, 7, 7) — three perfect fifths. Read top-to-bottom as A–D–G–C, it has stacking intervals (5, 5, 5) — three perfect fourths. These are the same chord, same pitch-class set {0, 2, 7, 9}, same step sequence [2, 5, 2, 3].

The step sequence is the same regardless of whether you read the chord as quintal or quartal — it depends only on the pitch-class set, not on the stacking direction. So the modes are identical. What differs is the **narrative**: in quintal, you're "ascending through fifths"; in quartal, you're "descending through fourths."

For the quartal module, provide:

**Type consistency note:** `quartal_orbit_modes` returns the same `OrbitModes` type from `quintal::modes` — the modes are identical (same PC set). The quartal module re-uses the quintal types via `use crate::quintal::modes::{OrbitModes, OthMode, ModeError}`. This follows the existing pattern where `quartal/` re-exports and delegates to `quintal/` types (e.g., `QuartalVoicedChord` wraps `VoicedChord`).

```rust
/// Compute modes for a quartal orbit, natively.
/// This returns the same modes as the quintal computation (because modes
/// depend on the PC set, not the stacking direction), but the API is
/// quartal-native — you pass a QuartalOrbit, and the mode descriptions
/// reference quartal interval vocabulary.
pub fn quartal_orbit_modes(orbit: &QuartalOrbit) -> OrbitModes

/// The quartal inversion operator t₋₁ (descending through the chord scale).
/// This is the quartal-native direction — it should be implemented directly,
/// not as "compute t₁ then reverse."
///
/// Algorithm: for each voice, move it DOWN to the next lower chord-scale degree
/// in its local register. This is the exact reverse of t₁.
///
/// IMPORTANT: Check if quintal/fiber.rs already has t_minus_1. If it does,
/// this can delegate. If not, implement it there and re-export.
pub fn t_minus_1(voiced: &VoicedChord) -> VoicedChord

/// Quartal inversion cycle: apply t₋₁ repeatedly (the quartal traversal direction).
/// Returns [root, 3rd_inv, 2nd_inv, 1st_inv] — same chords as quintal cycle but
/// in reverse order.
pub fn quartal_inversion_cycle_native(voiced: &VoicedChord) -> [VoicedChord; 4]
```

### 3.2 What This Means for Existing Quartal Code

Check `crates/mt/src/quartal/voicing.rs` — it currently has `quartal_inversion_cycle()` and `quartal_l1_distances()`. These may already do what we need. If so, the task is just to add the mode computation API and ensure it's quartal-native in its interface. If they delegate to quintal internally, that's fine for correctness but we should document it.

---

## Phase 4: CLI Subcommands — `crates/mt-cli/src/cli.rs`

Extend the existing CLI with OTH mode subcommands. Read the existing CLI structure first to match patterns.

```
mt oth modes                      # List all 48 distinct modes (compact table)
mt oth modes --orbit Q777         # All modes for Summit orbit
mt oth modes --cluster no-semitone  # All modes in NoSemitoneNoTritone cluster
mt oth modes --opening 1          # All modes with semitone opening
mt oth modes --orbit Q777 --json  # JSON output for one orbit
mt oth orbits                     # Summary of all 14 orbits with step-size multisets
mt oth orbits --cluster even-steps  # Orbits in EvenStepsOnly cluster
mt oth parent-scales              # Parent scale analysis for all 14 orbits  
mt oth parent-scales --orbit Q686 # Parent scales for Crossroads
mt oth verify                     # Run all verification checks
mt oth export                     # Full JSON export of everything
```

### Output Format (default, non-JSON)

For `mt oth modes`:

```
OTH Modes: 48 distinct modes across 14 orbits

Cluster: NoSemitoneNoTritone — steps from {2,3,4,5} (4 orbits, provisional grouping)
  Summit [7,7,7] (4-23, degree 8) — steps {2,3,5}: 4 modes
    M1  [2,5,2,3]  C D G A       opening: 2 (whole step)
    M2  [5,2,3,2]  C F G Bb      opening: 5 (P4)
    M3  [2,3,2,5]  C D F G       opening: 2 (whole step)
    M4  [3,2,5,2]  C Eb F Bb     opening: 3 (m3)
  ...

Cluster: EvenStepsOnly — steps from {2,4} (3 orbits, provisional grouping)
  Crossroads [6,8,6] (4-25, degree 8) — steps {2,4}: 2 modes
    M1  [2,4,2,4]  C D F# G#     opening: 2 (whole step)
    M2  [4,2,4,2]  C E F# Bb     opening: 4 (M3)
  ...
```

For `mt oth export` (JSON):

```json
{
  "meta": {
    "total_modes": 48,
    "total_orbits": 14,
    "generated_by": "mt-cli oth export",
    "version": "0.5.0"
  },
  "clusters": [
    {
      "id": "no_semitone_no_tritone",
      "label": "NoSemitoneNoTritone",
      "step_vocabulary": [2, 3, 4, 5],
      "description": "Steps from {2,3,4,5} — no semitone or tritone step",
      "provisional_note": "Grouping by step vocabulary only. Only the Summit's pentatonic connection is proven.",
      "orbits": [
        {
          "quintal_label": "Q777",
          "quartal_label": "Q555",
          "forte": "4-23",
          "prime_form": [0, 2, 7, 9],
          "degree": 8,
          "orbit_size": 12,
          "step_size_multiset": [2, 2, 3, 5],
          "step_cluster": "no_semitone_no_tritone",
          "step_cluster_note": "provisional grouping by step vocabulary — not a proven theoretical category",
          "parent_scales": [
            {"scale_type": "MajorPentatonic", "root": 0, "pcs": [0, 2, 4, 7, 9], "coverage_ratio": [4, 5]},
            {"scale_type": "MinorPentatonic", "root": 9, "pcs": [0, 2, 5, 7, 9], "coverage_ratio": [4, 5]}
          ],
          "modes": [
            {
              "rotation": 0,
              "steps": [2, 5, 2, 3],
              "pcs_from_c": [0, 2, 7, 9],
              "spelled_from_c": ["C", "D", "G", "A"],
              "opening_interval": 2
            },
            ...
          ]
        },
        ...
      ]
    },
    ...
  ]
}
```

---

## Phase 5: Tests

### Location

```
crates/mt/tests/quintal/test_modes.rs    # Main mode tests
crates/mt/tests/quartal/test_modes.rs    # Quartal-native mode tests  
```

### Required Test Cases

**NOTE:** All assertions below use accessor methods (e.g., `mode.steps()`, `om.distinct_count()`),
not direct field access, since all struct fields are private (TD-17).

**Step sequence computation:**
- Summit [7,7,7]: `orbit_step_sequence(&Orbit::Q777) == [2, 5, 2, 3]` from representative {0, 2, 7, 9}
- Crossroads [6,8,6]: `orbit_step_sequence(&Orbit::Q686) == [2, 4, 2, 4]` from representative {0, 2, 6, 8}
- Narrows [6,7,6]: `orbit_step_sequence(&Orbit::Q676) == [1, 5, 1, 5]` from representative {0, 1, 6, 7}
- All 14 orbits: `orbit_step_sequence(orbit).iter().sum::<u8>() == 12`

**Mode enumeration (using accessors):**
- `orbit_modes(&Orbit::Q777).distinct_count() == 4` (Summit has 4 distinct modes)
- `orbit_modes(&Orbit::Q686).distinct_count() == 2` (Crossroads, T₆ symmetry)
- `orbit_modes(&Orbit::Q676).distinct_count() == 2` (Narrows, T₆ symmetry)
- All other orbits: `distinct_count() == 4`
- `all_modes().iter().map(|om| om.distinct_count() as u32).sum::<u32>() == 48`
- Total mode slots = 52 (= 14 × 4 - 4 deduped)

**OthMode accessor tests:**
- `mode.opening_interval() == mode.steps()[0]` for all modes (derived, not stored)
- `mode.pcs_from_c()[0] == 0` for all modes (always starts on C)

**Step-vocabulary cluster assignment (provisional — based on step-size membership only):**
- NoSemitoneNoTritone: Summit [7,7,7], Plateau [7,8,7], Plateau [7,7,8], Upper Slope [6,8,7]
- ContainsSemitone: Upper Slope [6,7,7], Valley [8,7,8], Precipice [7,8,8], Lower Slope [6,7,8], Lower Slope [7,6,8]
- EvenStepsOnly: Crossroads [6,8,6], Valley [8,6,8], Precipice [6,8,8]
- ContainsTritoneStep: Valley [7,6,7], Narrows [6,7,6]

**NOTE on [6,8,7] (Upper Slope)**: its step multiset is {2, 3, 3, 4}. No semitone (1), no tritone step (6), not ⊆ {2,4}. The mechanical rule assigns it to NoSemitoneNoTritone. Whether this grouping reflects genuine scalar kinship with the pentatonic-connected Summit is an open question. The test should verify the mechanical assignment and document it.

**Step-size multiset uniqueness:**
- `verify_multiset_uniqueness().is_ok()`
- No two orbits share the same sorted step-size multiset
- `step_size_multiset(&[2, 5, 2, 3]) == [2, 2, 3, 5]` (returns sorted `[u8; 4]`)

**Mode rotation = fiber projection:**
- `verify_fiber_mode_connection().is_ok()` for all 14 orbits
- On failure, assert error variant: `assert!(matches!(err, ModeError::FiberModeMismatch { .. }))`

**Parent scales (using structured types and exact ratios):**
- Summit {0,2,7,9} ⊂ C major pentatonic {0,2,4,7,9} — `coverage_ratio() == (4, 5)`
- Crossroads {0,2,6,8} ⊂ whole-tone scale {0,2,4,6,8,10} — `coverage_ratio() == (4, 6)`
- Valley [8,6,8] {0,2,4,6} ⊂ whole-tone scale — `coverage_ratio() == (4, 6)`
- Precipice [6,8,8] {0,2,4,8} ⊂ whole-tone scale — `coverage_ratio() == (4, 6)`
- `parent.scale_type()` returns a `ScaleType` variant, not a string
- `parent.display_name()` produces human-readable output (e.g., "C Major Pentatonic")

**Quartal-native:**
- `quartal_orbit_modes(&QuartalOrbit::Q555).modes() == orbit_modes(&Orbit::Q777).modes()`
- t_minus_1 applied 4 times returns to root - T₁₂ (one octave down)
- quartal_inversion_cycle_native produces same chords as quintal cycle, reversed

**JSON export:**
- Deserializes without error (serde roundtrip)
- Contains exactly 14 orbits
- Contains exactly 48 modes
- All step sequences sum to 12
- All `pcs_from_c` start with 0
- `parent_scales` entries have `scale_type` (string from enum) and `coverage_ratio` (array of two ints), not `name`/`coverage` float

---

## Phase 6: Integration Points

### Wire into module tree

In `crates/mt/src/quintal/mod.rs`, add:
```rust
pub mod modes;
```

In `crates/mt/src/quartal/mod.rs`, add:
```rust
pub mod modes;
```

### Re-exports

In `crates/mt/src/quintal/mod.rs`, add to the public API:
```rust
pub use modes::{ModeError, OthMode, StepVocabularyCluster, OrbitModes, ParentScale};
pub use modes::{orbit_modes, orbit_step_sequence, step_vocabulary_cluster, all_modes};
pub use modes::{modes_by_opening_interval, modes_in_cluster, parent_scales, all_parent_scales};
pub use modes::{step_size_multiset, verify_multiset_uniqueness, verify_fiber_mode_connection};
```

### Update lib.rs docs

Add a section to the module-level docs mentioning the new mode/scale analysis capabilities.

---

## Implementation Notes

### Step Sequence from PcChord (not VoicedChord)

The existing `chord_scale()` in `fiber.rs` requires a `VoicedChord` (with MIDI pitches). For mode computation, we only need pitch classes. Write `orbit_step_sequence()` to work directly from a `PcChord`, avoiding the need to fabricate a VoicedChord in an arbitrary register. You may want to also add a `pub fn pc_chord_step_sequence(chord: &PcChord) -> [u8; 4]` utility.

### Enharmonic Spelling for Display

The `spelled_from_c` field in the JSON output needs note-name spelling. Use the existing `Pitch` type from `crates/mt/src/note/pitch.rs` and its display logic. For the "transposed to C" spelling, construct a `Pitch` from each PC and use its standard display. Be aware of enharmonic ambiguity (F♯ vs G♭, G♯ vs A♭) — use sharps for PCs 1, 3, 6, 8, 10 (C♯, D♯, F♯, G♯, A♯) as the default, unless the interval context demands flats. This is a display concern only — the underlying data is always pitch-class integers.

### Scale Library for Parent-Scale Analysis

Check what `ScaleType` in `crates/mt/src/scale/scale_type.rs` already covers. You will almost certainly need to add:
- Pentatonic major / minor (if not present)
- Whole-tone scale (if not present)
- Blues scale (if not present)
- Octatonic / diminished (if not present)
- Harmonic minor (if not present — check)
- Melodic minor ascending (if not present — check)

Do NOT modify existing scale types or break existing tests. Only extend.

### Performance

The full computation (all modes, all parent scales, all verifications) should complete in under 1 second. The spaces are small (14 orbits, 228 chords). Avoid unnecessary allocations but don't over-optimize.

### serde Feature Flag

All new public types MUST use the conditional serde pattern from the existing codebase:
```rust
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
```
This is already shown in the type definitions in Section 2.1. Do NOT use unconditional `#[derive(Serialize, Deserialize)]`.

---

## Verification Checklist

Before creating a PR:

1. `make test` passes (all existing + new tests)
2. `make lint` passes (clippy + fmt)
3. `make coverage` shows no decrease from current 96%+
4. `make docs` builds without warnings
5. `mt oth modes` produces correct output
6. `mt oth export` produces valid JSON that roundtrips through serde
7. `mt oth verify` passes all checks
8. All 48 distinct modes are enumerated correctly
9. Step-vocabulary cluster assignments match the expected classification above
10. Parent scale analysis identifies pentatonic and whole-tone connections
11. Fiber-mode connection verified for all 14 orbits
12. Quartal-native mode computation produces results identical to quintal

---

## What NOT To Do

- Do NOT modify existing quintal or quartal tests (unless fixing a genuine bug)
- Do NOT change the Orbit or QuartalOrbit enum variants
- Do NOT change the existing chord_scale() or inversion_cycle() functions
- Do NOT add dependencies without checking Cargo.toml first (notably: no `thiserror` — use manual `impl Display + Error` like `QuintalError`)
- Do NOT implement "character descriptions" or subjective mode qualities — this is a data computation module, not a reference document
- Do NOT try to implement full 7-note "scales over chords" — that's a future task. This module is about the 4-note step sequences and their properties.
- Do NOT use `pub` fields on structs — use private fields with accessor methods (TD-17, existing codebase pattern)
- Do NOT use `String` for error types — use structured `ModeError` enum (AP-61)
- Do NOT use `Vec<u8>` where `[u8; 4]` suffices — OTH chords are always 4-note (AP-62)
- Do NOT use `f32` for exact ratios — use integer numerator/denominator (TD-25)
- Do NOT skip `#[cfg_attr(feature = "serde", ...)]` on public types — every public type needs it
- Do NOT use partial derive stacks — follow the codebase standard: `Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord` where field types permit

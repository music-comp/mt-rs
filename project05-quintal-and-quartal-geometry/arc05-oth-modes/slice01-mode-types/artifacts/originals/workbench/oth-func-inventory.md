# OTH Public API Inventory

Complete inventory of public types, functions, and methods added by the OTH modes module. All items are re-exported from `music_comp_mt::quintal` and (where noted) `music_comp_mt::quartal`.

---

## Types

### `ModeError` (enum)

Error type for mode computation and verification. Re-exported from `quintal`.

- **Variants:**
  - `FiberModeMismatch { orbit: Orbit, rotation: u8, expected: [u8; 4], actual: [u8; 4] }`
  - `MultisetCollision { a: Orbit, b: Orbit, multiset: [u8; 4] }`
  - `InvalidStepSum { orbit: Orbit, steps: [u8; 4], sum: u8 }`
- **Traits:** `Debug`, `Clone`, `PartialEq`, `Eq`, `Display`, `Error`

### `StepVocabularyCluster` (enum, `#[non_exhaustive]`)

Provisional step-vocabulary cluster for an orbit. Re-exported from `quintal`.

- **Variants:**
  - `NoSemitoneNoTritone` — steps from {2, 3, 4, 5}
  - `ContainsSemitone` — step vocabulary includes 1 but not 6
  - `EvenStepsOnly` — step vocabulary ⊆ {2, 4}
  - `ContainsTritoneStep` — step vocabulary includes 6
- **Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq`, `Hash`, `PartialOrd`, `Ord`, `Display`, `Serialize`*, `Deserialize`*

### `OthMode` (struct, private fields)

A mode of an OTH orbit: a cyclic rotation of the chord-scale step sequence. Re-exported from `quintal`.

- **Constructor:**
  - `OthMode::new(orbit: Orbit, rotation: u8, steps: [u8; 4], pcs_from_c: [u8; 4]) -> Self`
- **Accessors:**
  - `orbit(&self) -> Orbit` — which orbit this mode belongs to
  - `rotation(&self) -> u8` — rotation index (0-3)
  - `steps(&self) -> [u8; 4]` — step sequence for this rotation (always sums to 12)
  - `pcs_from_c(&self) -> [u8; 4]` — pitch classes transposed to start on C (pc 0)
  - `opening_interval(&self) -> u8` — first step (derived from `steps[0]`)
- **Traits:** `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq`, `Hash`, `PartialOrd`, `Ord`, `Display`, `Serialize`*, `Deserialize`*

### `OrbitModes` (struct, private fields)

Complete mode data for one orbit. Re-exported from `quintal`.

- **Accessors:**
  - `orbit(&self) -> Orbit` — which orbit
  - `forte_number(&self) -> Option<String>` — Forte number computed on demand via `set_class`
  - `step_size_multiset(&self) -> [u8; 4]` — sorted step sizes (rotation-invariant)
  - `step_cluster(&self) -> StepVocabularyCluster` — provisional cluster assignment
  - `modes(&self) -> &[OthMode]` — 2 or 4 distinct modes
  - `distinct_count(&self) -> u8` — number of distinct modes (derived from `modes.len()`)
  - `parent_scales(&self) -> &[ParentScale]` — matching traditional scales (empty unless populated)
- **Traits:** `Debug`, `Clone`, `PartialEq`, `Eq`, `Serialize`*, `Deserialize`*

### `ParentScale` (struct, private fields)

A traditional scale that contains an orbit's PC set as a subset. Re-exported from `quintal`.

- **Constructor:**
  - `ParentScale::new(scale_type: ScaleType, root: u8, pcs: Vec<u8>) -> Self`
    - `scale_type` — variant of `ScaleType` enum (Diatonic, PentatonicMajor, WholeTone, etc.)
    - `root` — pitch class of scale root (0-11)
    - `pcs` — full scale pitch classes
    - coverage computed automatically as `4 / pcs.len()`
- **Accessors:**
  - `scale_type(&self) -> ScaleType` — which scale type
  - `root(&self) -> u8` — root pitch class (0-11)
  - `cardinality(&self) -> u8` — number of notes in the scale (5, 6, 7, 8)
  - `pcs(&self) -> &[u8]` — full scale pitch classes
  - `coverage(&self) -> f32` — coverage as float (e.g. 0.8 for 4/5)
  - `coverage_ratio(&self) -> (u8, u8)` — exact integer ratio (numerator, denominator)
- **Traits:** `Debug`, `Clone`, `PartialEq`, `Eq`, `Serialize`*, `Deserialize`*

---

## Free Functions

### Core Computation (`quintal::modes`)

- **`orbit_step_sequence(orbit: &Orbit) -> [u8; 4]`**
  - Compute the chord-scale step sequence for an orbit from its representative PcChord
  - Steps are chromatic intervals between consecutive sorted PCs (wrap-around included)
  - Always sums to 12

- **`pc_chord_step_sequence(chord: &PcChord) -> [u8; 4]`**
  - Compute the step sequence for any PcChord (4 PCs in ascending order)
  - Lower-level than `orbit_step_sequence` — works on arbitrary PC chords

- **`step_size_multiset(steps: &[u8; 4]) -> [u8; 4]`**
  - Sort a step sequence to produce a rotation-invariant multiset
  - Input: any `[u8; 4]` step sequence; output: sorted ascending

- **`step_vocabulary_cluster(orbit: &Orbit) -> StepVocabularyCluster`**
  - Classify an orbit into a provisional step-vocabulary cluster
  - Rules (first match wins): has 6 → ContainsTritoneStep; ⊆ {2,4} → EvenStepsOnly; has 1 → ContainsSemitone; else → NoSemitoneNoTritone

- **`orbit_modes(orbit: &Orbit) -> OrbitModes`**
  - Compute all distinct modes for an orbit
  - Generates 4 cyclic rotations, deduplicates (T₆-symmetric orbits → 2 modes)
  - Returns `OrbitModes` with modes, cluster, multiset (parent_scales empty)

### Collection / Filter

- **`all_modes() -> Vec<OrbitModes>`**
  - All modes across all 14 orbits (returns 14 `OrbitModes`)
  - Total of 52 distinct modes (12 orbits × 4 + 2 orbits × 2)

- **`modes_by_opening_interval(interval: u8) -> Vec<OthMode>`**
  - All modes whose first step equals `interval`
  - Returns owned `OthMode` values (Copy type)

- **`modes_in_cluster(cluster: StepVocabularyCluster) -> Vec<OrbitModes>`**
  - All orbits belonging to a given step-vocabulary cluster

### Parent-Scale Analysis

- **`parent_scales(pcs: &[u8; 4]) -> Vec<ParentScale>`**
  - Find all traditional scales containing the given 4-PC set as a subset
  - Checks 12 transpositions of each scale type in the library:
    - PentatonicMajor, PentatonicMinor
    - Diatonic (covers all 7 modes via transposition)
    - MelodicMinor, HarmonicMinor
    - WholeTone, Blues
    - Octatonic (half-whole and whole-half)
  - Returns results sorted by coverage descending, then scale_type + root

- **`all_parent_scales() -> Vec<(Orbit, Vec<ParentScale>)>`**
  - Parent scales for all 14 orbits
  - Returns vec of (Orbit, scales) pairs

### Verification

- **`verify_multiset_uniqueness() -> Result<(), ModeError>`**
  - Check whether any two orbits share the same step-size multiset
  - NOTE: currently returns `Err` — Q777 and Q877 both have [2,2,3,5]

- **`verify_fiber_mode_connection() -> Result<(), ModeError>`**
  - Verify that t₁ fiber action projects to mode rotation at the PC level
  - Checks all 14 orbits × 4 rotations
  - Currently returns `Ok(())` — all pass

### Quartal-Native (`quartal::modes`)

- **`quartal_orbit_modes(orbit: &QuartalOrbit) -> OrbitModes`**
  - Compute modes for a quartal orbit
  - Delegates to `quintal::orbit_modes(orbit.to_quintal())`
  - Returns identical modes (PC set is the same regardless of stacking direction)

---

## CLI Commands (`mt oth`)

| Command | Description |
|---------|-------------|
| `mt oth modes` | List all 52 distinct modes grouped by cluster |
| `mt oth modes --orbit Q777` | Modes for a specific orbit |
| `mt oth modes --opening 1` | Modes with a given opening interval |
| `mt oth orbits` | Summary of all 14 orbits |
| `mt oth parent-scales` | Parent scale analysis for all orbits |
| `mt oth parent-scales --orbit Q686` | Parent scales for a specific orbit |
| `mt oth verify` | Run multiset uniqueness + fiber-mode checks |
| `mt oth export` | Full JSON export of all mode data |

---

## Dependency Types (not new, but referenced)

These existing types appear in the OTH API signatures:

- `Orbit` — enum with 14 variants (Q777, Q767, Q787, Q676, Q686, Q878, Q868, Q776, Q877, Q867, Q876, Q788, Q786, Q688)
- `QuartalOrbit` — enum with 14 variants (Q555, Q565, Q545, Q656, Q646, Q454, Q464, Q655, Q554, Q564, Q654, Q445, Q645, Q446)
- `PcChord` — 4 pitch classes in ascending order, field `pcs: [u8; 4]` (public)
- `VoicedChord` — 4 MIDI pitches in ascending order, field `pitches: [u8; 4]` (public)
- `ScaleType` — enum: Diatonic, MelodicMinor, HarmonicMinor, PentatonicMajor, PentatonicMinor, Blues, Chromatic, WholeTone, Octatonic

---

*\* `Serialize`/`Deserialize` only with `serde` feature enabled.*

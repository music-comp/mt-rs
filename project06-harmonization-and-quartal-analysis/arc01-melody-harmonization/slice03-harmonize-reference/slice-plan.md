# Harmonize melody reference sketch

Status: historical-reconstructed-unverified. Reconstructed on 2026-12-08 from surviving source at `12dc43f2648333edff2a89a9b57052ee8cd56202`. This is a historical planning record, not a new execution assignment.

## Source authority and preserved evidence

- `docs/dev/0002-phase-1-harmonize-melody-reference-sketch-implementation-plan.md` → [`historical-primary`](artifacts/originals/docs/dev/0002-phase-1-harmonize-melody-reference-sketch-implementation-plan.md); SHA-256 `73f302fa661157763cb07fab81bb0702a201a8eaca3eee9f89dfe870991f3668`.

Original references, source metadata and historical instructions remain unchanged in the original. Extracts below retain the source wording; this wrapper supplies migration context only. No `cc-prompt.md` is fabricated.

## Historical scope and method

Original source: `docs/design/06-final/0007-melody-harmonization-feature-implementation-plan-phases-0-0.5-1.md`.

## Phase 1 — `harmonize_melody` reference sketch

### Goal

Produce a reviewable reference implementation of `harmonize_melody` in `crates/mt/src/quintal/harmonize.rs` (or a dedicated `crates/mt/src/harmonize/` module — see "Module location"), with full type signatures, algorithm, edge-case handling, and unit tests. Phase 1 deliverable is the *code* but with the understanding that it may be revised once Duncan reviews the sketch before Phase 2 (production implementation hardening, MCP wiring).

### Module location

Two options under consideration:

- **`crates/mt/src/quintal/harmonize.rs`** — keeps the feature inside the `quintal` module since the candidate enumeration walks the quintal `BaseSpace`. Uses both quintal and quartal sub-APIs.
- **`crates/mt/src/harmonize/mod.rs`** — top-level module signaling that harmonization is a cross-cutting concern that uses both quintal and quartal voicings symmetrically.

Recommend the second (top-level) given the symmetric quartal-API work in Phase 0.5. Reading `mt::harmonize::*` matches the conceptual frame better than `mt::quintal::harmonize::*`. Implementation cost is identical.

### Public API

```rust
//! Voice-led OTH chord progressions for melodies.
//!
//! Given a melody (a sequence of pitches or pitch classes), enumerate the
//! top-K voice-led progressions whose top-voice line traces out that melody,
//! drawing from the full fiber bundle E (all 4 inversions per PcChord) in
//! both quintal and quartal voicings.

use crate::quintal::{PcChord, VoicedChord};

/// Input melody: either pitch classes (caller-supplied octave-free) or
/// MIDI pitches (caller-supplied with octaves).
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum MelodyInput {
    /// Each element is a pitch class in `0..=11`.
    PitchClasses(Vec<u8>),
    /// Each element is a MIDI pitch in `0..=127`.
    Pitches(Vec<u8>),
}

/// Which voicing perspective(s) to draw candidates from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum DualityScope {
    QuintalOnly,
    QuartalOnly,
    Both,
}

impl Default for DualityScope {
    fn default() -> Self { DualityScope::Both }
}

/// Configuration for [`harmonize_melody`].
#[derive(Debug, Clone)]
pub struct HarmonizeOptions {
    /// Semitone offset from each melody pitch to that chord's top voice.
    /// Negative pulls the harmony below the melody. Default: -12 (one octave).
    pub top_voice_offset: i8,
    /// Used only with [`MelodyInput::PitchClasses`]: the octave to place the
    /// implied melody in before applying `top_voice_offset`. Default: 5.
    pub melody_octave: i8,
    /// Voicing perspective(s) to draw from. Default: [`DualityScope::Both`].
    pub duality: DualityScope,
    /// Number of distinct progressions to return, ordered by ascending total
    /// movement. Default: 10.
    pub k: usize,
}

impl Default for HarmonizeOptions {
    fn default() -> Self {
        HarmonizeOptions {
            top_voice_offset: -12,
            melody_octave: 5,
            duality: DualityScope::Both,
            k: 10,
        }
    }
}

/// One harmonization result: a sequence of voiced chords plus voice-leading
/// statistics.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Harmonization {
    /// One `VoicedChord` per melody position.
    pub chords: Vec<VoicedChord>,
    /// Per-step minimal voice-leading L1 distances. Length = chords.len() - 1.
    pub per_step_movements: Vec<u32>,
    /// Sum of `per_step_movements`.
    pub total_movement: u32,
}

/// Errors returned by [`harmonize_melody`].
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum HarmonizeError {
    #[error("melody must contain at least one note")]
    EmptyMelody,
    #[error("melody pitch class {0} is outside the valid range 0..=11")]
    InvalidPitchClass(u8),
    #[error(
        "no candidate chord found for melody position {position} \
         (top pitch {top_midi}); this should be unreachable for any \
         legal melody pitch in the supported MIDI range"
    )]
    NoCandidatesForPosition { position: usize, top_midi: u8 },
    #[error("requested K={requested} but only {available} distinct progressions exist")]
    InsufficientProgressions { requested: usize, available: usize },
}

/// Harmonize a melody with the top-K voice-led OTH chord progressions.
///
/// Each returned [`Harmonization`] has, for every melody position,
/// a [`VoicedChord`] whose top voice (`pitches[3]`) equals the melody pitch
/// at that position plus `options.top_voice_offset`. Progressions are
/// ranked by ascending `total_movement`.
///
/// # Errors
///
/// Returns [`HarmonizeError::EmptyMelody`] if `melody` contains no notes,
/// [`HarmonizeError::InvalidPitchClass`] if a [`MelodyInput::PitchClasses`]
/// entry is outside `0..=11`, or [`HarmonizeError::InsufficientProgressions`]
/// if fewer than `options.k` distinct progressions exist for the input.
///
/// # Examples
///
/// ```
/// use music_comp_mt::harmonize::{harmonize_melody, HarmonizeOptions, MelodyInput};
///
/// // Harmonize the melody [C, E, G] with default options.
/// let result = harmonize_melody(
///     MelodyInput::PitchClasses(vec![0, 4, 7]),
///     HarmonizeOptions::default(),
/// )?;
/// assert!(!result.is_empty());
/// # Ok::<(), music_comp_mt::harmonize::HarmonizeError>(())
/// ```
pub fn harmonize_melody(
    melody: MelodyInput,
    options: HarmonizeOptions,
) -> Result<Vec<Harmonization>, HarmonizeError>;
```

Notes on the API design choices:

- `#[non_exhaustive]` on `MelodyInput`, `DualityScope`, `HarmonizeError` so future variants don't break SemVer (TD-07).
- `HarmonizeOptions` is `Clone` (caller can reuse) but not `Copy` (it has no large data, but adding a future `Vec<...>` field would silently break Copy). `Default` impl encodes the defaults the user agreed to.
- `Result<Vec<Harmonization>, HarmonizeError>` returns the K results in ascending-cost order; an empty `Vec` is *not* an error case (e.g. K=0 returns `Ok(vec![])`).
- Errors are typed (no `anyhow` in a library — EH-04). The error variants enumerate the only failure modes; document them in the rustdoc `# Errors` section (DC-04).

### Algorithm

#### Step 1 — Canonicalize melody to target top MIDI pitches

```rust
fn canonicalize_melody(
    melody: &MelodyInput,
    options: &HarmonizeOptions,
) -> Result<Vec<u8>, HarmonizeError> {
    match melody {
        MelodyInput::PitchClasses(pcs) => {
            // Reject empty.
            // For each pc: validate in 0..=11; compute target_top = (12 * (melody_octave + 1)) + pc + top_voice_offset
            //   (the +1 is the standard MIDI octave convention where C-1 = 0; matches Note::midi_pitch())
            // Result is a Vec<u8> of MIDI pitches, each constrained to 0..=127 (clip or error if out of range).
        }
        MelodyInput::Pitches(midi) => {
            // Reject empty.
            // For each pitch: target_top = pitch + top_voice_offset (clamped to 0..=127, error if would underflow).
        }
    }
}
```

The function returns a `Vec<u8>` of target top MIDI pitches, one per melody position. After this step, both `MelodyInput` variants are unified.

#### Step 2 — Candidate enumeration per position

For each target top MIDI pitch `T_i`:

```rust
fn candidates_for_top(
    target_top_midi: u8,
    duality: DualityScope,
    space: &BaseSpace,
) -> Vec<VoicedChord> {
    let target_pc = target_top_midi % 12;
    let mut candidates = Vec::new();
    let base_octave = 0;  // arbitrary; we shift to target_top_midi at the end

    for pc_chord in space.chords() {
        if !pc_chord.pcs.contains(&target_pc) { continue; }

        if matches!(duality, DualityScope::QuintalOnly | DualityScope::Both) {
            let q_root = quintal::quintal_root(pc_chord, base_octave)?;
            for inv in quintal::inversion_cycle(&q_root) {
                if inv.pitches[3] % 12 == target_pc {
                    candidates.push(shift_to_top(inv, target_top_midi));
                    break;  // exactly one inversion per cycle has the target PC on top
                }
            }
        }

        if matches!(duality, DualityScope::QuartalOnly | DualityScope::Both) {
            let qv_root = quartal::quartal_root(pc_chord, base_octave)?;
            for inv in quartal::quartal_inversion_cycle(&qv_root) {
                if inv.0.pitches[3] % 12 == target_pc {
                    candidates.push(shift_to_top(inv.0, target_top_midi));
                    break;
                }
            }
        }
    }

    candidates
}

/// Shift a VoicedChord vertically so its top voice equals `target_midi`.
/// Preconditions: target_midi % 12 == chord.pitches[3] % 12.
fn shift_to_top(chord: VoicedChord, target_midi: u8) -> VoicedChord {
    let delta = target_midi as i32 - chord.pitches[3] as i32;
    debug_assert!(delta % 12 == 0);
    let octaves = delta / 12;
    let shifted = chord.pitches.map(|p| (p as i32 + octaves * 12) as u8);
    VoicedChord::new(shifted).expect("octave shift preserves ascending order")
}
```

Per-position candidate count: 76 with single duality, 152 with `Both`. This was derived from "228 PcChords × (4 PCs each / 12 total PCs) = 76 PcChords contain any given PC, each contributing exactly one inversion per cycle with that PC on top."

If `candidates.is_empty()` for any position, return `HarmonizeError::NoCandidatesForPosition`. Per the count argument this shouldn't occur for any in-range MIDI pitch, but the error variant exists for safety in case a target PC has no chord containing it (which can't happen for {0..=11}, but the `Result` discipline requires we account for it — see EH-02).

#### Step 3 — Top-K Viterbi

Standard k-best Viterbi (also called list Viterbi) over the layered DAG:

- Layers `0..N` correspond to melody positions.
- Layer `i` has `M_i` candidates (exactly the output of `candidates_for_top` for that position's target).
- Edge weight `c_i → c_{i+1}` is `voice_leading::min_voiced_chord_l1(c_i, c_{i+1})` (the new helper from Phase 0.5).

The k-best DP keeps, for each candidate at each layer, the K best paths reaching it (with predecessor pointers). At the final layer, gather all `M_{N-1} × K` candidates and pick the K best globally.

```rust
fn top_k_viterbi(
    layers: &[Vec<VoicedChord>],
    k: usize,
) -> Vec<Harmonization> {
    // For each (layer_idx, candidate_idx), maintain a Vec<PathState> of up to k entries:
    //   PathState { cost: u32, prev_layer_candidate: Option<usize>, prev_path_in_predecessor: Option<usize> }
    // Sorted ascending by cost.
    //
    // Layer 0: each candidate has a single PathState { cost: 0, prev: None, prev_path: None }.
    //
    // For layer i+1, for each candidate c_new:
    //   For each candidate c_prev in layer i:
    //     Compute edge_cost = min_voiced_chord_l1(c_prev, c_new).
    //     For each PathState p in c_prev's k-best list:
    //       Push (p.cost + edge_cost, c_prev_idx, p_idx) into a working buffer.
    //   Sort the buffer ascending by cost; take the first k; assign to c_new's k-best list.
    //
    // Final: gather all (cost, layer_N-1_candidate_idx, path_in_predecessor_idx) across the last layer's
    // k-best lists, sort, take top K globally, and reconstruct each path by backtracking through the
    // predecessor pointers.
}
```

Complexity: `O(N · M² · K · log K)` where `N` is melody length, `M` is per-position candidate count, `K` is requested progressions. With `N=20, M=152, K=10`, this is ≈ 1.5M elementary operations. Trivial — under a millisecond on any machine.

#### Step 4 — Construct `Harmonization` results

For each of the K best paths returned by Viterbi:

- `chords`: the sequence of `VoicedChord`s along the path.
- `per_step_movements`: the edge weights along the path.
- `total_movement`: sum of `per_step_movements`.

Return them in ascending `total_movement` order. If fewer than K distinct paths exist (e.g. melody has 1 note → only single-chord "progressions" exist), return what's available; if `k` was strictly greater than what's available *and the caller supplied k explicitly via options*, we have a design choice:

- Option A: Return what's available silently, document this in rustdoc.
- Option B: Return `HarmonizeError::InsufficientProgressions { requested, available }`.

Recommend Option A — for a brainstorming tool, "give me what you've got" is the right semantics. The error variant is defined in the public API but never returned by the reference implementation; document it as reserved for future use (or remove it from the sketch). **Open question for review:** keep the error variant or drop it?

### Edge cases

- **Single-note melody**: Returns up to `k` single-chord "progressions" with `total_movement = 0`. The K best are just the K candidates with… nothing to rank by, since per_step_movements is empty. **Open question:** what's the secondary sort key for single-note melodies? Possibilities: orbit centrality (tonics first), interval structure (palindromic first), arbitrary (insertion order). Recommend punting this until a real use case asks for it; for now, return them in the order `candidates_for_top` produces.
- **Melody with repeated consecutive notes** (e.g. `[C, C, E]`): The candidate sets for adjacent positions can overlap, so a "stay on the same chord" edge with weight 0 is naturally selected by Viterbi. Confirm this in tests.
- **Melody pitch outside MIDI range** (after applying `top_voice_offset`): Error or clamp? Recommend error; the user should know if their offset pushes the harmony out of range.
- **K = 0**: Return `Ok(vec![])`. Don't error.
- **DualityScope inconsistency**: All three variants are valid; no input combination should error. Test each with a 4-note melody.

### Tests

Co-located in `crates/mt/tests/harmonize/test_harmonize.rs` (registering a new `harmonize` test submodule):

1. `test_canonicalize_melody_pitches_with_default_offset` — `[C5, E5, G5]` with default options canonicalizes to `[C4, E4, G4]` (MIDI 60, 64, 67).
2. `test_canonicalize_melody_pcs_with_default_offset` — `[0, 4, 7]` with `melody_octave=5` canonicalizes to the same `[60, 64, 67]`.
3. `test_candidates_for_c4_with_quintal_only` — assert exactly 76 candidates returned, all with `pitches[3] == 60`.
4. `test_candidates_for_c4_with_both_dualities` — assert exactly 152 candidates returned.
5. `test_top_voice_pinned_for_short_melody` — for a 3-note melody, every chord in every returned harmonization has `pitches[3]` equal to the canonicalized target.
6. `test_total_movement_is_monotonic_in_returned_order` — for K=10, the returned `total_movement` values are non-decreasing.
7. `test_repeated_notes_admit_zero_movement_step` — for melody `[C, C]`, the top harmonization has `total_movement = 0` (achieved by choosing the same chord both positions).
8. `test_quartal_only_excludes_quintal_voicings` — for a one-note melody with `DualityScope::QuartalOnly`, every returned chord has interval structure in {4,5,6}-reverse-of-quintal terms.
9. `test_empty_melody_errors` — `HarmonizeError::EmptyMelody`.
10. `test_invalid_pitch_class_errors` — `MelodyInput::PitchClasses(vec![13])` returns `HarmonizeError::InvalidPitchClass`.
11. `test_default_options_match_documented_defaults` — sanity check on `Default` impl.

Doctests on `harmonize_melody` rustdoc validate the example.

### Acceptance criteria for Phase 1

- All public types and the `harmonize_melody` function compile and have full rustdoc with `# Errors` and `# Examples` (DC-02, DC-04).
- All tests above pass.
- `cargo clippy -- -D warnings` is clean.
- `cargo doc --no-deps` produces complete docs for the new module with no broken intra-doc links.
- Reference sketch is reviewed and approved by Duncan before Phase 2 (production hardening: profiling, performance optimizations if needed, MCP wiring) begins.

### Risks

- **API stability**: The public types here will be exposed via the MCP tool in Phase 2. Once the tool is in use, changing the types is a breaking change. Spend a little extra care on the types and field names; consider using a [builder pattern](https://rust-unofficial.github.io/patterns/idioms/ctor.html) for `HarmonizeOptions` if more options are likely to be added (current count = 4, manageable; revisit at 6+).
- **Top-K Viterbi correctness**: The k-best DP has classic off-by-one and pruning bugs. Test 6 above is the integration test; consider also a property-style test that compares against brute-force enumeration for tiny inputs (M ≤ 4, N ≤ 3).
- **`min_voiced_chord_l1` scope creep**: This belongs to Phase 0.5, but if its scope grows during implementation (e.g. "should it support 3-voice or 5-voice chords?"), defer the expansion — the harmonize feature only needs the 4-voice case.

---

Original source: `docs/dev/0002-phase-1-harmonize-melody-reference-sketch-implementation-plan.md`.

# Phase 1 — `harmonize_melody` Reference Sketch: Implementation Plan

## Context

Phase 0 confirmed 2 T1 orbits per PcChord (8 voicings). Phase 0.5 delivered `quintal_root`, `quartal_root`, and `min_voiced_chord_l1`. Phase 1 produces the reference implementation of `harmonize_melody` — the function that takes a melody and returns the top-K voice-led OTH chord progressions ranked by least total semitone movement.

---

## Deliverables

### New source files
1. `crates/mt/src/harmonize/mod.rs` — public types, `harmonize_melody` entry point
2. `crates/mt/src/harmonize/canonicalize.rs` — melody canonicalization (Step 1)
3. `crates/mt/src/harmonize/candidates.rs` — candidate enumeration (Step 2)
4. `crates/mt/src/harmonize/viterbi.rs` — top-K Viterbi DP (Step 3)

### Modified source files
5. `crates/mt/src/lib.rs` — add `pub mod harmonize;`
6. `crates/mt/Cargo.toml` — add `thiserror = "2"` dependency

### New test files
7. `crates/mt/tests/harmonize/mod.rs` — test module declaration
8. `crates/mt/tests/harmonize/test_harmonize.rs` — 11 tests per design doc

### Modified test files
9. `crates/mt/tests/tests.rs` — add `mod harmonize;`

---

## Implementation Details

### Step 1: Add `thiserror` dependency

**File:** `crates/mt/Cargo.toml`

```toml
[dependencies]
thiserror = "2"
```

The design doc mandates `thiserror` for library error types (EH-04). Current error types in `quintal` and `quartal` are manual; `HarmonizeError` will be the first to use the derive macro.

---

### Step 2: `crates/mt/src/harmonize/mod.rs` — Public API

The module-level doc, types, and `harmonize_melody` function follow the design doc's API sketch verbatim:

```rust
//! Voice-led OTH chord progressions for melodies.
//!
//! Given a melody (a sequence of pitches or pitch classes), enumerate the
//! top-K voice-led progressions whose top-voice line traces out that melody,
//! drawing from the full fiber bundle E (all 4 inversions per PcChord) in
//! both quintal and quartal voicings.
//!
//! # Architecture
//!
//! 1. **Canonicalize** the melody to target top MIDI pitches (one per position).
//! 2. **Enumerate candidates** for each position: all VoicedChords whose top
//!    voice matches the target pitch class, shifted to the target octave.
//! 3. **Top-K Viterbi** finds the K lowest-cost paths through the layered DAG
//!    where edge weights are [`min_voiced_chord_l1`](crate::voice_leading::min_voiced_chord_l1).
//!
//! See [`crate::quintal::BaseSpace`] for the 228-chord candidate pool,
//! [`crate::quintal::quintal_root`] / [`crate::quartal::quartal_root`] for
//! canonical voicing construction.

mod canonicalize;
mod candidates;
mod viterbi;

use crate::quintal::VoicedChord;

// ... public types and harmonize_melody function ...
```

**Types (exactly per design doc):**
- `MelodyInput` — enum with `PitchClasses(Vec<u8>)` and `Pitches(Vec<u8>)`, `#[non_exhaustive]`
- `DualityScope` — enum (`QuintalOnly`, `QuartalOnly`, `Both`), `#[non_exhaustive]`, `Default = Both`
- `HarmonizeOptions` — struct with `top_voice_offset: i8`, `melody_octave: i8`, `duality: DualityScope`, `k: usize`; `Default` impl per doc
- `Harmonization` — struct with `chords: Vec<VoicedChord>`, `per_step_movements: Vec<u32>`, `total_movement: u32`; `#[cfg_attr(feature = "serde", derive(...))]`
- `HarmonizeError` — `#[derive(Debug, thiserror::Error)]`, `#[non_exhaustive]`, variants: `EmptyMelody`, `InvalidPitchClass(u8)`, `NoCandidatesForPosition { position, top_midi }`, `InsufficientProgressions { requested, available }`

**Main function:**
```rust
pub fn harmonize_melody(
    melody: MelodyInput,
    options: HarmonizeOptions,
) -> Result<Vec<Harmonization>, HarmonizeError>
```

Per design doc recommendation (Option A): return what's available silently when fewer than K paths exist. The `InsufficientProgressions` variant remains defined but is never returned — documented as reserved.

---

### Step 3: `crates/mt/src/harmonize/canonicalize.rs`

```rust
use super::{HarmonizeError, HarmonizeOptions, MelodyInput};

/// Canonicalize a melody to target top MIDI pitches.
pub(super) fn canonicalize_melody(
    melody: &MelodyInput,
    options: &HarmonizeOptions,
) -> Result<Vec<u8>, HarmonizeError> {
    match melody {
        MelodyInput::PitchClasses(pcs) => {
            if pcs.is_empty() {
                return Err(HarmonizeError::EmptyMelody);
            }
            pcs.iter()
                .map(|&pc| {
                    if pc > 11 {
                        return Err(HarmonizeError::InvalidPitchClass(pc));
                    }
                    // melody_octave 5, offset -12 → octave 4 = MIDI 48+pc
                    // General: MIDI = 12 * (melody_octave + 1) + pc + offset
                    let midi = 12i16 * (options.melody_octave as i16 + 1)
                        + pc as i16
                        + options.top_voice_offset as i16;
                    if midi < 0 || midi > 127 {
                        return Err(HarmonizeError::NoCandidatesForPosition {
                            position: 0, // will be refined in caller
                            top_midi: 0,
                        });
                    }
                    Ok(midi as u8)
                })
                .collect()
        }
        MelodyInput::Pitches(pitches) => {
            if pitches.is_empty() {
                return Err(HarmonizeError::EmptyMelody);
            }
            pitches.iter()
                .map(|&p| {
                    let target = p as i16 + options.top_voice_offset as i16;
                    if target < 0 || target > 127 {
                        return Err(HarmonizeError::NoCandidatesForPosition {
                            position: 0,
                            top_midi: p,
                        });
                    }
                    Ok(target as u8)
                })
                .collect()
        }
    }
}
```

---

### Step 4: `crates/mt/src/harmonize/candidates.rs`

```rust
use crate::quintal::{
    inversion_cycle, quintal_root, BaseSpace, VoicedChord,
};
use crate::quartal::{quartal_inversion_cycle, quartal_root};

use super::{DualityScope, HarmonizeError};

/// Enumerate all candidate VoicedChords for a given target top MIDI pitch.
pub(super) fn candidates_for_top(
    target_top_midi: u8,
    duality: DualityScope,
    space: &BaseSpace,
) -> Result<Vec<VoicedChord>, HarmonizeError> {
    let target_pc = target_top_midi % 12;
    let mut candidates = Vec::new();

    for pc_chord in space.chords() {
        if !pc_chord.pcs.contains(&target_pc) {
            continue;
        }

        if matches!(duality, DualityScope::QuintalOnly | DualityScope::Both) {
            if let Ok(q_root) = quintal_root(pc_chord, 0) {
                for inv in inversion_cycle(&q_root) {
                    if inv.pitches[3] % 12 == target_pc {
                        candidates.push(shift_to_top(&inv, target_top_midi));
                        break;
                    }
                }
            }
        }

        if matches!(duality, DualityScope::QuartalOnly | DualityScope::Both) {
            if let Ok(qv_root) = quartal_root(pc_chord, 0) {
                for inv in quartal_inversion_cycle(&qv_root) {
                    if inv.0.pitches[3] % 12 == target_pc {
                        candidates.push(shift_to_top(&inv.0, target_top_midi));
                        break;
                    }
                }
            }
        }
    }

    Ok(candidates)
}

/// Shift a VoicedChord vertically so pitches[3] == target_midi.
fn shift_to_top(chord: &VoicedChord, target_midi: u8) -> VoicedChord {
    let delta = target_midi as i32 - chord.pitches[3] as i32;
    debug_assert!(delta % 12 == 0, "shift_to_top: PC mismatch");
    let shifted = chord.pitches.map(|p| (p as i32 + delta) as u8);
    VoicedChord { pitches: shifted }
}
```

**Key insight:** `shift_to_top` bypasses `VoicedChord::new()` validation because an octave shift of an ascending sequence is still ascending. We directly construct with the struct literal since `pitches` is `pub`. The `debug_assert!` catches misuse in tests.

---

### Step 5: `crates/mt/src/harmonize/viterbi.rs`

The k-best Viterbi DP:

```rust
use crate::quintal::VoicedChord;
use crate::voice_leading::min_voiced_chord_l1;

use super::Harmonization;

/// Internal path state for k-best tracking.
#[derive(Clone)]
struct PathState {
    cost: u32,
    prev_candidate: Option<usize>,
    prev_path: Option<usize>,
}

/// Run the top-K Viterbi algorithm over layered candidate sets.
pub(super) fn top_k_viterbi(
    layers: &[Vec<VoicedChord>],
    k: usize,
) -> Vec<Harmonization> {
    if layers.is_empty() || k == 0 {
        return Vec::new();
    }

    let n = layers.len();

    // dp[layer][candidate] = Vec<PathState>, sorted by cost ascending, max len k
    let mut dp: Vec<Vec<Vec<PathState>>> = Vec::with_capacity(n);

    // Layer 0: each candidate starts with cost 0, no predecessor
    let first_layer: Vec<Vec<PathState>> = layers[0]
        .iter()
        .map(|_| vec![PathState { cost: 0, prev_candidate: None, prev_path: None }])
        .collect();
    dp.push(first_layer);

    // Forward pass: layers 1..n
    for layer_idx in 1..n {
        let mut layer_dp: Vec<Vec<PathState>> = Vec::with_capacity(layers[layer_idx].len());

        for (c_new_idx, c_new) in layers[layer_idx].iter().enumerate() {
            let mut candidates_for_state: Vec<PathState> = Vec::new();

            for (c_prev_idx, c_prev) in layers[layer_idx - 1].iter().enumerate() {
                let edge_cost = min_voiced_chord_l1(c_prev, c_new);

                for (p_idx, p_state) in dp[layer_idx - 1][c_prev_idx].iter().enumerate() {
                    candidates_for_state.push(PathState {
                        cost: p_state.cost + edge_cost,
                        prev_candidate: Some(c_prev_idx),
                        prev_path: Some(p_idx),
                    });
                }
            }

            // Sort by cost, keep only the best k
            candidates_for_state.sort_by_key(|ps| ps.cost);
            candidates_for_state.truncate(k);
            layer_dp.push(candidates_for_state);
        }

        dp.push(layer_dp);
    }

    // Gather the global best K paths from the final layer
    let last = n - 1;
    let mut finals: Vec<(u32, usize, usize)> = Vec::new(); // (cost, candidate_idx, path_idx)
    for (c_idx, paths) in dp[last].iter().enumerate() {
        for (p_idx, ps) in paths.iter().enumerate() {
            finals.push((ps.cost, c_idx, p_idx));
        }
    }
    finals.sort_by_key(|&(cost, _, _)| cost);
    finals.truncate(k);

    // Backtrack to reconstruct each path
    finals.iter().map(|&(total_cost, mut c_idx, mut p_idx)| {
        let mut chord_indices: Vec<usize> = Vec::with_capacity(n);
        chord_indices.push(c_idx);

        for layer_idx in (1..n).rev() {
            let state = &dp[layer_idx][c_idx][p_idx];
            c_idx = state.prev_candidate.unwrap();
            p_idx = state.prev_path.unwrap();
            chord_indices.push(c_idx);
        }
        chord_indices.reverse();

        let chords: Vec<VoicedChord> = chord_indices
            .iter()
            .enumerate()
            .map(|(layer, &ci)| layers[layer][ci])
            .collect();

        let per_step_movements: Vec<u32> = chords
            .windows(2)
            .map(|w| min_voiced_chord_l1(&w[0], &w[1]))
            .collect();

        Harmonization {
            chords,
            per_step_movements,
            total_movement: total_cost,
        }
    }).collect()
}
```

---

### Step 6: Wire `harmonize_melody` together in `mod.rs`

The top-level function:

```rust
pub fn harmonize_melody(
    melody: MelodyInput,
    options: HarmonizeOptions,
) -> Result<Vec<Harmonization>, HarmonizeError> {
    if options.k == 0 {
        return Ok(Vec::new());
    }

    let targets = canonicalize::canonicalize_melody(&melody, &options)?;
    let space = crate::quintal::BaseSpace::new();

    let mut layers: Vec<Vec<VoicedChord>> = Vec::with_capacity(targets.len());
    for (pos, &target) in targets.iter().enumerate() {
        let cands = candidates::candidates_for_top(target, options.duality, &space)?;
        if cands.is_empty() {
            return Err(HarmonizeError::NoCandidatesForPosition {
                position: pos,
                top_midi: target,
            });
        }
        layers.push(cands);
    }

    Ok(viterbi::top_k_viterbi(&layers, options.k))
}
```

---

### Step 7: Register in `lib.rs`

Add `pub mod harmonize;` to `crates/mt/src/lib.rs` (alphabetically between `harmony` and `interval`).

---

### Step 8: Tests

**File:** `crates/mt/tests/harmonize/mod.rs`
```rust
mod test_harmonize;
```

**File:** `crates/mt/tests/harmonize/test_harmonize.rs`

11 tests per design doc:

1. `test_canonicalize_melody_pitches_with_default_offset` — `Pitches(vec![72, 76, 79])` + offset -12 → `[60, 64, 67]`
2. `test_canonicalize_melody_pcs_with_default_offset` — `PitchClasses(vec![0, 4, 7])`, melody_octave=5, offset=-12 → `[60, 64, 67]`
3. `test_candidates_for_c4_with_quintal_only` — assert 76 candidates, all with `pitches[3] == 60`
4. `test_candidates_for_c4_with_both_dualities` — assert 152 candidates
5. `test_top_voice_pinned_for_short_melody` — 3-note melody, every chord in every result has correct top voice
6. `test_total_movement_is_monotonic_in_returned_order` — K=10, `total_movement` values non-decreasing
7. `test_repeated_notes_admit_zero_movement_step` — melody `[C, C]` (same pitch twice), best result has `total_movement == 0`
8. `test_quartal_only_excludes_quintal_voicings` — 1-note melody with `QuartalOnly`, all candidates have quartal-range raw intervals
9. `test_empty_melody_errors` — `EmptyMelody`
10. `test_invalid_pitch_class_errors` — `PitchClasses(vec![13])` → `InvalidPitchClass(13)`
11. `test_default_options_match_documented_defaults` — sanity check on `Default` impl values

**Register in `tests/tests.rs`:** add `mod harmonize;`

---

### Step 9: Doctest on `harmonize_melody`

The docstring example in the design doc is the doctest. It exercises `PitchClasses(vec![0, 4, 7])` with `HarmonizeOptions::default()`.

---

## Implementation Order

1. Add `thiserror = "2"` to `Cargo.toml`
2. Create `crates/mt/src/harmonize/mod.rs` with all public types and `harmonize_melody`
3. Create `crates/mt/src/harmonize/canonicalize.rs`
4. Create `crates/mt/src/harmonize/candidates.rs`
5. Create `crates/mt/src/harmonize/viterbi.rs`
6. Add `pub mod harmonize;` to `lib.rs`
7. `cargo check` — verify compilation
8. Create test files and register
9. `cargo test` — all tests pass
10. `cargo clippy -- -D warnings` — lint clean
11. `cargo doc --no-deps` — docs build, no broken links

---

## Design Decisions (resolved per doc recommendations)

| Question | Resolution |
|----------|-----------|
| Module path | `crates/mt/src/harmonize/mod.rs` (top-level) |
| `InsufficientProgressions` | Keep variant defined, never returned (Option A — return what's available) |
| Single-note sort | Insertion order from `candidates_for_top` |
| `melody_octave` default | 5 (target top lands at octave 4 after −12 offset) |
| `shift_to_top` visibility | Private helper (`fn`, not `pub`) |
| Performance | No caching; trivial at expected scale |

---

## Verification

```bash
cargo test                          # all tests pass (580+ expected)
cargo clippy -- -D warnings         # lint clean
cargo doc --no-deps                 # docs build, no broken intra-doc links

# Specific new tests
cargo test harmonize
cargo test test_candidates_for_c4
cargo test test_total_movement
```

---

## Acceptance Criteria (from design doc)

- All public types and `harmonize_melody` compile with full rustdoc including `# Errors` and `# Examples`
- All 11 tests pass
- Doctest passes
- `cargo clippy -- -D warnings` clean
- `cargo doc --no-deps` produces complete docs for the `harmonize` module with no broken intra-doc links
- Reference sketch ready for Duncan's review before Phase 2


## Verification and exit interpretation

The source acceptance criteria, commands and expected values above retain their historical meaning. This migration checks extraction and byte preservation; it does not rerun or independently accept historical implementation. Historical acceptance is unknown unless an attributed record says otherwise. See `ledger.md`.

## Version history

- 2026-12-08 v1.0 — Faithful historical extraction under the Operator’s migration override.

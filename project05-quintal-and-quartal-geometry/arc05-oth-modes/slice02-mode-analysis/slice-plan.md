# Collection, verification and parent scales

Status: historical-reconstructed-unverified. Reconstructed on 2026-12-08 from surviving source at `12dc43f2648333edff2a89a9b57052ee8cd56202`. This is a historical planning record, not a new execution assignment.

## Source authority and preserved evidence

Source text below is extracted from an original preserved elsewhere in this project; its original path is named at each extract. Resolve the exact preserved destination using `migration-manifest.json`.

Original references, source metadata and historical instructions remain unchanged in the original. Extracts below retain the source wording; this wrapper supplies migration context only. No `cc-prompt.md` is fabricated.

## Historical scope and method

Original source: `docs/superpowers/plans/2026-04-12-oth-modes-scales.md`.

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

Original source: `docs/superpowers/plans/2026-04-12-oth-modes-scales.md`.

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

Original source: `docs/superpowers/plans/2026-04-12-oth-modes-scales.md`.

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


## Verification and exit interpretation

The source acceptance criteria, commands and expected values above retain their historical meaning. This migration checks extraction and byte preservation; it does not rerun or independently accept historical implementation. Historical acceptance is unknown unless an attributed record says otherwise. See `ledger.md`.

## Version history

- 2026-12-08 v1.0 — Faithful historical extraction under the Operator’s migration override.

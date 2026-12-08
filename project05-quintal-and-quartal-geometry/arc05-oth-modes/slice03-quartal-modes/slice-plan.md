# Quartal-native modes

Status: historical-reconstructed-unverified. Reconstructed on 2026-12-08 from surviving source at `12dc43f2648333edff2a89a9b57052ee8cd56202`. This is a historical planning record, not a new execution assignment.

## Source authority and preserved evidence

Source text below is extracted from an original preserved elsewhere in this project; its original path is named at each extract. Resolve the exact preserved destination using `migration-manifest.json`.

Original references, source metadata and historical instructions remain unchanged in the original. Extracts below retain the source wording; this wrapper supplies migration context only. No `cc-prompt.md` is fabricated.

## Historical scope and method

Original source: `docs/superpowers/plans/2026-04-12-oth-modes-scales.md`.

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


## Verification and exit interpretation

The source acceptance criteria, commands and expected values above retain their historical meaning. This migration checks extraction and byte preservation; it does not rerun or independently accept historical implementation. Historical acceptance is unknown unless an attributed record says otherwise. See `ledger.md`.

## Version history

- 2026-12-08 v1.0 — Faithful historical extraction under the Operator’s migration override.

# CLI, JSON and integration

Status: historical-reconstructed-unverified. Reconstructed on 2026-12-08 from surviving source at `12dc43f2648333edff2a89a9b57052ee8cd56202`. This is a historical planning record, not a new execution assignment.

## Source authority and preserved evidence

Source text below is extracted from an original preserved elsewhere in this project; its original path is named at each extract. Resolve the exact preserved destination using `migration-manifest.json`.

Original references, source metadata and historical instructions remain unchanged in the original. Extracts below retain the source wording; this wrapper supplies migration context only. No `cc-prompt.md` is fabricated.

## Historical scope and method

Original source: `docs/superpowers/plans/2026-04-12-oth-modes-scales.md`.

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

Original source: `docs/superpowers/plans/2026-04-12-oth-modes-scales.md`.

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

Original source: `docs/superpowers/plans/2026-04-12-oth-modes-scales.md`.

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

Original source: `docs/superpowers/plans/2026-04-12-oth-modes-scales.md`.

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


## Verification and exit interpretation

The source acceptance criteria, commands and expected values above retain their historical meaning. This migration checks extraction and byte preservation; it does not rerun or independently accept historical implementation. Historical acceptance is unknown unless an attributed record says otherwise. See `ledger.md`.

## Version history

- 2026-12-08 v1.0 — Faithful historical extraction under the Operator’s migration override.

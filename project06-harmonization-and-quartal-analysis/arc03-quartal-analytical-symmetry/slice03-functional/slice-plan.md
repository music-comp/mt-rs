# OTH4 T2: functional

Status: historical-reconstructed-unverified. Reconstructed on 2026-12-08 from surviving source at `12dc43f2648333edff2a89a9b57052ee8cd56202`. This is a historical planning record, not a new execution assignment.

Surviving implementer ledger is attestation, not independent acceptance.

## Source authority and preserved evidence

- `docs/design/06-final/0010-oth4-t2-implementation-spec.md` → [`historical-primary`](artifacts/originals/docs/design/06-final/0010-oth4-t2-implementation-spec.md); SHA-256 `225f3c5cc511a182d3662d2efea20d415f687f9d488ff7b2217d751b7113b1f2`.
- `docs/dev/quartal/0007-oth4-t2-quartal-functional-implementation-plan.md` → [`historical-primary`](artifacts/originals/docs/dev/quartal/0007-oth4-t2-quartal-functional-implementation-plan.md); SHA-256 `f9ad0aee9ec517af24baf6dcaa5b19b5de41e0c23f67c6258db11c13e5a43098`.
- `oth4/oth4-T2-ledger.md` → [`historical-doer-attestation`](artifacts/originals/oth4/oth4-T2-ledger.md); SHA-256 `3947f59d6cc742884e1d3979b3356ef562e023a13c0685e46fe138e512090590`.

Original references, source metadata and historical instructions remain unchanged in the original. Extracts below retain the source wording; this wrapper supplies migration context only. No `cc-prompt.md` is fabricated.

## Historical scope and method

Original source: `docs/design/06-final/0010-oth4-t2-implementation-spec.md`.

# oth4 — T2 Implementation Spec

**Status:** Ready for handoff to Claude Code, 2026-05-04
**Phase:** T2 (third of five tooling phases for the OTH4 programme)
**Anchor docs:** [PLAN.md](./PLAN.md) §6, [oth4-00-tooling.md](./oth4-00-tooling.md) §3.1
**Predecessor:** [`oth4-T1-spec.md`](./oth4-T1-spec.md) — T1 merged 2026-05-04, branch `feat/oth4-t1-quartal-display-centrality`
**Repository:** `mt-rs` (Rust music-theory library)

---

## 1. Context (just enough)

T0 added `quartal/duality.rs` and `quartal/verification.rs`. T1 added `quartal/display.rs` and `quartal/centrality.rs`. T2 closes the last analytical-symmetry gap: a quartal-side **functional grammar** module, mirroring `crates/mt/src/quintal/functional.rs`.

After T2 lands, the quartal module has full analytical symmetry with quintal on five surfaces (`duality`, `verification`, `display`, `centrality`, `functional`). T3 (MCP tool exposure) and T4 (the walkthrough) follow. The walkthrough is the natural place to discover whether any further analytical helpers are needed; T2 deliberately ships a small, focused surface and defers speculative additions.

The quintal functional module defines two perspective-invariant types — `FunctionalRegion` (Summit, Plateau, Slope, Valley, Saddle, Precipice, Narrows) and `Pathway` (Cadence, Departure) — plus an `Orbit::functional_region()` extension method and `Pathway::region_sequence()` / `Pathway::all()` accessors. T2 re-exports the two types through `quartal::functional`, adds the symmetric extension method `QuartalOrbit::functional_region()`, and adds two free functions for quartal-labelled orbit-list queries that the walkthrough documents will need.

T2 is the smallest of the three tooling phases so far — estimated ~80 source lines + ~80 test lines, well under T1's footprint.

---

## 2. Files to Create

| Path | Purpose |
|---|---|
| `crates/mt/src/quartal/functional.rs` | Quartal-perspective functional grammar |
| `crates/mt/tests/quartal/test_functional.rs` | Integration tests for the new module |

## 3. Files to Modify

| Path | Change |
|---|---|
| `crates/mt/src/quartal/mod.rs` | Declare `mod functional;`; add one `pub use` block |
| `crates/mt/tests/quartal/mod.rs` | Add `mod test_functional;` |

The `mod` declarations are alphabetical; insert as appropriate. **No other files** should change.

---

## 4. Spec — `crates/mt/src/quartal/functional.rs`

### 4.1 Module-level intent

Quartal-perspective functional grammar. The mathematical content — the seven landform regions, the orbit-to-region mapping, the two canonical pathways — is perspective-invariant and lives in `crate::quintal::functional`. This module re-exports both enums and adds quartal-specific ergonomics: an extension method on `QuartalOrbit` and two free helpers for narrative-document orbit-list queries.

Module docstring should make the symmetry with `crate::quintal::functional` explicit and explain that regions and pathways are perspective-invariant by design.

### 4.2 Public surface

```rust
//! Quartal-perspective functional grammar — symmetric counterpart to
//! [`crate::quintal::functional`].
//!
//! The seven [`FunctionalRegion`] variants and two [`Pathway`] variants are
//! perspective-invariant — they describe the *topographic role* of an
//! orbit (Summit, Saddle, Slope, …), not its interval structure. Both
//! types are re-exported as-is from quintal. This module adds quartal-side
//! ergonomics: [`QuartalOrbit::functional_region`] as an extension method,
//! and two free functions returning quartal-labelled orbit lists.
//!
//! Region-level queries (e.g. "which quartal orbits live on the Slope?")
//! and pathway-level queries (e.g. "what is the quartal stop list for the
//! Cadence pathway?") are the primary use cases the walkthrough documents
//! will exercise.

use super::orbit::QuartalOrbit;

// Re-exports of perspective-invariant types from quintal.

/// The seven OTH functional regions.
///
/// Re-exported from [`crate::quintal::functional::FunctionalRegion`].
/// The regions describe topographic role on the shared base-space graph —
/// they are perspective-invariant. The same orbit, read in either quintal
/// or quartal vocabulary, lives in the same region.
pub use crate::quintal::FunctionalRegion;

/// A canonical OTH functional pathway.
///
/// Re-exported from [`crate::quintal::functional::Pathway`].
/// Pathway region sequences are perspective-invariant.
pub use crate::quintal::Pathway;

impl QuartalOrbit {
    /// Return the [`FunctionalRegion`] this orbit belongs to.
    ///
    /// Symmetric counterpart to [`crate::quintal::Orbit::functional_region`].
    /// Delegates via [`QuartalOrbit::to_quintal`] to maintain a single source
    /// of truth for the orbit-to-region mapping.
    ///
    /// # Examples
    ///
    /// ```
    /// use music_comp_mt::quartal::{FunctionalRegion, QuartalOrbit};
    ///
    /// assert_eq!(QuartalOrbit::Q555.functional_region(), FunctionalRegion::Summit);
    /// assert_eq!(QuartalOrbit::Q646.functional_region(), FunctionalRegion::Saddle);
    /// // Asymmetric orbits map correctly too:
    /// assert_eq!(QuartalOrbit::Q554.functional_region(), FunctionalRegion::Plateau);
    /// ```
    #[must_use]
    pub fn functional_region(&self) -> FunctionalRegion {
        self.to_quintal().functional_region()
    }
}

/// All quartal orbits that belong to a given functional region.
///
/// Returns the orbits in [`QuartalOrbit::all`] declaration order. The
/// returned `Vec` length matches the canonical region sizes:
/// Summit (1), Plateau (2), Slope (4), Valley (3), Saddle (1),
/// Precipice (2), Narrows (1) — totalling 14.
///
/// # Examples
///
/// ```
/// use music_comp_mt::quartal::{quartal_orbits_in, FunctionalRegion, QuartalOrbit};
///
/// assert_eq!(quartal_orbits_in(FunctionalRegion::Summit), vec![QuartalOrbit::Q555]);
/// assert_eq!(quartal_orbits_in(FunctionalRegion::Saddle), vec![QuartalOrbit::Q646]);
/// assert_eq!(quartal_orbits_in(FunctionalRegion::Slope).len(), 4);
/// ```
#[must_use]
pub fn quartal_orbits_in(region: FunctionalRegion) -> Vec<QuartalOrbit> {
    QuartalOrbit::all()
        .iter()
        .filter(|orbit| orbit.functional_region() == region)
        .copied()
        .collect()
}

/// The quartal-labelled stop list for a canonical [`Pathway`].
///
/// Returns one entry per region in [`Pathway::region_sequence`], pairing
/// the region with all quartal orbits in that region (in
/// [`QuartalOrbit::all`] declaration order). Used directly by the
/// walkthrough documents to render pathway tables in quartal vocabulary.
///
/// For [`Pathway::Cadence`] the returned slice has length 3 (Saddle →
/// Slope → Summit). For [`Pathway::Departure`] the length is 4
/// (Summit → Plateau → Slope → Saddle).
///
/// # Examples
///
/// ```
/// use music_comp_mt::quartal::{quartal_pathway_stops, FunctionalRegion, Pathway, QuartalOrbit};
///
/// let stops = quartal_pathway_stops(Pathway::Cadence);
/// assert_eq!(stops.len(), 3);
/// assert_eq!(stops[0].0, FunctionalRegion::Saddle);
/// assert_eq!(stops[0].1, vec![QuartalOrbit::Q646]);
/// assert_eq!(stops[2].0, FunctionalRegion::Summit);
/// assert_eq!(stops[2].1, vec![QuartalOrbit::Q555]);
/// ```
#[must_use]
pub fn quartal_pathway_stops(pathway: Pathway) -> Vec<(FunctionalRegion, Vec<QuartalOrbit>)> {
    pathway
        .region_sequence()
        .iter()
        .map(|&region| (region, quartal_orbits_in(region)))
        .collect()
}
```

### 4.3 Implementation notes

- The `QuartalOrbit::functional_region` body delegates to `self.to_quintal().functional_region()` — a one-line bridge. Decision **D-quartal-T2-001**: prefer delegation over a direct 14-arm `match` block, on the grounds that no new mathematics is introduced and the orbit-to-region mapping has a single source of truth in `quintal/functional.rs`. Document this in the rustdoc.
- `quartal_orbits_in` filters `QuartalOrbit::all()` by region. The order is `QuartalOrbit::all()` declaration order — match the convention used by the quintal tests' tables (which iterate orbits in `Orbit::all()` order).
- `quartal_pathway_stops` composes `Pathway::region_sequence()` with `quartal_orbits_in` — a five-line implementation. No additional state; pathway data is already canonical in quintal.
- Both free functions get `#[must_use]`. The extension method on `QuartalOrbit` also gets `#[must_use]` (matches `quintal::Orbit::functional_region`'s implicit pattern even though that method doesn't carry the attribute — we are *adding* the convention here per the T1 lesson).
- Every public item gets a runnable doctest (T1 lesson; spec §12 reaffirmed). Docstring examples should include at least one *asymmetric* orbit (Q554 or similar) to keep the asymmetric-coverage discipline visible even though the mapping is direct lookup.
- No new types, no new dependencies.

---

## 5. Spec — `crates/mt/src/quartal/mod.rs` updates

### 5.1 Add module declaration

Insert `functional` alphabetically (after `error`, before `interval`) in the existing `mod` block:

```rust
mod centrality;
mod constructors;
mod conversion;
mod display;
mod duality;
mod error;
mod functional;          // <-- new
mod interval;
mod modes;
mod orbit;
mod types;
mod verification;
mod voicing;
```

### 5.2 Add public re-export block

Insert after the `pub use error::QuartalError;` line and before `pub use interval::{...}`:

```rust
pub use functional::{
    quartal_orbits_in, quartal_pathway_stops, FunctionalRegion, Pathway,
};
```

(Four symbols, alphabetised within the brace.)

### 5.3 Do not modify

- Existing module declarations or `pub use` blocks (T0 and T1 left them in good shape).
- The `base_space()` helper.
- The bottom-of-file `pub use crate::quintal::...` block. `FunctionalRegion` and `Pathway` are now reachable as `crate::quartal::FunctionalRegion` / `crate::quartal::Pathway` via the new functional re-export — and **also** indirectly via `crate::quintal::FunctionalRegion`. Per the T1-locked-in convention (perspective-specific views go through their topical submodule, perspective-invariant infrastructure stays in the bottom-of-file `pub use crate::quintal::*` block), `FunctionalRegion` lives in `quartal::functional` because it is a *functional-grammar* concern even though the values themselves are perspective-invariant. There is no existing `pub use crate::quintal::FunctionalRegion` to compete with; no deduplication is required.

---

## 6. Spec — Tests

### 6.1 `crates/mt/tests/quartal/test_functional.rs`

Test cases (all should pass):

| Test | Assertion |
|---|---|
| `test_all_14_quartal_orbits_map_to_correct_region` | Table-driven: every `QuartalOrbit` variant maps to the expected `FunctionalRegion`. Includes asymmetric variants (Q554 → Plateau, Q655 → Slope, Q654 → Slope, Q564 → Slope, Q645 → Slope, Q445 → Precipice) — this is the analog of the asymmetric-chord regression test from T0/T1, ensuring no asymmetric orbit is mis-classified. |
| `test_quartal_orbits_in_summit` | `quartal_orbits_in(Summit) == vec![Q555]`. |
| `test_quartal_orbits_in_plateau` | Returns 2 orbits including Q545 and Q554. |
| `test_quartal_orbits_in_slope` | Returns 4 orbits including Q645, Q655, Q654, Q564. |
| `test_quartal_orbits_in_valley` | Returns 3 orbits including Q565, Q464, Q454. |
| `test_quartal_orbits_in_saddle` | `quartal_orbits_in(Saddle) == vec![Q646]`. |
| `test_quartal_orbits_in_precipice` | Returns 2 orbits including Q446 and Q445. |
| `test_quartal_orbits_in_narrows` | `quartal_orbits_in(Narrows) == vec![Q656]`. |
| `test_quartal_orbits_in_partition_is_complete` | Across all 7 regions, every `QuartalOrbit` variant appears in exactly one region's list; total cardinality is 14. |
| `test_quartal_pathway_stops_cadence` | Cadence pathway has 3 stops: (Saddle, [Q646]) → (Slope, 4 orbits) → (Summit, [Q555]). |
| `test_quartal_pathway_stops_departure` | Departure pathway has 4 stops in order: Summit → Plateau → Slope → Saddle. |
| `test_quartal_pathway_stops_match_region_sequence` | For both pathways, the stop count and region sequence match `Pathway::region_sequence()`, and each stop's orbit list equals `quartal_orbits_in(region)`. |
| `test_functional_region_re_export` | `crate::quartal::FunctionalRegion::Summit` is reachable; the `Display` impl renders `"Summit"`. |
| `test_pathway_re_export` | `crate::quartal::Pathway::Cadence` is reachable; `Display` renders `"Cadence"`. |

### 6.2 Test module wiring

Update `crates/mt/tests/quartal/mod.rs` to add `mod test_functional;` in alphabetical position. After insertion, the block should be:

```rust
mod test_centrality;
mod test_constructors;
mod test_display;
mod test_duality;
mod test_functional;
mod test_modes;
mod test_quartal_quintal_identity;
mod test_root_constructors;
mod test_types;
mod test_verification;
mod test_voicing;
```

---

## 7. Acceptance Criteria

T2 is complete when **all** of the following hold:

- [ ] `cargo build` succeeds with no new warnings.
- [ ] `cargo build --features midi` succeeds with no new warnings.
- [ ] `cargo test` passes — current main is **829 passing** (post-T1); after T2 the count should be **829 + N** where N is the number of new tests added (at least 14 integration + 3 doctests = 17 expected).
- [ ] `cargo test --features midi` passes with the same delta from baseline 834.
- [ ] `cargo clippy --all-targets` produces **zero new warnings** (current baseline is zero).
- [ ] `cargo clippy --all-targets --features midi` likewise.
- [ ] `cargo doc --no-deps` produces zero missing-docs and zero broken intra-doc links on the new symbols.
- [ ] `cargo fmt --check` is clean.
- [ ] Every public function in `quartal/functional.rs` has `#[must_use]` and at least one runnable doctest.
- [ ] No changes to files outside `crates/mt/src/quartal/`, `crates/mt/tests/quartal/`, and the new ledger doc.
- [ ] Serde feature flag honoured on any new public types (none expected — T2 adds no new public types beyond the re-exports from quintal, which already carry their `cfg_attr` derives).

---

## 8. Ledger Report Template

After implementation, CC produces `oth4/oth4-T2-ledger.md` following the same template as T1. Reproduced here for self-containment:

```markdown
# oth4 — T2 Ledger Report

**Implementer:** Claude Code
**Date:** YYYY-MM-DD
**Branch / commit:** <branch>@<sha>
**Spec followed:** oth4-T2-spec.md
**Plan followed:** docs/dev/quartal/<NNNN>-oth4-t2-...-plan.md

## 1. Summary
One paragraph: what was built, anything notable.

## 2. Files Created
List each new file with line count.

## 3. Files Modified
List each modified file with a one-sentence change summary.

## 4. Public API Surface Added
Every new public symbol, by module. List re-exports separately.

## 5. Tests Added
Per file, list test name and one-line description.

## 6. Test Results
- `cargo test`: <pass count>/<total>, time
- `cargo test --features midi`: <pass count>/<total>, time
- `cargo clippy --all-targets`: <warning count> (expected 0)
- `cargo clippy --all-targets --features midi`: <warning count>
- `cargo doc --no-deps`: <missing-doc count> + <broken-link count> (both expected 0)
- `cargo fmt --check`: clean / not clean

## 7. Specced but Skipped
Any item from §2–§6 of the spec that was *not* delivered, with rationale.

## 8. Added Beyond Spec
Any code or test added that the spec did not request, with rationale.

## 9. Judgment Calls
Any decisions where the spec was ambiguous and CC made a choice. Document
the choice and why.

## 10. Open Questions
Anything the implementer wants Duncan / Claude to resolve before T3.
```

---

## 9. Out of Scope (do not do)

- ❌ Adding any module other than `functional.rs`.
- ❌ Modifying `crates/mt/src/quintal/` in any way.
- ❌ Adding MCP tools — that's T3.
- ❌ Adding speculative narrative-helper structs (e.g. `QuartalFunctionalSummary`, `QuartalRegionDetail`, etc.). The walkthrough (T4) is the natural place to evaluate whether such structs are needed; designing them speculatively risks importing assumptions the walkthrough doesn't actually need.
- ❌ Implementing a direct 14-arm `match` for `QuartalOrbit::functional_region`. Use delegation (D-quartal-T2-001) — single source of truth for the orbit-to-region mapping.
- ❌ Adding new `Display` impls. The re-exported `FunctionalRegion` and `Pathway` already have their `Display` impls from quintal; those carry through transparently.
- ❌ Updating `CLAUDE.md` to correct the stale `module_inception` warning expectation (carried forward from T0 / T1 ledger §10).
- ❌ Refactoring existing quartal modules.
- ❌ Adding new dependencies to `Cargo.toml`.

If a spec point is unclear during implementation, prefer "do less, document the question in §9 of the ledger" over expanding scope.

---

## 10. Style Notes (T2 conventions, locked from T0/T1)

- Match existing rustdoc conventions: triple-slash, intra-doc links via `[Type]`, examples on each public function (mirror `quintal/functional.rs` and the T1 doctest discipline).
- `#[must_use]` on all four new public items (the inherent method on `QuartalOrbit` plus the two free functions; the re-exports inherit their attributes from quintal).
- Use `super::` for sibling modules within `quartal/`, and `crate::quintal` for cross-module references.
- The Rust SKILL referenced in `crates/mt/CLAUDE.md` (`assets/ai/rust/SKILL.md`) is authoritative for general Rust style.
- Doctest examples in §4.2 include at least one asymmetric orbit (Q554) — keep that discipline. The implementation rustdoc's running examples should include all three flavours: a Summit (palindromic, single-orbit region), a Saddle (palindromic, single-orbit region), and an asymmetric orbit (Q554 → Plateau).

---

## 11. Decisions Recorded in This Spec

For convenient reference in the ledger:

| ID | Decision | Rationale |
|---|---|---|
| D-quartal-T2-001 | `QuartalOrbit::functional_region` delegates to `self.to_quintal().functional_region()` rather than re-implementing a 14-arm match. | No new mathematics; single source of truth for the orbit-to-region mapping; `to_quintal` is already public and free. |
| D-quartal-T2-002 | `FunctionalRegion` and `Pathway` are re-exposed from `quartal::functional`, **not** from the bottom-of-file `pub use crate::quintal::*` block. | Per T1-locked-in convention: topical-submodule wins for related symbols even when perspective-invariant. A reader looking for "quartal functional grammar" should find the types in `quartal::functional`, not by scanning the bottom of `mod.rs`. |
| D-quartal-T2-003 | T2 ships `QuartalOrbit::functional_region`, `quartal_orbits_in`, and `quartal_pathway_stops` only. No `QuartalFunctionalSummary`-style speculative struct. | Symmetric with T1's deferral of `QuartalCentralitySummary`. Walkthrough (T4) drives any such design. |
| D-quartal-T2-004 | T2 does not edit `CLAUDE.md`. The stale `module_inception` warning expectation is now flagged in three consecutive ledger reports; landing it as a separate one-line commit is preferred. | Same rationale as T1's D-quartal-T1-004; coupling unrelated cleanup to T2 expands scope. |

---

## 12. Estimated Effort

Spec author's estimate: **1–1.5 hours** of focused implementation + test work for an experienced Rust developer with the codebase loaded. This is the smallest of the three tooling phases so far.

- Source: ~80 lines (re-exports + 3 functions, including substantial rustdoc + doctests).
- Tests: ~80 lines (14 integration tests, mostly table-driven and small).
- Total ~160 lines, well under T1's ~310 source-and-test footprint.

If the implementation expands beyond ~250 lines total (excluding the ledger), that's a signal that scope has crept and §9 should be revisited.

---

## 13. T0/T1 Lessons Already Applied

For convenient reference — these are baked into the spec, no action required:

- **Baseline numbers cited live, not from CLAUDE.md.** Acceptance criteria reference 829/834, not "530+" or whatever CLAUDE.md says.
- **Asymmetric coverage discipline.** The 14-orbit table-driven test plus the explicit asymmetric examples in doctests (Q554 in `QuartalOrbit::functional_region` doctest) ensure asymmetric orbits aren't silently mis-classified. The orbit-to-region mapping is direct lookup so the bug surface is "wrong region for an orbit" — the table-driven test catches that.
- **Speculative-struct deferral.** Symmetric with T1's `QuartalCentralitySummary` deferral.
- **Topical-submodule re-export.** Locked in T1 §6 of the implementation review; D-quartal-T2-002 records the application here.
- **`#[must_use]` everywhere.** All four new items.
- **Doctests everywhere.** All public items.
- **`CLAUDE.md` cleanup explicitly out of scope.** Carried forward from T0/T1.

---

*End of oth4-T2-spec.md*

Original source: `docs/dev/quartal/0007-oth4-t2-quartal-functional-implementation-plan.md`.

# OTH4 — T2 Quartal Functional Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Add a quartal-perspective `functional` module to `crates/mt/src/quartal/`, mirroring `crates/mt/src/quintal/functional.rs`. Re-exports two perspective-invariant types from quintal (`FunctionalRegion`, `Pathway`) and adds three quartal-specific ergonomics: `QuartalOrbit::functional_region` (extension method) plus `quartal_orbits_in` and `quartal_pathway_stops` (free functions for narrative-document orbit-list queries).

**Architecture:** One thin perspective-layer module, ~80 lines. The mathematical content (the orbit-to-region mapping and the two canonical pathways) lives in quintal — `QuartalOrbit::functional_region` delegates to `self.to_quintal().functional_region()` (D-quartal-T2-001, single source of truth). The two free functions compose the orbit list and the pathway data already canonical in quintal.

**Tech Stack:** Rust 2024 (already on `edition = "2024"`), `crate::quintal::{FunctionalRegion, Pathway}` for the re-exports, `super::orbit::QuartalOrbit` for the extension method's receiver. No new dependencies. Adheres to the project's Rust skill (`assets/ai/rust/SKILL.md`): `#[must_use]` on every new public item, runnable doctest on every public item, intra-doc links to the dual quintal symbols.

**Source spec:** `docs/design/05-active/0010-oth4-t2-implementation-spec.md` (oth4-T2-spec).

**Predecessors:**
- T0 plan: `docs/dev/quartal/0005-oth4-t0-quartal-duality-verification-implementation-plan.md` (merged 2026-05-04)
- T1 plan: `docs/dev/quartal/0006-centrality-implementation-plan.md` (merged 2026-05-04)
- Post-T1 baseline: **829 tests / 0 clippy warnings / 0 doc warnings**.

---

## 1. Context

T0 added `quartal/duality.rs` and `quartal/verification.rs`. T1 added `quartal/display.rs` and `quartal/centrality.rs`. T2 closes the last analytical-symmetry gap: a quartal-side `functional` module mirroring `quintal/functional.rs`. After T2, the quartal module has full analytical symmetry with quintal on five surfaces (`duality`, `verification`, `display`, `centrality`, `functional`). T3 (MCP tool exposure) and T4 (the walkthrough) follow.

The quintal `functional.rs` already defines the two perspective-invariant types — `FunctionalRegion` (Summit, Plateau, Slope, Valley, Saddle, Precipice, Narrows) and `Pathway` (Cadence, Departure) — plus an inherent `Orbit::functional_region()` method and `Pathway::region_sequence()` / `Pathway::all()` accessors. T2 re-exports the two types through `quartal::functional`, adds the symmetric extension method `QuartalOrbit::functional_region()`, and adds two quartal-labelled orbit-list queries: `quartal_orbits_in` and `quartal_pathway_stops`.

Spec author estimates ~80 source lines + ~80 test lines (smallest of T0/T1/T2). Pre-recorded D-quartal-T2 decisions in spec §11; all four are direct adoptions of T0/T1 lessons.

---

## 2. Spec Findings (for CDC review)

The spec is well-prepared and pre-records four decisions in §11. The only finding worth flagging:

### F-T2-001 — `FunctionalRegion` / `Pathway` not currently re-exported from `crate::quartal`

**Spec §5.3 anticipates:** "There is no existing `pub use crate::quintal::FunctionalRegion` to compete with; no deduplication is required."

**Reality (`crates/mt/src/quartal/mod.rs`):** confirmed. The post-T1 bottom-of-file `pub use crate::quintal::{...}` block re-exports `BaseSpace, FiberClass, PcChord`, plus various betweenness / distance / geodesic / saddle helpers, but **not** `FunctionalRegion` or `Pathway`. Neither is currently reachable via `crate::quartal::*`.

**Resolution:** the spec's anticipated state matches reality. D-quartal-T2-002 (re-expose through `quartal::functional`) is straightforward — just add the new `pub use functional::{FunctionalRegion, Pathway, ...}` block; no cleanup of the bottom-of-file block. This finding is mostly a confirmation rather than a course-correction; it parallels the T1 plan's F-T1-001.

### F-T2-002 — Per-region orbit ordering is deterministic; tests should pin it exactly

**Spec §6.1 wording:** several tests use "Returns 2 orbits *including* Q545 and Q554" — "including" suggests the spec author wasn't certain of the deterministic order.

**Reality:** `quartal_orbits_in(region)` is implemented as `QuartalOrbit::all().iter().filter(...).copied().collect()`. `QuartalOrbit::all()` returns a fixed-order static slice (declaration order: `Q555, Q565, Q545, Q656, Q646, Q454, Q464, Q655, Q554, Q564, Q654, Q445, Q645, Q446`). So the per-region output is fully determined.

**Hand-derived per-region outputs** (filtering declaration order):

| Region | Output (declaration order) | Length |
|---|---|---|
| `Summit` | `[Q555]` | 1 |
| `Plateau` | `[Q545, Q554]` | 2 |
| `Slope` | `[Q655, Q564, Q654, Q645]` | 4 |
| `Valley` | `[Q565, Q454, Q464]` | 3 |
| `Saddle` | `[Q646]` | 1 |
| `Precipice` | `[Q445, Q446]` | 2 |
| `Narrows` | `[Q656]` | 1 |

Total: 14 ✓.

**Resolution:** the plan's test bodies use **exact equality** (`assert_eq!(quartal_orbits_in(region), vec![...])`) for every region, including the orderings derived above. Tighter than spec wording; catches any future regression in `QuartalOrbit::all()` ordering as a side-effect.

### F-T2-003 — Pathway stop counts and orderings (sanity check)

`Pathway::region_sequence` (defined in `quintal/functional.rs:73-87`):

- `Cadence`: `[Saddle, Slope, Summit]` → 3 stops
- `Departure`: `[Summit, Plateau, Slope, Saddle]` → 4 stops

So `quartal_pathway_stops(Cadence)` returns:

```
[
    (Saddle,   [Q646]),
    (Slope,    [Q655, Q564, Q654, Q645]),
    (Summit,   [Q555]),
]
```

And `quartal_pathway_stops(Departure)` returns:

```
[
    (Summit,   [Q555]),
    (Plateau,  [Q545, Q554]),
    (Slope,    [Q655, Q564, Q654, Q645]),
    (Saddle,   [Q646]),
]
```

These outputs flow directly from `quartal_orbits_in` per F-T2-002; the plan's pathway tests assert the structural shape (length, region ordering, first/last stops) plus a cross-check against `Pathway::region_sequence()`.

---

## 3. File Structure

```
crates/mt/src/quartal/
├── mod.rs                  # MODIFY: declare one new mod, add one pub-use block
└── functional.rs           # CREATE: ~80 lines, 2 re-exports + 1 inherent method + 2 free fns

crates/mt/tests/quartal/
├── mod.rs                  # MODIFY: declare one new test module
└── test_functional.rs      # CREATE: ~120 lines, 14 tests
```

Total: ~205 lines added across 4 files (excluding the ledger doc). Spec §12 caps at ~250; safely respected.

### Critical existing files / utilities to reuse (do not reinvent)

| Path | What | Why we use it |
|---|---|---|
| `crates/mt/src/quintal/functional.rs:7-43` | `FunctionalRegion` enum + `Display` impl | Re-exported via `quartal::functional` |
| `crates/mt/src/quintal/functional.rs:45-58` | `impl Orbit { fn functional_region(&self) -> FunctionalRegion }` | Single source of truth for the orbit-to-region mapping; quartal delegates here |
| `crates/mt/src/quintal/functional.rs:60-93` | `Pathway` enum + `region_sequence()` + `all()` | Re-exported + used by `quartal_pathway_stops` |
| `crates/mt/src/quartal/orbit.rs:131-148` | `QuartalOrbit::to_quintal(&self) -> Orbit` | The 1-line bridge for `QuartalOrbit::functional_region` (D-quartal-T2-001) |
| `crates/mt/src/quartal/orbit.rs:74-76` | `QuartalOrbit::all() -> &'static [QuartalOrbit; 14]` | Iteration source for `quartal_orbits_in` |

---

## 4. Tasks

### Task 1: Baseline check + register new (empty) module

**Files:**
- Create: `crates/mt/src/quartal/functional.rs` (initially empty stub)
- Modify: `crates/mt/src/quartal/mod.rs` (add one `mod` line)
- Create: `crates/mt/tests/quartal/test_functional.rs` (empty stub)
- Modify: `crates/mt/tests/quartal/mod.rs` (add one `mod` line)

This task wires up an empty module so subsequent compile/test cycles are fast and incremental.

- [ ] **Step 1.1: Confirm working tree + branch state**

Run: `git status -sb`
Expected: clean working tree on a fresh feature branch (e.g. `feat/oth4-t2-quartal-functional`). If still on `main`, create the branch:
`git checkout -b feat/oth4-t2-quartal-functional`

- [ ] **Step 1.2: Capture baseline test count**

Run: `cargo test 2>&1 | grep -E "^test result:"`
Expected (post-T1 merge): six "test result" lines summing to **829 passed**, 0 failed (58 lib unit + 86 + 619 + 34 + 6 + 26 doc).

Run: `cargo test --features midi 2>&1 | grep -E "^test result:"`
Expected: **834 passed** (63 lib unit + 86 + 619 + 34 + 6 + 26 doc).

Run: `cargo clippy --all-targets 2>&1 | grep -cE "^warning"`
Expected: **0**.

Run: `cargo doc --no-deps 2>&1 | grep -ciE "missing|broken"`
Expected: **0**.

Record all four numbers — the ledger §6 needs them.

- [ ] **Step 1.3: Create empty `functional.rs` stub**

Create `crates/mt/src/quartal/functional.rs` with only the module docstring:

```rust
//! Quartal-perspective functional grammar — symmetric counterpart to
//! [`crate::quintal::functional`].
//!
//! The seven [`FunctionalRegion`] variants and two [`Pathway`] variants are
//! perspective-invariant — they describe the *topographic role* of an
//! orbit (Summit, Saddle, Slope, …), not its interval structure. Both
//! types are re-exported as-is from quintal. This module adds quartal-side
//! ergonomics: [`super::orbit::QuartalOrbit::functional_region`] as an
//! extension method, and two free functions returning quartal-labelled
//! orbit lists.
//!
//! Region-level queries (e.g. "which quartal orbits live on the Slope?")
//! and pathway-level queries (e.g. "what is the quartal stop list for the
//! Cadence pathway?") are the primary use cases the walkthrough documents
//! will exercise.
```

- [ ] **Step 1.4: Wire `mod` declaration in `crates/mt/src/quartal/mod.rs`**

Current `mod` block (post-T1):
```rust
mod centrality;
mod constructors;
mod conversion;
mod display;
mod duality;
mod error;
mod interval;
mod modes;
mod orbit;
mod types;
mod verification;
mod voicing;
```

Insert `functional` between `error` and `interval` (alphabetical):

```rust
mod centrality;
mod constructors;
mod conversion;
mod display;
mod duality;
mod error;
mod functional;
mod interval;
mod modes;
mod orbit;
mod types;
mod verification;
mod voicing;
```

Do NOT add the `pub use` line yet — adding an empty re-export block now would emit "unused import" warnings.

- [ ] **Step 1.5: Create empty test stub**

Create `crates/mt/tests/quartal/test_functional.rs` with only:
```rust
extern crate music_comp_mt as theory;
```

- [ ] **Step 1.6: Wire test `mod` declaration**

`crates/mt/tests/quartal/mod.rs` post-T1 has ten entries. Insert `test_functional` between `test_duality` and `test_modes` (alphabetical):

```rust
mod test_centrality;
mod test_constructors;
mod test_display;
mod test_duality;
mod test_functional;
mod test_modes;
mod test_quartal_quintal_identity;
mod test_root_constructors;
mod test_types;
mod test_verification;
mod test_voicing;
```

- [ ] **Step 1.7: Verify the empty wiring compiles cleanly**

Run: `cargo build`
Expected: succeeds, 0 new warnings.

Run: `cargo test 2>&1 | grep -E "^test result:"`
Expected: same baseline (**829 passed**) — the new test file declares zero tests.

Run: `cargo clippy --all-targets 2>&1 | grep -cE "^warning"`
Expected: 0.

- [ ] **Step 1.8: Commit**

```bash
git add crates/mt/src/quartal/functional.rs \
        crates/mt/src/quartal/mod.rs \
        crates/mt/tests/quartal/test_functional.rs \
        crates/mt/tests/quartal/mod.rs
git commit -m "feat(quartal): scaffold functional module stub (oth4-T2)"
```

---

### Task 2: Implement `quartal::functional` (TDD)

**Files:**
- Modify: `crates/mt/src/quartal/functional.rs`
- Modify: `crates/mt/src/quartal/mod.rs` (add `pub use functional::{...}`)
- Modify: `crates/mt/tests/quartal/test_functional.rs`

The module exposes:

| Symbol | Origin | Notes |
|---|---|---|
| `pub use crate::quintal::FunctionalRegion` | Re-export | Perspective-invariant; carries `Display` and serde impls |
| `pub use crate::quintal::Pathway` | Re-export | Perspective-invariant; carries `Display`, `region_sequence`, `all` |
| `impl QuartalOrbit { pub fn functional_region(&self) -> FunctionalRegion }` | New extension method | Delegates to `self.to_quintal().functional_region()` (D-quartal-T2-001) |
| `pub fn quartal_orbits_in(region: FunctionalRegion) -> Vec<QuartalOrbit>` | New free fn | Filters `QuartalOrbit::all()` |
| `pub fn quartal_pathway_stops(pathway: Pathway) -> Vec<(FunctionalRegion, Vec<QuartalOrbit>)>` | New free fn | Composes `Pathway::region_sequence()` with `quartal_orbits_in` |

- [ ] **Step 2.1: Write failing tests in `tests/quartal/test_functional.rs`**

Replace the file contents with:

```rust
extern crate music_comp_mt as theory;

use theory::quartal::{
    quartal_orbits_in, quartal_pathway_stops, FunctionalRegion, Pathway, QuartalOrbit,
};

// ────────────────────────── QuartalOrbit::functional_region ─────────────────

/// Table-driven: every QuartalOrbit variant maps to the expected
/// FunctionalRegion. Includes asymmetric orbits (Q554, Q655, Q654, Q564,
/// Q645, Q445, Q446, Q565, Q464, Q454) — analog of the asymmetric-chord
/// regression discipline established in T0/T1.
#[test]
fn test_all_14_quartal_orbits_map_to_correct_region() {
    use FunctionalRegion::*;
    let expected: [(QuartalOrbit, FunctionalRegion); 14] = [
        (QuartalOrbit::Q555, Summit),
        // Plateau (palindromic + asymmetric):
        (QuartalOrbit::Q545, Plateau),
        (QuartalOrbit::Q554, Plateau),
        // Slope (all asymmetric):
        (QuartalOrbit::Q655, Slope),
        (QuartalOrbit::Q564, Slope),
        (QuartalOrbit::Q654, Slope),
        (QuartalOrbit::Q645, Slope),
        // Valley (palindromic):
        (QuartalOrbit::Q565, Valley),
        (QuartalOrbit::Q454, Valley),
        (QuartalOrbit::Q464, Valley),
        // Saddle:
        (QuartalOrbit::Q646, Saddle),
        // Precipice (asymmetric):
        (QuartalOrbit::Q445, Precipice),
        (QuartalOrbit::Q446, Precipice),
        // Narrows:
        (QuartalOrbit::Q656, Narrows),
    ];
    assert_eq!(expected.len(), 14);
    for (orbit, region) in expected {
        assert_eq!(
            orbit.functional_region(),
            region,
            "{:?} should map to {:?}",
            orbit,
            region
        );
    }
}

// ────────────────────────── quartal_orbits_in ───────────────────────────────

#[test]
fn test_quartal_orbits_in_summit() {
    assert_eq!(
        quartal_orbits_in(FunctionalRegion::Summit),
        vec![QuartalOrbit::Q555]
    );
}

#[test]
fn test_quartal_orbits_in_plateau() {
    assert_eq!(
        quartal_orbits_in(FunctionalRegion::Plateau),
        vec![QuartalOrbit::Q545, QuartalOrbit::Q554]
    );
}

#[test]
fn test_quartal_orbits_in_slope() {
    assert_eq!(
        quartal_orbits_in(FunctionalRegion::Slope),
        vec![
            QuartalOrbit::Q655,
            QuartalOrbit::Q564,
            QuartalOrbit::Q654,
            QuartalOrbit::Q645,
        ]
    );
}

#[test]
fn test_quartal_orbits_in_valley() {
    assert_eq!(
        quartal_orbits_in(FunctionalRegion::Valley),
        vec![QuartalOrbit::Q565, QuartalOrbit::Q454, QuartalOrbit::Q464]
    );
}

#[test]
fn test_quartal_orbits_in_saddle() {
    assert_eq!(
        quartal_orbits_in(FunctionalRegion::Saddle),
        vec![QuartalOrbit::Q646]
    );
}

#[test]
fn test_quartal_orbits_in_precipice() {
    assert_eq!(
        quartal_orbits_in(FunctionalRegion::Precipice),
        vec![QuartalOrbit::Q445, QuartalOrbit::Q446]
    );
}

#[test]
fn test_quartal_orbits_in_narrows() {
    assert_eq!(
        quartal_orbits_in(FunctionalRegion::Narrows),
        vec![QuartalOrbit::Q656]
    );
}

#[test]
fn test_quartal_orbits_in_partition_is_complete() {
    // Across all 7 regions, every QuartalOrbit variant must appear exactly
    // once; total cardinality is 14 (the size of QuartalOrbit::all()).
    use std::collections::BTreeSet;
    let regions = [
        FunctionalRegion::Summit,
        FunctionalRegion::Plateau,
        FunctionalRegion::Slope,
        FunctionalRegion::Valley,
        FunctionalRegion::Saddle,
        FunctionalRegion::Precipice,
        FunctionalRegion::Narrows,
    ];
    let mut seen: BTreeSet<QuartalOrbit> = BTreeSet::new();
    let mut total = 0usize;
    for region in regions {
        let orbits = quartal_orbits_in(region);
        total += orbits.len();
        for orbit in orbits {
            assert!(
                seen.insert(orbit),
                "{:?} appears in more than one region",
                orbit
            );
        }
    }
    assert_eq!(total, 14, "total orbit count across all regions should be 14");
    assert_eq!(seen.len(), 14, "every QuartalOrbit variant should appear exactly once");
    for variant in QuartalOrbit::all() {
        assert!(
            seen.contains(variant),
            "QuartalOrbit::{:?} missing from partition",
            variant
        );
    }
}

// ────────────────────────── quartal_pathway_stops ───────────────────────────

#[test]
fn test_quartal_pathway_stops_cadence() {
    let stops = quartal_pathway_stops(Pathway::Cadence);
    assert_eq!(stops.len(), 3);
    assert_eq!(stops[0].0, FunctionalRegion::Saddle);
    assert_eq!(stops[0].1, vec![QuartalOrbit::Q646]);
    assert_eq!(stops[1].0, FunctionalRegion::Slope);
    assert_eq!(stops[1].1.len(), 4);
    assert_eq!(stops[2].0, FunctionalRegion::Summit);
    assert_eq!(stops[2].1, vec![QuartalOrbit::Q555]);
}

#[test]
fn test_quartal_pathway_stops_departure() {
    let stops = quartal_pathway_stops(Pathway::Departure);
    assert_eq!(stops.len(), 4);
    assert_eq!(stops[0].0, FunctionalRegion::Summit);
    assert_eq!(stops[0].1, vec![QuartalOrbit::Q555]);
    assert_eq!(stops[1].0, FunctionalRegion::Plateau);
    assert_eq!(stops[1].1, vec![QuartalOrbit::Q545, QuartalOrbit::Q554]);
    assert_eq!(stops[2].0, FunctionalRegion::Slope);
    assert_eq!(stops[2].1.len(), 4);
    assert_eq!(stops[3].0, FunctionalRegion::Saddle);
    assert_eq!(stops[3].1, vec![QuartalOrbit::Q646]);
}

#[test]
fn test_quartal_pathway_stops_match_region_sequence() {
    // For every canonical pathway: stop count matches region_sequence; each
    // stop's region matches; each stop's orbit list equals quartal_orbits_in.
    for &pathway in Pathway::all() {
        let stops = quartal_pathway_stops(pathway);
        let regions = pathway.region_sequence();
        assert_eq!(
            stops.len(),
            regions.len(),
            "stop count for {:?} must match region_sequence length",
            pathway
        );
        for (i, &expected_region) in regions.iter().enumerate() {
            assert_eq!(
                stops[i].0, expected_region,
                "stop {} region for {:?} mismatch",
                i, pathway
            );
            assert_eq!(
                stops[i].1,
                quartal_orbits_in(expected_region),
                "stop {} orbits for {:?} must equal quartal_orbits_in({:?})",
                i,
                pathway,
                expected_region
            );
        }
    }
}

// ────────────────────────── Re-export reachability ──────────────────────────

#[test]
fn test_functional_region_re_export() {
    // Reachable via crate::quartal::*; Display impl renders the variant name.
    let region = FunctionalRegion::Summit;
    assert_eq!(format!("{}", region), "Summit");
}

#[test]
fn test_pathway_re_export() {
    let pathway = Pathway::Cadence;
    assert_eq!(format!("{}", pathway), "Cadence");
}
```

(14 integration tests total, exactly matching spec §6.1.)

- [ ] **Step 2.2: Run failing tests to confirm they fail to compile**

Run: `cargo test --test tests quartal::test_functional 2>&1 | tail -25`
Expected: `error[E0432]: unresolved imports` for `quartal_orbits_in`, `quartal_pathway_stops`, `FunctionalRegion`, `Pathway` (and possibly `QuartalOrbit::functional_region` as a missing method).

If errors are different, stop and reconcile.

- [ ] **Step 2.3: Write the functional module body**

Replace `crates/mt/src/quartal/functional.rs` with:

```rust
//! Quartal-perspective functional grammar — symmetric counterpart to
//! [`crate::quintal::functional`].
//!
//! The seven [`FunctionalRegion`] variants and two [`Pathway`] variants are
//! perspective-invariant — they describe the *topographic role* of an
//! orbit (Summit, Saddle, Slope, …), not its interval structure. Both
//! types are re-exported as-is from quintal. This module adds quartal-side
//! ergonomics: [`QuartalOrbit::functional_region`] as an extension method,
//! and two free functions returning quartal-labelled orbit lists.
//!
//! Region-level queries (e.g. "which quartal orbits live on the Slope?")
//! and pathway-level queries (e.g. "what is the quartal stop list for the
//! Cadence pathway?") are the primary use cases the walkthrough documents
//! will exercise.

use super::orbit::QuartalOrbit;

// Re-exports of perspective-invariant types from quintal.

/// The seven OTH functional regions.
///
/// Re-exported from [`crate::quintal::FunctionalRegion`].
/// The regions describe topographic role on the shared base-space graph —
/// they are perspective-invariant. The same orbit, read in either quintal
/// or quartal vocabulary, lives in the same region.
pub use crate::quintal::FunctionalRegion;

/// A canonical OTH functional pathway.
///
/// Re-exported from [`crate::quintal::Pathway`].
/// Pathway region sequences are perspective-invariant.
pub use crate::quintal::Pathway;

impl QuartalOrbit {
    /// Return the [`FunctionalRegion`] this orbit belongs to.
    ///
    /// Symmetric counterpart to [`crate::quintal::Orbit::functional_region`].
    /// Delegates via [`QuartalOrbit::to_quintal`] to maintain a single source
    /// of truth for the orbit-to-region mapping (decision D-quartal-T2-001).
    ///
    /// # Examples
    ///
    /// ```
    /// use music_comp_mt::quartal::{FunctionalRegion, QuartalOrbit};
    ///
    /// // Palindromic, single-orbit region:
    /// assert_eq!(QuartalOrbit::Q555.functional_region(), FunctionalRegion::Summit);
    /// // Palindromic, single-orbit region:
    /// assert_eq!(QuartalOrbit::Q646.functional_region(), FunctionalRegion::Saddle);
    /// // Asymmetric orbit maps correctly too:
    /// assert_eq!(QuartalOrbit::Q554.functional_region(), FunctionalRegion::Plateau);
    /// ```
    #[must_use]
    pub fn functional_region(&self) -> FunctionalRegion {
        self.to_quintal().functional_region()
    }
}

/// All quartal orbits that belong to a given functional region.
///
/// Returns the orbits in [`QuartalOrbit::all`] declaration order. The
/// returned `Vec` length matches the canonical region sizes:
/// Summit (1), Plateau (2), Slope (4), Valley (3), Saddle (1),
/// Precipice (2), Narrows (1) — totalling 14.
///
/// # Examples
///
/// ```
/// use music_comp_mt::quartal::{quartal_orbits_in, FunctionalRegion, QuartalOrbit};
///
/// assert_eq!(quartal_orbits_in(FunctionalRegion::Summit), vec![QuartalOrbit::Q555]);
/// assert_eq!(quartal_orbits_in(FunctionalRegion::Saddle), vec![QuartalOrbit::Q646]);
/// assert_eq!(quartal_orbits_in(FunctionalRegion::Slope).len(), 4);
/// ```
#[must_use]
pub fn quartal_orbits_in(region: FunctionalRegion) -> Vec<QuartalOrbit> {
    QuartalOrbit::all()
        .iter()
        .filter(|orbit| orbit.functional_region() == region)
        .copied()
        .collect()
}

/// The quartal-labelled stop list for a canonical [`Pathway`].
///
/// Returns one entry per region in [`Pathway::region_sequence`], pairing
/// the region with all quartal orbits in that region (in
/// [`QuartalOrbit::all`] declaration order). Used directly by the
/// walkthrough documents to render pathway tables in quartal vocabulary.
///
/// For [`Pathway::Cadence`] the returned `Vec` has length 3 (Saddle →
/// Slope → Summit). For [`Pathway::Departure`] the length is 4
/// (Summit → Plateau → Slope → Saddle).
///
/// # Examples
///
/// ```
/// use music_comp_mt::quartal::{quartal_pathway_stops, FunctionalRegion, Pathway, QuartalOrbit};
///
/// let stops = quartal_pathway_stops(Pathway::Cadence);
/// assert_eq!(stops.len(), 3);
/// assert_eq!(stops[0].0, FunctionalRegion::Saddle);
/// assert_eq!(stops[0].1, vec![QuartalOrbit::Q646]);
/// assert_eq!(stops[2].0, FunctionalRegion::Summit);
/// assert_eq!(stops[2].1, vec![QuartalOrbit::Q555]);
/// ```
#[must_use]
pub fn quartal_pathway_stops(pathway: Pathway) -> Vec<(FunctionalRegion, Vec<QuartalOrbit>)> {
    pathway
        .region_sequence()
        .iter()
        .map(|&region| (region, quartal_orbits_in(region)))
        .collect()
}
```

- [ ] **Step 2.4: Add `pub use` block to `crates/mt/src/quartal/mod.rs`**

Insert after `pub use error::QuartalError;` and before `pub use interval::{...}` (alphabetical):

```rust
pub use functional::{
    quartal_orbits_in, quartal_pathway_stops, FunctionalRegion, Pathway,
};
```

(Four symbols; alphabetised within the brace.)

- [ ] **Step 2.5: Run tests; confirm functional tests pass**

Run: `cargo test --test tests quartal::test_functional 2>&1 | tail -25`
Expected: 14 tests pass.

If `test_all_14_quartal_orbits_map_to_correct_region` fails, the most likely cause is an off-by-one in `to_quintal()` (or someone silently changed the orbit declaration order). Compare the failing variant's `.to_quintal()` output against the spec table.

- [ ] **Step 2.6: Run full test suite + doctests**

Run: `cargo test 2>&1 | grep -E "^test result:"`
Expected after Task 2:

- lib unit: **58** (unchanged)
- the unrelated three suites (86, 34, 6): unchanged
- integration `tests` target: **633** (baseline 619 + 14 new functional tests)
- doctests: **29** (baseline 26 + 3 new in `functional.rs`)
- total: **846 passed** (baseline 829 + 17)

Run: `cargo test --features midi 2>&1 | grep -E "^test result:"`
Expected: total **851 passed** (baseline 834 + 17).

- [ ] **Step 2.7: Lint + doc check**

Run: `cargo clippy --all-targets 2>&1 | grep -cE "^warning"`
Expected: 0.

Run: `cargo clippy --all-targets --features midi 2>&1 | grep -cE "^warning"`
Expected: 0.

Run: `cargo doc --no-deps 2>&1 | grep -ciE "missing|broken"`
Expected: 0.

Likely clippy candidates and fixes:
- `clippy::needless_pass_by_value` on `quartal_orbits_in(region: FunctionalRegion)` — `FunctionalRegion` is `Copy` (size 1, single-byte enum); passing by value is fine. Suppress only if clippy actually flags it, with a one-line `#[allow]` and an inline comment.
- `clippy::redundant_closure` on the `.map(|&region| ...)` — leave as-is; the explicit closure clarifies the dereference.

- [ ] **Step 2.8: Commit**

```bash
git add crates/mt/src/quartal/functional.rs \
        crates/mt/src/quartal/mod.rs \
        crates/mt/tests/quartal/test_functional.rs
git commit -m "feat(quartal): add functional module — perspective-invariant region/pathway re-exports + quartal helpers (oth4-T2)"
```

---

### Task 3: Final acceptance verification + ledger report

- [ ] **Step 3.1: Walk the spec §7 acceptance criteria one by one**

| Criterion | Command | Pass condition |
|---|---|---|
| `cargo build` succeeds | `cargo build` | exit 0, no new warnings |
| `cargo build --features midi` succeeds | `cargo build --features midi` | exit 0, no new warnings |
| `cargo test` passes | `cargo test 2>&1 \| grep -E "^test result:"` | total **846** passing |
| `cargo test --features midi` passes | `cargo test --features midi 2>&1 \| grep -E "^test result:"` | total **851** passing |
| `cargo clippy --all-targets` clean | `cargo clippy --all-targets 2>&1 \| grep -cE '^warning'` | 0 |
| `cargo clippy --all-targets --features midi` clean | `cargo clippy --all-targets --features midi 2>&1 \| grep -cE '^warning'` | 0 |
| `cargo doc --no-deps` clean | `cargo doc --no-deps 2>&1 \| grep -ciE 'missing\|broken'` | 0 |
| `cargo fmt --check` clean | `cargo fmt --check` | empty output |
| Every public fn has `#[must_use]` + doctest | manual eyeball of `functional.rs` | three `#[must_use]` + three `# Examples` blocks |
| No changes outside `quartal/` | `git diff $(git merge-base HEAD main) --stat \| grep -vE 'crates/mt/(src\|tests)/quartal/\|oth4/'` | empty |
| Serde feature flag honoured | (no new public types) | manual confirmation — re-exports inherit cfg_attr from quintal |

- [ ] **Step 3.2: Confirm scope compliance (spec §9)**

Run: `git diff $(git merge-base HEAD main) --stat`
Expected output should mention only:
- `crates/mt/src/quartal/functional.rs` (new)
- `crates/mt/src/quartal/mod.rs` (modified)
- `crates/mt/tests/quartal/test_functional.rs` (new)
- `crates/mt/tests/quartal/mod.rs` (modified)
- `oth4/oth4-T2-ledger.md` (new — explicit deliverable per spec §8)

5 file changes total. If anything else appears, revert it (or document why in the ledger §7/§9).

- [ ] **Step 3.3: Generate the ledger report**

Create `oth4/oth4-T2-ledger.md` per spec §8. Section-by-section content guidance:

- **§1 Summary:** one paragraph; mention F-T2-001 (no `FunctionalRegion`/`Pathway` re-export conflict — direct adoption of D-quartal-T2-002), F-T2-002 (per-region orderings tightened to exact equality), F-T2-003 (pathway stop sanity check), plus the four pre-recorded D-quartal-T2 spec decisions adopted as-is.
- **§2 Files Created:** four files with line counts (`wc -l <path>`).
- **§3 Files Modified:** the two `mod.rs` files; one sentence each.
- **§4 Public API Surface Added:**
  - Inherent method: `QuartalOrbit::functional_region(&self) -> FunctionalRegion`
  - Free fns: `quartal::quartal_orbits_in(FunctionalRegion) -> Vec<QuartalOrbit>`, `quartal::quartal_pathway_stops(Pathway) -> Vec<(FunctionalRegion, Vec<QuartalOrbit>)>`
  - Re-exports: `quartal::FunctionalRegion`, `quartal::Pathway`
- **§5 Tests Added:** 14 integration tests in `test_functional.rs` (table-driven mapping + 7 region partitions + 3 pathway tests + 2 re-export reachability tests) + 3 doctests = **17 net test additions**.
- **§6 Test Results:** plug in actual numbers from §3.1 (expected: 846 default, 851 midi, 0 clippy / 0 doc / clean fmt).
- **§7 Specced but Skipped:** none expected.
- **§8 Added Beyond Spec:**
  - The plan tightened the spec's "Returns N orbits including X, Y, Z" wording to **exact-equality assertions** with the deterministic per-region orderings (F-T2-002). Tests are stricter than the spec required; this is a strengthening, not a deviation.
  - `test_quartal_orbits_in_partition_is_complete` cross-checks against `QuartalOrbit::all()` (every variant present exactly once); spec asked only for "every variant in exactly one region's list".
- **§9 Judgment Calls:**
  - **D-quartal-T2-001 (spec):** `QuartalOrbit::functional_region` delegates to `self.to_quintal().functional_region()`. Adopted as-is.
  - **D-quartal-T2-002 (spec):** `FunctionalRegion` and `Pathway` re-exposed from `quartal::functional`. Per F-T2-001, no existing `pub use crate::quintal::FunctionalRegion` to compete with, so no `mod.rs` cleanup needed.
  - **D-quartal-T2-003 (spec):** `QuartalFunctionalSummary`-style speculative struct deferred. T2 ships the three new public items only.
  - **D-quartal-T2-004 (spec):** T2 does not edit `CLAUDE.md`. The stale `module_inception` warning expectation is now flagged in three consecutive ledger reports (T0, T1, T2) — a one-line correction commit can land outside any T-phase scope.
  - **F-T2-002 strengthening:** tests use exact-equality on `quartal_orbits_in` outputs. Catches any future regression in `QuartalOrbit::all()` ordering as a side effect.
- **§10 Open Questions:** flagged repeatedly in T0/T1/T2 ledgers — the `CLAUDE.md` `module_inception` staleness fix; `QuartalFunctionalSummary` design (defer to walkthrough T4).

- [ ] **Step 3.4: Commit the ledger**

```bash
git add oth4/oth4-T2-ledger.md
git commit -m "docs(oth4): add T2 ledger report"
```

---

## 5. Verification (end-to-end smoke)

After all three tasks land, the following sequence should pass on a clean checkout of the implementation branch:

```bash
git status                                                    # clean tree, on the impl branch
cargo fmt --check                                             # exit 0, empty output
cargo build                                                   # exit 0
cargo build --features midi                                   # exit 0
cargo test 2>&1 | grep -E "^test result:"                     # all six lines, 846 total passed
cargo test --features midi 2>&1 | grep -E "^test result:"     # 851 total passed
cargo clippy --all-targets 2>&1 | grep -cE "^warning"         # 0
cargo clippy --all-targets --features midi 2>&1 | grep -cE "^warning"  # 0
cargo doc --no-deps 2>&1 | grep -ciE "missing|broken"         # 0
git diff $(git merge-base HEAD main) --stat | wc -l           # 5 file changes
```

Manual eyeball check:
- Open `target/doc/music_comp_mt/quartal/functional/index.html` — module renders with docstring, the three new public items each have a one-line summary, intra-doc links to quintal counterparts, runnable doctests.
- Open `target/doc/music_comp_mt/quartal/struct.QuartalOrbit.html` (or wherever the inherent method appears) — `functional_region` shows up as an inherent method on `QuartalOrbit`, with its doctest visible.
- Confirm `Cargo.toml` MSRV (`rust-version`) is unchanged.
- Confirm `Cargo.lock` is unchanged (no new dependencies).

---

## 6. Out of Scope (do not do — spec §9)

- ❌ Adding any module other than `functional.rs`.
- ❌ Modifying `crates/mt/src/quintal/` in any way.
- ❌ Adding MCP tools (T3).
- ❌ Adding speculative narrative-helper structs (`QuartalFunctionalSummary`, `QuartalRegionDetail`, etc.).
- ❌ Implementing a direct 14-arm `match` for `QuartalOrbit::functional_region` — use delegation per D-quartal-T2-001.
- ❌ Adding new `Display` impls — re-exported types' `Display` carries through transparently.
- ❌ Updating `CLAUDE.md` (D-quartal-T2-004).
- ❌ Refactoring existing quartal modules (constructors, types, voicing, …).
- ❌ Adding new dependencies to `Cargo.toml`.

If a spec point is unclear during implementation, the spec instruction (§9 last line) is: prefer "do less, document the question in §9 of the ledger" over expanding scope.

---

## 7. Self-review checklist (run this after Task 3 completes)

- [ ] Every spec §2 / §3 file appears in the diff.
- [ ] Every spec §4.2 public item is present in `functional.rs` with `#[must_use]` and at least one doctest.
- [ ] Every spec §6.1 test is present (with the F-T2-002 strengthening to exact equality).
- [ ] No `todo!()` or placeholder remains in shipped code.
- [ ] Every `pub fn` / `pub use` in `functional.rs` has a rustdoc comment containing at least one intra-doc link to its quintal dual.
- [ ] `cargo fmt --check` is clean.
- [ ] `cargo clippy --all-targets` emits 0 warnings.
- [ ] `cargo doc --no-deps` emits 0 warnings (missing-docs + broken intra-doc).
- [ ] No file outside `crates/mt/src/quartal/`, `crates/mt/tests/quartal/`, or the new `oth4/oth4-T2-ledger.md` is touched.

---

*End of plan.*


## Verification and exit interpretation

The source acceptance criteria, commands and expected values above retain their historical meaning. This migration checks extraction and byte preservation; it does not rerun or independently accept historical implementation. Historical acceptance is unknown unless an attributed record says otherwise. See `ledger.md`.

## Version history

- 2026-12-08 v1.0 — Faithful historical extraction under the Operator’s migration override.

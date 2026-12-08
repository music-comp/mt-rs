# OTH4 T3: external mcp

Status: historical-reconstructed-unverified. Reconstructed on 2026-12-08 from surviving source at `12dc43f2648333edff2a89a9b57052ee8cd56202`. This is a historical planning record, not a new execution assignment.

External MCP server plan: historical intention only.

## Source authority and preserved evidence

- `docs/design/05-active/0011-oth4-t3-implementation-spec.md` → [`historical-primary`](artifacts/originals/docs/design/05-active/0011-oth4-t3-implementation-spec.md); SHA-256 `8750de85c65c1b69bc990ae5433bf04b9835cb497f84056a0511868fc559b550`.
- `docs/dev/quartal/0008-oth4-t3-quartal-mcp-tools-implementation-plan.md` → [`historical-primary`](artifacts/originals/docs/dev/quartal/0008-oth4-t3-quartal-mcp-tools-implementation-plan.md); SHA-256 `8bfb3c3062aca55876bb7d31a0b0376057392d9fc8fc4138c492ca2ba5dae0d7`.
- `docs/design/index.md` → [`historical-design-index`](artifacts/originals/docs/design/index.md); SHA-256 `a022d7c6c245846e2e0dcf965dd7bc6d79d2184b6dc824467cfb7a7249ce6321`.
- `docs/design/.odm/state.json` → [`legacy-planning-state-not-acceptance`](artifacts/originals/docs/design/.odm/state.json); SHA-256 `3787eefaeeeecf1dc29e77bcb4aa119f0b7e96507a039941cd5281c1eff765a0`.
- `docs/design/.odm/.gitignore` → [`legacy-ignore-metadata`](artifacts/originals/docs/design/.odm/_gitignore.original); SHA-256 `cdbcae15105d6b781e620813c79c7e868740d4e9cc53ce6f5fcbbc12387adf4b`.

Original references, source metadata and historical instructions remain unchanged in the original. Extracts below retain the source wording; this wrapper supplies migration context only. No `cc-prompt.md` is fabricated.

## Historical scope and method

Original source: `docs/design/05-active/0011-oth4-t3-implementation-spec.md`.

# oth4 — T3 Implementation Spec

**Status:** Ready for handoff to Claude Code, 2026-05-05
**Phase:** T3 (MCP exposure — phase 1 of 2; see §1.1 below)
**Anchor docs:** [PLAN.md](./PLAN.md) §6, [oth4-00-tooling.md](./oth4-00-tooling.md) §4
**Predecessor:** [`oth4-T2-spec.md`](./oth4-T2-spec.md) — T2 merged 2026-05-05, branch `feat/oth4-t2-quartal-functional`
**Repository:** `ai-music-theory` (the MCP server) — *not* `mt-rs` this time
**Live mt-rs baseline (pre-T3 dep bump):** `0.5` pinned; bumping to `0.6.0+` is the first task of T3.

---

## 1. Context (just enough)

T0–T2 added five quartal-side analytical surfaces to `mt-rs/crates/mt/src/quartal/`: `duality`, `verification`, `display`, `centrality`, `functional`. Those surfaces are now mathematically symmetric to their quintal counterparts, but they are **invisible to the MCP server** — `ai-music-theory/mcp-server/Cargo.toml` pins `music-comp-mt = "0.5"`, predating all T0/T1/T2 work (which landed on mt-rs 0.6.0).

T3 is the first phase of MCP exposure. Two things happen:

1. **Bump the `music-comp-mt` dependency from 0.5 to 0.6.x** so the new quartal additions are actually accessible in the MCP server.
2. **Add five new MCP tools** that surface the T1/T2 analytical layer (functional grammar + centrality + display) through the MCP protocol with a `q4_*` naming prefix.

The remaining MCP tools — chord-level computation (`q4_fiber_cycle`, `q4_chord_neighbours`, etc.) and verifiers (`verify_q4_universal_l1_law`, `verify_q4_orbits_self_dual`) — will land in T4. The walkthrough phase (originally T4 in PLAN.md) is then renumbered to T5+; the document numbering (`oth4-01` through `oth4-09`) is independent of T-phase numbering and does not change.

### 1.1 Why split MCP exposure across two phases?

T0 → T1 → T2 each added ~150–500 lines and concluded with a clean review. Doing all 10 v2-tooling-spec MCP tools in one phase would be a sudden ~600–1200 line phase — an outlier that breaks the rhythm. Splitting into two phases of ~5 tools each keeps the per-phase discipline that's been working. T3 (this spec) handles the read-only descriptive tools that mirror the T1/T2 analytical layer; T4 will handle chord-level compute and verifier tools.

### 1.2 What's already in place on the MCP side

Significant quartal awareness already exists in `crates/server/src/tools/oth.rs` (1881 lines, 45 tests):

- `parse_orbit_identifier` already accepts both quintal (`Q777`) and quartal (`Q555`) orbit labels.
- The shared `OrbitObject` response struct already includes `quartal_label: String` alongside `quintal_label: String`.
- All 12 existing `oth_*` tools that return orbit info already surface quartal labels.
- Tests already cover quartal-label parsing and quartal_label-in-response.

T3 does **not** modify any of this. It adds new tools alongside existing ones and reuses existing helpers (`parse_orbit_identifier`, `pc_to_note_name`, `OrbitObject`, etc.) where applicable.

### 1.3 What's invisible until the dep bump

Without bumping mt-rs to 0.6, the MCP server cannot use:

- T0: `verify_quartal_universal_l1_law`, `verify_quartal_fiber_classes`, `quartal_reading`, `quintal_reading`, `t_quartal_reversal_equivalence`.
- T1: `render_quartal_chord_dashed`, `render_quartal_is`, `quartal_saddle_chords`, `quartal_orbits_by_betweenness`.
- T2: `QuartalOrbit::functional_region`, `quartal_orbits_in`, `quartal_pathway_stops`, `FunctionalRegion`, `Pathway`.

The dep bump is non-negotiable; everything in T3 (and T4) depends on it.

---

## 2. Files to Create

| Path | Purpose |
|---|---|
| `crates/server/src/tools/q4.rs` | New tool-handler file for the q4_* family |

## 3. Files to Modify

| Path | Change |
|---|---|
| `Cargo.toml` (workspace root) | Bump `music-comp-mt` from `"0.5"` to `"0.6"` |
| `Cargo.lock` | Auto-regenerated by `cargo build` after dep bump |
| `crates/server/src/tools/mod.rs` | Add `pub mod q4;` declaration |
| `crates/server/src/server.rs` | Register the five new tools in a new `Q4ToolsRegistry` and add it to the server's registry list |

**No other files** should change. In particular, `crates/server/src/tools/oth.rs` is not touched — including its existing `quartal_label` fields, its `parse_orbit_identifier` quartal handling, or its 45 existing tests.

---

## 4. Spec — `crates/server/src/tools/q4.rs`

### 4.1 Module-level intent

Quartal-perspective MCP tools that surface the T1/T2 analytical layer of `music-comp-mt::quartal`. Mirrors the organisational shape of `oth.rs` but contains only quartal-perspective tools. No new mathematics — every handler is a thin wrapper around a quartal API call from mt-rs, plus serialization into a JSON-friendly response struct.

Module docstring should reference `crate::tools::oth` as the analogous quintal-perspective home and explain the topical separation: `oth.rs` houses tools whose primary perspective is quintal (with quartal labels included as a courtesy field); `q4.rs` houses tools whose primary perspective is quartal.

### 4.2 Public surface (5 tools)

#### Tool 1 — `q4_functional_region`

**Purpose.** Given a [`FunctionalRegion`] (Summit, Plateau, Slope, Valley, Saddle, Precipice, Narrows), return the quartal orbits in that region with quartal IS labels.

**MCP-level signature:**

```rust
#[derive(Deserialize)]
pub struct Q4FunctionalRegionArgs {
    /// Region name: "Summit", "Plateau", "Slope", "Valley", "Saddle", "Precipice", "Narrows".
    /// Case-insensitive.
    pub region: String,
}

#[derive(Serialize)]
pub struct Q4FunctionalRegionResponse {
    pub region: String,
    pub orbit_count: usize,
    pub quartal_orbits: Vec<Q4OrbitSummary>,
}

#[derive(Serialize)]
pub struct Q4OrbitSummary {
    pub quartal_label: String,    // e.g., "Q555"
    pub quintal_label: String,    // e.g., "Q777"
    pub quartal_is: [u8; 3],      // e.g., [5, 5, 5]
    pub quintal_is: [u8; 3],      // e.g., [7, 7, 7]
    pub size: usize,
    pub degree: usize,
}
```

**Handler.** Calls `parse_region(args.region)` (a new helper), then `quartal_orbits_in(region)`, then maps each `QuartalOrbit` into `Q4OrbitSummary` via a new `build_q4_orbit_summary(orbit)` builder.

**Tool description (for MCP schema):** `"Get all quartal orbits in a given functional region (Summit, Plateau, Slope, Valley, Saddle, Precipice, Narrows). Returns orbits with their quartal and quintal interval structures, sizes, and degrees."`

#### Tool 2 — `q4_pathway`

**Purpose.** Given a canonical `Pathway` (`Cadence` or `Departure`), return the quartal-labelled stop list — region by region, with quartal orbits at each stop.

**MCP-level signature:**

```rust
#[derive(Deserialize)]
pub struct Q4PathwayArgs {
    /// Pathway name: "Cadence" or "Departure". Case-insensitive.
    pub pathway: String,
}

#[derive(Serialize)]
pub struct Q4PathwayResponse {
    pub pathway: String,
    pub stops: Vec<Q4PathwayStop>,
    pub stop_count: usize,
}

#[derive(Serialize)]
pub struct Q4PathwayStop {
    pub region: String,
    pub quartal_orbits: Vec<Q4OrbitSummary>,
}
```

**Handler.** Calls `parse_pathway(args.pathway)`, then `quartal_pathway_stops(pathway)`, then maps each `(FunctionalRegion, Vec<QuartalOrbit>)` into `Q4PathwayStop`.

**Tool description:** `"Get the quartal-labelled stop list for a canonical OTH pathway (Cadence: Saddle → Slope → Summit, or Departure: Summit → Plateau → Slope → Saddle). Each stop pairs the region with its quartal orbits."`

#### Tool 3 — `q4_orbits_by_betweenness`

**Purpose.** Return all 14 quartal orbits ranked by maximum betweenness centrality of any member chord (descending), in quartal vocabulary.

**MCP-level signature:**

```rust
#[derive(Deserialize)]
pub struct Q4OrbitsByBetweennessArgs {} // no input

#[derive(Serialize)]
pub struct Q4OrbitsByBetweennessResponse {
    pub ranking: Vec<Q4OrbitBetweennessEntry>,
}

#[derive(Serialize)]
pub struct Q4OrbitBetweennessEntry {
    pub rank: usize,                    // 1..=14
    pub quartal_label: String,
    pub quintal_label: String,
    pub quartal_is: [u8; 3],
    pub max_betweenness: f64,
    pub functional_region: String,      // e.g., "Saddle"
}
```

**Handler.** Calls `quartal_orbits_by_betweenness(get_space())` and zips with `1..=14` for rank. For each entry, also includes the functional region (via `orbit.functional_region()`).

**Tool description:** `"Rank all 14 quartal orbits by maximum betweenness centrality of any member chord (descending). Returns each orbit's quartal label, quintal label, interval structure, max betweenness, and functional region (e.g., Saddle, Summit)."`

#### Tool 4 — `q4_saddle_chords`

**Purpose.** Return the six saddle chords (top by betweenness centrality) as quartal-perspective chord descriptions, including each chord's quartal interval structure and the quartal-perspective dashed rendering.

**MCP-level signature:**

```rust
#[derive(Deserialize)]
pub struct Q4SaddleChordsArgs {} // no input

#[derive(Serialize)]
pub struct Q4SaddleChordsResponse {
    pub orbit: String,                  // always "Q646" (= quintal Q686)
    pub chords: Vec<Q4ChordSummary>,
}

#[derive(Serialize)]
pub struct Q4ChordSummary {
    pub pcs: Vec<u8>,                   // e.g., [0, 2, 6, 8]
    pub notes: Vec<String>,             // ascending pc → note names ["C", "D", "F#", "G#"]
    pub quartal_is: [u8; 3],            // e.g., [6, 4, 6]
    pub quartal_dashed: String,         // quartal stack walk: "D–G#–C–F#"
    pub quintal_dashed: String,         // quintal stack walk: "C–F#–D–G#"
}
```

**Handler.** Calls `quartal_saddle_chords(get_space())`, maps each `(PcChord, QuartalIntervalStructure)` into a `Q4ChordSummary` via the existing `pc_to_note_name` helper plus calls to `render_quartal_chord_dashed` and `render_chord_dashed`.

**Tool description:** `"Get the six saddle chords (members of the Q646 / Q686 orbit at maximum betweenness centrality) with their quartal interval structures and both quartal and quintal stack-walk renderings."`

#### Tool 5 — `q4_render_chord`

**Purpose.** Given a four-pc chord, return both its quartal and quintal stack-walk renderings, plus quartal IS.

**MCP-level signature:**

```rust
#[derive(Deserialize)]
pub struct Q4RenderChordArgs {
    /// Four pitch classes in 0..=11.
    pub pcs: Vec<u8>,
}

#[derive(Serialize)]
pub struct Q4RenderChordResponse {
    pub pcs: Vec<u8>,
    pub pcset_dashed: String,          // ascending: "C–D–G–A"
    pub quartal_dashed: String,        // quartal walk: "A–D–G–C"
    pub quintal_dashed: String,        // quintal walk: "C–G–D–A"
    pub quartal_is: Option<[u8; 3]>,   // None if chord has no legal IS (out of base space)
    pub quintal_is: Option<[u8; 3]>,   // None if chord has no legal IS
    pub orbit: Option<Q4OrbitSummary>, // None if chord is not in BaseSpace
}
```

**Handler.** Validates `args.pcs.len() == 4`, constructs a `PcChord`, calls `render_pcset_dashed`, `render_quartal_chord_dashed`, `render_chord_dashed` (the existing quintal-side renderer from mt-rs), `pc_chord_quartal_intervals`, `chord.interval_structure()`, and `classify_orbit`. Returns the assembled response with `Option` fields for cases where the chord lies outside the legal base space.

**Tool description:** `"Render a four-pc chord in three forms: ascending pitch-class set, quartal stack walk (using [4,5,6]-legal forward intervals), and quintal stack walk (using [6,7,8]-legal forward intervals). Also returns quartal/quintal interval structures and orbit classification when the chord is in the canonical base space."`

### 4.3 Helper functions (new, in `q4.rs`)

```rust
/// Parse a [`FunctionalRegion`] from a case-insensitive string.
/// Returns `Err(Error::parse(...))` with the list of valid names if unknown.
fn parse_region(s: &str) -> Result<FunctionalRegion>;

/// Parse a [`Pathway`] from a case-insensitive string ("Cadence" or "Departure").
fn parse_pathway(s: &str) -> Result<Pathway>;

/// Build a [`Q4OrbitSummary`] from a [`QuartalOrbit`] reference.
/// Combines quartal IS, quintal IS, size, degree, region.
fn build_q4_orbit_summary(orbit: &QuartalOrbit) -> Q4OrbitSummary;
```

The helper functions live in `q4.rs` private scope (no `pub`); only the tool handler functions and Args/Response structs are public.

### 4.4 Imports and reuse

Reuse the following from `crate::tools::oth` (already `pub`):

- `pc_to_note_name` — existing helper
- (optionally) `parse_chord_pcs` — for tool 5's input validation, if its signature suits

Do **not** re-import `OrbitObject` or `ChordSummary` from `oth.rs` for the Q4 responses. Q4 uses its own `Q4OrbitSummary` and `Q4ChordSummary` because they carry slightly different semantics (quartal-first ordering of fields, additional `quartal_dashed` field, etc.). The discipline is: when fields are quartal-perspective-specific, use a new struct rather than augmenting an existing oth struct.

### 4.5 Implementation notes

- `quartal::quartal_saddle_chords(space)` returns `Vec<(PcChord, QuartalIntervalStructure)>` — pair the IS with the `PcChord` directly; don't recompute.
- The quintal-side renderer needed by tool 4 is `music_comp_mt::quintal::render_chord_dashed` (already accessible). Tool 5 needs both.
- Use `OnceLock`-cached `BaseSpace` (the existing `get_space()` in `oth.rs` is private — the q4 module should add its own `get_space()` or reuse the existing one. **Recommendation: add a private cached `get_space()` in `q4.rs`** to avoid a cross-module pub upgrade.) **Decision D-quartal-T3-001.**
- All five handlers are synchronous (`pub fn name(args: ArgsType) -> Result<ResponseType>`) — match the existing `oth.rs` pattern.
- `#[derive(Deserialize)]` on Args, `#[derive(Serialize)]` on Response. No JSON Schema derives required (the registry uses inline `json!({...})` schemas).

---

## 5. Spec — `crates/server/src/server.rs` updates

### 5.1 Add `Q4ToolsRegistry`

After `OthToolsRegistry` (around line 352), add a new `Q4ToolsRegistry` struct + `impl ToolRegistry for Q4ToolsRegistry`. The registry follows the same shape: `tools()` returns `Vec<Tool>` via `make_tool(name, description, schema)`; `call(name, args)` matches on tool name and dispatches to handlers in `crate::tools::q4`.

### 5.2 Register `Q4ToolsRegistry` with the server

In the server-construction code (likely `FabrykMcpServer::new(...)` or similar — find the existing call that registers `OthToolsRegistry` and extend it). **Decision D-quartal-T3-002**: register `Q4ToolsRegistry` after `OthToolsRegistry` so dispatch order is deterministic — `oth_*` tools dispatch first, `q4_*` tools second. The two registries do not share tool names, so the order is academic, but the convention should be locked.

### 5.3 Schema specifications for the five tools

Each tool needs an inline `json!({...})` schema in the `tools()` method. Given the MCP server's existing pattern, schemas should:

- Set `"type": "object"`.
- Document each `properties` field with a `"description"` and (where applicable) an `"enum"`.
- List required fields in `"required"`.

Example for `q4_functional_region`:

```rust
make_tool(
    "q4_functional_region",
    "Get all quartal orbits in a given functional region (Summit, Plateau, Slope, Valley, Saddle, Precipice, Narrows). Returns orbits with their quartal and quintal interval structures, sizes, and degrees.",
    json!({
        "type": "object",
        "properties": {
            "region": {
                "type": "string",
                "enum": ["Summit", "Plateau", "Slope", "Valley", "Saddle", "Precipice", "Narrows"],
                "description": "Functional region name (case-insensitive)."
            }
        },
        "required": ["region"]
    }),
),
```

Schemas for the other four follow the same pattern — see §4.2 for required fields.

### 5.4 Do not modify

- The existing `MusicTheoryToolsRegistry` (9 tools).
- The existing `OthToolsRegistry` (12 tools, 45 inline tests in `oth.rs`).
- Any handler in `crates/server/src/tools/oth.rs`.
- Any existing tests.

---

## 6. Spec — Tests

All tests live inline in `q4.rs` under `#[cfg(test)] mod tests { ... }`, mirroring the pattern in `oth.rs`. Test naming follows the MCP server's convention: `test_<fn>_<scenario>` (per the project's `CLAUDE.md`).

### 6.1 Test cases (16 minimum)

Per-tool tests:

| Test | Assertion |
|---|---|
| **`q4_functional_region`** | |
| `test_q4_functional_region_summit` | `region: "Summit"` returns 1 orbit (Q555) with quintal_label "Q777". |
| `test_q4_functional_region_slope` | `region: "Slope"` returns 4 orbits in declaration order [Q655, Q564, Q654, Q645] including the asymmetric ones. |
| `test_q4_functional_region_case_insensitive` | `region: "saddle"` works (lowercase). |
| `test_q4_functional_region_invalid` | `region: "Bogus"` returns `Err`. |
| **`q4_pathway`** | |
| `test_q4_pathway_cadence` | `pathway: "Cadence"` returns 3 stops: Saddle/Slope/Summit, with Q646 at first and Q555 at last. |
| `test_q4_pathway_departure` | `pathway: "Departure"` returns 4 stops in order Summit/Plateau/Slope/Saddle. |
| `test_q4_pathway_invalid` | `pathway: "Cadenza"` returns `Err`. |
| **`q4_orbits_by_betweenness`** | |
| `test_q4_orbits_by_betweenness_count` | Returns 14 entries, ranked 1..=14. |
| `test_q4_orbits_by_betweenness_top_is_saddle` | `ranking[0].quartal_label == "Q646"`. |
| `test_q4_orbits_by_betweenness_descending` | `ranking[i].max_betweenness >= ranking[i+1].max_betweenness` for all i. |
| **`q4_saddle_chords`** | |
| `test_q4_saddle_chords_count` | Returns 6 chords; `orbit == "Q646"`. |
| `test_q4_saddle_chords_quartal_is` | All 6 chords have `quartal_is == [6, 4, 6]`. |
| `test_q4_saddle_chords_renderings_differ` | For each chord, `quartal_dashed != quintal_dashed` (palindromic check on the labels — saddles render different walk orderings even though the IS is palindromic). |
| **`q4_render_chord`** | |
| `test_q4_render_chord_q777_summit` | pcs `[0,2,7,9]` → quartal_dashed `"A–D–G–C"`, quintal_dashed `"C–G–D–A"`, quartal_is `[5,5,5]`, quintal_is `[7,7,7]`, orbit Q555/Q777. |
| `test_q4_render_chord_q554_asymmetric` | pcs `[0,3,8,10]` → quartal_dashed `"A#–D#–G#–C"`, quintal_dashed `"C–G#–D#–A#"`, quartal_is `[5,5,4]`, quintal_is `[8,7,7]`. **Asymmetric regression test** — catches predicate-direction bugs in the render or IS pipeline. |
| `test_q4_render_chord_invalid_pcs_count` | pcs `[0, 2, 7]` (only 3 pcs) returns `Err`. |
| `test_q4_render_chord_outside_base_space` | pcs `[0, 1, 2, 3]` (no legal IS) returns chord with `quartal_is: None`, `quintal_is: None`, `orbit: None`, but valid `pcset_dashed` and (fallback) `quartal_dashed` / `quintal_dashed` strings. |

That's 16 tests total — within the spirit of the test count for a 5-tool surface, with explicit asymmetric coverage in the chord-rendering tool.

### 6.2 Test fixtures

No external fixture files needed. All test inputs are inline pcs arrays or string identifiers.

### 6.3 No integration tests required for T3

The MCP server's existing `oth.rs` uses inline unit tests against the handler functions directly (not against the full MCP protocol). Match that convention: T3 tests call `q4_functional_region(args)` etc. directly, not through the MCP transport. T4 may add cross-tool integration tests if needed; T3 does not.

---

## 7. Acceptance Criteria

T3 is complete when **all** of the following hold:

- [ ] `Cargo.toml` has `music-comp-mt = { version = "0.6", features = ["serde"] }` (or current `0.6.x`); `Cargo.lock` regenerates cleanly.
- [ ] `cargo build` (workspace) succeeds with no new warnings.
- [ ] `cargo test` passes — current MCP-server baseline + N new tests where N ≥ 16 (the test-case table in §6.1). Use `make test` if that's the canonical project command.
- [ ] `cargo clippy --all-targets` produces zero new warnings beyond the existing baseline. Capture the existing baseline as the first task and gate on "0 new" — the MCP server's CLAUDE.md does not commit to "0 total" the way mt-rs's does.
- [ ] All five new public tool functions in `q4.rs` have rustdoc comments describing the tool's purpose and one runnable doctest where natural (some MCP handler calls don't doctest cleanly — use rustdoc descriptions instead in those cases).
- [ ] Tool registry registration in `server.rs`: all five `q4_*` tools appear in `Q4ToolsRegistry::tools()` and dispatch correctly in `Q4ToolsRegistry::call(name, args)`.
- [ ] No changes outside the §2/§3 file list. In particular, `crates/server/src/tools/oth.rs` is unchanged.
- [ ] `make lint` and `make format` (or `cargo clippy`/`cargo fmt --check` if `make` isn't available) succeed.
- [ ] Asymmetric-coverage discipline preserved: `test_q4_render_chord_q554_asymmetric` is in the test set.

---

## 8. Ledger Report Template

After implementation, CC produces `oth4/oth4-T3-ledger.md` following the same template as T0–T2:

```markdown
# oth4 — T3 Ledger Report

**Implementer:** Claude Code
**Date:** YYYY-MM-DD
**Branch / commit:** <branch>@<sha>
**Spec followed:** oth4-T3-spec.md
**Plan followed:** docs/dev/quartal/<NNNN>-oth4-t3-...-plan.md (in ai-music-theory repo)

## 1. Summary
One paragraph: what was built, anything notable. Mention the dep bump prominently.

## 2. Files Created
List each new file with line count.

## 3. Files Modified
- Cargo.toml — dependency bump from 0.5 to 0.6.x
- Cargo.lock — auto-regenerated
- crates/server/src/tools/mod.rs — `pub mod q4;`
- crates/server/src/server.rs — `Q4ToolsRegistry` registered

## 4. Public API Surface Added
List the five new tool handler functions, their Args/Response struct names,
and the JSON-RPC tool names registered in the schema (e.g., "q4_functional_region").

## 5. Tests Added
Per file, list test name and one-line description.

## 6. Test Results
- `cargo test` (or `make test`): <pass count>/<total>, time
- `cargo clippy --all-targets`: <warning count> vs baseline
- `cargo doc --no-deps`: <missing-doc count> + <broken-link count>
- `cargo fmt --check`: clean / not clean

Capture and document the pre-T3 baseline test count and clippy warning count
in §6 so the deltas are auditable.

## 7. Specced but Skipped
Any item from §2–§6 of the spec that was *not* delivered, with rationale.

## 8. Added Beyond Spec
Any code or test added that the spec did not request, with rationale.

## 9. Judgment Calls
Any decisions where the spec was ambiguous and CC made a choice. Document
the choice and why.

## 10. Open Questions
Anything the implementer wants Duncan / Claude to resolve before T4.
```

---

## 9. Out of Scope (do not do)

- ❌ Modifying `crates/server/src/tools/oth.rs` in any way (including its `quartal_label` fields, its `parse_orbit_identifier`, or its 45 existing tests).
- ❌ Modifying the existing `MusicTheoryToolsRegistry` or the existing `OthToolsRegistry`.
- ❌ Adding the chord-level compute tools (`q4_fiber_cycle`, `q4_chord_neighbours`, `q4_chord_info`, etc.) — those are T4.
- ❌ Adding the verifier tools (`verify_q4_universal_l1_law`, `verify_q4_orbits_self_dual`) — those are T4.
- ❌ Modifying `mt-rs` in any way. T0–T2 are merged; T3 only consumes them.
- ❌ Adding cross-tool MCP integration tests (live transport tests). T3 uses inline unit tests.
- ❌ Updating `mt-rs/CLAUDE.md` (already cleaned up at end of T2). The MCP server's own CLAUDE.md may need a mention of the new q4 tool family — that's reasonable and in-scope; **Decision D-quartal-T3-003**.
- ❌ Adding new dependencies to `Cargo.toml` beyond the mt-rs version bump.
- ❌ Renumbering the v2 tooling spec's MCP tool list. Some of the original 10 tools land in T3, the rest in T4; the v2 spec stays as the inventory.
- ❌ Adding speculative response-helper structs (e.g., a `Q4PathwayDetail` with stop-by-stop chord enumerations). Walkthrough drives any such design. The five Q4 tools shipped in T3 are the read-only-descriptive minimum.

---

## 10. Style Notes (T3 conventions)

- Tool handler functions are `pub fn name(args: ArgsType) -> Result<ResponseType>` (synchronous, matches `oth.rs`).
- Args structs derive `Deserialize`. Response structs derive `Serialize, Clone`.
- Field naming in JSON output follows the existing `oth.rs` convention (`snake_case`).
- Tests use `test_<fn>_<scenario>` naming (project CLAUDE.md convention).
- Error reporting uses `Error::parse(format!(...))` for input-validation failures, matching existing patterns.
- `#[must_use]` on response struct types where natural; not required on tool handler functions (they're called by the MCP dispatch layer, not by user code that could ignore the result).
- Doctests on public response struct types are nice-to-have but not required (they're often not naturally doctestable — the response shape is the documentation).
- Asymmetric-coverage discipline (T0/T1/T2 lesson): at least one test per tool that operates on chord/orbit data must use an asymmetric orbit (Q554) or a chord from such an orbit. Already baked into §6.1.

---

## 11. Decisions Recorded in This Spec

| ID | Decision | Rationale |
|---|---|---|
| D-quartal-T3-001 | `q4.rs` adds its own private `OnceLock`-cached `get_space()` rather than upgrading `oth.rs::get_space()` to `pub(crate)` | Avoids modifying `oth.rs`; the duplication is one function. |
| D-quartal-T3-002 | `Q4ToolsRegistry` is registered after `OthToolsRegistry` on the server | Deterministic dispatch order even though tool names don't collide; locks the convention for T4. |
| D-quartal-T3-003 | The MCP server's own `CLAUDE.md` (in `ai-music-theory/mcp-server/CLAUDE.md`) may receive a one-paragraph addition mentioning the q4 tool family | The mt-rs CLAUDE.md got a similar topical-submodule paragraph at the end of T2; symmetry across the two repos is a small but visible consistency win. **Optional, not gating.** |
| D-quartal-T3-004 | Q4 tools use new `Q4OrbitSummary` and `Q4ChordSummary` structs rather than reusing `OrbitObject` and `ChordSummary` from `oth.rs` | Quartal-perspective-specific field ordering and additional fields (`quartal_dashed`, `quartal_is` as `[u8; 3]` vs the raw `interval_structure: [u8; 3]` in `OrbitObject` which is the quintal IS) are clearer in dedicated types. |
| D-quartal-T3-005 | Split MCP exposure across T3 (read-only descriptive) and T4 (chord-level compute + verifiers) | Maintains the per-phase scope discipline established in T0/T1/T2; doing all 10 v2-tooling-spec MCP tools in one phase would be a sudden ~600+ line outlier. |
| D-quartal-T3-006 | T3 does not add MCP-transport-level integration tests | Existing `oth.rs` tests are inline against handler functions, not through the transport. T3 follows the same convention. |

---

## 12. Estimated Effort

Spec author's estimate: **2–3 hours** of focused implementation + test work. T3 is bigger than T1 (and significantly bigger than T2), reflecting both the dep bump and five tools' worth of Args/Response/handler/tests. The dep bump alone may surface unexpected `Cargo.lock` churn or compilation issues if any consumed mt-rs API changed signatures between 0.5 and 0.6 — flag any such issue in the ledger §10.

- Source: ~350 lines (`q4.rs`: ~5 handler functions + Args/Response structs + 3 helpers + module docstring).
- Tests: ~250 lines (16 inline tests in the same file).
- Server registry additions: ~80 lines (5 tool entries with schemas + dispatch).
- **Total ~680 lines**, modestly larger than T1's ~480 (excluding plan/ledger).

If implementation expands beyond ~900 lines, scope has crept and §9 should be revisited.

---

## 13. T0–T2 Lessons Already Applied

For convenient reference — these are baked in:

- **`#[must_use]` on every new public function/struct where natural.** Tool handlers are an exception (per §10 above); response structs use it.
- **Asymmetric-coverage discipline.** §6.1 includes `test_q4_render_chord_q554_asymmetric` — explicit regression test against pcs `[0,3,8,10]` checking quartal IS `(5,5,4)`, distinct from the palindromic Q555/Q646 cases.
- **Speculative-struct deferral.** No `Q4PathwayDetail` with chord enumerations — walkthrough drives any such design.
- **Topical-submodule organization.** New `q4.rs` mirrors mt-rs's quartal/ topical-submodule convention.
- **Cite live baselines.** §7 acceptance gates on "baseline + N", not on absolute counts (the MCP server's baseline differs from mt-rs's and this spec doesn't have visibility into the exact pre-T3 count — that's CC's first task at implementation time).
- **Plan-doc-to-main convention** (locked at end of T2): the T3 plan document, when CC produces it, should land on `main` of `ai-music-theory` *before* the impl branch starts work, or be cherry-picked to `main` first if produced in one continuous session.
- **CLAUDE.md cleanup is out of scope by default**, except where a one-paragraph addition is symmetric with the mt-rs CLAUDE.md update (optional; D-quartal-T3-003).
- **No CLAUDE.md edits coupled to T-phase work.** Same rule, different repo.

---

## 14. T4 Preview (informational, not part of T3 scope)

T4 will cover:

- `q4_chord_info` — chord-level info with quartal-perspective primary fields (parallels `get_oth_chord_info`).
- `q4_chord_neighbours` — voice-leading neighbours of a chord, quartal-labelled (parallels `get_oth_neighbors`).
- `q4_fiber_cycle` — quartal-direction inversion cycle through a chord's fiber (uses `quartal_inversion_cycle`).
- `verify_q4_universal_l1_law` — verifier with detailed pass/fail report.
- `verify_q4_orbits_self_dual` — verifier with per-orbit detail.

After T4, the walkthrough phase begins (T5+; documents `oth4-01` through `oth4-09`).

---

*End of oth4-T3-spec.md*

Original source: `docs/dev/quartal/0008-oth4-t3-quartal-mcp-tools-implementation-plan.md`.

# OTH4 — T3 Quartal MCP Tools Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.
>
> ⚠️ **Cross-repo work.** Unlike T0–T2 (mt-rs only), T3 happens in the **`ai-music-theory` MCP-server repo** (`~/lab/music-comp/ai-music-theory/mcp-server`). T3 only *consumes* the merged T0–T2 work in mt-rs; it does not modify mt-rs.

**Goal:** Bump `music-comp-mt` from `0.5` → `0.6` in the MCP server, then add five new MCP tools (`q4_functional_region`, `q4_pathway`, `q4_orbits_by_betweenness`, `q4_saddle_chords`, `q4_render_chord`) that surface the T1/T2 quartal analytical layer through the MCP protocol with a `q4_*` naming prefix.

**Architecture:** One new tool-handler file (`crates/server/src/tools/q4.rs`, ~350 lines) following the same pattern as `oth.rs` — synchronous `pub fn handler(args: ArgsType) -> Result<ResponseType>`, Args structs derive `Deserialize`, Response structs derive `Serialize, Clone`. Tools are registered through a new `Q4ToolsRegistry` struct in `server.rs` (~80 lines added), composed into `build_server` after `OthToolsRegistry`. `oth.rs` is **not** touched.

**Tech Stack:** Rust 2021 edition (workspace setting), `tokio`, `serde`, `serde_json`, `fabryk_mcp` (registry framework), `music-comp-mt = "0.6"` (bumped from 0.5). No new external dependencies. Adheres to the project's Rust skill (`assets/ai/ai-rust/skills/claude/SKILL.md` in this repo): rustdoc on every public item, `Result` propagation, no `unwrap`/`expect` outside test code.

**Source spec:** `mt-rs/docs/design/05-active/0011-oth4-t3-implementation-spec.md` (oth4-T3-spec).

**Predecessors (mt-rs):**
- T0 plan: `docs/dev/quartal/0005-...` (merged 2026-05-04)
- T1 plan: `docs/dev/quartal/0006-centrality-implementation-plan.md` (merged 2026-05-04)
- T2 plan: `docs/dev/quartal/0007-oth4-t2-quartal-functional-implementation-plan.md` (merged 2026-05-05)

**Live MCP-server baseline (pre-T3):** to be captured at Step 1.2 — current `make test` run + `make lint` warning count + a `cargo build` confirmation against mt-rs 0.5.

---

## 1. Context

T0–T2 added five quartal-side analytical surfaces to `mt-rs/crates/mt/src/quartal/`: `duality`, `verification`, `display`, `centrality`, `functional`. Those landed on **mt-rs 0.6**. The MCP server, however, pins `music-comp-mt = "0.5"` (in `~/lab/music-comp/ai-music-theory/mcp-server/Cargo.toml:63`) — the new quartal additions are invisible until that pin is bumped.

T3 is the **first phase of MCP exposure** (T4 will add the chord-level compute and verifier tools). The split is per spec §1.1: doing all 10 v2-tooling-spec MCP tools in one phase would be a sudden ~600–1200 line outlier breaking the per-phase rhythm. T3 ships read-only descriptive tools mirroring the T1/T2 analytical layer; T4 ships chord-level computation and verifiers.

Significant quartal awareness already exists in `oth.rs` (1881 lines, 45 tests) — `parse_orbit_identifier` accepts both quintal (`Q777`) and quartal (`Q555`) labels; the shared `OrbitObject` already carries `quartal_label` alongside `quintal_label`; all 12 existing `oth_*` tools surface quartal labels in their responses. T3 does **not** modify any of this — it adds new tools alongside existing ones in a new sibling file `q4.rs`.

---

## 2. Findings (for CDC review)

### F-T3-001 — `pc_to_note_name` uses flats in `oth.rs`, sharps in mt-rs (resolution: use mt-rs's sharps version)

**Spec §4.4 recommends:** "Reuse the following from `crate::tools::oth` (already `pub`): `pc_to_note_name` — existing helper".

**Reality (`crates/server/src/tools/oth.rs:50-56`):**

```rust
const NOTE_NAMES: [&str; 12] = [
    "C", "Db", "D", "Eb", "E", "F", "F#", "G", "Ab", "A", "Bb", "B",
];

fn pc_to_note_name(pc: u8) -> &'static str {
    NOTE_NAMES[(pc % 12) as usize]
}
```

This uses **flats** (`Db`, `Eb`, `Gb`, `Ab`, `Bb`). It's also `fn` (private), not `pub` — so it's not actually re-importable as the spec text suggests.

**mt-rs (`quintal/display.rs:69-87`, re-exported at `quartal::pc_to_note_name` since T1):**

```rust
match pc % 12 {
    0 => "C", 1 => "C#", 2 => "D", 3 => "D#", 4 => "E", 5 => "F",
    6 => "F#", 7 => "G", 8 => "G#", 9 => "A", 10 => "A#", 11 => "B",
    ...
}
```

This uses **sharps**.

**Spec test expectations (§6.1):**

- `test_q4_render_chord_q554_asymmetric`: `quartal_dashed == "A#–D#–G#–C"` ← sharps
- `test_q4_render_chord_q777_summit`: `quintal_dashed == "C–G–D–A"` ← no enharmonic ambiguity
- `q4_saddle_chords` example: `quartal_dashed == "D–G#–C–F#"` ← sharps

The dashed-rendering helpers in mt-rs (`render_quartal_chord_dashed`, `render_chord_dashed`, `render_pcset_dashed`) all internally call mt-rs's sharps-based `pc_to_note_name`. So the rendered string fields *are* sharps.

**Recommended resolution:** Q4 tools use **mt-rs's sharps-based `pc_to_note_name`** (via `music_comp_mt::quartal::pc_to_note_name`) for any `notes: Vec<String>` field, in addition to the dashed renderers. This keeps Q4's spelling internally consistent — `notes` and `quartal_dashed`/`quintal_dashed` would otherwise disagree on enharmonic spelling. Document the divergence from `oth.rs`'s flats convention as a deliberate Q4-perspective choice.

The plan's tool implementations import `music_comp_mt::quartal::pc_to_note_name` rather than touching `oth.rs`.

### F-T3-002 — Test naming convention (2-segment vs 3-segment)

**MCP-server CLAUDE.md (`~/lab/music-comp/ai-music-theory/mcp-server/CLAUDE.md:64`) prescribes:** `test_<fn>_<scenario>_<expectation>` (3 segments).

**Existing `oth.rs` precedent:** most of the 45 existing tests use 2-segment names (`test_get_oth_orbit_info_q777`, `test_parse_orbit_identifier_invalid`, etc.). Only a few of the older simple-helper tests use 3 segments.

**Spec §6.1 test names:** all 16 are 2-segment (`test_q4_functional_region_summit`, `test_q4_render_chord_q554_asymmetric`).

**Resolution:** follow the spec / `oth.rs` 2-segment precedent. The CLAUDE.md guidance is aspirational rather than enforced; matching `oth.rs` style keeps the new file consistent with its sibling.

### F-T3-003 — Coverage gate

**MCP-server CLAUDE.md (line 42):** "All tests pass (`make test`)" + "Coverage ≥ 95% (`make coverage`)".

**Spec §7 acceptance criteria:** does not gate on coverage explicitly.

**Resolution:** the 16 spec tests + the doctest count should easily clear 95% on the new `q4.rs` (5 small handlers, 3 helpers, ~10 trivial Args/Response struct field-list functions). If `make coverage` reports below 95% on q4.rs, the ledger §10 should flag specific uncovered branches. Plan §4.5 includes `make coverage` as an optional verification step.

### F-T3-004 — Plan-doc location convention

**Spec §13 says:** "the T3 plan document, when CC produces it, should land on `main` of `ai-music-theory` *before* the impl branch starts work, or be cherry-picked to `main` first if produced in one continuous session."

**Reality:** `~/lab/music-comp/ai-music-theory/mcp-server/` has no `docs/` directory yet. T0–T2 plans landed in `mt-rs/docs/dev/quartal/0005..0007-...md`.

**Resolution:** for self-consistency with the T0–T2 docs trail, write *this plan* into `mt-rs/docs/dev/quartal/0008-...md`. The user can relocate / rename as needed. The implementation deliverables (q4.rs, server.rs edits, the ledger) land in ai-music-theory; only the plan doc itself is in mt-rs. This is consistent with T0–T2's pattern of "spec + plan in mt-rs/docs/, implementation wherever".

### F-T3-005 — `parse_chord_pcs` re-use

**Spec §4.4:** "(optionally) `parse_chord_pcs` — for tool 5's input validation, if its signature suits".

**Reality (`oth.rs:150-159`):**

```rust
fn parse_chord_pcs(pcs: Vec<u8>) -> Result<PcChord> { ... }
```

This is `fn` (private), not `pub`. Same accessibility issue as `pc_to_note_name`. Re-using it would require either (a) upgrading it to `pub(crate)` in `oth.rs`, or (b) reproducing the 8 lines locally in `q4.rs`.

**Resolution:** reproduce the small validation locally in `q4.rs`'s `q4_render_chord` handler. Spec §11 D-quartal-T3-001 already establishes the precedent of "duplicate small private helpers rather than upgrade visibility on existing helpers" (for `get_space()`); apply the same rule here. ~6 lines duplicated.

---

## 3. File Structure

**Repo:** `~/lab/music-comp/ai-music-theory/mcp-server` (the workspace root).

```
crates/server/src/
├── tools/
│   ├── mod.rs              # MODIFY: add `pub mod q4;`
│   ├── oth.rs              # UNCHANGED — explicitly out of scope
│   └── q4.rs               # CREATE: ~350 lines, 5 handlers + 3 helpers + 16 tests
└── server.rs               # MODIFY: add Q4ToolsRegistry + register in build_server

Cargo.toml                  # MODIFY: bump music-comp-mt = "0.5" → "0.6"
Cargo.lock                  # AUTO-REGENERATED on cargo build
```

Plus the ledger:

```
oth4/oth4-T3-ledger.md      # CREATE: implementation report (lives in ai-music-theory)
```

Total source-and-test addition: ~430 lines (350 in q4.rs + ~80 in server.rs registry additions). Spec §12 caps at ~900; safely respected.

### Critical existing files / utilities to reuse (do not reinvent)

| Path (in ai-music-theory) | What | Why we use it |
|---|---|---|
| `crates/server/src/error.rs` | `Error::parse(String)`, `Result<T>` | Match `oth.rs` error pattern |
| `crates/server/src/server.rs:357-820` (`OthToolsRegistry`) | Tool-registry impl pattern | Mirror exact shape for `Q4ToolsRegistry` |
| `crates/server/src/server.rs:863-1199` (`build_server`) | `.add(oth_tools)` line | Insert `.add(q4_tools)` on the next line |
| `make_tool` from `fabryk_mcp` | Tool descriptor builder | Same as oth.rs |

| Path (in mt-rs, via `music-comp-mt = "0.6"`) | What | Why we use it |
|---|---|---|
| `quartal::pc_to_note_name` (T1) | Sharps-based note-name helper | Q4 tools' `notes` field (F-T3-001) |
| `quartal::render_quartal_chord_dashed` (T1) | `[4,5,6]`-legal stack walk | `q4_saddle_chords`, `q4_render_chord` |
| `quartal::render_pcset_dashed` (T1, re-export) | Ascending-pc form | `q4_render_chord` |
| `quintal::render_chord_dashed` | `[6,7,8]`-legal stack walk | `q4_saddle_chords`, `q4_render_chord` |
| `quartal::quartal_orbits_in` (T2) | `FunctionalRegion → Vec<QuartalOrbit>` | `q4_functional_region` |
| `quartal::quartal_pathway_stops` (T2) | `Pathway → Vec<(FunctionalRegion, Vec<QuartalOrbit>)>` | `q4_pathway` |
| `quartal::quartal_orbits_by_betweenness` (T1) | All 14 ranked | `q4_orbits_by_betweenness` |
| `quartal::quartal_saddle_chords` (T1) | `Vec<(PcChord, QuartalIntervalStructure)>` | `q4_saddle_chords` |
| `quartal::QuartalOrbit::functional_region` (T2) | Region of an orbit | All `Q4OrbitSummary` builds |
| `quartal::FunctionalRegion`, `Pathway` (T2 re-exports) | Enum types | Args parsing + Response field types |
| `quintal::classify_orbit`, `BaseSpace::new` | Orbit classification + cached space | Orbit lookup in `q4_render_chord` |

### Existing helpers in `oth.rs` that we **don't** reuse (duplicate or re-implement locally per F-T3-001/005)

- `oth.rs::pc_to_note_name` — uses flats; Q4 needs sharps (F-T3-001).
- `oth.rs::parse_chord_pcs` — private (F-T3-005); reproduce ~6 lines locally.
- `oth.rs::get_space()` — private (D-quartal-T3-001); add own private cached `get_space()` in `q4.rs`.

---

## 4. Tasks

### Task 1: Dep bump + baseline capture

**Files:**
- Modify: `Cargo.toml` (workspace root in ai-music-theory/mcp-server)
- Auto-update: `Cargo.lock`

This task does *only* the dep bump, captures the post-bump baseline, and confirms the workspace still builds clean. Splitting it from the scaffold task gives a clean checkpoint where any compile breakage from the 0.5 → 0.6 transition is isolated to a single commit (and easy to bisect).

- [ ] **Step 1.1: Confirm working tree state in ai-music-theory**

```bash
cd ~/lab/music-comp/ai-music-theory/mcp-server
git status -sb
```
Expected: clean working tree on `main` (or whatever the equivalent default branch is).

Create a feature branch:
```bash
git checkout -b feat/oth4-t3-quartal-mcp-tools
```

- [ ] **Step 1.2: Capture pre-bump baselines**

```bash
make test 2>&1 | tee /tmp/t3-pre-test.txt | tail -20
```
Record total passing test count + total time. The exact format of `make test` output should reveal the running totals.

```bash
make lint 2>&1 | tee /tmp/t3-pre-lint.txt | grep -cE "^warning"
```
Record the warning count. The MCP server's CLAUDE.md doesn't commit to "0 total" — gate on "no new warnings beyond this baseline".

```bash
cargo build 2>&1 | tail -5
```
Expected: clean build against mt-rs 0.5.

Record all numbers in scratch — the ledger §6 will need them.

- [ ] **Step 1.3: Bump `music-comp-mt` from `"0.5"` → `"0.6"`**

Edit `~/lab/music-comp/ai-music-theory/mcp-server/Cargo.toml`. Find:

```toml
music-comp-mt = { version = "0.5", features = ["serde"] }
```

Replace with:

```toml
music-comp-mt = { version = "0.6", features = ["serde"] }
```

(Leave the `features = ["serde"]` exactly as-is; serde gates the cfg_attr derives on `FunctionalRegion`, `Pathway`, etc.)

- [ ] **Step 1.4: Regenerate `Cargo.lock`**

```bash
cargo build 2>&1 | tee /tmp/t3-postbump-build.txt | tail -10
```

Expected: clean build. If compilation errors appear, the most likely cause is a signature change between mt-rs 0.5 and 0.6 in something `oth.rs` consumes. Inspect the error, fix the breakage in the **minimum** affected file, and document the change in the ledger §9 ("Judgment Calls — incidental compile fix").

If a function on the consumed surface was deprecated and replaced (e.g., `crossroads_chords` → `saddle_chords`), prefer migrating to the new name with a one-line `#[allow(deprecated)]` removal. Cite the change in the ledger.

If the build is clean (expected), proceed.

- [ ] **Step 1.5: Confirm tests + lint still pass post-bump**

```bash
make test 2>&1 | grep -E "test result:" | tail -10
```
Expected: same pre-bump totals (no behavioural change in mt-rs's API surfaces consumed by the existing tools).

```bash
make lint 2>&1 | grep -cE "^warning"
```
Expected: same as pre-bump baseline.

If anything changed, capture and document.

- [ ] **Step 1.6: Commit the dep bump**

```bash
git add Cargo.toml Cargo.lock
git commit -m "feat(deps): bump music-comp-mt 0.5 → 0.6 to access T0-T2 quartal additions (oth4-T3)"
```

---

### Task 2: Scaffold `q4.rs` + `mod.rs` declaration

**Files:**
- Create: `crates/server/src/tools/q4.rs` (initially: module docstring + private `get_space()` + empty inline `tests` mod)
- Modify: `crates/server/src/tools/mod.rs` (add `pub mod q4;`)

This task wires up an empty module so subsequent compile/test cycles are fast and incremental, and confirms the registry framework picks it up.

- [ ] **Step 2.1: Create `crates/server/src/tools/q4.rs` stub**

Create the file with module docstring + private cached `get_space()` (D-quartal-T3-001) + empty test module:

```rust
//! Quartal-perspective MCP tools — surfaces the T1/T2 analytical layer of
//! [`music_comp_mt::quartal`] through the MCP protocol with a `q4_*`
//! naming prefix.
//!
//! This module is the quartal-perspective sibling of [`crate::tools::oth`].
//! `oth.rs` houses tools whose primary perspective is quintal (with quartal
//! labels included as a courtesy field on every orbit response); `q4.rs`
//! houses tools whose primary perspective is quartal — region/pathway
//! queries, betweenness rankings in quartal vocabulary, saddle-chord
//! quartal renderings, and chord-rendering with both perspectives side by side.
//!
//! No new mathematics — every handler is a thin wrapper around a quartal
//! API call from mt-rs (T0–T2 work) plus serialisation into a
//! JSON-friendly response struct.

use std::sync::OnceLock;

use serde::{Deserialize, Serialize};

use music_comp_mt::quartal::{
    pc_to_note_name, quartal_orbits_by_betweenness, quartal_orbits_in, quartal_pathway_stops,
    quartal_saddle_chords, render_pcset_dashed, render_quartal_chord_dashed,
    FunctionalRegion, Pathway, QuartalIntervalStructure, QuartalOrbit,
};
use music_comp_mt::quintal::{
    classify_orbit, render_chord_dashed, BaseSpace, Orbit, PcChord,
};

use crate::error::{Error, Result};

// ============================================================================
// Module-level cache (D-quartal-T3-001: own private get_space, no upgrade
// of oth.rs's get_space visibility)
// ============================================================================

static SPACE: OnceLock<BaseSpace> = OnceLock::new();

fn get_space() -> &'static BaseSpace {
    SPACE.get_or_init(BaseSpace::new)
}

#[cfg(test)]
mod tests {
    // Tests added in Task 3.
}
```

- [ ] **Step 2.2: Wire `pub mod q4;` in `crates/server/src/tools/mod.rs`**

Current contents:
```rust
pub mod music_theory;
pub mod oth;
```

Change to:
```rust
pub mod music_theory;
pub mod oth;
pub mod q4;
```

- [ ] **Step 2.3: Verify the empty wiring compiles cleanly**

```bash
cargo build 2>&1 | tail -3
```
Expected: succeeds, no new warnings.

```bash
make lint 2>&1 | grep -cE "^warning"
```
Expected: same as Task 1 post-bump baseline. (The empty `q4.rs` brings in unused imports — they're under `use` statements that the handler implementations will exercise in Task 3. If clippy flags this in Task 2, prefix the imports with `#[allow(unused_imports)]` and remove the allow once Task 3 implements the handlers.)

If clippy *does* flag unused imports here, an alternative is to write the module skeleton with a trivial comment-only body — then add the imports incrementally in Task 3 alongside the handlers. Pick whichever creates fewer warnings noise.

```bash
make test 2>&1 | grep -E "test result:" | tail -5
```
Expected: same total as Task 1 baseline (zero new tests).

- [ ] **Step 2.4: Commit the scaffold**

```bash
git add crates/server/src/tools/q4.rs crates/server/src/tools/mod.rs
git commit -m "feat(server): scaffold q4 tool-handler module stub (oth4-T3)"
```

---

### Task 3: Implement five Q4 tool handlers + tests (TDD)

**Files:**
- Modify: `crates/server/src/tools/q4.rs` (substantial expansion — ~350 lines total)

This task implements all five handlers and their tests in a single TDD pass: write test → fail → implement → pass → repeat. The five tools are independent (no inter-dependencies), so they can land in any order — the plan suggests a `simple → complex` ordering for fast feedback.

The structure of the file after Task 3 will be:

1. Module docstring (Task 2)
2. `use` statements (Task 2 — possibly augmented if needed)
3. `OnceLock` cache + `get_space()` (Task 2)
4. Helper fns (`parse_region`, `parse_pathway`, `build_q4_orbit_summary`)
5. Tool 1: `q4_functional_region` (Args, Response, handler)
6. Tool 2: `q4_pathway` (Args, Response, handler, plus `Q4PathwayStop` shared struct)
7. Tool 3: `q4_orbits_by_betweenness` (Args, Response, `Q4OrbitBetweennessEntry` struct, handler)
8. Tool 4: `q4_saddle_chords` (Args, Response, `Q4ChordSummary` shared struct, handler)
9. Tool 5: `q4_render_chord` (Args, Response, handler — uses `Q4ChordSummary` and `Q4OrbitSummary`)
10. `#[cfg(test)] mod tests` with 16 tests

Shared structs (`Q4OrbitSummary`, `Q4ChordSummary`) defined once at file scope; per-tool Args and Response next to their handler.

- [ ] **Step 3.1: Write the first failing tests (Tool 1: `q4_functional_region`)**

Inside the `#[cfg(test)] mod tests { ... }` block at the bottom of `q4.rs`:

```rust
#[cfg(test)]
mod tests {
    use super::*;

    // ───────────────────────── q4_functional_region ─────────────────────────

    #[test]
    fn test_q4_functional_region_summit() {
        let resp = q4_functional_region(Q4FunctionalRegionArgs {
            region: "Summit".into(),
        })
        .unwrap();
        assert_eq!(resp.region, "Summit");
        assert_eq!(resp.orbit_count, 1);
        assert_eq!(resp.quartal_orbits.len(), 1);
        assert_eq!(resp.quartal_orbits[0].quartal_label, "Q555");
        assert_eq!(resp.quartal_orbits[0].quintal_label, "Q777");
    }

    #[test]
    fn test_q4_functional_region_slope() {
        let resp = q4_functional_region(Q4FunctionalRegionArgs {
            region: "Slope".into(),
        })
        .unwrap();
        assert_eq!(resp.orbit_count, 4);
        let labels: Vec<&str> = resp
            .quartal_orbits
            .iter()
            .map(|o| o.quartal_label.as_str())
            .collect();
        // Declaration order from QuartalOrbit::all() filter (F-T2-002):
        assert_eq!(labels, vec!["Q655", "Q564", "Q654", "Q645"]);
    }

    #[test]
    fn test_q4_functional_region_case_insensitive() {
        let resp = q4_functional_region(Q4FunctionalRegionArgs {
            region: "saddle".into(),
        })
        .unwrap();
        assert_eq!(resp.region, "Saddle");
        assert_eq!(resp.orbit_count, 1);
        assert_eq!(resp.quartal_orbits[0].quartal_label, "Q646");
    }

    #[test]
    fn test_q4_functional_region_invalid() {
        let result = q4_functional_region(Q4FunctionalRegionArgs {
            region: "Bogus".into(),
        });
        assert!(result.is_err());
    }
}
```

Run: `cargo test --package server tools::q4::tests 2>&1 | tail -20`
Expected: `error[E0425]: cannot find function q4_functional_region`. (Test compile failure since handler not yet implemented.)

- [ ] **Step 3.2: Implement Tool 1's helpers + Args/Response/handler**

Above the `#[cfg(test)]` block, add the shared `Q4OrbitSummary` struct, the `parse_region` and `build_q4_orbit_summary` helpers, then Tool 1 itself:

```rust
// ============================================================================
// Shared response struct — used by tools 1, 2, 3, 4, 5.
// ============================================================================

/// Quartal-perspective orbit summary, returned by all Q4 tools that
/// surface orbit-level data.
#[derive(Serialize, Clone)]
pub struct Q4OrbitSummary {
    pub quartal_label: String,
    pub quintal_label: String,
    pub quartal_is: [u8; 3],
    pub quintal_is: [u8; 3],
    pub size: usize,
    pub degree: usize,
}

// ============================================================================
// Helpers
// ============================================================================

/// Parse a [`FunctionalRegion`] from a case-insensitive string. Returns
/// `Err(Error::parse)` listing the seven valid names if unrecognised.
fn parse_region(s: &str) -> Result<FunctionalRegion> {
    match s.trim().to_lowercase().as_str() {
        "summit" => Ok(FunctionalRegion::Summit),
        "plateau" => Ok(FunctionalRegion::Plateau),
        "slope" => Ok(FunctionalRegion::Slope),
        "valley" => Ok(FunctionalRegion::Valley),
        "saddle" => Ok(FunctionalRegion::Saddle),
        "precipice" => Ok(FunctionalRegion::Precipice),
        "narrows" => Ok(FunctionalRegion::Narrows),
        _ => Err(Error::parse(format!(
            "Unknown functional region '{}'. Valid: Summit, Plateau, Slope, \
             Valley, Saddle, Precipice, Narrows.",
            s
        ))),
    }
}

/// Build a [`Q4OrbitSummary`] from a [`QuartalOrbit`].
fn build_q4_orbit_summary(orbit: &QuartalOrbit) -> Q4OrbitSummary {
    let quintal = orbit.to_quintal();
    let qis = orbit.representative();
    let qisr = quintal.representative();
    Q4OrbitSummary {
        quartal_label: format!("{:?}", orbit),
        quintal_label: format!("{:?}", quintal),
        quartal_is: qis.intervals(),
        quintal_is: qisr.intervals(),
        size: orbit.size(),
        degree: orbit.degree(),
    }
}

// ============================================================================
// Tool 1: q4_functional_region
// ============================================================================

#[derive(Deserialize)]
pub struct Q4FunctionalRegionArgs {
    /// Region name (case-insensitive): Summit, Plateau, Slope, Valley,
    /// Saddle, Precipice, Narrows.
    pub region: String,
}

#[derive(Serialize)]
pub struct Q4FunctionalRegionResponse {
    pub region: String,
    pub orbit_count: usize,
    pub quartal_orbits: Vec<Q4OrbitSummary>,
}

/// Get all quartal orbits in a given functional region, with quartal +
/// quintal interval structures, sizes, and degrees.
pub fn q4_functional_region(
    args: Q4FunctionalRegionArgs,
) -> Result<Q4FunctionalRegionResponse> {
    let region = parse_region(&args.region)?;
    let orbits = quartal_orbits_in(region);
    let summaries: Vec<Q4OrbitSummary> = orbits.iter().map(build_q4_orbit_summary).collect();
    Ok(Q4FunctionalRegionResponse {
        region: format!("{}", region),
        orbit_count: summaries.len(),
        quartal_orbits: summaries,
    })
}
```

**Note:** `QuartalIntervalStructure::intervals()` returns `[u8; 3]`. `IntervalStructure::intervals()` likewise. Confirm these methods exist when implementing — if a method is missing, expose `.0`, `.1`, `.2` directly via a `to_array()` helper (small change, document in ledger §9).

- [ ] **Step 3.3: Run Tool 1 tests + verify pass**

```bash
cargo test --package server tools::q4::tests::test_q4_functional_region 2>&1 | tail -15
```
Expected: 4 tests pass.

- [ ] **Step 3.4: Implement Tool 2 (`q4_pathway`)**

Append to `q4.rs` (above the test module):

```rust
// ============================================================================
// Tool 2: q4_pathway
// ============================================================================

#[derive(Deserialize)]
pub struct Q4PathwayArgs {
    /// Pathway name: "Cadence" or "Departure" (case-insensitive).
    pub pathway: String,
}

#[derive(Serialize)]
pub struct Q4PathwayResponse {
    pub pathway: String,
    pub stops: Vec<Q4PathwayStop>,
    pub stop_count: usize,
}

#[derive(Serialize, Clone)]
pub struct Q4PathwayStop {
    pub region: String,
    pub quartal_orbits: Vec<Q4OrbitSummary>,
}

fn parse_pathway(s: &str) -> Result<Pathway> {
    match s.trim().to_lowercase().as_str() {
        "cadence" => Ok(Pathway::Cadence),
        "departure" => Ok(Pathway::Departure),
        _ => Err(Error::parse(format!(
            "Unknown pathway '{}'. Valid: Cadence, Departure.",
            s
        ))),
    }
}

/// Get the quartal-labelled stop list for a canonical OTH pathway
/// (Cadence: Saddle → Slope → Summit, or Departure:
/// Summit → Plateau → Slope → Saddle).
pub fn q4_pathway(args: Q4PathwayArgs) -> Result<Q4PathwayResponse> {
    let pathway = parse_pathway(&args.pathway)?;
    let pairs = quartal_pathway_stops(pathway);
    let stops: Vec<Q4PathwayStop> = pairs
        .into_iter()
        .map(|(region, orbits)| Q4PathwayStop {
            region: format!("{}", region),
            quartal_orbits: orbits.iter().map(build_q4_orbit_summary).collect(),
        })
        .collect();
    let stop_count = stops.len();
    Ok(Q4PathwayResponse {
        pathway: format!("{}", pathway),
        stops,
        stop_count,
    })
}
```

Add tests in the test module:

```rust
    // ───────────────────────────── q4_pathway ─────────────────────────────

    #[test]
    fn test_q4_pathway_cadence() {
        let resp = q4_pathway(Q4PathwayArgs {
            pathway: "Cadence".into(),
        })
        .unwrap();
        assert_eq!(resp.stop_count, 3);
        assert_eq!(resp.stops[0].region, "Saddle");
        assert_eq!(resp.stops[0].quartal_orbits[0].quartal_label, "Q646");
        assert_eq!(resp.stops[2].region, "Summit");
        assert_eq!(resp.stops[2].quartal_orbits[0].quartal_label, "Q555");
    }

    #[test]
    fn test_q4_pathway_departure() {
        let resp = q4_pathway(Q4PathwayArgs {
            pathway: "Departure".into(),
        })
        .unwrap();
        assert_eq!(resp.stop_count, 4);
        let regions: Vec<&str> = resp.stops.iter().map(|s| s.region.as_str()).collect();
        assert_eq!(regions, vec!["Summit", "Plateau", "Slope", "Saddle"]);
    }

    #[test]
    fn test_q4_pathway_invalid() {
        let result = q4_pathway(Q4PathwayArgs {
            pathway: "Cadenza".into(),
        });
        assert!(result.is_err());
    }
```

Run: `cargo test --package server tools::q4::tests::test_q4_pathway 2>&1 | tail -15` — expect 3 pass.

- [ ] **Step 3.5: Implement Tool 3 (`q4_orbits_by_betweenness`)**

Append:

```rust
// ============================================================================
// Tool 3: q4_orbits_by_betweenness
// ============================================================================

#[derive(Deserialize)]
pub struct Q4OrbitsByBetweennessArgs {}

#[derive(Serialize)]
pub struct Q4OrbitsByBetweennessResponse {
    pub ranking: Vec<Q4OrbitBetweennessEntry>,
}

#[derive(Serialize, Clone)]
pub struct Q4OrbitBetweennessEntry {
    pub rank: usize,
    pub quartal_label: String,
    pub quintal_label: String,
    pub quartal_is: [u8; 3],
    pub max_betweenness: f64,
    pub functional_region: String,
}

/// Rank all 14 quartal orbits by maximum betweenness centrality of any
/// member chord (descending).
pub fn q4_orbits_by_betweenness(
    _args: Q4OrbitsByBetweennessArgs,
) -> Result<Q4OrbitsByBetweennessResponse> {
    let ranked = quartal_orbits_by_betweenness(get_space());
    let entries: Vec<Q4OrbitBetweennessEntry> = ranked
        .into_iter()
        .enumerate()
        .map(|(i, (orbit, value))| {
            let quintal = orbit.to_quintal();
            Q4OrbitBetweennessEntry {
                rank: i + 1,
                quartal_label: format!("{:?}", orbit),
                quintal_label: format!("{:?}", quintal),
                quartal_is: orbit.representative().intervals(),
                max_betweenness: value,
                functional_region: format!("{}", orbit.functional_region()),
            }
        })
        .collect();
    Ok(Q4OrbitsByBetweennessResponse { ranking: entries })
}
```

Add tests:

```rust
    // ───────────────────── q4_orbits_by_betweenness ───────────────────────

    #[test]
    fn test_q4_orbits_by_betweenness_count() {
        let resp = q4_orbits_by_betweenness(Q4OrbitsByBetweennessArgs {}).unwrap();
        assert_eq!(resp.ranking.len(), 14);
        for (i, entry) in resp.ranking.iter().enumerate() {
            assert_eq!(entry.rank, i + 1);
        }
    }

    #[test]
    fn test_q4_orbits_by_betweenness_top_is_saddle() {
        let resp = q4_orbits_by_betweenness(Q4OrbitsByBetweennessArgs {}).unwrap();
        assert_eq!(resp.ranking[0].quartal_label, "Q646");
        assert_eq!(resp.ranking[0].functional_region, "Saddle");
    }

    #[test]
    fn test_q4_orbits_by_betweenness_descending() {
        let resp = q4_orbits_by_betweenness(Q4OrbitsByBetweennessArgs {}).unwrap();
        for window in resp.ranking.windows(2) {
            assert!(
                window[0].max_betweenness >= window[1].max_betweenness,
                "betweenness must be non-strictly descending: {} < {}",
                window[0].max_betweenness,
                window[1].max_betweenness
            );
        }
    }
```

Run: `cargo test --package server tools::q4::tests::test_q4_orbits_by_betweenness 2>&1 | tail -10` — expect 3 pass.

- [ ] **Step 3.6: Implement Tool 4 (`q4_saddle_chords`)**

Append:

```rust
// ============================================================================
// Shared chord summary — used by tools 4 + 5
// ============================================================================

/// Quartal-perspective chord summary.
#[derive(Serialize, Clone)]
pub struct Q4ChordSummary {
    pub pcs: Vec<u8>,
    pub notes: Vec<String>,
    pub quartal_is: [u8; 3],
    pub quartal_dashed: String,
    pub quintal_dashed: String,
}

fn build_q4_chord_summary(chord: &PcChord, quartal_is: QuartalIntervalStructure) -> Q4ChordSummary {
    let pcs = chord.pcs.to_vec();
    let notes: Vec<String> = pcs.iter().map(|&pc| pc_to_note_name(pc).to_string()).collect();
    Q4ChordSummary {
        pcs,
        notes,
        quartal_is: [quartal_is.0, quartal_is.1, quartal_is.2],
        quartal_dashed: render_quartal_chord_dashed(chord),
        quintal_dashed: render_chord_dashed(chord),
    }
}

// ============================================================================
// Tool 4: q4_saddle_chords
// ============================================================================

#[derive(Deserialize)]
pub struct Q4SaddleChordsArgs {}

#[derive(Serialize)]
pub struct Q4SaddleChordsResponse {
    pub orbit: String,
    pub chords: Vec<Q4ChordSummary>,
}

/// Get the six saddle chords (top by betweenness centrality, all members
/// of the Q646 / Q686 orbit) with quartal interval structures and both
/// quartal and quintal stack-walk renderings.
pub fn q4_saddle_chords(_args: Q4SaddleChordsArgs) -> Result<Q4SaddleChordsResponse> {
    let pairs = quartal_saddle_chords(get_space());
    let chords: Vec<Q4ChordSummary> = pairs
        .into_iter()
        .map(|(chord, qis)| build_q4_chord_summary(&chord, qis))
        .collect();
    Ok(Q4SaddleChordsResponse {
        orbit: "Q646".to_string(),
        chords,
    })
}
```

**Implementation note:** `PcChord::pcs` is a public field per mt-rs (verified during T1 implementation — `pcs: [u8; 4]`). Use `chord.pcs.to_vec()` directly, no method call.

Tests:

```rust
    // ─────────────────────────── q4_saddle_chords ─────────────────────────

    #[test]
    fn test_q4_saddle_chords_count() {
        let resp = q4_saddle_chords(Q4SaddleChordsArgs {}).unwrap();
        assert_eq!(resp.orbit, "Q646");
        assert_eq!(resp.chords.len(), 6);
    }

    #[test]
    fn test_q4_saddle_chords_quartal_is() {
        let resp = q4_saddle_chords(Q4SaddleChordsArgs {}).unwrap();
        for chord in &resp.chords {
            assert_eq!(
                chord.quartal_is, [6, 4, 6],
                "saddle chord {:?} did not have IS [6, 4, 6]",
                chord.pcs
            );
        }
    }

    #[test]
    fn test_q4_saddle_chords_renderings_differ() {
        // Each saddle chord should render to a different walk in quartal vs
        // quintal — palindromic IS does not imply identical walk strings.
        let resp = q4_saddle_chords(Q4SaddleChordsArgs {}).unwrap();
        for chord in &resp.chords {
            assert_ne!(
                chord.quartal_dashed, chord.quintal_dashed,
                "saddle chord {:?} produced identical quartal and quintal walks: '{}'",
                chord.pcs, chord.quartal_dashed
            );
        }
    }
```

Run: `cargo test --package server tools::q4::tests::test_q4_saddle_chords 2>&1 | tail -10` — expect 3 pass.

- [ ] **Step 3.7: Implement Tool 5 (`q4_render_chord`)**

This is the most complex tool — handles validation (4 pcs required), graceful fallback for chords outside the canonical base space, and includes orbit classification.

Append:

```rust
// ============================================================================
// Tool 5: q4_render_chord
// ============================================================================

#[derive(Deserialize)]
pub struct Q4RenderChordArgs {
    /// Four pitch classes in 0..=11.
    pub pcs: Vec<u8>,
}

#[derive(Serialize)]
pub struct Q4RenderChordResponse {
    pub pcs: Vec<u8>,
    pub pcset_dashed: String,
    pub quartal_dashed: String,
    pub quintal_dashed: String,
    pub quartal_is: Option<[u8; 3]>,
    pub quintal_is: Option<[u8; 3]>,
    pub orbit: Option<Q4OrbitSummary>,
}

/// Render a four-pc chord in three forms (ascending pcset, quartal stack
/// walk, quintal stack walk) plus quartal/quintal interval structures and
/// orbit classification.
pub fn q4_render_chord(args: Q4RenderChordArgs) -> Result<Q4RenderChordResponse> {
    if args.pcs.len() != 4 {
        return Err(Error::parse(format!(
            "Expected exactly 4 pitch classes, got {}",
            args.pcs.len()
        )));
    }
    let arr: [u8; 4] = [args.pcs[0], args.pcs[1], args.pcs[2], args.pcs[3]];
    let chord = PcChord::new(arr)
        .map_err(|e| Error::parse(format!("Invalid pitch classes: {}", e)))?;

    let quintal_is = chord.interval_structure().map(|is| is.intervals());
    let quartal_is = music_comp_mt::quartal::pc_chord_quartal_intervals(&chord)
        .map(|qis| [qis.0, qis.1, qis.2]);
    let orbit = classify_orbit(&chord)
        .map(|o| build_q4_orbit_summary(&QuartalOrbit::from_quintal(&o)));

    Ok(Q4RenderChordResponse {
        pcs: chord.pcs.to_vec(),
        pcset_dashed: render_pcset_dashed(&chord),
        quartal_dashed: render_quartal_chord_dashed(&chord),
        quintal_dashed: render_chord_dashed(&chord),
        quartal_is,
        quintal_is,
        orbit,
    })
}
```

**Method signature checks** (verify when implementing):
- `PcChord::interval_structure(&self) -> Option<IntervalStructure>` — returns `None` for non-`[6,8]`-legal chords. ✓ confirmed in mt-rs
- `quartal::pc_chord_quartal_intervals(&PcChord) -> Option<QuartalIntervalStructure>` — confirmed ✓
- `classify_orbit(&PcChord) -> Option<Orbit>` — confirmed ✓
- `IntervalStructure::intervals(&self) -> [u8; 3]` — confirmed ✓
- `QuartalIntervalStructure(.0, .1, .2)` — public tuple-struct fields ✓

Tests:

```rust
    // ─────────────────────────── q4_render_chord ──────────────────────────

    #[test]
    fn test_q4_render_chord_q777_summit() {
        let resp = q4_render_chord(Q4RenderChordArgs {
            pcs: vec![0, 2, 7, 9],
        })
        .unwrap();
        assert_eq!(resp.pcset_dashed, "C–D–G–A");
        assert_eq!(resp.quartal_dashed, "A–D–G–C");
        assert_eq!(resp.quintal_dashed, "C–G–D–A");
        assert_eq!(resp.quartal_is, Some([5, 5, 5]));
        assert_eq!(resp.quintal_is, Some([7, 7, 7]));
        let orbit = resp.orbit.unwrap();
        assert_eq!(orbit.quartal_label, "Q555");
        assert_eq!(orbit.quintal_label, "Q777");
    }

    #[test]
    fn test_q4_render_chord_q554_asymmetric() {
        // ASYMMETRIC regression: pcs [0, 3, 8, 10] is Q554 quartal /
        // Q877 quintal. The sharps-spelled walk strings catch any
        // accidental flats-spelling regression (F-T3-001).
        let resp = q4_render_chord(Q4RenderChordArgs {
            pcs: vec![0, 3, 8, 10],
        })
        .unwrap();
        assert_eq!(resp.quartal_dashed, "A#–D#–G#–C");
        assert_eq!(resp.quartal_is, Some([5, 5, 4]));
        assert_eq!(resp.quintal_is, Some([8, 7, 7]));
        let orbit = resp.orbit.unwrap();
        assert_eq!(orbit.quartal_label, "Q554");
        assert_eq!(orbit.quintal_label, "Q877");
    }

    #[test]
    fn test_q4_render_chord_invalid_pcs_count() {
        let result = q4_render_chord(Q4RenderChordArgs {
            pcs: vec![0, 2, 7],
        });
        assert!(result.is_err());
    }

    #[test]
    fn test_q4_render_chord_outside_base_space() {
        // pcs [0,1,2,3] has no [6,8]-legal IS — should return Some(_) for
        // the rendering fields (fallback to ascending-pc) but None for
        // quartal_is, quintal_is, and orbit.
        let resp = q4_render_chord(Q4RenderChordArgs {
            pcs: vec![0, 1, 2, 3],
        })
        .unwrap();
        assert_eq!(resp.pcset_dashed, "C–C#–D–D#");
        assert_eq!(resp.quartal_dashed, "C–C#–D–D#"); // fallback
        assert_eq!(resp.quintal_dashed, "C–C#–D–D#"); // fallback
        assert_eq!(resp.quartal_is, None);
        assert_eq!(resp.quintal_is, None);
        assert!(resp.orbit.is_none());
    }
```

Run: `cargo test --package server tools::q4::tests::test_q4_render_chord 2>&1 | tail -10` — expect 4 pass.

- [ ] **Step 3.8: Run all 16 q4 tests + verify clean lint/build**

```bash
cargo test --package server tools::q4 2>&1 | tail -25
```
Expected: **16 tests pass** (4 + 3 + 3 + 3 + 4 = 17 wait — let me recount: 4 region + 3 pathway + 3 betweenness + 3 saddle + 4 render = 17). Hmm — let me recheck the spec: spec §6.1 lists 16 tests. The plan adds one extra `test_q4_orbits_by_betweenness_count` rank-numbering check. So **17 inline tests total**. The spec wording is "16 minimum" — 17 is above that floor. Document the extra in ledger §8.

```bash
make test 2>&1 | grep -E "test result:" | tail -10
```
Expected: existing-baseline + 17.

```bash
make lint 2>&1 | grep -cE "^warning"
```
Expected: same as baseline. If clippy flags `clippy::needless_pass_by_value` on `q4_orbits_by_betweenness(_args: Q4OrbitsByBetweennessArgs)` (the empty-args struct), follow its suggestion or add `#[allow]` with a comment that no-args structs are an MCP convention.

```bash
cargo doc --no-deps 2>&1 | grep -ciE "missing|broken"
```
Expected: 0 (matching mt-rs's discipline; the MCP server doesn't have a hard "0 missing" rule but cleanness is the local norm).

- [ ] **Step 3.9: Commit Task 3**

```bash
git add crates/server/src/tools/q4.rs
git commit -m "feat(server): add five q4_* tool handlers + 17 tests (oth4-T3)"
```

---

### Task 4: Register `Q4ToolsRegistry` in `server.rs`

**Files:**
- Modify: `crates/server/src/server.rs`

This task wires the five handlers into the MCP dispatch layer. Mirrors the exact shape of `OthToolsRegistry` (lines 355–820 in current server.rs).

- [ ] **Step 4.1: Add `Q4ToolsRegistry` struct + impl**

Insert *after* `OthToolsRegistry`'s closing `}` (around line 820), *before* the `// === Server builder ===` separator. Layout:

```rust
// ============================================================================
// Q4ToolsRegistry (5 tools — quartal-perspective MCP tooling, oth4-T3)
// ============================================================================

struct Q4ToolsRegistry;

impl ToolRegistry for Q4ToolsRegistry {
    fn tools(&self) -> Vec<Tool> {
        vec![
            make_tool(
                "q4_functional_region",
                "Get all quartal orbits in a given functional region (Summit, \
                 Plateau, Slope, Valley, Saddle, Precipice, Narrows). Returns \
                 orbits with their quartal and quintal interval structures, \
                 sizes, and degrees.",
                json!({
                    "type": "object",
                    "properties": {
                        "region": {
                            "type": "string",
                            "enum": ["Summit", "Plateau", "Slope", "Valley", "Saddle", "Precipice", "Narrows"],
                            "description": "Functional region name (case-insensitive)."
                        }
                    },
                    "required": ["region"]
                }),
            ),
            make_tool(
                "q4_pathway",
                "Get the quartal-labelled stop list for a canonical OTH pathway \
                 (Cadence: Saddle → Slope → Summit, or Departure: Summit → \
                 Plateau → Slope → Saddle). Each stop pairs the region with its \
                 quartal orbits.",
                json!({
                    "type": "object",
                    "properties": {
                        "pathway": {
                            "type": "string",
                            "enum": ["Cadence", "Departure"],
                            "description": "Pathway name (case-insensitive)."
                        }
                    },
                    "required": ["pathway"]
                }),
            ),
            make_tool(
                "q4_orbits_by_betweenness",
                "Rank all 14 quartal orbits by maximum betweenness centrality \
                 of any member chord (descending). Returns each orbit's quartal \
                 label, quintal label, interval structure, max betweenness, and \
                 functional region.",
                json!({
                    "type": "object",
                    "properties": {}
                }),
            ),
            make_tool(
                "q4_saddle_chords",
                "Get the six saddle chords (members of the Q646 / Q686 orbit \
                 at maximum betweenness centrality) with their quartal interval \
                 structures and both quartal and quintal stack-walk renderings.",
                json!({
                    "type": "object",
                    "properties": {}
                }),
            ),
            make_tool(
                "q4_render_chord",
                "Render a four-pc chord in three forms: ascending pitch-class \
                 set, quartal stack walk (using [4,5,6]-legal forward intervals), \
                 and quintal stack walk (using [6,7,8]-legal forward intervals). \
                 Also returns quartal/quintal interval structures and orbit \
                 classification when the chord is in the canonical base space.",
                json!({
                    "type": "object",
                    "properties": {
                        "pcs": {
                            "type": "array",
                            "items": { "type": "integer", "minimum": 0, "maximum": 11 },
                            "minItems": 4,
                            "maxItems": 4,
                            "description": "Four pitch classes (0-11)."
                        }
                    },
                    "required": ["pcs"]
                }),
            ),
        ]
    }

    fn call(&self, name: &str, args: Value) -> Option<ToolResult> {
        match name {
            "q4_functional_region" => Some(Box::pin(async move {
                let args: tools::q4::Q4FunctionalRegionArgs = serde_json::from_value(args)
                    .map_err(|e| {
                        ErrorData::new(
                            ErrorCode::INVALID_PARAMS,
                            format!("Invalid parameters: {}", e),
                            None,
                        )
                    })?;
                let response = tools::q4::q4_functional_region(args)
                    .map_err(|e| e.to_mcp_error_with_context("Error in q4_functional_region"))?;
                serialize_response(&response)
            })),
            "q4_pathway" => Some(Box::pin(async move {
                let args: tools::q4::Q4PathwayArgs = serde_json::from_value(args)
                    .map_err(|e| {
                        ErrorData::new(
                            ErrorCode::INVALID_PARAMS,
                            format!("Invalid parameters: {}", e),
                            None,
                        )
                    })?;
                let response = tools::q4::q4_pathway(args)
                    .map_err(|e| e.to_mcp_error_with_context("Error in q4_pathway"))?;
                serialize_response(&response)
            })),
            "q4_orbits_by_betweenness" => Some(Box::pin(async move {
                let args: tools::q4::Q4OrbitsByBetweennessArgs = serde_json::from_value(args)
                    .map_err(|e| {
                        ErrorData::new(
                            ErrorCode::INVALID_PARAMS,
                            format!("Invalid parameters: {}", e),
                            None,
                        )
                    })?;
                let response = tools::q4::q4_orbits_by_betweenness(args)
                    .map_err(|e| e.to_mcp_error_with_context("Error in q4_orbits_by_betweenness"))?;
                serialize_response(&response)
            })),
            "q4_saddle_chords" => Some(Box::pin(async move {
                let args: tools::q4::Q4SaddleChordsArgs = serde_json::from_value(args)
                    .map_err(|e| {
                        ErrorData::new(
                            ErrorCode::INVALID_PARAMS,
                            format!("Invalid parameters: {}", e),
                            None,
                        )
                    })?;
                let response = tools::q4::q4_saddle_chords(args)
                    .map_err(|e| e.to_mcp_error_with_context("Error in q4_saddle_chords"))?;
                serialize_response(&response)
            })),
            "q4_render_chord" => Some(Box::pin(async move {
                let args: tools::q4::Q4RenderChordArgs = serde_json::from_value(args)
                    .map_err(|e| {
                        ErrorData::new(
                            ErrorCode::INVALID_PARAMS,
                            format!("Invalid parameters: {}", e),
                            None,
                        )
                    })?;
                let response = tools::q4::q4_render_chord(args)
                    .map_err(|e| e.to_mcp_error_with_context("Error in q4_render_chord"))?;
                serialize_response(&response)
            })),
            _ => None,
        }
    }
}
```

- [ ] **Step 4.2: Register `Q4ToolsRegistry` in `build_server`**

In `build_server` (around line 863), find:

```rust
    let music_theory_tools = MusicTheoryToolsRegistry;
    let oth_tools = OthToolsRegistry;
```

Add:
```rust
    let music_theory_tools = MusicTheoryToolsRegistry;
    let oth_tools = OthToolsRegistry;
    let q4_tools = Q4ToolsRegistry;
```

Then find the `.add(...)` chain (around line 1198–1199):

```rust
        .add(music_theory_tools)
        .add(oth_tools);
```

Change to:

```rust
        .add(music_theory_tools)
        .add(oth_tools)
        .add(q4_tools);
```

(Per D-quartal-T3-002: register `Q4ToolsRegistry` *after* `OthToolsRegistry` for deterministic dispatch order.)

- [ ] **Step 4.3: Build + test + lint**

```bash
cargo build 2>&1 | tail -3
```
Expected: clean.

```bash
make test 2>&1 | grep -E "test result:" | tail -10
```
Expected: same as Task 3 (registry registration adds no new tests).

```bash
make lint 2>&1 | grep -cE "^warning"
```
Expected: same as baseline.

- [ ] **Step 4.4: (Optional) Smoke-test the registry via tool list**

If the project has a CLI command that lists registered MCP tools (e.g. `cargo run --bin music-theory-mcp -- list-tools`), run it and confirm the five `q4_*` tools appear after the `oth_*` tools. If no such command, skip this step.

- [ ] **Step 4.5: Commit Task 4**

```bash
git add crates/server/src/server.rs
git commit -m "feat(server): register Q4ToolsRegistry with 5 new q4_* MCP tools (oth4-T3)"
```

---

### Task 5: Final acceptance verification + ledger report

**Files:**
- Create: `oth4/oth4-T3-ledger.md` (in ai-music-theory)

- [ ] **Step 5.1: Walk the spec §7 acceptance criteria**

| Criterion | Command | Pass condition |
|---|---|---|
| `Cargo.toml` bumped | `grep music-comp-mt Cargo.toml` | shows `version = "0.6"` |
| `Cargo.lock` regenerated | `git log -1 --stat Cargo.lock` | mod time post-bump |
| `cargo build` (workspace) | `cargo build` | exit 0, no new warnings |
| `make test` passes | `make test \| tail -10` | baseline + 17 |
| `cargo clippy --all-targets` | `make lint \| grep -cE '^warning'` | same as baseline |
| Public rustdoc on all 5 handlers | manual eyeball of `q4.rs` | each `pub fn` has `///` block |
| Registry registration | `grep Q4ToolsRegistry server.rs` | Both definition and `.add()` present |
| Asymmetric coverage | `grep test_q4_render_chord_q554_asymmetric q4.rs` | matches |
| `make format` | `make format && git diff` | empty (no fmt drift) |
| No changes outside §2/§3 | `git diff $(git merge-base HEAD main) --stat` | only Cargo.toml/lock + tools/mod.rs + tools/q4.rs + server.rs + ledger |

- [ ] **Step 5.2: (Optional) Coverage check**

```bash
make coverage 2>&1 | tail -10
```
If the project has the `make coverage` target wired up (per CLAUDE.md line 42), check the `q4.rs` line is ≥95%. If below 95%, identify uncovered branches and either (a) add a test, or (b) document in ledger §10. Per F-T3-003, coverage is not a hard gate, but it is the project's stated standard.

- [ ] **Step 5.3: Generate the ledger report**

Create `~/lab/music-comp/ai-music-theory/oth4/oth4-T3-ledger.md` per spec §8 template. (Create the `oth4/` directory if it doesn't exist — same convention as mt-rs's `oth4/`).

Section-by-section content guidance:

- **§1 Summary:** mention the dep bump prominently. Note the cross-repo nature (T0–T2 in mt-rs, T3 in ai-music-theory). Cite F-T3-001 sharps/flats finding and the resolution of using mt-rs's `pc_to_note_name`.
- **§2 Files Created:** `crates/server/src/tools/q4.rs` (line count via `wc -l`), the ledger.
- **§3 Files Modified:** Cargo.toml (dep bump), Cargo.lock (regenerated), tools/mod.rs (`pub mod q4;`), server.rs (Q4ToolsRegistry).
- **§4 Public API Surface Added:**
  - Five tool handler functions: `q4::q4_functional_region`, `q4::q4_pathway`, `q4::q4_orbits_by_betweenness`, `q4::q4_saddle_chords`, `q4::q4_render_chord`
  - Five Args structs (`Q4FunctionalRegionArgs`, `Q4PathwayArgs`, `Q4OrbitsByBetweennessArgs`, `Q4SaddleChordsArgs`, `Q4RenderChordArgs`)
  - Five Response structs (`Q4FunctionalRegionResponse` etc.)
  - Two shared structs: `Q4OrbitSummary`, `Q4ChordSummary`
  - Two helper structs: `Q4PathwayStop`, `Q4OrbitBetweennessEntry`
  - JSON-RPC tool names: `q4_functional_region`, `q4_pathway`, `q4_orbits_by_betweenness`, `q4_saddle_chords`, `q4_render_chord`
- **§5 Tests Added:** 17 inline tests in `q4.rs::tests`. Per-tool counts: 4 region + 3 pathway + 3 betweenness + 3 saddle + 4 render. (Spec §6.1 specified 16 minimum; plan ships 17 — see §8 below.)
- **§6 Test Results:** plug in actual numbers from §5.1. Capture pre-bump baseline + post-bump baseline + post-T3 baseline so deltas are auditable.
- **§7 Specced but Skipped:** none expected.
- **§8 Added Beyond Spec:**
  - `test_q4_orbits_by_betweenness_count` includes a rank-numbering check (`entry.rank == i + 1`) that the spec §6.1 wording "Returns 14 entries, ranked 1..=14" implies but doesn't explicitly assert. The extra check is a guard against off-by-one errors in the enumerate-zip pairing.
  - The shared `Q4ChordSummary` struct is used by *both* `q4_saddle_chords` (Tool 4) and `q4_render_chord` (Tool 5). Spec §4.2 sketched the chord-summary shape per-tool; the plan factors out the common shape into a single struct + builder (`build_q4_chord_summary`), saving ~30 lines and keeping the two tools' chord shapes structurally identical. Justified DRY refactor.
- **§9 Judgment Calls:**
  - **D-quartal-T3-001 (spec):** `q4.rs` adds its own private `OnceLock`-cached `get_space()` rather than upgrading `oth.rs::get_space()` to `pub(crate)`. Adopted as-is.
  - **D-quartal-T3-002 (spec):** `Q4ToolsRegistry` registered after `OthToolsRegistry`. Adopted as-is.
  - **D-quartal-T3-003 (spec):** MCP-server `CLAUDE.md` not modified. (Optional per spec; I chose "no", consistent with the T0–T2 pattern of treating CLAUDE.md cleanup as a separate concern.)
  - **D-quartal-T3-004 (spec):** Q4 uses dedicated structs (`Q4OrbitSummary`, `Q4ChordSummary`) rather than reusing `OrbitObject`/`ChordSummary` from `oth.rs`. Adopted as-is.
  - **F-T3-001 resolution (sharps spelling):** Q4 imports `music_comp_mt::quartal::pc_to_note_name` (sharps) for `notes` field, departing from `oth.rs`'s flats convention. The two are now perspective-locally consistent: `oth.rs` flats throughout, `q4.rs` sharps throughout. Documented inline in `build_q4_chord_summary`'s doc comment.
  - **F-T3-005 resolution (parse_chord_pcs duplication):** ~6 lines of pcs-validation logic duplicated locally in `q4_render_chord` rather than upgrading `oth.rs::parse_chord_pcs` to `pub(crate)`.
  - **(Possible incidental judgment call — see Task 1.4):** any compile fix needed if mt-rs 0.5 → 0.6 surfaced a signature change. Document with the pattern ID and rationale.
- **§10 Open Questions:**
  - Coverage on `q4.rs` (F-T3-003): if `make coverage` reports below 95%, list specific uncovered branches.
  - The `notes` field's flats-vs-sharps divergence (F-T3-001): should `oth.rs` migrate to sharps too at some point for consistency? Out-of-scope for T3, but worth a stance for T4/T5.
  - Plan-doc location convention (F-T3-004): the T3 plan currently lives in `mt-rs/docs/dev/quartal/0008-...md`. If the user prefers a future convention where MCP-server plans live in `ai-music-theory/docs/`, T4 can establish that.

- [ ] **Step 5.4: Commit the ledger**

```bash
mkdir -p oth4 && cd ~/lab/music-comp/ai-music-theory/mcp-server
# (create the file via Write tool)
git add oth4/oth4-T3-ledger.md
git commit -m "docs(oth4): add T3 ledger report"
```

(Note: `oth4/` is at the *repo* root, not the workspace root — matching mt-rs's convention where `oth4/` lives at the top level.)

---

## 5. Verification (end-to-end smoke)

After all five tasks land, the following sequence should pass on a clean checkout of the implementation branch:

```bash
cd ~/lab/music-comp/ai-music-theory/mcp-server
git status                                          # clean tree, on the impl branch
make format && git diff                             # empty — no fmt drift
cargo build                                         # exit 0
make test 2>&1 | grep -E "test result:" | tail -10  # baseline + 17 passing
make lint 2>&1 | grep -cE "^warning"                # ≤ baseline
cargo doc --no-deps 2>&1 | grep -ciE "missing|broken"  # 0
git diff $(git merge-base HEAD main) --stat | wc -l    # 6 file changes
```

Manual eyeball check:
- Open `target/doc/server/tools/q4/index.html` (path may vary per crate name) — module renders with docstring, the five public tool functions visible, each with rustdoc.
- Confirm `Cargo.toml` shows `music-comp-mt = "0.6"` (or `"0.6.x"`).
- Confirm `Cargo.lock` shows the new `music-comp-mt 0.6.0` entry.
- Confirm no edits to `crates/server/src/tools/oth.rs` (`git diff main -- crates/server/src/tools/oth.rs` should be empty).

---

## 6. Out of Scope (do not do — spec §9)

- ❌ Modifying `crates/server/src/tools/oth.rs` in any way (including its `quartal_label` fields, its `parse_orbit_identifier`, or its 45 existing tests).
- ❌ Modifying the existing `MusicTheoryToolsRegistry` or the existing `OthToolsRegistry`.
- ❌ Adding the chord-level compute tools (`q4_fiber_cycle`, `q4_chord_neighbours`, `q4_chord_info`, etc.) — those are T4.
- ❌ Adding the verifier tools (`verify_q4_universal_l1_law`, `verify_q4_orbits_self_dual`) — those are T4.
- ❌ Modifying `mt-rs` in any way. T0–T2 are merged; T3 only consumes them.
- ❌ Adding cross-tool MCP integration tests (live transport tests). T3 uses inline unit tests.
- ❌ Updating `mt-rs/CLAUDE.md` (already cleaned up at end of T2).
- ❌ Updating `ai-music-theory/mcp-server/CLAUDE.md` (D-quartal-T3-003 — optional, deferring).
- ❌ Adding new dependencies to `Cargo.toml` beyond the mt-rs version bump.
- ❌ Renumbering the v2 tooling spec's MCP tool list. Some of the original 10 tools land in T3, the rest in T4; the v2 spec stays as the inventory.
- ❌ Adding speculative response-helper structs (e.g. `Q4PathwayDetail` with stop-by-stop chord enumerations).

If a spec point is unclear during implementation, prefer "do less, document the question in §9 of the ledger" over expanding scope.

---

## 7. Self-review checklist (run this after Task 5 completes)

- [ ] `Cargo.toml` shows `music-comp-mt = "0.6"`.
- [ ] `Cargo.lock` regenerated (one entry for `music-comp-mt 0.6.x`).
- [ ] `crates/server/src/tools/q4.rs` exists, ~350 lines, contains 5 handlers + 3 helpers + 17 tests.
- [ ] `crates/server/src/tools/mod.rs` declares `pub mod q4;`.
- [ ] `crates/server/src/server.rs` defines `Q4ToolsRegistry` (after `OthToolsRegistry`) and registers it in `build_server` (after `oth_tools`).
- [ ] All five MCP tools appear in `Q4ToolsRegistry::tools()` with `make_tool` schemas.
- [ ] All five tools dispatch in `Q4ToolsRegistry::call(...)` with `serde_json::from_value` + `to_mcp_error_with_context`.
- [ ] No edits in `crates/server/src/tools/oth.rs`.
- [ ] `test_q4_render_chord_q554_asymmetric` is present (asymmetric-coverage discipline preserved).
- [ ] `make test` passes (baseline + 17).
- [ ] `make lint` ≤ baseline warning count.
- [ ] `make format` produces no diff.
- [ ] `cargo doc --no-deps` clean.
- [ ] No file outside the §3 list is touched (except the ledger).

---

*End of plan.*


## Verification and exit interpretation

The source acceptance criteria, commands and expected values above retain their historical meaning. This migration checks extraction and byte preservation; it does not rerun or independently accept historical implementation. Historical acceptance is unknown unless an attributed record says otherwise. See `ledger.md`.

## Version history

- 2026-12-08 v1.0 — Faithful historical extraction under the Operator’s migration override.

# Geodesic distribution revisions

Status: historical-reconstructed-unverified. Reconstructed on 2026-12-08 from surviving source at `12dc43f2648333edff2a89a9b57052ee8cd56202`. This is a historical planning record, not a new execution assignment.

The source specifically requires excludes-source per_chord semantics and root-form rendering. Its historical function-level coverage requirement remains evidence of that assignment, not a fabricated measured result.

## Source authority and preserved evidence

- `workbench/oth_section6_revision_instructions.md` → [`historical-primary`](artifacts/originals/workbench/oth_section6_revision_instructions.md); SHA-256 `dba7e27607d22fa85678f952267e98518bbc8d0281b1864299c0dc756d41bb69`.
- `workbench/0.5.2-release-notes.md` → [`historical-release-draft`](artifacts/originals/workbench/0.5.2-release-notes.md); SHA-256 `ac6784b6542bb071ac4ad14d384259ac7331b1983b9c5c4c5223f5b2b1112be3`.

Original references, source metadata and historical instructions remain unchanged in the original. Extracts below retain the source wording; this wrapper supplies migration context only. No `cc-prompt.md` is fabricated.

## Historical scope and method

Original source: `workbench/oth_section6_revision_instructions.md`.

# Revision Instructions: §6 Geodesic Distribution

These are the required revisions on top of commit `073c5a3`
(`feat(quintal): add §6 geodesic-distribution profile`) before the §6
verification work can be cited from `Quintal Harmony as a Fiber Bundle.{md,docx}`.

Three blocking changes plus a coverage gate. Each is a **must**, not a nice-to-have.

Companion docs already in the repo:

- `docs/design/05-active/0006-tooling-spec-6-geodesic-distribution-verification.md`
- `docs/dev/0001-implementation-plan-6-geodesic-distribution-mt-rs-side.md`

---

## Scope framing

The working scope for this revision is *the set of things that caused the
previous Claude session so many problems extracting information from the OTH
MCP server*. That is: the renderers and surface conventions need to be
unambiguous, well-named, and shared between the CLI today and the
`ai-music-theory` MCP wrapper tomorrow. Anything that forces a downstream
caller to redo set-vs-stack disambiguation by hand is in scope; anything
internal to `BaseSpace` / `PcChord` / `Orbit` semantics is not.

---

## 1. `per_chord` MUST exclude the source

### Current state

`geodesic_distribution()` in `crates/mt/src/quintal/geodesics.rs` builds
`per_chord` from `distances.iter()`, which includes the source itself at
`distance = 0`. So `per_chord.len() == 228`. The buckets exclude `d == 0`,
so `reachable_chords == 227`. The two disagree, and the docstring on
`per_chord` says "Per-target detail" — the source isn't a target.

### Required

Filter `d == 0` out at construction time. After the change:

- `dist.per_chord.len() == 227` for any in-space source on the connected
  base space.
- `dist.per_chord.len() == dist.reachable_chords` always.
- `dist.per_chord.iter().all(|e| e.distance >= 1)` always.

### Docstring requirements (apply ALL of these)

The convention deliberately diverges between `distances_and_geodesic_counts`
(raw BFS, includes the source at `d=0`, σ=1) and `geodesic_distribution`
(aggregate, excludes the source). That divergence is fine, but it must be
**loud** in the docs. Update each of the following docstrings to call it out
explicitly — no implicit knowledge:

1. **`distances_and_geodesic_counts`** — explicitly state both maps
   *include the source* with distance 0 and σ = 1, and that
   `len() == reachable_count` (228 for a connected source). The current doc
   already mentions this; tighten it to a single sentence at the top of the
   doc comment so it can't be missed.

2. **`geodesic_distribution`** — explicitly state that the result *excludes
   the source* from `per_chord` and from every bucket. Use a phrasing like:

   > The source itself is **not** included as a row in `per_chord` and is
   > excluded from every bucket. With |B| = 228 and the source in the base
   > space, `per_chord.len() == reachable_chords == 227` — one row per
   > *other* chord. If you need σ(source | source) = 1, use
   > [`distances_and_geodesic_counts`] instead.

3. **`GeodesicDistribution::per_chord`** field doc — same explicit "source
   excluded" call-out, with a one-line cross-reference to
   `distances_and_geodesic_counts` for the include-source variant.

4. **`GeodesicDistribution::reachable_chords`** field doc — pin the
   "excludes source" semantics here too. Currently reads "Total reachable
   chords excluding the source itself." Keep that phrasing or sharpen, but
   make sure it's symmetric with the new `per_chord` wording.

5. **`DistAndGeodesicCounts`** field docs — explicitly state that *both*
   maps include the source. Currently "the source itself is included with
   `distance = 0` and `geodesic_count = 1`" appears at the struct level;
   that's fine, but echo it on each field doc for grepability.

The rule: a caller reading any one of these docstrings in isolation should
know whether the source is included.

---

## 2. Dashed-rendering helpers — fix `render_chord_dashed`, add `render_pcset_dashed`

### Current state

`render_chord_dashed` in `crates/mt-cli/src/cli.rs` joins
`chord.pcs` (which is sorted ascending) with en-dashes. For C–G–D–A
(pcs `[0, 2, 7, 9]`) it produces `"C–D–G–A"`. The §6 paper convention is
**stack form** — `"C–G–D–A"` for a four-fifths stack. The mismatch is the
exact kind of papercut the scope framing above targets.

### Required

#### 2a. Fix `render_chord_dashed` to render in root chord form (no inversions)

For any chord in `B`, "root chord form" means: render the four pitch classes
in the canonical [6,8] stack ordering — i.e., the ordering produced by
walking the chord's own [6,8]-legal interval recipe (returned by
`chord.interval_structure()`) from the appropriate root pc, *not* by
sorting the pcs ascending.

**Signature**:

```rust
pub fn render_chord_dashed(chord: &PcChord) -> String
```

**Behaviour spec** — these are required for the listed inputs:

| Source pcs | Orbit | Required `render_chord_dashed` output |
| ---------- | ----- | ------------------------------------- |
| `[0, 2, 7, 9]` | Q777 | `"C–G–D–A"` |
| `[1, 3, 8, 10]` | Q777 | `"C#–G#–D#–A#"` |
| `[0, 2, 6, 8]` | Q686 | `"C–F#–D–G#"` |
| `[1, 4, 5, 11]` | Q867 | `"E–B–F–C#"` (one of the two corrected d=7 max chords) |

For the Q686 row, both `"C–F#–D–G#"` (start = 0) and `"F#–C–G#–D"` (start = 6)
are *valid* [6,8] root-form stacks of the same pcset. The tiebreak rule below
deterministically picks `start = 0`, hence `"C–F#–D–G#"`.

Algorithm sketch (one possibility):

1. Call `chord.interval_structure()`. For chords in `B` this returns
   `Some(IntervalStructure(r1, r2, r3))` with each `r_i ∈ {6, 7, 8}`. **Use
   the chord's own interval structure, not the orbit's
   `representative()`** — inverted chords in an orbit have a *reversed*
   recipe relative to the orbit's canonical form (e.g., a Q867 chord has
   either `(8, 6, 7)` or `(7, 6, 8)` depending on whether it's the canonical
   stack or its inversion).
2. For each of the four pcs in `chord.pcs`, walk `(r1, r2, r3)` from that pc
   mod 12 and check whether the resulting four pcs equal `chord.pcs` as a
   set. The starting pc(s) that match are the stack roots.
3. Tiebreak: if multiple starts qualify (palindromic / degenerate orbits —
   Q686 is the textbook example), pick the **smallest** starting pc in
   `0..=11`. Document the tiebreak in the function doc.
4. Walk `(r1, r2, r3)` from the chosen root, mod 12, and render each pc via
   the `pc_to_note_name` helper located in `display.rs` (see §2 placement
   rules below). Join with en-dashes.

#### 2a-bis. Behaviour for non-[6,8]-legal chords

A `PcChord` may be constructed by `PcChord::new([0,1,2,3])` — distinct,
in-range pcs, but no [6,8]-legal stacking. For such chords,
`chord.interval_structure()` returns `None`.

**Required behaviour**: when `interval_structure()` is `None`, fall back to
`render_pcset_dashed`'s output (pcs-ascending). The function always returns
a `String`, never panics, never returns `Option`.

**Required docstring**: explicitly state the fallback. Example phrasing:

> If the chord has no [6,8]-legal stacking (i.e.,
> `chord.interval_structure()` is `None`), this function falls back to
> ascending-pc rendering — equivalent to [`render_pcset_dashed`]. This makes
> the function total over all `PcChord` values; pass only chords from
> [`BaseSpace`] if you need root-form output guaranteed.

This must be tested (see §3c).

**Note on accidentals**: `pc_to_note_name` is sharps-only. Don't try to
spell-correct here — sharps-only is fine for the §6 table and matches the
existing convention. Enharmonic spelling is a separate concern.

#### 2b. Add `render_pcset_dashed`

The new function MUST be named `render_pcset_dashed` (no alternative names —
the rest of this document references it by that name).

**Signature**:

```rust
pub fn render_pcset_dashed(chord: &PcChord) -> String
```

**Behaviour**:

- Renders the chord's four pcs in **ascending pc order**, en-dash joined.
- For `[0, 2, 7, 9]` → `"C–D–G–A"` (the *current* `render_chord_dashed`
  behaviour, preserved under the new name).
- Total over all `PcChord` values — never panics, never returns `Option`.
- This is what you reach for when you want pcset identity (set-class
  comparison, sorted display) rather than chord-as-quintal-stack identity.

**Required docstring contrast** on both functions — each must reference the
other in a single line so the choice is explicit at the API level. Example
phrasing for `render_pcset_dashed`:

> Renders the chord's pitch-class set as ascending dashed note names
> (e.g., `"C–D–G–A"` for pcs `[0, 2, 7, 9]`). Use this when you want the
> pcset identity, **not** the chord-as-quintal-stack identity. For the
> latter — which renders in root chord form ordered by the chord's
> [6,8] stacking — use [`render_chord_dashed`].

### Where these functions MUST live

**Both functions MUST be lifted into the `mt-rs` library**, in a new
`crates/mt/src/quintal/display.rs` module. No feature gate — both are
available unconditionally as part of the default public API. CLI-side
helpers are not an acceptable substitute for this revision.

Reasons (non-negotiable):

- The `ai-music-theory` MCP wrapper will need both. Any CLI-only solution
  forces duplication and guarantees drift between CLI output and MCP
  output.
- They're stateless rendering helpers over `PcChord` (the renderer itself
  doesn't need the orbit — it reads `chord.interval_structure()`). Nothing
  CLI-specific. There is no good reason for them to live in the CLI crate.

Re-export from `crates/mt/src/quintal/mod.rs`:

```rust
pub use display::{pc_to_note_name, render_chord_dashed, render_pcset_dashed};
```

(Drop `pc_to_note_name` from this `pub use` if you decide to keep it
`pub(crate)` per the alternative above.)

The CLI's existing private `render_chord_dashed` MUST be removed; the CLI
imports the library version.

**`pc_to_note_name` MUST move into `display.rs` as well**, since the two
renderers (in `display.rs`) need it. Visibility is CC's call:

- Simplest: make it `pub(crate)` in `display.rs`, re-export it `pub use`
  from `quintal/mod.rs` so the CLI imports it from `mt-rs` like everything
  else.
- Alternative: keep it `pub(crate)` in `display.rs` and have the CLI
  reimplement its own (small) copy. Acceptable but discouraged — exactly
  the kind of duplication this revision is meant to eliminate.

Default: lift `pc_to_note_name` to public mt-rs API alongside the
renderers. The CLI's existing copy is removed and replaced with a `use`.

#### 2c. Update `format_distribution_md` to use the fixed `render_chord_dashed`

The MD formatter must use the *new* (root-form) `render_chord_dashed` for:

- The header: `"Geodesic distribution from {root-form} ({orbit:?})"` —
  reads `"C–G–D–A (Q777)"` for the default source.
- The "Max-σ chord(s)" cells: each chord rendered in stack order.

**This change is the §6 blocker.** The paper convention is stack-form.

---

## 3. Tests — required additions and a coverage gate

### 3a. Pin the corrected §6 paper claim

The corrected finding from the prior commit's run — *the max-σ chord at d=7
from C–G–D–A is **not** the antipode of the quintal stack; it's two chords
in Q867 with σ = 298* — currently has no test. Add it:

```rust
#[test]
fn cgda_max_sigma_at_d_7_lives_in_q867() {
    let space = BaseSpace::new();
    let source = PcChord::new([0, 2, 7, 9]).unwrap();
    let dist = geodesic_distribution(&space, &source).unwrap();
    let d7 = dist.buckets.iter()
        .find(|b| b.distance == 7)
        .expect("d=7 bucket exists");
    assert_eq!(d7.max_geodesics, 298);
    assert_eq!(d7.max_chords.len(), 2,
               "expected exactly two max-σ chords at d=7");
    for (_, orbit) in &d7.max_chords {
        assert_eq!(*orbit, Orbit::Q867,
                   "max-σ chords at d=7 should both be in Q867");
    }
}
```

This locks the paper's revised claim under regression protection.

### 3b. Update the `per_chord`-touching test

The existing `distribution_geodesic_counts_match_pairwise` test iterates
`per_chord.iter().take(20)`. Add an assertion that pins the new invariant:

```rust
assert_eq!(dist.per_chord.len(), 227,
           "per_chord should exclude the source");
assert!(dist.per_chord.iter().all(|e| e.distance >= 1),
        "no per_chord entry should have distance 0");
```

### 3c. Tests for the rendering helpers

At minimum:

- **Summit (canonical Q777)**:
  `render_chord_dashed(PcChord::new([0,2,7,9]).unwrap()) == "C–G–D–A"`.
- **Transposed Summit**:
  `render_chord_dashed(PcChord::new([1,3,8,10]).unwrap()) == "C#–G#–D#–A#"`.
- **Q686 palindromic / tiebreak case**: use the explicit pcset
  `PcChord::new([0,2,6,8]).unwrap()` (NOT pulled from `saddle_chords`,
  whose iteration order depends on `HashMap` hashing and is not
  deterministic). Pin the exact output: `"C–F#–D–G#"`. This test is also
  the regression guard for the smallest-pc tiebreak rule.
- **Inverted-recipe case (Q867)**: pin
  `render_chord_dashed(PcChord::new([1,4,5,11]).unwrap()) == "E–B–F–C#"`.
  This is one of the two corrected d=7 max-σ chords from §3a — the test
  doubles as evidence that the renderer handles inverted chords (where the
  chord's `interval_structure()` differs from the orbit's
  `representative()`).
- **`render_pcset_dashed` parity**:
  `render_pcset_dashed(PcChord::new([0,2,7,9]).unwrap()) == "C–D–G–A"`.
- **`render_pcset_dashed` agrees with `render_chord_dashed` on pcs-ascending
  inputs only when the stack happens to coincide**: assert that for
  `PcChord::new([0,2,7,9])` the two functions produce *different* strings,
  pinning the design split.
- **Non-[6,8]-legal fallback**: `PcChord::new([0,1,2,3]).unwrap()` has no
  legal stacking. Assert that `render_chord_dashed` returns the same string
  as `render_pcset_dashed` (i.e., the documented fallback path).
- One test per orbit is overkill; the four above (Summit, transposed
  Summit, Q686, Q867) plus one of any further orbit (e.g., Q787) is
  sufficient breadth.

### 3d. Tests for `note_name_to_pc`

- ASCII naturals: `"C"` → 0, `"F"` → 5, `"B"` → 11.
- ASCII accidentals: `"C#"` → 1, `"Bb"` → 10.
- Unicode accidentals: `"C♯"` → 1, `"B♭"` → 10.
- Whitespace tolerance: `" C "` → 0.
- Edge cases: `"Cb"` → 11, `"B#"` → 0 (the `rem_euclid(12)` wraparound).
- Rejects (return `None`):
  - Empty string `""`.
  - Lowercase `"c"`.
  - Invalid letter `"H"`.
  - Double accidental `"C##"`, `"Cbb"`.
  - Letter + accidental + extra `"C#x"`.

### 3e. CLI handler tests for `run_oth_geodesic_distribution`

Add to the existing `crates/mt-cli/src/cli.rs` test module:

- Default-source path: no flags → uses C–G–D–A; MD output's first non-empty
  line starts with `"Geodesic distribution from C–G–D–A"`.
- `--from "C,G,D,A"` produces output identical to the default.
- `--from-pcs "0,2,7,9"` produces output identical to the default.
- `--from "Db,Ab,Eb,Bb"` (a transposition): assert the buckets agree with
  the default's `(distance, chords_at_d, max_geodesics)` triples — this
  exercises the parse-notes path *and* re-uses the §6.4 isometry guarantee
  via the CLI surface.
- Three-token input `--from "C,G,D"` returns a `CliError::Oth` whose message
  contains `"expected 4"`.
- Invalid token `--from "X,Y,Z,W"` returns a `CliError::Oth` mentioning
  `"invalid note name"`.
- Out-of-space source `--from-pcs "0,1,2,3"` returns
  `CliError::Oth("source chord is not in the base space")`.
- JSON format (`--format json`) produces valid JSON that round-trips back
  into `GeodesicDistribution` via `serde_json::from_str`.

### 3f. Coverage gate — 95–100% per function

Run `cargo llvm-cov` (install with `cargo install cargo-llvm-cov` if needed):

```bash
cargo llvm-cov --workspace --html        # for inspection
cargo llvm-cov --workspace --summary-only # for the summary table
```

`cargo llvm-cov`'s `--fail-under-lines` flag enforces a **workspace-level**
threshold, not per-function. The gate here is per-function, so verification
is by reading the HTML report (or the JSON output via `--json`) and pinning
the numbers in the commit message. A workspace-level `--fail-under-lines`
gate may also be set in CI, but it doesn't substitute for the per-function
check.

Functions in scope for the gate (all introduced or substantially modified
in commit `073c5a3` plus this revision):

- `crates/mt/src/quintal/geodesics.rs`:
  - `distances_and_geodesic_counts`
  - `geodesic_distribution`
  - (`bfs_with_parents` is pre-existing and already used by other tests; it
    will be incidentally covered. Not part of the gate.)
- `crates/mt/src/quintal/display.rs` (new module — see §2):
  - `render_chord_dashed`
  - `render_pcset_dashed`
  - `pc_to_note_name` (if lifted per §2's default)
- `crates/mt-cli/src/cli.rs`, geodesic-distribution section:
  - `note_name_to_pc`
  - `parse_four`
  - `resolve_source_chord`
  - `format_distribution_md`
  - `run_oth_geodesic_distribution`

**Required: 95–100% line coverage on each function above.** Target 100% on
happy paths. Branches unreachable by clap-level invariants (e.g., the
`(Some, Some)` arm of `resolve_source_chord` rejected by `conflicts_with`
at parse time) are exempt — annotate with a comment, e.g.:

```rust
// Unreachable in practice: clap's `conflicts_with` rejects this combination
// at parse time. Branch retained for match exhaustiveness.
```

Report per-function coverage as a small table in the commit message. If
anything lands below 95%, justify why inline.

---

## Acceptance criteria summary

A reviewer can sign off on this revision when **all** of the following hold:

1. `dist.per_chord.len() == 227` for every in-space source. The
   include-source / exclude-source convention is documented on
   `distances_and_geodesic_counts`, `geodesic_distribution`,
   `GeodesicDistribution::per_chord`, `GeodesicDistribution::reachable_chords`,
   and on the `DistAndGeodesicCounts` field docs.

2. `render_chord_dashed(PcChord::new([0,2,7,9]).unwrap()) == "C–G–D–A"`. The
   §6 MD formatter's header reads `"C–G–D–A"`, and Max-σ cells render in
   stack order. `render_pcset_dashed` exists, returns
   `"C–D–G–A"` for the same input, and both functions cross-reference each
   other in their docstrings. Both functions live in
   `crates/mt/src/quintal/display.rs` and are re-exported from
   `crates/mt/src/quintal/mod.rs` as part of the default mt-rs public API.
   The CLI's previous private `render_chord_dashed` is removed; the CLI
   calls the library version.

3. The d=7 orbit-pin test passes: max-σ at d=7 is exactly two chords, both
   in Q867, σ = 298. The `per_chord`-invariant assertion is added to the
   existing pairwise test. Tests for both rendering helpers, all
   `note_name_to_pc` cases, and all CLI handler paths are present.

4. `cargo llvm-cov` reports 95–100% line coverage on every function listed
   in §3f. Exemptions are marked inline with a comment naming the reason.

5. All previously-passing tests still pass (`make check` is green on stable
   1.95.0 — the toolchain version that caught the clippy lint last round).

---

## Out of scope (explicitly)

- The MCP wrapper in `ai-music-theory` — the next task once this lands.
- Enharmonic note-name spelling (e.g., D♭ vs C♯). Sharps-only via
  `pc_to_note_name` is the §6 standard for now.
- Any change to BFS, `BaseSpace`, `PcChord`, or `Orbit` semantics.
- All-pairs geodesic distribution.
- Performance work — the current implementation is correct (one BFS per
  call) and fast enough.


## Verification and exit interpretation

The source acceptance criteria, commands and expected values above retain their historical meaning. This migration checks extraction and byte preservation; it does not rerun or independently accept historical implementation. Historical acceptance is unknown unless an attributed record says otherwise. See `ledger.md`.

## Version history

- 2026-12-08 v1.0 — Faithful historical extraction under the Operator’s migration override.

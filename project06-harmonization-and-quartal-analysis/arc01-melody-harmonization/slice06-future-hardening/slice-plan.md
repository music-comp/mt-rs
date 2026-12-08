# Historical future robustness, performance, CLI and MCP work

Status: historical-reconstructed-unverified. Reconstructed on 2026-12-08 from surviving source at `12dc43f2648333edff2a89a9b57052ee8cd56202`. This is a historical planning record, not a new execution assignment.

No execution is inferred for Phases2.6–2.9. Phase2.9 is external ai-music-theory scope. These future plans are retained, not silently added to0.7.0 scope.

## Source authority and preserved evidence

Source text below is extracted from an original preserved elsewhere in this project; its original path is named at each extract. Resolve the exact preserved destination using `migration-manifest.json`.

Original references, source metadata and historical instructions remain unchanged in the original. Extracts below retain the source wording; this wrapper supplies migration context only. No `cc-prompt.md` is fabricated.

## Historical scope and method

Original source: `docs/dev/0003-melody-harmonization-phase-2-production-hardening-mcp-integration.md`.

## Phase 2.6 — Property and robustness tests

### Goal

Move beyond "the example tests pass" to "the algorithm satisfies its specification on adversarial inputs."

### Deliverables

**Add property tests** in `crates/mt/tests/harmonize/test_properties.rs` (new file). Use `proptest` (add to `dev-dependencies`). Properties:

- For any valid melody and any K ≥ 1: every returned `Harmonization`'s `total_movement` equals the sum of its `per_step_movements`.
- For any valid melody: every returned chord's `pitches[3]` equals the canonicalized target for its position.
- For any valid melody and K=10: returned progressions are non-decreasing in `total_movement`.
- For any valid 1-note melody: every returned chord's pitch class set is a member of `BaseSpace`, and the chord is voiced ascending.
- For any valid melody and `DualityScope::Both`: per-position candidate count = 152 (verifiable via the public API by running with K=200 on a 1-note melody).

**Brute-force comparison test for top-K Viterbi.** For tiny inputs (N ≤ 3 melody notes, K ≤ 3), enumerate all paths through the layered DAG by full Cartesian product, compute total cost for each, sort, and assert the top K matches what `harmonize_melody` returns. Lives in `tests/harmonize/test_viterbi_brute_force.rs`. Hand-construct a 2-position melody where the ground-truth top-3 paths can be verified by hand.

**Edge-case tests**:

- Melody at MIDI minimum (target = 0..=23): expect `TargetMidiOutOfRange` for some/all candidates; document expected behavior.
- Melody at MIDI maximum (target = 120..=127): no underflow but verify behavior near the top of range.
- Very long melody (N = 50): verify performance stays under 100ms; verify result correctness on a known-monotonic melody.
- Very large K (K = 500): verify no panic, returns at most `min(K, available_paths)` results.

**Determinism test.** Two consecutive calls with identical inputs must produce identical outputs. (`Vec` ordering, `BTreeMap` traversal, no-`HashSet`-in-the-pipeline — verify.) If determinism is hard to guarantee due to internal hashing, document the source of nondeterminism.

### Acceptance criteria

All property tests pass with at least 256 generated cases each. Brute-force comparison passes for all enumerated inputs. Edge-case tests pass with documented behavior. `cargo test` total runtime stays under ~30s.

---

Original source: `docs/dev/0003-melody-harmonization-phase-2-production-hardening-mcp-integration.md`.

## Phase 2.7 — Performance characterization

### Goal

Document expected performance and detect regressions. Not optimize — Phase 1 deliberately deferred optimization.

### Deliverables

**Add `criterion` benchmarks** in `crates/mt/benches/harmonize.rs`:

- `bench_single_note_melody` — 1-note melody, default options (~152 candidates, no Viterbi).
- `bench_typical_4_note_melody` — 4-note melody, default options (152 × 4 candidates, K=10 Viterbi).
- `bench_long_melody` — 20-note melody, K=10.
- `bench_long_melody_high_k` — 20-note melody, K=100.

Run via `cargo bench`. Document the observed timings on the development machine in the module-level rustdoc:

> # Performance
>
> On a typical modern laptop (2024 reference), `harmonize_melody` completes in
> approximately:
>
> - `<1ms` for melodies up to 4 notes with K=10.
> - `<10ms` for melodies up to 20 notes with K=10.
> - `<50ms` for melodies up to 50 notes with K=100.
>
> The algorithm is `O(N · M² · K · log K)` where N is melody length, M is
> candidate count per position (76 for single duality, 152 for `Both`), and K
> is requested progressions. Memory is `O(N · M · K)`.

**Profile and identify bottlenecks** if benchmarks reveal anything surprising. Likely candidates: `min_voiced_chord_l1` (24 perms × 4 voices per call) — could memoize per `(c_prev_idx, c_new_idx)` pair within Viterbi to halve total invocations. Defer the actual optimization unless benchmarks show it's needed; capture the analysis in the rustdoc.

**Add a `cargo test --release` line to CI** to catch perf regressions on the integration tests (debug builds can mask 10× slowdowns).

### Acceptance criteria

Benchmarks compile and run. Observed timings are documented in module rustdoc. The rustdoc claims match observed reality within 2×.

---

Original source: `docs/dev/0003-melody-harmonization-phase-2-production-hardening-mcp-integration.md`.

## Phase 2.8 — CLI integration

### Goal

`mt harmonize ...` is a first-class CLI subcommand alongside `mt scale`, `mt chord`, `mt oth modes`, etc.

### Deliverables

**Add `Commands::Harmonize` variant** to the CLI's `Commands` enum in `crates/mt-cli/src/cli.rs`, following the pattern of `Commands::Oth { action: OthAction }`:

```rust
Harmonize {
    /// Melody as comma-separated note names (e.g., "C5,E5,G5") or pitch
    /// classes ("0,4,7" with --pcs flag).
    melody: String,
    #[arg(long, default_value_t = 10)]
    k: usize,
    #[arg(long, default_value_t = -12)]
    top_voice_offset: i8,
    #[arg(long, default_value_t = 5)]
    melody_octave: i8,
    #[arg(long, value_enum, default_value_t = CliDualityScope::Both)]
    duality: CliDualityScope,
    #[arg(long)]
    pcs: bool,
    #[arg(long, value_enum, default_value_t = CliFormat::Pretty)]
    format: CliFormat,
}
```

Where `CliDualityScope` mirrors `DualityScope` and `CliFormat` is one of `Pretty | Json | Markdown`.

**Input parsing.** Accept melodies as:

- Comma-separated note names: `"C5,E5,G5"` (default).
- Comma-separated MIDI integers: `"60,64,67"` (with `--midi` flag, optional).
- Comma-separated pitch classes: `"0,4,7"` (with `--pcs` flag).

Reuse the note-parsing helpers from existing CLI surfaces (`mt scale C Ionian` etc.) so naming is consistent.

**Output formatting** (three formats):

- *Pretty (default):* Each progression on its own block with chord-by-chord layout, note names, optional orbit classification per chord, total movement.
- *JSON:* Machine-readable. Schema mirrors the Rust types with note names alongside MIDI numbers.
- *Markdown:* Pasteable into a notebook or document. Tabular layout.

For pretty/markdown output, render each chord as both note names and OTH classification — e.g.:

```
Progression 1 (total movement: 8 semitones)
  Position 1: C-G-D-A    [Q777 Summit]    top=C5
  Position 2: D-G-D-A    [Q877 Plateau]   top=E5
  Position 3: D-G-D-A    [Q877 Plateau]   top=G5
```

Look up orbit classification via `classify_orbit` and orbit name via the existing `Orbit::name()` (or whichever method exposes the human-readable name — e.g. "Summit", "Saddle"). If those aren't on the public API today, add them in Phase 2.3.

**CLI tests** in `crates/mt-cli/src/cli.rs` `#[cfg(test)] mod tests`:

- Round-trip: a known input produces known output.
- Each format produces valid output (JSON parses, markdown table is well-formed).
- Error paths surface through CLI as nonzero exit and human-readable stderr.
- Position info from `TargetMidiOutOfRange` reaches the user.

**README update** with the CLI subsection mirroring the existing `mt oth modes` examples:

```sh
mt harmonize "C5,E5,G5"                                  # default options, pretty
mt harmonize "C,E,G" --pcs --melody-octave 5             # pitch-class input
mt harmonize "60,64,67" --midi --k 5                     # MIDI input, top 5
mt harmonize "C5,E5,G5" --duality quartal-only           # quartal voicings only
mt harmonize "C5,E5,G5" --format json                    # JSON output
```

### Acceptance criteria

`mt harmonize "C5,E5,G5"` produces sensible output. All three formats produce valid output. CLI tests pass. README examples match what the CLI actually accepts. The CLI surface is consistent with `mt oth *` — naming, flag conventions, error formatting.

---

Original source: `docs/dev/0003-melody-harmonization-phase-2-production-hardening-mcp-integration.md`.

## Phase 2.9 — MCP server integration

### Goal

A `harmonize_melody` MCP tool registered in `music-theory-mcp` that Claude can invoke from a conversation. The tool's input/output schema is JSON, but the rendered output should feel like a music-theorist talking to a musician — note names, orbit classifications, fiber class, parent scale where relevant.

### Deliverables

**Investigate the existing `music-theory-mcp` tool registration pattern.** The MCP server already exposes ~50 tools (visible in this conversation's tool list under `mcp__music-theory__*`). Read one of the OTH tools — `get_oth_chord_info`, `get_oth_neighbors`, `analyze_roman_numerals` — to understand:

- The trait/macro pattern for tool registration.
- Input schema declaration (JSON Schema or Rust struct + serde).
- Output serialization (likely `serde_json::Value`).
- Error mapping from library error to MCP error.

Document the pattern so the harmonize tool follows it.

**Tool definition.** Register `harmonize_melody` as an MCP tool with:

- *Input schema:*
  - `melody`: array of pitches (string note names like `"C5"` or numeric MIDI like `60`) or pitch classes (`0..11`).
  - `melody_format`: enum `"note_names" | "midi" | "pitch_classes"`.
  - `k`: integer, default 10.
  - `top_voice_offset`: integer, default -12.
  - `melody_octave`: integer, default 5 (used only when `melody_format = "pitch_classes"`).
  - `duality`: enum `"quintal_only" | "quartal_only" | "both"`, default `"both"`.

- *Output schema:* an array of `Harmonization` objects, each containing:
  - `total_movement`: integer.
  - `per_step_movements`: array of integers.
  - `chords`: array of objects, each with:
    - `pitches`: array of MIDI integers.
    - `notes`: array of note names (e.g., `["C4", "G4", "D5", "A5"]`).
    - `pitch_classes`: array of integers.
    - `orbit`: orbit label (e.g., `"Q777"`).
    - `orbit_name`: terrain feature name (e.g., `"Summit"`, `"Saddle"`).
    - `fiber_class`: `"A"` or `"B"`.
    - `parent_scale`: scale name and root if in a recognizable scale family, else `null`.

The richer-than-strictly-needed output is the right call here — Claude will use the orbit name, fiber class, and parent scale to write a musically-literate explanation back to the user.

**Implementation.** New module `mcp-server/crates/server/src/harmonize.rs` (path matches the existing music-theory-mcp layout — confirm during implementation). The tool handler:

1. Validates input against the schema.
2. Constructs `MelodyInput` and `HarmonizeOptions` from the JSON.
3. Calls `harmonize_melody`.
4. Maps the result to the rich JSON output (looking up orbit/fiber/scale info via the existing `quintal::classify_orbit`, `quintal::FiberClass`, parent-scale helpers).
5. Maps `HarmonizeError` to an MCP error response with the same field detail (position, target_midi).

**Note-name conversion helper.** MIDI integer → note name (e.g., 60 → "C4") needs to live somewhere. If `crates/mt` doesn't already have a public helper, add one in this phase — it's useful for the CLI and the MCP layer both. Recommend `Note::from_midi(midi: u8) -> Note` (already exists?) plus `impl Display for Note` rendering to `"C4"`. Verify during implementation; add what's missing to the underlying crate, not in the MCP wrapper.

**MCP tool tests.** In `mcp-server/crates/server/tests/harmonize_tool.rs`:

- Happy path: 4-note melody, K=5, expected count and shape of returned objects.
- Note-name input: `"C5,E5,G5"` produces same result as `[72, 76, 79]` MIDI.
- Pitch-class input: `[0, 4, 7]` with `melody_octave=5` produces same canonical targets as MIDI `[72, 76, 79]`.
- Error mapping: invalid pitch class returns the MCP error with the right code/message.
- Schema validation: malformed input is rejected with a useful error before reaching the library.

**Tool documentation.** Update the MCP server's tool index (whatever README or docs file lists the tools) with a `harmonize_melody` entry: one-paragraph description, input/output schema link, example invocation. Match the existing entries' structure.

### Acceptance criteria

The tool appears in the MCP server's tool list and can be invoked end-to-end. A round-trip test from JSON input through `harmonize_melody` to JSON output produces results consistent with calling the library directly. Error paths surface to the MCP client with sufficient detail. The output shape includes orbit name and fiber class for every chord. Documentation lands alongside the implementation.

---


## Verification and exit interpretation

The source acceptance criteria, commands and expected values above retain their historical meaning. This migration checks extraction and byte preservation; it does not rerun or independently accept historical implementation. Historical acceptance is unknown unless an attributed record says otherwise. See `ledger.md`.

## Version history

- 2026-12-08 v1.0 — Faithful historical extraction under the Operator’s migration override.

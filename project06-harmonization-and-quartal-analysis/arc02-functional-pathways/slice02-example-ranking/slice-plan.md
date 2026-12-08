# Example pathway ranking

Status: historical-reconstructed-unverified. Reconstructed on 2026-12-08 from surviving source at `12dc43f2648333edff2a89a9b57052ee8cd56202`. This is a historical planning record, not a new execution assignment.

## Source authority and preserved evidence

Source text below is extracted from an original preserved elsewhere in this project; its original path is named at each extract. Resolve the exact preserved destination using `migration-manifest.json`.

Original references, source metadata and historical instructions remain unchanged in the original. Extracts below retain the source wording; this wrapper supplies migration context only. No `cc-prompt.md` is fabricated.

## Historical scope and method

Original source: `docs/dev/0006-functional-pathway-detection-implementation-plan.md`.

## Commit 2: Example Update

### 2.1 — Add `--sort=<mode>` flag

Replace the original `--functional-mode` boolean with a value-bearing flag `--sort=<mode>` that admits multiple ranking modes. The flag idiom is more idiomatic for clap-style CLIs and gives us room for future ranking modes (e.g. `--sort=key-changes` once the modulation iteration ships) without flag-name proliferation.

Add a small enum local to the example:

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SortMode {
    /// Default. Rank progressions by ascending `total_movement`.
    Movement,
    /// Rank by descending count of canonical pathway matches, ties broken
    /// by ascending `total_movement`.
    Functional,
}

fn parse_sort_mode(args: &[String]) -> Result<SortMode, String> {
    for arg in args {
        if let Some(value) = arg.strip_prefix("--sort=") {
            return match value {
                "movement" => Ok(SortMode::Movement),
                "functional" => Ok(SortMode::Functional),
                other => Err(format!(
                    "unknown --sort value: {other:?} (expected one of: movement, functional)"
                )),
            };
        }
    }
    Ok(SortMode::Movement)
}
```

Parse via `env::args()` consistent with the existing `--export-midi <path>` pattern. An unknown `--sort=` value produces an error printed to stderr and exits non-zero; a missing flag defaults to `SortMode::Movement`.

### 2.2 — When `SortMode::Functional` is selected:

- After `harmonize_melody`, compute `match_functional_pathways` and `classify_trajectory` for each result.
- Re-sort: primary key = pathway match count (descending), secondary key = `total_movement` (ascending). Use `sort_by` (which is **stable** in Rust's standard library — equal-key results preserve their original relative order, which is the property we want).
- Annotate each chord line with `[Region]`.
- Add summary to progression header: matched pathway names with positions, trajectory label.

### 2.3 — When `SortMode::Movement` is selected (default, no flag):

Output is byte-identical to v0.6.0 today. No annotations, no re-sort, no trajectory line. Backward compatibility for the existing example invocation is non-negotiable.

### 2.4 — Example output format (`--sort=functional`):

```
Progression 1 (total movement: 26 semitones | Cadence@5–7, Mixed)
  Position 1: B1–F#2–G#2–C3 [Slope] (Orbit: Q(8,6,7), quartal inv 3)
  Position 2: C2–F#2–G#2–D3 [Saddle] (Orbit: Q(6,8,6) [augmented], quartal inv 3)
  ...
```

### 2.5 — Verification

```bash
# Default — unchanged output (byte-identical to v0.6.0)
cargo run -p music-comp-mt --example harmonize_melody

# Explicit movement mode — equivalent to default
cargo run -p music-comp-mt --example harmonize_melody -- --sort=movement

# Functional mode — annotated, re-sorted by pathway-match-count
cargo run -p music-comp-mt --example harmonize_melody -- --sort=functional

# Combined with existing flag
cargo run -p music-comp-mt --example harmonize_melody -- --sort=functional --export-midi out.mid

# Error path — unknown sort mode produces a clear error
cargo run -p music-comp-mt --example harmonize_melody -- --sort=bananas
```

---


## Verification and exit interpretation

The source acceptance criteria, commands and expected values above retain their historical meaning. This migration checks extraction and byte preservation; it does not rerun or independently accept historical implementation. Historical acceptance is unknown unless an attributed record says otherwise. See `ledger.md`.

## Version history

- 2026-12-08 v1.0 — Faithful historical extraction under the Operator’s migration override.

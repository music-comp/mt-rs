# Documentation and examples

Status: historical-reconstructed-unverified. Reconstructed on 2026-12-08 from surviving source at `12dc43f2648333edff2a89a9b57052ee8cd56202`. This is a historical planning record, not a new execution assignment.

## Source authority and preserved evidence

- `docs/dev/0005-phase-2.4-2.5-dev-plan-documentation-bundle.md` → [`historical-primary`](artifacts/originals/docs/dev/0005-phase-2.4-2.5-dev-plan-documentation-bundle.md); SHA-256 `2574835e9fb26570b7f6bf401045fdbfbaee48ad903072cce6ddd0267a5fdf82`.

Original references, source metadata and historical instructions remain unchanged in the original. Extracts below retain the source wording; this wrapper supplies migration context only. No `cc-prompt.md` is fabricated.

## Historical scope and method

Original source: `docs/dev/0005-phase-2.4-2.5-dev-plan-documentation-bundle.md`.

# Phase 2.4 + 2.5 Dev Plan — Documentation Bundle

## Context

The cleanup bundle (2.1 + 2.2 + 2.3) shipped: internal modules are `pub(crate)`, error type is refined, API surface is locked to 6 `pub` symbols, serde derives gated. This bundle takes the module from "correct and stable" to "documented, exemplified, and versioned for public consumption."

---

## Commit Structure

Two commits:
1. `docs(harmonize): Phase 2.4 — rustdoc completeness, intra-doc links, doctests`
2. `feat: Phase 2.5 — runnable example, README section, version bump to 0.6.0`

Note: this project does not maintain a `CHANGELOG.md`; release notes live in git history and tagged release notes. The existing root-level `CHANGELOG.md` is legacy and will be left untouched (or removed in a separate housekeeping pass — out of scope for this bundle).

---

## Phase 2.4 Changes (documentation completeness)

### 2.4.1 — Module-level rustdoc replacement

**File:** `crates/mt/src/harmonize/mod.rs` (lines 1–18)

Replace the current 18-line module doc with a full introduction. The text below IS the deliverable:

```rust
//! Melody harmonization with voice-led OTH chord progressions.
//!
//! Given a melody (a sequence of pitches or pitch classes), this module
//! finds the top-K chord progressions whose top voices trace out that
//! melody, ranked by least total semitone movement across all voice parts.
//! Candidate chords are drawn from the full 228-chord Open Tone Harmony
//! base space in both quintal and quartal voicings.
//!
//! # Conceptual model
//!
//! Each melody note pins the **top voice** of a four-note voiced chord.
//! For every pitch class in the melody, all chords in
//! [`crate::quintal::BaseSpace`] containing that pitch class contribute
//! exactly one inversion with that PC on top — from both the quintal
//! cycle (intervals in {6, 7, 8} semitones) and the quartal cycle
//! (intervals in {4, 5, 6} semitones). This yields 76 candidates per
//! pitch class per perspective, or 152 with both perspectives enabled.
//!
//! The algorithm then finds the K lowest-cost paths through the resulting
//! layered graph, where edge cost is the assignment-optimal L1 voice-leading
//! distance ([`crate::voice_leading::min_voiced_chord_l1`]).
//!
//! # Quick example
//!
//! ```
//! use music_comp_mt::harmonize::{harmonize_melody, HarmonizeOptions, MelodyInput};
//!
//! // Harmonize C–E–G (as pitch classes) with default options.
//! let results = harmonize_melody(
//!     MelodyInput::PitchClasses(vec![0, 4, 7]),
//!     HarmonizeOptions::default(),
//! )?;
//!
//! // Default K=10: up to 10 progressions, sorted by ascending movement.
//! assert!(results.len() <= 10);
//! assert!(results[0].total_movement <= results.last().unwrap().total_movement);
//!
//! // Every chord's top voice matches the melody target.
//! for chord in &results[0].chords {
//!     assert!(chord.pitches[3] <= 127);
//! }
//! # Ok::<(), music_comp_mt::harmonize::HarmonizeError>(())
//! ```
//!
//! # How it works
//!
//! Internally, [`harmonize_melody`] runs three stages:
//!
//! 1. **Canonicalize** — convert the input melody to target MIDI pitches
//!    by applying [`HarmonizeOptions::top_voice_offset`] (and
//!    [`HarmonizeOptions::melody_octave`] for pitch-class input).
//! 2. **Enumerate candidates** — for each target, find all voiced chords
//!    in the OTH base space whose top voice matches, drawn from quintal
//!    and/or quartal inversion cycles per [`DualityScope`].
//! 3. **Top-K Viterbi** — a k-best dynamic programming pass over the
//!    layered candidate graph, minimizing total L1 voice-leading cost.
//!
//! # When to use this
//!
//! - **Composers** exploring voice-led harmonizations of a melodic line
//!   within the OTH sound world.
//! - **Music theorists** investigating minimal-movement paths through the
//!   228-chord quintal/quartal space.
//! - **ML and algorithmic composition** pipelines that need a ranked list
//!   of harmonization candidates as training data or generation seeds.
//!
//! # See also
//!
//! - [`crate::quintal::BaseSpace`] — the 228-chord candidate pool.
//! - [`crate::quintal::Orbit`] — the 14 T/I orbit classification.
//! - [`crate::voice_leading::min_voiced_chord_l1`] — the edge-weight function.
//! - [`crate::quintal::quintal_root`] / [`crate::quartal::quartal_root`] —
//!   canonical voicing constructors used internally.
```

**Ref:** Phase 2 plan §2.4 deliverable 1.

### 2.4.2 — Per-type rustdoc for `MelodyInput`

**File:** `crates/mt/src/harmonize/mod.rs`

Expand the variant docs:

```rust
/// Input melody: either pitch classes (octave-free) or absolute MIDI pitches.
///
/// Use [`MelodyInput::PitchClasses`] when you have scale degrees or pitch
/// classes without a specific octave — the octave is supplied via
/// [`HarmonizeOptions::melody_octave`]. Use [`MelodyInput::Pitches`] when
/// you already have concrete MIDI pitch numbers.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[non_exhaustive]
pub enum MelodyInput {
    /// Pitch classes in `0..=11` (C=0, C#=1, ..., B=11).
    ///
    /// The actual octave placement is determined by
    /// [`HarmonizeOptions::melody_octave`].
    PitchClasses(Vec<u8>),

    /// Absolute MIDI pitches in `0..=127` (Middle C = 60, A4 = 69).
    Pitches(Vec<u8>),
}
```

### 2.4.3 — Per-variant rustdoc for `DualityScope`

```rust
/// Which voicing perspective(s) to draw candidates from.
///
/// The OTH base space admits two disjoint inversion cycles per chord:
/// one quintal (intervals in {6, 7, 8}) and one quartal (intervals in
/// {4, 5, 6}). This enum controls which cycles contribute candidates.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[non_exhaustive]
pub enum DualityScope {
    /// Draw candidates only from quintal inversion cycles (76 per position).
    QuintalOnly,
    /// Draw candidates only from quartal inversion cycles (76 per position).
    QuartalOnly,
    /// Draw from both quintal and quartal cycles (152 per position).
    #[default]
    Both,
}
```

### 2.4.4 — Per-field rustdoc for `Harmonization`

```rust
/// One harmonization result: a chord progression with voice-leading statistics.
///
/// Each [`Harmonization`] represents a complete assignment of one
/// [`VoicedChord`](crate::quintal::VoicedChord) per melody position,
/// together with the per-step and total voice-leading costs.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Harmonization {
    /// One [`VoicedChord`](crate::quintal::VoicedChord) per melody position.
    /// `chords.len()` always equals the input melody length.
    pub chords: Vec<VoicedChord>,

    /// Per-step minimal voice-leading L1 distances.
    /// `per_step_movements[i]` is the cost of moving from `chords[i]` to
    /// `chords[i+1]`. Length is always `chords.len() - 1`.
    pub per_step_movements: Vec<u32>,

    /// Total voice-leading cost: the sum of [`per_step_movements`](Self::per_step_movements).
    pub total_movement: u32,
}
```

### 2.4.5 — Audit `harmonize_melody` rustdoc

The existing rustdoc is close to the `quintal_root` bar. One gap: the `# Errors` section doesn't mention `NoCandidatesForPosition`. Add it for completeness (even though it's structurally unreachable):

```rust
/// # Errors
///
/// - [`HarmonizeError::EmptyMelody`] — the input melody contains no notes.
/// - [`HarmonizeError::InvalidPitchClass`] — a [`MelodyInput::PitchClasses`]
///   entry is outside `0..=11`.
/// - [`HarmonizeError::TargetMidiOutOfRange`] — the computed target MIDI pitch
///   (melody note + `top_voice_offset`) fell outside `0..=127`.
/// - [`HarmonizeError::NoCandidatesForPosition`] — no chord in the base space
///   has the target pitch class on top after shifting. Structurally unreachable
///   for any PC in `0..=11`.
```

### 2.4.6 — OTH-framed doctest on `harmonize_melody`

Add a second example that names the OTH context explicitly:

```rust
/// # OTH framing
///
/// The returned progressions draw exclusively from the 228-chord OTH base
/// space. Each chord is a four-note quintal or quartal voicing; the
/// progression minimizes total semitone movement across all four voices.
///
/// ```
/// use music_comp_mt::harmonize::{
///     harmonize_melody, DualityScope, HarmonizeOptions, MelodyInput,
/// };
///
/// // Two-note melody: C then E (as MIDI, octave 5).
/// let results = harmonize_melody(
///     MelodyInput::Pitches(vec![72, 76]),
///     HarmonizeOptions { k: 3, ..Default::default() },
/// )?;
///
/// assert_eq!(results.len(), 3);
/// // Each result has exactly 2 chords (one per melody note).
/// for r in &results {
///     assert_eq!(r.chords.len(), 2);
///     assert_eq!(r.per_step_movements.len(), 1);
///     assert_eq!(r.total_movement, r.per_step_movements[0]);
/// }
/// // Results are sorted by ascending movement.
/// assert!(results[0].total_movement <= results[2].total_movement);
/// # Ok::<(), music_comp_mt::harmonize::HarmonizeError>(())
/// ```
```

### 2.4.7 — Intra-doc link audit

Scan all rustdoc in `mod.rs` for bare type/function names and linkify:
- `VoicedChord` → `[`VoicedChord`](crate::quintal::VoicedChord)` (in struct field docs)
- `harmonize_melody` → `[`harmonize_melody`]` (in type docs)
- `HarmonizeOptions` → `[`HarmonizeOptions`]`
- `MelodyInput` → `[`MelodyInput`]`
- `DualityScope` → `[`DualityScope`]`

Run `RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --all-features` and fix any broken links.

### 2.4 Verification

```bash
cargo test --doc --all-features     # all doctests pass
RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --all-features  # no broken links
```

---

## Phase 2.5 Changes (example + README + version)

### 2.5.1 — Create `crates/mt/examples/harmonize_melody.rs`

A runnable example with two demonstrations:

```rust
//! Melody harmonization example.
//!
//! Run with: `cargo run -p music-comp-mt --example harmonize_melody`

use music_comp_mt::harmonize::{
    harmonize_melody, DualityScope, HarmonizeOptions, MelodyInput,
};
use music_comp_mt::quintal::pc_to_note_name;

fn midi_to_name(midi: u8) -> String {
    let pc = midi % 12;
    let octave = (midi / 12) as i8 - 1;
    format!("{}{}", pc_to_note_name(pc), octave)
}

fn print_harmonization(results: &[music_comp_mt::harmonize::Harmonization], label: &str) {
    println!("=== {} ===\n", label);
    for (i, h) in results.iter().enumerate() {
        println!("Progression {} (total movement: {} semitones)", i + 1, h.total_movement);
        for (pos, chord) in h.chords.iter().enumerate() {
            let names: Vec<String> = chord.pitches.iter().map(|&p| midi_to_name(p)).collect();
            println!("  Position {}: {}", pos + 1, names.join("–"));
        }
        if !h.per_step_movements.is_empty() {
            println!("  Step costs: {:?}", h.per_step_movements);
        }
        println!();
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Example A: C–E–G–C ascending melody, default options, K=5
    println!("Melody: C5–E5–G5–C6 (MIDI 72, 76, 79, 84)\n");
    let results = harmonize_melody(
        MelodyInput::Pitches(vec![72, 76, 79, 84]),
        HarmonizeOptions { k: 5, ..Default::default() },
    )?;
    print_harmonization(&results, "Both dualities (quintal + quartal), K=5");

    // Example B: Same melody, quartal voicings only, K=3
    let results = harmonize_melody(
        MelodyInput::Pitches(vec![72, 76, 79, 84]),
        HarmonizeOptions {
            k: 3,
            duality: DualityScope::QuartalOnly,
            ..Default::default()
        },
    )?;
    print_harmonization(&results, "Quartal only, K=3");

    Ok(())
}
```

**Ref:** Phase 2 plan §2.5 deliverable 1.

### 2.5.2 — Update README.md

**Insert after the "OTH mode analysis" bullet (line 150) in the feature list:**

```markdown
- **Melody harmonization** — top-K voice-led OTH chord progressions ranked by least total semitone movement, drawing from quintal and/or quartal voicings of the full 228-chord space
```

**Insert a new `### Melody Harmonization` section between "Open Tone Harmony Mode Analysis" (line 324) and "Open Tone Harmony CLI Commands" (line 366):**

```markdown
### Melody Harmonization

The `harmonize` module finds optimal voice-led chord progressions for a given melody, drawing candidates from the full 228-chord OTH base space in both quintal and quartal voicings. Progressions are ranked by total semitone movement across all four voices.

```rust
use music_comp_mt::harmonize::{harmonize_melody, HarmonizeOptions, MelodyInput};

// Harmonize a C–E–G melody with default options (K=10, both dualities).
let results = harmonize_melody(
    MelodyInput::PitchClasses(vec![0, 4, 7]),
    HarmonizeOptions::default(),
).unwrap();

// Results sorted by ascending total voice-leading cost.
println!("Best progression: {} semitones total movement", results[0].total_movement);
for chord in &results[0].chords {
    println!("  {:?}", chord.pitches);
}
```

Run the full example: `cargo run -p music-comp-mt --example harmonize_melody`

The `mt harmonize` CLI subcommand arrives in v0.6.x with the CLI integration bundle.
```

**Ref:** Phase 2 plan §2.5 deliverables 2–3.

### 2.5.3 — Version bump to 0.6.0

**File:** `crates/mt/Cargo.toml` — change `version = "0.5.2"` to `version = "0.6.0"`

**File:** `crates/mt-cli/Cargo.toml` — change `music-comp-mt = { version = "0.5"` to `version = "0.6"`

**Ref:** Phase 2 plan §2.5 deliverable 4.

### 2.5.4 — Update README version in the `Feature Flags` section

**File:** `README.md` (line 160)

Change: `music-comp-mt = { version = "0.5", features = ["serde", "midi"] }`
To: `music-comp-mt = { version = "0.6", features = ["serde", "midi"] }`

### 2.5 Verification

```bash
cargo run -p music-comp-mt --example harmonize_melody  # readable output
cargo build --all-features                              # builds at 0.6.0
cargo build -p music-comp-mt-cli                       # CLI builds against 0.6
cargo test --all-features                              # all pass
cargo test --doc --all-features                        # doctests pass
```

---

## Sequencing

1. **2.4.1** — Module-level rustdoc replacement
2. **2.4.2–2.4.4** — Per-type rustdoc expansions
3. **2.4.5** — Audit `harmonize_melody` `# Errors`
4. **2.4.6** — OTH-framed doctest
5. **2.4.7** — Intra-doc link audit and fix pass
6. `cargo test --doc --all-features` — verify all doctests
7. `RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --all-features` — verify no broken links
8. **Commit 2.4**
9. **2.5.1** — Create example file
10. `cargo run -p music-comp-mt --example harmonize_melody` — read output
11. **2.5.2** — README updates
12. **2.5.3** — Version bump
13. **2.5.4** — README version string
14. Full acceptance suite
15. **Commit 2.5**

---

## Acceptance Criteria (full bundle)

```bash
cargo build --all-features                                    # clean at 0.6.0
cargo build -p music-comp-mt-cli                             # CLI builds
cargo test --all-features                                     # all pass
cargo test --doc --all-features                              # all doctests pass
RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --all-features # clean
cargo run -p music-comp-mt --example harmonize_melody         # sensible output
```

Additionally:
- Module-level doc page reads as a self-contained introduction
- Every public symbol renders a populated doc page
- All intra-doc links resolve (enforced by `-D warnings`)
- Example output shows ascending note names, per-step costs, and total movement
- README new section is well-formed markdown

---

## Uncertainties / Observations

1. **No OTH glossary doc found** in the repo. The "See also" section references `crate::quintal::Orbit` but not a standalone glossary document. Omitting glossary cross-reference; the orbit module is sufficient.
2. **`pc_to_note_name` uses sharps only** (C#, not Db). The example output will show C#/D#/F#/G#/A# — acceptable for a programmatic context; note this in the example's leading comment if it matters for musicality. No change needed.
3. **The `README.md` code example** uses `.unwrap()` rather than `?` because it's in a markdown fenced block, not a runnable doctest. This matches the existing README patterns (line 175 uses `.unwrap()` in the harmony example).
4. **CLI version pin** in `crates/mt-cli/Cargo.toml` is `version = "0.5"` with a `path = "../mt"` override. Cargo uses the path dep for workspace builds, but the version field matters for publishing. Updating to `"0.6"` is correct.


## Verification and exit interpretation

The source acceptance criteria, commands and expected values above retain their historical meaning. This migration checks extraction and byte preservation; it does not rerun or independently accept historical implementation. Historical acceptance is unknown unless an attributed record says otherwise. See `ledger.md`.

## Version history

- 2026-12-08 v1.0 — Faithful historical extraction under the Operator’s migration override.

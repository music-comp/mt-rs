# Symmetric API surface

Status: historical-reconstructed-unverified. Reconstructed on 2026-12-08 from surviving source at `12dc43f2648333edff2a89a9b57052ee8cd56202`. This is a historical planning record, not a new execution assignment.

## Source authority and preserved evidence

Source text below is extracted from an original preserved elsewhere in this project; its original path is named at each extract. Resolve the exact preserved destination using `migration-manifest.json`.

Original references, source metadata and historical instructions remain unchanged in the original. Extracts below retain the source wording; this wrapper supplies migration context only. No `cc-prompt.md` is fabricated.

## Historical scope and method

Original source: `docs/design/06-final/0007-melody-harmonization-feature-implementation-plan-phases-0-0.5-1.md`.

## Phase 0.5 — Symmetric quintal/quartal API surface

### Goal

Expose a parallel, mirror-image API for quintal and quartal perspectives, so that Phase 1 (and any future feature) can write code that treats the two perspectives symmetrically rather than reaching into asymmetric internal helpers.

The current state has asymmetries:

- `quintal::base_space::BaseSpace` exists; there is no `quartal::base_space`.
- `quartal::from_stacked_fourths_voiced(root_pc, intervals)` builds a `QuartalVoicedChord` from stacking parameters; there is no `quintal::from_stacked_fifths_voiced` parallel.
- Neither side has a `xxx_root(pc_chord, octave) -> VoicedChord` constructor that goes from a `PcChord` (an abstract pitch-class set) directly to a canonical voiced root in either perspective. Today the path is `pc_chord.interval_structure()` → manual stacking, which leaks pre-API ceremony into every caller.

### API additions

#### `quintal::quintal_root(pc_chord, base_octave) -> Result<VoicedChord, QuintalError>`

Builds the canonical quintal-root `VoicedChord` for a given `PcChord`, with the bottom voice at MIDI `12 * base_octave + first_pc_in_legal_stacking`.

Implementation:

1. Call `pc_chord.interval_structure()` to get the (first) legal quintal interval triple `(i1, i2, i3)`.
2. Determine the bottom PC of the legal stacking by finding which permutation produced that interval triple. (Either expose this from `PcChord` as `legal_quintal_stacking_permutation()` or recompute inline via brute force — recommend exposing it.)
3. Stack from `bottom_midi = 12 * base_octave + bottom_pc`: `[bottom, bottom+i1, bottom+i1+i2, bottom+i1+i2+i3]`.
4. Construct via `VoicedChord::new(pitches)`.

Errors:

- `PcChord` admits no legal quintal stacking (cannot occur for chords from `BaseSpace`, but the public API should still return `Result` rather than panic).
- Resulting MIDI pitches exceed the u8 range (only relevant for absurd `base_octave` values; document the safe range).

#### `quartal::quartal_root(pc_chord, base_octave) -> Result<QuartalVoicedChord, QuartalError>`

Mirror of the above. Builds the canonical quartal-root `QuartalVoicedChord`.

Implementation: derive the quartal interval triple by complementing-and-reversing the quintal interval structure (i.e. `(12 - i3, 12 - i2, 12 - i1)`), and the quartal bottom PC is the quintal *top* PC of the legal stacking. (This was confirmed in the design discussion as a generalization that holds for all cases.) Then call the existing `from_stacked_fourths_voiced`.

#### `quartal::base_space() -> BaseSpace`

Re-export of `quintal::BaseSpace::new()` (the underlying base space is the same — the 228 PcChords are the same set; only the perspective changes). Add as a thin alias for symmetric naming; document explicitly that "the base space is shared, only the voicing perspective differs."

Optional: if the team prefers a stronger conceptual separation, expose a `quartal::BaseSpace` *newtype* that wraps the quintal one. This is more ceremony but makes the symmetric naming complete. Recommend the alias approach for now; promote to a newtype if downstream API users find the bare alias confusing.

#### `quintal::min_voice_leading_l1(a, b) -> u32` and `quartal::min_voice_leading_l1(a, b) -> u32`

The current `quintal::fiber::l1_distance(a, b)` computes the *positional* L1 distance — voices matched by stored array position, not by optimal assignment. This is correct for the Universal L1 Law verification (which depends on positional identity through the fiber) but not for general voice-leading distance.

`voice_leading::minimal_movement(from, to) -> VoiceLeading` already provides the assignment-optimal version on `&[Note]`. The harmonize feature wants this on `&VoicedChord` directly, without the `Note` round-trip. Add a thin helper that does the 24-permutation brute force on `[u8; 4]` arrays. Document the difference between this and the positional `l1_distance` clearly to avoid future confusion.

This helper could live in `voice_leading::` as a `VoicedChord`-specialized variant, or alongside `quintal::fiber::l1_distance`. Recommend `voice_leading::min_voiced_chord_l1` as the canonical home, with re-exports from both `quintal` and `quartal` for symmetric naming.

### Docstring fixes

The doc comment in `crates/mt/src/quartal/voicing.rs` claims:

> "These are the same 4 voiced chords as the quintal cycle but in reverse order: quartal `[inv0, inv1, inv2, inv3]` = quintal `[inv0, inv3, inv2, inv1]`."

This is correct only when the input chord is the same starting voicing — i.e. quintal and quartal cycles starting from the *same* `VoicedChord` are the same 4 chords because `t_minus1` is the inverse of `t1`. It is *not* a statement about the relationship between the quintal-rooted cycle and the quartal-rooted cycle of the same `PcChord` (which the worked example {0, 2, 7, 9} shows are 8 distinct voicings).

Tighten the doc comment to make the "starting from the same chord" qualifier explicit, and add a separate note (cross-referenced from `quartal::quartal_root`) that the *quintal-rooted* and *quartal-rooted* cycles of a `PcChord` are disjoint.

### Tests

Add tests in `crates/mt/tests/quintal/test_constructors.rs` and `crates/mt/tests/quartal/test_constructors.rs`:

- `quintal_root` produces a `VoicedChord` whose interval structure matches `pc_chord.interval_structure()`.
- `quartal_root` produces a `QuartalVoicedChord` whose interval structure is the reverse-complement of the quintal interval structure.
- `quintal_root(pc_chord, octave_a).pitches[3] - 12 * (octave_a - octave_b) == quintal_root(pc_chord, octave_b).pitches[3]` — confirms the octave parameter does what it says.
- `min_voice_leading_l1` agrees with `voice_leading::minimal_movement(...).total_distance` after `Note` conversion (round-trip equivalence).
- Round-trip through `quintal_root` → `to_pc_chord` returns the same `PcChord`.

### Acceptance criteria

- New API symbols exported from `quintal::` and `quartal::` modules and visible through `music_comp_mt::quintal::` / `music_comp_mt::quartal::`.
- Existing tests still pass (`cargo test`).
- New tests pass.
- `cargo clippy -- -D warnings` is clean (the project's existing 4 `module_inception` warnings are expected and tolerated; do not introduce new ones).
- Updated rustdoc renders correctly: `cargo doc --no-deps --open` and visually verify the "Module quintal" and "Module quartal" pages now have parallel structure.

### Risks

- The "alias vs newtype" choice for `quartal::base_space` carries some downstream cost if changed later. Land it as an alias initially and document the choice; revisit if API consumers find it confusing.
- The `legal_quintal_stacking_permutation()` exposure on `PcChord` is the riskiest API addition because it's a fundamental piece of internal machinery. Consider whether it should be `pub(crate)` for now and only promoted to `pub` when a downstream caller actually needs it. Recommend `pub(crate)` initially.

---


## Verification and exit interpretation

The source acceptance criteria, commands and expected values above retain their historical meaning. This migration checks extraction and byte preservation; it does not rerun or independently accept historical implementation. Historical acceptance is unknown unless an attributed record says otherwise. See `ledger.md`.

## Version history

- 2026-12-08 v1.0 — Faithful historical extraction under the Operator’s migration override.

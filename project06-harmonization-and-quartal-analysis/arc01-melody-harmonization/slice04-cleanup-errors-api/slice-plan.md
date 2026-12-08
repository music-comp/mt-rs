# Cleanup, errors and API stability

Status: historical-reconstructed-unverified. Reconstructed on 2026-12-08 from surviving source at `12dc43f2648333edff2a89a9b57052ee8cd56202`. This is a historical planning record, not a new execution assignment.

## Source authority and preserved evidence

- `docs/dev/0004-phase-2.1-2.2-2.3-dev-plan.md` → [`historical-primary`](artifacts/originals/docs/dev/0004-phase-2.1-2.2-2.3-dev-plan.md); SHA-256 `ed4f982ec6bcc3eddb809bc302bbe23da6c4954ffe1a264bd8b8b28141745775`.
- `docs/dev/0003-melody-harmonization-phase-2-production-hardening-mcp-integration.md` → [`historical-primary`](artifacts/originals/docs/dev/0003-melody-harmonization-phase-2-production-hardening-mcp-integration.md); SHA-256 `b3ba19375659dc9198d19e917f6c6a162e66cb1659bc4f2e2832977c3b5b194e`.

Original references, source metadata and historical instructions remain unchanged in the original. Extracts below retain the source wording; this wrapper supplies migration context only. No `cc-prompt.md` is fabricated.

## Historical scope and method

Original source: `docs/dev/0004-phase-2.1-2.2-2.3-dev-plan.md`.

# Phase 2.1 + 2.2 + 2.3 Dev Plan

## Context

Phase 1 landed `harmonize_melody` (commit `7c89f63`). This bundle takes the reference sketch from "compiles and tests pass" to "production-quality public API." Three sub-phases are bundled because they share file boundaries: changing `target_midi` to `i16` (2.2) breaks test assertions written against `u8` (2.1/2.3), and tightening visibility (2.3) requires restructuring the tests that reach into internals (2.1's `test_candidates.rs` and `test_canonicalize.rs`).

Locked constraints from `0008-phase-2-open-questions-resolved.md`:
- #1: No crate-root re-exports. Access via `music_comp_mt::harmonize::*`.
- #2: `TargetMidiOutOfRange.target_midi` field is `i16`.
- #6: No builder for `HarmonizeOptions`. Document struct-update idiom.

---

## Commit Structure

Three commits, one per sub-phase, for reviewability:
1. `refactor(harmonize): Phase 2.1 — test cleanup and dead code removal`
2. `fix(harmonize): Phase 2.2 — error refinement (i16 field, drop InsufficientProgressions)`
3. `refactor(harmonize): Phase 2.3 — visibility tightening, serde derives, API lock`

---

## Phase 2.1 Changes (cleanup)

### 2.1.1 — `test_specific_chord_cgda` becomes assertion-bearing

**File:** `crates/mt/tests/harmonize/test_candidates.rs` (lines 86–105)

**Before:** Uses `if let Some / else` and `eprintln!` without asserting.

**After:**
```rust
#[test]
fn test_specific_chord_cgda() {
    let space = BaseSpace::new();
    let candidates = candidates_for_top(60, DualityScope::QuintalOnly, &space, 0).unwrap();
    let cgda = candidates
        .iter()
        .find(|c| {
            let pcs: BTreeSet<u8> = c.pitches.iter().map(|&p| p % 12).collect();
            pcs == [0, 2, 7, 9].iter().copied().collect()
        })
        .expect("CGDA must be in quintal candidates for top=60");
    eprintln!("CGDA candidate with top=60: {:?}", cgda.pitches);
    assert_eq!(cgda.pitches[3], 60);
}
```

**Ref:** Phase 2 plan §2.1 deliverable 1.

### 2.1.2 — `test_shift_overflow` renamed with explicit invariant assertion

**File:** `crates/mt/src/harmonize/candidates.rs` (lines 125–167 in the `#[cfg(test)]` block)

**Before:** 40-line rambling comment body that concludes "overflow is impossible" with only an identity-shift assertion.

**After:** Rename to `test_overflow_unreachable_for_u8_target` with a concise assertion. **Use a target that PC-matches the chord's top voice** — `shift_to_top` has a `debug_assert!(delta % 12 == 0)` precondition, so passing a PC-mismatching target panics in debug mode rather than returning a useful result.

```rust
#[test]
fn test_overflow_unreachable_for_u8_target() {
    // For any ascending VoicedChord and any target_midi: u8 (≤ 127),
    // top_after = target_midi ≤ 127, and bottom_after < top_after
    // (because pitches are strictly ascending). So bottom_after ≤ 127.
    // Overflow is structurally impossible — verified here at the upper
    // boundary. Underflow handling is verified by `test_shift_underflow`.
    let c = VoicedChord::new([48, 55, 62, 69]).unwrap();
    // c.pitches[3] = 69, PC 9. Highest PC-9 MIDI ≤ 127 is 117.
    // delta = +48; bottom = 96, top = 117. Both in [0, 127].
    assert!(shift_to_top(&c, 117, 0).is_ok());
}
```

(Do NOT add an underflow assertion here. PC-mismatch targets violate `shift_to_top`'s precondition and panic in debug; PC-matching low targets duplicate `test_shift_underflow`'s coverage. Keep this test focused on its name.)

**Ref:** Phase 2 plan §2.1 deliverable 2.

### 2.1.3 — Remove redundant `top_after` bounds check in `shift_to_top`

**File:** `crates/mt/src/harmonize/candidates.rs` (lines 71–73)

**Before:**
```rust
let bottom_after = chord.pitches[0] as i32 + delta;
let top_after = chord.pitches[3] as i32 + delta;
if !(0..=127).contains(&bottom_after) || !(0..=127).contains(&top_after) {
```

**After:**
```rust
// Only bottom can underflow: top_after = target_midi (u8 ≤ 127) by
// construction, and bottom < top for ascending chords.
let bottom_after = chord.pitches[0] as i32 + delta;
if bottom_after < 0 {
```

**Ref:** Phase 2 plan §2.1 deliverable 3.

### 2.1.4 — Rename misleading integration test names

**File:** `crates/mt/tests/harmonize/test_harmonize.rs` (lines 9, 21)

- `test_canonicalize_melody_pitches_with_default_offset` → `test_harmonize_with_pitches_default_offset`
- `test_canonicalize_melody_pcs_with_default_offset` → `test_harmonize_with_pcs_default_offset`

**Ref:** Phase 2 plan §2.1 deliverable 4.

### 2.1.5 — Position-field correctness test

**File:** `crates/mt/tests/harmonize/test_canonicalize.rs` (append)

```rust
#[test]
fn test_position_field_carries_correct_index() {
    let opts = HarmonizeOptions { top_voice_offset: -12, ..Default::default() };
    let result = canonicalize_melody(
        &MelodyInput::Pitches(vec![60, 5, 60]),
        &opts,
    );
    eprintln!("position_field_check: {:?}", result);
    assert!(matches!(
        result,
        Err(HarmonizeError::TargetMidiOutOfRange { position: 1, .. })
    ));
}
```

**Ref:** Phase 2 plan §2.1 deliverable 5.

### 2.1 Verification

```bash
cargo test harmonize -- --nocapture
cargo clippy -- -D warnings
```

---

## Phase 2.2 Changes (error refinement)

### 2.2.1 — `TargetMidiOutOfRange.target_midi`: `u8` → `i16`

**File:** `crates/mt/src/harmonize/mod.rs` (line 101)

**Before:**
```rust
TargetMidiOutOfRange { position: usize, target_midi: u8 },
```

**After:**
```rust
TargetMidiOutOfRange { position: usize, target_midi: i16 },
```

**Ref:** Locked resolution #2.

### 2.2.2 — Update construction sites in `canonicalize.rs`

**File:** `crates/mt/src/harmonize/canonicalize.rs` (lines 22–24, 41–43)

**Before (PitchClasses arm):**
```rust
return Err(HarmonizeError::TargetMidiOutOfRange {
    position,
    target_midi: midi.clamp(0, 255) as u8,
});
```

**After:**
```rust
return Err(HarmonizeError::TargetMidiOutOfRange {
    position,
    target_midi: midi,
});
```

Same pattern for the Pitches arm: `target_midi: target` (already `i16`).

### 2.2.3 — Update construction site in `candidates.rs` `shift_to_top`

**File:** `crates/mt/src/harmonize/candidates.rs` (line 74–77)

**Before:**
```rust
return Err(HarmonizeError::TargetMidiOutOfRange {
    position,
    target_midi,
});
```

**After:**
```rust
return Err(HarmonizeError::TargetMidiOutOfRange {
    position,
    target_midi: target_midi as i16,
});
```

(Note: `target_midi` param is still `u8` — the field stores the value as `i16` for uniformity with the canonicalize path. Here the value is always valid so the cast is lossless.)

### 2.2.4 — Verify test assertions that match `target_midi` still compile

**File:** `crates/mt/src/harmonize/candidates.rs` test `test_shift_underflow`:

After 2.2.1, `target_midi`'s field type is `i16`. The existing assertion uses an integer-literal pattern:

```rust
Err(HarmonizeError::TargetMidiOutOfRange { position: 3, target_midi: 9 })
```

The literal `9` infers to `i16` from the field type, so no source change is needed. Verify compilation after 2.2.1 lands; if Rust's inference complains in any context, add an explicit suffix (`9_i16`).

This is a verification step, not an edit step.

### 2.2.5 — Remove `InsufficientProgressions` variant

**File:** `crates/mt/src/harmonize/mod.rs` (lines 109–110)

Delete:
```rust
    #[error("requested K={requested} but only {available} distinct progressions exist")]
    InsufficientProgressions { requested: usize, available: usize },
```

**Ref:** Phase 2 plan §2.2 deliverable 3.

### 2.2.6 — Display audit: unit test for each error variant's rendered message

**File:** `crates/mt/src/harmonize/mod.rs` — add `#[cfg(test)] mod tests` at the bottom:

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_error_display_messages() {
        let cases: Vec<(HarmonizeError, &str)> = vec![
            (HarmonizeError::EmptyMelody, "melody must contain at least one note"),
            (HarmonizeError::InvalidPitchClass(13), "melody pitch class 13 is outside the valid range 0..=11"),
            (
                HarmonizeError::TargetMidiOutOfRange { position: 2, target_midi: -7 },
                "target MIDI pitch -7 at position 2 is out of the playable range after applying top_voice_offset",
            ),
            (
                HarmonizeError::NoCandidatesForPosition { position: 0, top_midi: 60 },
                "no candidate chord found for melody position 0 (top pitch 60)",
            ),
        ];
        for (err, expected) in cases {
            assert_eq!(err.to_string(), expected, "Display mismatch for {:?}", err);
        }
    }
}
```

**Ref:** Phase 2 plan §2.2 deliverable 2.

### 2.2.7 — Per-variant rustdoc paragraphs on `HarmonizeError`

**File:** `crates/mt/src/harmonize/mod.rs`

Add doc comments above each variant:

```rust
/// Errors returned by [`harmonize_melody`].
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum HarmonizeError {
    /// The input melody was empty. At least one note is required.
    #[error("melody must contain at least one note")]
    EmptyMelody,

    /// A pitch class in [`MelodyInput::PitchClasses`] was outside `0..=11`.
    #[error("melody pitch class {0} is outside the valid range 0..=11")]
    InvalidPitchClass(u8),

    /// The computed target MIDI pitch (melody note + `top_voice_offset`) fell
    /// outside the playable range `0..=127`. The `target_midi` field contains
    /// the actual computed value (which may be negative or above 127).
    #[error(
        "target MIDI pitch {target_midi} at position {position} is out of \
         the playable range after applying top_voice_offset"
    )]
    TargetMidiOutOfRange { position: usize, target_midi: i16 },

    /// No candidate chord exists for the target pitch class at the given
    /// position. This should be unreachable for any legal pitch class in
    /// `0..=11` — every PC is contained in at least 76 of the 228 base-space
    /// chords.
    #[error(
        "no candidate chord found for melody position {position} \
         (top pitch {top_midi})"
    )]
    NoCandidatesForPosition { position: usize, top_midi: u8 },
}
```

### 2.2 Verification

```bash
cargo test harmonize -- --nocapture
cargo clippy -- -D warnings
cargo doc --no-deps
```

---

## Phase 2.3 Changes (API stability)

### 2.3.1 — Tighten `pub mod canonicalize` and `pub mod candidates` to `pub(crate) mod`

**File:** `crates/mt/src/harmonize/mod.rs` (lines 20–21)

**Before:**
```rust
pub mod canonicalize;
pub mod candidates;
```

**After:**
```rust
pub(crate) mod canonicalize;
pub(crate) mod candidates;
```

Also change function visibility in both files:
- `canonicalize.rs`: `pub fn canonicalize_melody` → `pub(crate) fn canonicalize_melody`
- `candidates.rs`: `pub fn candidates_for_top` → `pub(crate) fn candidates_for_top`; `pub fn shift_to_top` → `pub(crate) fn shift_to_top`

### 2.3.2 — Restructure integration tests that reach into internals

**Files affected:**
- `crates/mt/tests/harmonize/test_canonicalize.rs` — DELETE entirely
- `crates/mt/tests/harmonize/test_candidates.rs` — DELETE entirely
- `crates/mt/tests/harmonize/mod.rs` — remove `mod test_candidates;` and `mod test_canonicalize;`

**Move critical assertions into:**
1. The in-module `#[cfg(test)]` blocks (already exist in `candidates.rs`; add one to `canonicalize.rs`).
2. The public-API integration test (`test_harmonize.rs`) already covers the same paths end-to-end.

**New in-module test block for `canonicalize.rs`:**
```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_pitches_with_default_offset() {
        let opts = HarmonizeOptions::default();
        let result = canonicalize_melody(&MelodyInput::Pitches(vec![72, 76, 79]), &opts).unwrap();
        assert_eq!(result, vec![60, 64, 67]);
    }

    #[test]
    fn test_pcs_with_default_offset() {
        let opts = HarmonizeOptions::default();
        let result = canonicalize_melody(&MelodyInput::PitchClasses(vec![0, 4, 7]), &opts).unwrap();
        assert_eq!(result, vec![60, 64, 67]);
    }

    #[test]
    fn test_invalid_pitch_class() {
        let opts = HarmonizeOptions::default();
        let result = canonicalize_melody(&MelodyInput::PitchClasses(vec![13]), &opts);
        assert!(matches!(result, Err(HarmonizeError::InvalidPitchClass(13))));
    }

    #[test]
    fn test_empty_melody() {
        let opts = HarmonizeOptions::default();
        let result = canonicalize_melody(&MelodyInput::PitchClasses(vec![]), &opts);
        assert!(matches!(result, Err(HarmonizeError::EmptyMelody)));
    }

    #[test]
    fn test_underflow_target() {
        let opts = HarmonizeOptions { top_voice_offset: -12, ..Default::default() };
        let result = canonicalize_melody(&MelodyInput::Pitches(vec![5]), &opts);
        assert!(matches!(result, Err(HarmonizeError::TargetMidiOutOfRange { position: 0, .. })));
    }

    #[test]
    fn test_overflow_target() {
        let opts = HarmonizeOptions { top_voice_offset: 12, ..Default::default() };
        let result = canonicalize_melody(&MelodyInput::Pitches(vec![127]), &opts);
        assert!(matches!(result, Err(HarmonizeError::TargetMidiOutOfRange { position: 0, .. })));
    }

    #[test]
    fn test_position_field_carries_correct_index() {
        let opts = HarmonizeOptions { top_voice_offset: -12, ..Default::default() };
        let result = canonicalize_melody(&MelodyInput::Pitches(vec![60, 5, 60]), &opts);
        assert!(matches!(result, Err(HarmonizeError::TargetMidiOutOfRange { position: 1, .. })));
    }
}
```

**For `test_candidates.rs` content:** The `test_specific_chord_cgda` and the 76/152 candidate-count tests move into the `#[cfg(test)] mod tests` block in `candidates.rs` (which already has shift_to_top tests). Add:

```rust
// In candidates.rs #[cfg(test)] mod tests:

#[test]
fn test_quintal_only_76_candidates() {
    let space = BaseSpace::new();
    let candidates = candidates_for_top(60, DualityScope::QuintalOnly, &space, 0).unwrap();
    assert_eq!(candidates.len(), 76);
    for c in &candidates { assert_eq!(c.pitches[3], 60); }
}

#[test]
fn test_quartal_only_76_candidates() {
    let space = BaseSpace::new();
    let candidates = candidates_for_top(60, DualityScope::QuartalOnly, &space, 0).unwrap();
    assert_eq!(candidates.len(), 76);
    for c in &candidates { assert_eq!(c.pitches[3], 60); }
}

#[test]
fn test_both_152_distinct() {
    use std::collections::BTreeSet;
    let space = BaseSpace::new();
    let candidates = candidates_for_top(60, DualityScope::Both, &space, 0).unwrap();
    assert_eq!(candidates.len(), 152);
    let unique: BTreeSet<_> = candidates.iter().map(|c| c.pitches).collect();
    assert_eq!(unique.len(), 152);
}

#[test]
fn test_specific_chord_cgda() {
    use std::collections::BTreeSet;
    let space = BaseSpace::new();
    let candidates = candidates_for_top(60, DualityScope::QuintalOnly, &space, 0).unwrap();
    let cgda = candidates
        .iter()
        .find(|c| {
            let pcs: BTreeSet<u8> = c.pitches.iter().map(|&p| p % 12).collect();
            pcs == [0, 2, 7, 9].iter().copied().collect()
        })
        .expect("CGDA must be in quintal candidates for top=60");
    assert_eq!(cgda.pitches[3], 60);
}
```

### 2.3.3 — `pub` symbol audit

After 2.3.1, the only `pub` items from `harmonize` are:
- `MelodyInput` (enum)
- `DualityScope` (enum)
- `HarmonizeOptions` (struct)
- `Harmonization` (struct)
- `HarmonizeError` (enum)
- `harmonize_melody` (function)

No internal helpers exposed. Confirmed: `viterbi` is already `mod viterbi` (private). ✓

### 2.3.4 — Document struct-update idiom in `HarmonizeOptions` rustdoc

**File:** `crates/mt/src/harmonize/mod.rs`

Add to the doc comment on `HarmonizeOptions`:
```rust
/// Configuration for [`harmonize_melody`].
///
/// Use struct-update syntax to override only the fields you need:
///
/// ```
/// use music_comp_mt::harmonize::{HarmonizeOptions, DualityScope};
///
/// let opts = HarmonizeOptions {
///     k: 5,
///     duality: DualityScope::QuintalOnly,
///     ..Default::default()
/// };
/// ```
```

**Ref:** Locked resolution #6.

### 2.3.5 — Add `serde` derives to remaining public types

**File:** `crates/mt/src/harmonize/mod.rs`

Add `#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]` to:
- `MelodyInput` (line 28)
- `DualityScope` (line 38)
- `HarmonizeOptions` (line 48)
- `HarmonizeError` (line 88)

(`Harmonization` already has it.)

### 2.3.6 — Confirm no crate-root re-exports

**File:** `crates/mt/src/lib.rs`

Verify `pub mod harmonize;` is present but NO `pub use harmonize::*;` or individual re-exports exist. Per locked resolution #1.

### 2.3 Verification

```bash
cargo build --all-features
cargo test --all-features
cargo test --doc
cargo clippy --all-features -- -D warnings
RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --all-features
```

---

## Sequencing (interleave-aware)

1. **2.1.1** — Fix `test_specific_chord_cgda` assertion (independent)
2. **2.1.2** — Rename/fix `test_shift_overflow` (independent)
3. **2.1.3** — Remove `top_after` check in `shift_to_top` (independent, but do before 2.2 which changes the error type)
4. **2.1.4** — Rename integration tests (independent)
5. **2.1.5** — Add position-field test (independent)
6. **Commit 2.1** — `cargo test && cargo clippy`
7. **2.2.1** — Change `target_midi` field to `i16`
8. **2.2.2** — Update canonicalize construction sites (removes clamp)
9. **2.2.3** — Update shift_to_top construction site
10. **2.2.5** — Remove `InsufficientProgressions`
11. **2.2.7** — Add per-variant rustdoc
12. **2.2.6** — Add Display unit test (depends on 2.2.1 + 2.2.5 being done)
13. **Commit 2.2** — `cargo test && cargo clippy && cargo doc`
14. **2.3.2** — Move internal tests into `#[cfg(test)]` blocks
15. **2.3.1** — Tighten visibility to `pub(crate)`
16. **2.3.5** — Add serde derives
17. **2.3.4** — Add struct-update doctest to `HarmonizeOptions`
18. **2.3.6** — Verify no crate-root re-exports
19. **Commit 2.3** — full acceptance suite

(2.3.2 MUST come before 2.3.1: if you tighten visibility first, the external test files won't compile. Move the tests first, then restrict access.)

---

## Acceptance Criteria (full bundle)

All of the following must succeed after the final commit:

```bash
cargo build --all-features                                    # clean
cargo test --all-features                                     # all pass
cargo test --doc                                              # doctests pass
cargo clippy --all-features -- -D warnings                    # clean
RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --all-features # clean
```

Additionally:
- In-module unit tests pass with `--nocapture` and printed values are physically reasonable
- No `pub` symbols in `harmonize` beyond the 6 listed in §2.3.3
- `InsufficientProgressions` is gone from the enum
- `target_midi` field is `i16` everywhere
- Each error variant has its own rustdoc paragraph
- `serde` feature compiles clean with derives on all public types

---

## Uncertainties / Observations

1. **No bugs found.** The code is correct as written; Phase 2.1–2.3 are pure cleanup/hardening.
2. **The `test_candidates.rs` and `test_canonicalize.rs` files currently import `theory::harmonize::canonicalize::canonicalize_melody` and `theory::harmonize::candidates::candidates_for_top` directly.** These paths break the moment visibility is tightened. The sequencing handles this (move tests first in 2.3.2, then tighten in 2.3.1).
3. **`HarmonizeError` does not derive `PartialEq`/`Eq`** (it uses `thiserror::Error` which doesn't require them). The Display test uses `.to_string()` comparison, not pattern matching. This is fine.
4. **The `position_field_carries_correct_index` test (2.1.5) uses `canonicalize_melody` directly**, which will be `pub(crate)` after 2.3.1. It moves into the in-module test block during 2.3.2 — but for Phase 2.1's commit it lives in `test_canonicalize.rs` temporarily. This is acceptable: the file will be deleted in the same PR (Phase 2.3 commit).


## Verification and exit interpretation

The source acceptance criteria, commands and expected values above retain their historical meaning. This migration checks extraction and byte preservation; it does not rerun or independently accept historical implementation. Historical acceptance is unknown unless an attributed record says otherwise. See `ledger.md`.

## Version history

- 2026-12-08 v1.0 — Faithful historical extraction under the Operator’s migration override.

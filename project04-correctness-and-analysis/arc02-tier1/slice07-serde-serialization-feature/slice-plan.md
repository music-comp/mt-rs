# Serde Serialization Feature

Status: historical-reconstructed-unverified. Reconstructed on 2026-12-08 from surviving source at `12dc43f2648333edff2a89a9b57052ee8cd56202`. This is a historical planning record, not a new execution assignment.

Task text is extracted verbatim from the surviving historical implementation plan. Historical superpowers instructions are inactive evidence.

## Source authority and preserved evidence

Source text below is extracted from an original preserved elsewhere in this project; its original path is named at each extract. Resolve the exact preserved destination using `migration-manifest.json`.

Original references, source metadata and historical instructions remain unchanged in the original. Extracts below retain the source wording; this wrapper supplies migration context only. No `cc-prompt.md` is fabricated.

## Historical scope and method

Original source: `docs/superpowers/plans/2026-03-20-tier1-music-theory-enhancements.md`.

## Task 7: Serde Serialization Feature

**Files:**
- Modify: `Cargo.toml`
- Modify: `src/note/pitch.rs` (derive Serialize/Deserialize on NoteLetter, Pitch)
- Modify: `src/note/note.rs` (derive on Note)
- Modify: `src/note/pitch_symbol.rs` (derive on PitchSymbol)
- Modify: `src/note/key_signature.rs` (derive on KeySignature)
- Modify: `src/interval/interval.rs` (derive on Quality, Number, Step, Interval)
- Modify: `src/chord/chord.rs` (derive on Chord)
- Modify: `src/chord/quality.rs` (derive on Quality)
- Modify: `src/chord/number.rs` (derive on Number)
- Modify: `src/scale/scale.rs` (derive on Scale, Direction)
- Modify: `src/scale/mode.rs` (derive on Mode)
- Modify: `src/scale/scale_type.rs` (derive on ScaleType)
- Modify: `src/harmony/diatonic.rs` (derive on DiatonicChord)
- Modify: `src/analysis/roman.rs` (derive on RomanNumeral)

- [ ] **Step 1: Add serde dependency to Cargo.toml**

```toml
[features]
default = []
midi = []
serde = ["dep:serde"]

[dependencies]
serde = { version = "1", features = ["derive"], optional = true }

[dev-dependencies]
serde_json = "1"
```

- [ ] **Step 2: Add conditional derives to all public types**

Use `#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]` on every public struct and enum. Apply to:

- `NoteLetter`, `Pitch`, `Note`, `PitchSymbol`, `KeySignature`
- `interval::Quality`, `interval::Number`, `interval::Step`, `Interval`
- `chord::Quality`, `chord::Number`, `Chord`
- `Scale`, `ScaleType`, `Mode`, `Direction`
- `DiatonicChord`, `RomanNumeral`

- [ ] **Step 3: Verify it compiles without feature**

Run: `cargo build`
Expected: Compiles (serde not activated).

- [ ] **Step 4: Verify it compiles with feature**

Run: `cargo build --features serde`
Expected: Compiles with serde derives.

- [ ] **Step 5: Add a round-trip test and verify**

Add to an appropriate test file (e.g., `tests/note/test_pitch.rs`):
```rust
#[test]
#[cfg(feature = "serde")]
fn test_pitch_serde_round_trip() {
    let pitch = Pitch::new(NoteLetter::C, 1);
    let json = serde_json::to_string(&pitch).unwrap();
    let deserialized: Pitch = serde_json::from_str(&json).unwrap();
    assert_eq!(pitch, deserialized);
}
```

Run: `cargo test --features serde`
Expected: All existing tests still pass, plus serde round-trip test.

- [ ] **Step 6: Commit**

```bash
git add Cargo.toml src/
git commit -m "feat: add serde feature flag for JSON serialization of all public types"
```

---


## Verification and exit interpretation

The source acceptance criteria, commands and expected values above retain their historical meaning. This migration checks extraction and byte preservation; it does not rerun or independently accept historical implementation. Historical acceptance is unknown unless an attributed record says otherwise. See `ledger.md`.

## Version history

- 2026-12-08 v1.0 — Faithful historical extraction under the Operator’s migration override.

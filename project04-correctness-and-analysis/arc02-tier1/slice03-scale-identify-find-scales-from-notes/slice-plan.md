# `Scale::identify()` — Find Scales from Notes

Status: historical-reconstructed-unverified. Reconstructed on 2026-12-08 from surviving source at `12dc43f2648333edff2a89a9b57052ee8cd56202`. This is a historical planning record, not a new execution assignment.

Task text is extracted verbatim from the surviving historical implementation plan. Historical superpowers instructions are inactive evidence.

## Source authority and preserved evidence

Source text below is extracted from an original preserved elsewhere in this project; its original path is named at each extract. Resolve the exact preserved destination using `migration-manifest.json`.

Original references, source metadata and historical instructions remain unchanged in the original. Extracts below retain the source wording; this wrapper supplies migration context only. No `cc-prompt.md` is fabricated.

## Historical scope and method

Original source: `docs/superpowers/plans/2026-03-20-tier1-music-theory-enhancements.md`.

## Task 3: `Scale::identify()` — Find Scales from Notes

**Files:**
- Modify: `src/scale/scale.rs`
- Create: `tests/scale/test_identify.rs`
- Modify: `tests/tests.rs`

- [ ] **Step 1: Write failing tests**

```rust
// tests/scale/test_identify.rs
extern crate rust_music_theory as theory;
use theory::note::{NoteLetter, Pitch, PitchSymbol::*};
use theory::scale::Mode;

#[cfg(test)]
mod identify_tests {
    use super::*;
    use theory::scale::Scale;

    #[test]
    fn test_identify_c_major() {
        let notes = vec![C, D, E, F, G, A, B]
            .into_iter()
            .map(Pitch::from)
            .collect::<Vec<_>>();
        let matches = Scale::identify(&notes);
        assert!(matches.iter().any(|(p, m)| p.letter == NoteLetter::C && *m == Mode::Ionian));
    }

    #[test]
    fn test_identify_d_dorian() {
        let notes = vec![D, E, F, G, A, B, C]
            .into_iter()
            .map(Pitch::from)
            .collect::<Vec<_>>();
        let matches = Scale::identify(&notes);
        assert!(matches.iter().any(|(p, m)| p.letter == NoteLetter::D && *m == Mode::Dorian));
        // D Dorian has the same notes as C Ionian
        assert!(matches.iter().any(|(p, m)| p.letter == NoteLetter::C && *m == Mode::Ionian));
    }

    #[test]
    fn test_identify_g_major_from_subset() {
        // Pentatonic subset of G major
        let notes = vec![G, A, B, D, E]
            .into_iter()
            .map(Pitch::from)
            .collect::<Vec<_>>();
        let matches = Scale::identify(&notes);
        // Should match G major pentatonic
        assert!(matches.iter().any(|(p, m)|
            p.letter == NoteLetter::G && *m == Mode::PentatonicMajor
        ));
    }

    #[test]
    fn test_identify_empty_returns_empty() {
        let matches = Scale::identify(&[]);
        assert!(matches.is_empty());
    }
}
```

- [ ] **Step 2: Register test module**

Add to `tests/tests.rs` scale section: `mod test_identify;`

- [ ] **Step 3: Run tests to verify they fail**

Run: `cargo test identify_tests -- --no-capture`
Expected: FAIL — `Scale::identify` doesn't exist.

- [ ] **Step 4: Implement `Scale::identify()`**

In `src/scale/scale.rs`, add:

```rust
impl Scale {
    /// Find all scales whose pitch-class set contains the given pitches.
    /// Returns (tonic, mode) pairs sorted by closeness of fit.
    pub fn identify(pitches: &[Pitch]) -> Vec<(Pitch, Mode)> {
        use strum::IntoEnumIterator;

        if pitches.is_empty() {
            return vec![];
        }

        let input_pcs: std::collections::HashSet<u8> = pitches.iter()
            .map(|p| p.as_u8())
            .collect();

        let mut matches = Vec::new();

        // Try all 12 chromatic tonics × all modes
        for semitone in 0..12u8 {
            let tonic = Pitch::from_u8(semitone);
            for mode in Mode::iter() {
                let scale_type = ScaleType::from_mode(mode);
                if let Ok(scale) = Scale::new(
                    scale_type, tonic, 4, Some(mode), Direction::Ascending,
                ) {
                    let scale_pcs: std::collections::HashSet<u8> = scale.notes()
                        .iter()
                        .map(|n| n.pitch.as_u8())
                        .collect();

                    if input_pcs.is_subset(&scale_pcs) {
                        matches.push((tonic, mode, scale_pcs.len()));
                    }
                }
            }
        }

        // Sort: exact matches first (smallest scale that contains all notes),
        // then by scale size
        matches.sort_by_key(|(_, _, size)| *size);
        matches.into_iter().map(|(p, m, _)| (p, m)).collect()
    }
}
```

Note: This requires `Mode` to implement `IntoEnumIterator` from `strum`. Check if `Mode` already derives `EnumIter` — if not, add `#[derive(EnumIter)]` and `use strum::IntoEnumIterator` in the mode.rs file.

- [ ] **Step 5: Run tests to verify they pass**

Run: `cargo test identify_tests -v`
Expected: All 4 tests PASS.

- [ ] **Step 6: Commit**

```bash
git add src/scale/scale.rs src/scale/mode.rs tests/scale/test_identify.rs tests/tests.rs
git commit -m "feat: add Scale::identify() to find scales from a set of pitches"
```

---


## Verification and exit interpretation

The source acceptance criteria, commands and expected values above retain their historical meaning. This migration checks extraction and byte preservation; it does not rerun or independently accept historical implementation. Historical acceptance is unknown unless an attributed record says otherwise. See `ledger.md`.

## Version history

- 2026-12-08 v1.0 — Faithful historical extraction under the Operator’s migration override.

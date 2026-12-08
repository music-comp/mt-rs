# First-Species Counterpoint

Status: historical-reconstructed-unverified. Reconstructed on 2026-12-08 from surviving source at `12dc43f2648333edff2a89a9b57052ee8cd56202`. This is a historical planning record, not a new execution assignment.

Task text is extracted verbatim from the surviving historical implementation plan. Historical superpowers instructions are inactive evidence.

## Source authority and preserved evidence

Source text below is extracted from an original preserved elsewhere in this project; its original path is named at each extract. Resolve the exact preserved destination using `migration-manifest.json`.

Original references, source metadata and historical instructions remain unchanged in the original. Extracts below retain the source wording; this wrapper supplies migration context only. No `cc-prompt.md` is fabricated.

## Historical scope and method

Original source: `docs/superpowers/plans/2026-03-20-tier3-advanced-music-theory.md`.

## Task 3: First-Species Counterpoint

**Files:**
- Create: `src/counterpoint/mod.rs`
- Create: `tests/counterpoint/mod.rs`, `tests/counterpoint/test_counterpoint.rs`
- Modify: `src/lib.rs`, `tests/tests.rs`

- [ ] **Step 1: Write failing tests**

```rust
// tests/counterpoint/test_counterpoint.rs
extern crate rust_music_theory as theory;
use theory::counterpoint::{check_first_species, Violation};
use theory::note::{Note, NoteLetter, Pitch};

#[cfg(test)]
mod counterpoint_tests {
    use super::*;

    fn n(letter: NoteLetter, acc: i8, oct: u8) -> Note {
        Note::new(Pitch::new(letter, acc), oct)
    }

    #[test]
    fn test_valid_counterpoint() {
        // Simple valid first-species: C-F melody against C-A counterpoint
        // Vertical intervals: octave (C4-C5), 6th (D4-B4), 3rd (E4-G4),
        // 5th (F4-C5) — all consonant, no parallels, starts/ends on P consonance
        let cf = vec![
            n(NoteLetter::C, 0, 4),
            n(NoteLetter::D, 0, 4),
            n(NoteLetter::E, 0, 4),
            n(NoteLetter::F, 0, 4),
        ];
        let cp = vec![
            n(NoteLetter::C, 0, 5),
            n(NoteLetter::B, 0, 4),
            n(NoteLetter::G, 0, 4),
            n(NoteLetter::C, 0, 5),
        ];
        let result = check_first_species(&cf, &cp);
        assert!(result.valid, "Expected valid counterpoint, got violations: {:?}", result.violations);
    }

    #[test]
    fn test_parallel_fifths_detected() {
        // C→D in bass, G→A in upper = two consecutive perfect 5ths
        let cf = vec![
            n(NoteLetter::C, 0, 4),
            n(NoteLetter::D, 0, 4),
        ];
        let cp = vec![
            n(NoteLetter::G, 0, 4),
            n(NoteLetter::A, 0, 4),
        ];
        let result = check_first_species(&cf, &cp);
        assert!(!result.valid);
        assert!(result.violations.iter().any(|v| v.rule == "parallel_perfect"));
    }

    #[test]
    fn test_parallel_octaves_detected() {
        let cf = vec![
            n(NoteLetter::C, 0, 4),
            n(NoteLetter::D, 0, 4),
        ];
        let cp = vec![
            n(NoteLetter::C, 0, 5),
            n(NoteLetter::D, 0, 5),
        ];
        let result = check_first_species(&cf, &cp);
        assert!(!result.valid);
        assert!(result.violations.iter().any(|v| v.rule == "parallel_perfect"));
    }

    #[test]
    fn test_dissonant_interval_detected() {
        // C and Db = minor 2nd (dissonant)
        let cf = vec![n(NoteLetter::C, 0, 4)];
        let cp = vec![n(NoteLetter::D, -1, 4)];
        let result = check_first_species(&cf, &cp);
        assert!(!result.valid);
        assert!(result.violations.iter().any(|v| v.rule == "dissonance"));
    }

    #[test]
    fn test_must_start_on_perfect_consonance() {
        // Starting on a 3rd (C-E) violates first-species opening rule
        let cf = vec![
            n(NoteLetter::C, 0, 4),
            n(NoteLetter::D, 0, 4),
        ];
        let cp = vec![
            n(NoteLetter::E, 0, 4),
            n(NoteLetter::D, 0, 5),
        ];
        let result = check_first_species(&cf, &cp);
        assert!(result.violations.iter().any(|v| v.rule == "opening"));
    }

    #[test]
    fn test_must_end_on_perfect_consonance() {
        let cf = vec![
            n(NoteLetter::C, 0, 4),
            n(NoteLetter::D, 0, 4),
        ];
        let cp = vec![
            n(NoteLetter::C, 0, 5),
            n(NoteLetter::F, 0, 4),   // ends on 3rd (D-F) — not perfect
        ];
        let result = check_first_species(&cf, &cp);
        assert!(result.violations.iter().any(|v| v.rule == "closing"));
    }

    #[test]
    fn test_voice_crossing_detected() {
        // Upper voice goes below lower voice
        let cf = vec![
            n(NoteLetter::E, 0, 4),
            n(NoteLetter::E, 0, 4),
        ];
        let cp = vec![
            n(NoteLetter::G, 0, 4),   // above
            n(NoteLetter::D, 0, 4),   // below! crossing
        ];
        let result = check_first_species(&cf, &cp);
        assert!(result.violations.iter().any(|v| v.rule == "voice_crossing"));
    }

    #[test]
    fn test_empty_inputs() {
        let result = check_first_species(&[], &[]);
        assert!(result.valid);
    }
}
```

- [ ] **Step 2: Create module structure and register**

- [ ] **Step 3: Implement**

`src/counterpoint/mod.rs`:
```rust
use crate::note::Note;

#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Violation {
    pub position: usize,
    pub rule: &'static str,
    pub description: String,
}

#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct CounterpointResult {
    pub valid: bool,
    pub violations: Vec<Violation>,
}

fn absolute_pitch(note: &Note) -> i16 {
    note.octave as i16 * 12 + note.pitch.as_u8() as i16
}

fn interval_class(a: &Note, b: &Note) -> u8 {
    let diff = (absolute_pitch(b) - absolute_pitch(a)).unsigned_abs() as u8;
    diff % 12
}

fn is_consonant(ic: u8) -> bool {
    matches!(ic, 0 | 3 | 4 | 5 | 7 | 8 | 9) // P1, m3, M3, P4(?), P5, m6, M6
    // Note: P4 (5) is treated as consonant in upper voices in first species
}

fn is_perfect_consonance(ic: u8) -> bool {
    matches!(ic, 0 | 5 | 7) // unison, P4, P5
    // Also octave (0 after mod 12)
}

/// Check two voices against first-species counterpoint rules.
pub fn check_first_species(cantus_firmus: &[Note], counterpoint: &[Note]) -> CounterpointResult {
    let n = cantus_firmus.len().min(counterpoint.len());
    if n == 0 {
        return CounterpointResult { valid: true, violations: vec![] };
    }

    let mut violations = Vec::new();

    // Check each vertical interval
    for i in 0..n {
        let ic = interval_class(&cantus_firmus[i], &counterpoint[i]);

        // Rule: consonance
        if !is_consonant(ic) {
            violations.push(Violation {
                position: i,
                rule: "dissonance",
                description: format!("Dissonant interval (ic {}) at position {}", ic, i),
            });
        }

        // Rule: voice crossing (counterpoint should be above cantus firmus)
        if i > 0 && absolute_pitch(&counterpoint[i]) < absolute_pitch(&cantus_firmus[i])
            && absolute_pitch(&counterpoint[0]) >= absolute_pitch(&cantus_firmus[0])
        {
            violations.push(Violation {
                position: i,
                rule: "voice_crossing",
                description: format!("Voice crossing at position {}", i),
            });
        }
    }

    // Rule: opening must be perfect consonance
    if n >= 1 {
        let first_ic = interval_class(&cantus_firmus[0], &counterpoint[0]);
        if !is_perfect_consonance(first_ic) {
            violations.push(Violation {
                position: 0,
                rule: "opening",
                description: format!("Opening interval (ic {}) must be a perfect consonance", first_ic),
            });
        }
    }

    // Rule: closing must be perfect consonance
    if n >= 2 {
        let last_ic = interval_class(&cantus_firmus[n - 1], &counterpoint[n - 1]);
        if !is_perfect_consonance(last_ic) {
            violations.push(Violation {
                position: n - 1,
                rule: "closing",
                description: format!("Closing interval (ic {}) must be a perfect consonance", last_ic),
            });
        }
    }

    // Rule: no parallel perfect consonances
    for i in 1..n {
        let prev_ic = interval_class(&cantus_firmus[i - 1], &counterpoint[i - 1]);
        let curr_ic = interval_class(&cantus_firmus[i], &counterpoint[i]);

        if is_perfect_consonance(prev_ic) && prev_ic == curr_ic && prev_ic != 0 {
            // Same perfect interval in succession = parallel perfects
            violations.push(Violation {
                position: i,
                rule: "parallel_perfect",
                description: format!("Parallel perfect consonance (ic {}) at positions {}-{}", curr_ic, i - 1, i),
            });
        }

        // Also catch parallel octaves (both 0 mod 12)
        if prev_ic == 0 && curr_ic == 0 {
            violations.push(Violation {
                position: i,
                rule: "parallel_perfect",
                description: format!("Parallel unisons/octaves at positions {}-{}", i - 1, i),
            });
        }
    }

    CounterpointResult {
        valid: violations.is_empty(),
        violations,
    }
}
```

- [ ] **Step 4: Run tests, verify pass, commit**

```bash
git commit -m "feat: add counterpoint module with first-species rule checking"
```

---


## Verification and exit interpretation

The source acceptance criteria, commands and expected values above retain their historical meaning. This migration checks extraction and byte preservation; it does not rerun or independently accept historical implementation. Historical acceptance is unknown unless an attributed record says otherwise. See `ledger.md`.

## Version history

- 2026-12-08 v1.0 — Faithful historical extraction under the Operator’s migration override.

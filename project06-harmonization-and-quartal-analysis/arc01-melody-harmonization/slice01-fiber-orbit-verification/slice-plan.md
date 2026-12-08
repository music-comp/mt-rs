# Empirical fiber-orbit verification

Status: historical-reconstructed-unverified. Reconstructed on 2026-12-08 from surviving source at `12dc43f2648333edff2a89a9b57052ee8cd56202`. This is a historical planning record, not a new execution assignment.

## Source authority and preserved evidence

- `docs/design/06-final/0007-melody-harmonization-feature-implementation-plan-phases-0-0.5-1.md` → [`historical-primary`](artifacts/originals/docs/design/06-final/0007-melody-harmonization-feature-implementation-plan-phases-0-0.5-1.md); SHA-256 `d7f40ce9595c64c5291ebaf25450db35568e6d03220c12ff216bcbd7b969ab81`.

Original references, source metadata and historical instructions remain unchanged in the original. Extracts below retain the source wording; this wrapper supplies migration context only. No `cc-prompt.md` is fabricated.

## Historical scope and method

Original source: `docs/design/06-final/0007-melody-harmonization-feature-implementation-plan-phases-0-0.5-1.md`.

## Phase 0 — Empirical fiber-orbit verification

### Goal

Confirm or falsify the working hypothesis that **every legal PcChord has exactly two T1 orbits among its OTH-relevant voicings: one quintal (rooted at the {6,7,8} stacking) and one quartal (rooted at the {4,5,6} stacking) — totalling 8 distinct VoicedChords per PcChord modulo octave.**

The hypothesis was developed by working through three specific examples on paper:

- {0, 2, 7, 9} with palindromic interval structure (7,7,7): one quintal-legal stacking + one quartal-legal stacking, in two disjoint cycles. 2 orbits, 8 voicings.
- {0, 1, 6, 9} with non-palindromic (6,7,8): same structure. 2 orbits, 8 voicings.
- {0, 2, 6, 10} with (6,8,8) and chord-scale-symmetric step pattern (2,4,4,2): two distinct quintal-legal stackings *and* two distinct quartal-legal stackings exist, but they pair up into the same two T1 cycles (T1^0 and T1^1 of each cycle are both legal under the respective constraint). 2 orbits, 8 voicings.

The mechanism behind the third case is that T1 advances every voice by one chord-scale step, equivalent to rotating the stacking's "skip pattern" forward by one chord-scale index. When two distinct chord-scale starting indices both produce a legal stacking under the same skip pattern, the cycle contains two legal stackings as adjacent inversions.

We need to confirm this generalizes across all 228 PcChords. If a chord exists where the legal stackings span 3 or 4 disjoint orbits, the candidate enumeration in Phase 1 must change.

### Test location and shape

New integration test file:

```
crates/mt/tests/quintal/test_fiber_orbits.rs
```

Registered in `crates/mt/tests/quintal/mod.rs` (already declared as a submodule of `crates/mt/tests/tests.rs`).

### Algorithm

For each of the 228 PcChords in `quintal::base_space::enumerate_all()`:

1. Brute-force the 24 PC permutations.
2. For each permutation, compute the 3 forward intervals (mod 12) and classify:
   - `Quintal` if all in {6, 7, 8}
   - `Quartal` if all in {4, 5, 6}
   - `Neither` otherwise
3. For each `Quintal` and `Quartal` stacking, build the corresponding `VoicedChord` at a canonical low octave (e.g. start MIDI 12 = C0 for the bottom voice).
4. For each such `VoicedChord`, compute its T1 inversion cycle (4 entries) and store the canonical pitch-class-set fingerprint of each entry.
5. Group the legal stackings by which T1 orbit they belong to (using a `BTreeMap<OrbitFingerprint, Vec<Stacking>>`, where the orbit fingerprint is the sorted set of the 4 cycle members reduced to PC-set + relative-pitch signature).
6. Accumulate per-chord summary: `(num_quintal_orbits, num_quartal_orbits, num_legal_quintal_stackings, num_legal_quartal_stackings)`.

### Acceptance criteria

The test asserts, for every one of the 228 PcChords:

- `num_quintal_orbits == 1`
- `num_quartal_orbits == 1`
- The quintal orbit and the quartal orbit are disjoint (no shared cycle entry modulo octave)
- The total number of distinct VoicedChords across both orbits, modulo octave, equals 8

It also reports (via `eprintln!` so it appears in `cargo test -- --nocapture`) the distribution of `num_legal_quintal_stackings` across chords (we expect this to be 1 or 2 per chord; values higher than 2 would be surprising and worth investigating).

### What if the hypothesis is falsified

If any chord produces 3+ orbits or fewer than 8 total voicings, halt and discuss before continuing. The candidate-enumeration design in Phase 1 assumes exactly 2 orbits per chord; a different result reshapes that step. Specifically:

- More than 2 orbits → the harmonize candidate pool grows, and we need to decide which orbits are "OTH-relevant" (the ones with at least one legal stacking) versus "fiber-but-non-OTH" (e.g. close-position cycles that aren't anyone's idea of a quintal/quartal voicing).
- Fewer than 8 voicings → some chord has a degenerate fiber where quintal and quartal voicings coincide at some inversion. Investigate before proceeding.

### Test-design notes

- This is a pure-computation test, no I/O, no fixtures. Should run in well under a second.
- Use `BaseSpace::new()` (cached internally, but instantiate once for the test).
- Re-use the existing `PERMUTATIONS_4` constant from `quintal::types` if exposed; otherwise duplicate locally with a comment pointing at the original.
- Do not depend on the Phase 0.5 API additions — Phase 0 must be runnable against the current codebase.

### Deliverable

A single test file plus a one-line update to the test module declaration. Commit with a message referencing `[6,8]` framework documentation: e.g. `test(quintal): verify exactly two T1 orbits per PcChord (1 quintal + 1 quartal)`.

---


## Verification and exit interpretation

The source acceptance criteria, commands and expected values above retain their historical meaning. This migration checks extraction and byte preservation; it does not rerun or independently accept historical implementation. Historical acceptance is unknown unless an attributed record says otherwise. See `ledger.md`.

## Version history

- 2026-12-08 v1.0 — Faithful historical extraction under the Operator’s migration override.

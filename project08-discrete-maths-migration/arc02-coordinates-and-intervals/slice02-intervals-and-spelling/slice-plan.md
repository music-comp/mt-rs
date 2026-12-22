# Arc02 · slice02 · Intervals and directed spelling

[Arc](../arc-plan.md) · [Ledger](ledger.md) · [Assignment](cc-prompt.md)

Adopt the accepted provider in crates/mt/src/{note,interval,scale,chord,figured_bass,counterpoint} and targeted tests. Repin both references in docs/discrete-maths-development.md. No API, manifest, lock, feature, notation, ranking or wire changes. Extend the existing private note adapter with a crate-only pitch-class translation and a checked canonical forward distance as needed. Expressions converting the result to a byte must rely on evident period bounds. Use forward_distance for seven-letter distance, Interval::between and Chord::identify, preserving forward_gap in the ordered parser. For spelled chord tones use only residues 0,1,11 for natural, sharp, flat and preserve the canonical fallback for all others. Avoid reimplementing signed wrap. Preserve the suspended letter offsets and chord order.

Use signed translation in Pitch transpositions and contextual methods, relative key offsets (+3, -2, -4, -5, -7, -11 including minor, pentatonic and blues policies), ascending and descending scale steps, chord roots with cumulative offsets, and interval sound targets. A negative interval uses a widened displacement. Preserve exact zero spelling and canonical choices, compound simple semantics, Interval::invert's raw 12 exception, direction preferences and typed errors. Delegate plain unsigned reductions to std where already sufficient. Reuse shared helpers, including the spelling solver. Do not change the degree, quality, pattern or symbol tables.

The foundational sweep found two seven-position decompositions in figured_bass/mod.rs (realize and key_letter_defaults) and the ordered nonnegative staff_steps in counterpoint/mod.rs::interval_family. Adopt translate_with_carry for staff steps without changing octave bias, accidental validation order or signed interval checks. Use the already-proven Scale::absolute_intervals or sequence::exclusive_prefix_sums for the figured-bass degree prefixes where appropriate. Use local musical conversions for the proven domain. Keep harmony, set actions, OTH and harmonizer edits for their own scopes.

Provider 26ec9b1324bb46d7b75e04ee8e090bcf60278e9c and mt-rs 8b7b964e8ba09a7ee45ac9ef474e0fd59b047068. Counterpart at `/Users/oubiwann/lab/music-comp/discrete-maths/.worktrees/planning/project01-extract-general-maths/arc02-coordinates-and-intervals/slice04-intervals-and-spelling`. Project08 owns the adopter patch.

Add meaningful independent regression cases. Cover raw 0 through 255 inversion (0,7,12,24,255 → 0,5,12,0,9), both directions, 49 letter pairs and chromatic pairs, modal offsets and preference, scales, chords including duplicates and extension spellings. Exercise staff seams and error precedence. Run the existing affected module suites with locked Cargo and the exact patch. Check current outputs against the prior public implementations, historical inversion at 20c9f2a and its correction 1923fcf. Sophie additionally compares 9,569 public rows and handles the full matrix and staging.

Sophie owns application and the Git indexes. CC returns a proposed report. CDC verifies every row independently and writes a retrospective. Record scope findings and resolutions before dependent work. Keep necessary reusable proof under artifacts/ in the owning slice.

## Assignment history

2026-12-22 · Sophie prepared the initial handoff for dispatch with the planning revisions. Preserve this prompt. Issue numbered refinements only on findings.

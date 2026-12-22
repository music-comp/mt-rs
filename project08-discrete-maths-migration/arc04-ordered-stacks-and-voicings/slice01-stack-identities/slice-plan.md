# Project08 · Arc04 · Ordered stacks and voicings · slice01-stack-identities · Stack identity, duals and alterations

[Arc](../arc-plan.md) · [Ledger](ledger.md) · [First assignment](cc-prompt.md)

Provider `e715c3c16e17875d72904c168fbb3c36b88381e6` at /Users/oubiwann/lab/music-comp/discrete-maths/.worktrees/release-0.1.x, adopter `43427eb8720aacc491efc015d650556912f4954f` at /Users/oubiwann/lab/music-comp/mt-rs/.worktrees/release-0.8.x. Target mt-rs. Work only on quintal/stack, orbit and duality, quartal/constructors and interval, oth/mod, direct tests and the provider pin with its guide. Use the plan and ledger of this assignment at the exact planning commit communicated by Sophie. The Arc04 authority, source branches, ownership and staging boundaries in the paired arc plans apply.

## Adopt ordered pitch-class stacks and notation

One mt-rs patch only, after provider acceptance. Change the full SHA in .github/actions/discrete-maths/action.yml and both instances in docs/discrete-maths-development.md together. No dependency declaration, lock, version, public signature, spelling, error or wire changes. Work in crates/mt/src and focused tests under crates/mt/tests.

1. quintal/stack.rs must preserve the validation order of PcStack::new and from_intervals. Validate the root and each raw step in its original family before the provider walk. Keep duplicates distinct from out-of-range errors. Replace repeated modular differences with the accepted directed distance, use slice reversal for dual and keep its family switch. Replace the production table of 24 permutations with traversal::index_permutations::<4>(). Use the sorted PcChord basis, first valid candidate and stop. Do not collect on the legality hot path. Retain independent quartal selection and selected-quintal reversal. On [0,1,6,7] these produce [1,7,0,6] and [7,1,6,0] respectively.
2. quartal/constructors.rs from_stacked_fourths should reuse the validated ordered projection, retain root, count, step and duplicate precedence and exact QuartalError variants. Preserve public preconditions. Route quintal/orbit.rs representative projection through the same ordered mechanism where valid. Inspect all remaining callers. Avoid a second recipe accumulator.
3. quartal/interval.rs complement uses the accepted directed translation or distance with full byte normalization. A raw step of 255 must give 9. Use slice reversal and the shared operation for both structures. quintal/duality.rs raw reversal preserves arbitrary bytes without complement. Preserve both public tuple types and wrapper reexports.
4. For oth/mod.rs ascii and FromStr, use integrate from zero over deviations and differences from zero over signed member displacements, respectively. Keep parser policy, allowed accidentals, input errors, bass and raw step validation. Do not erase interior zero changes or reinterpret the root as an alteration. Test legal stacks with displacements outside ±1. Physical voicing and fibre changes land in the next assignment.
5. Compare all 12 × 27 recipes per family, 252 valid generators each over the same 228 sets. Confirm 204 single and 24 double generators per family, 13 independent-selection differences, 495 quartet classifications, all 2,016 name/bass combinations and 5,472 distinct set/order inputs. Preserve 1,824 recognised orders, lexical ties, altered names, canonical and noncanonical Serde validation, malformed steps and the distinct reverse operation. Use tractable independent oracles with unit/integration tests. Sophie runs the full external comparisons. Run affected tests, fmt, Clippy, locked metadata and the pin check on exact exports. State all migrated or retained sites and existing test witnesses.

## Assignment history

- v1.0 · 2026-12-22. Initial assignment cc-prompt.md for the exact source pair above. CC supplies a proposed result and CDC reviews it independently.

- v1.1 · 2026-12-22. [Accepted locally](closing-report.md) at e715c3c and 4a79cdc after [independent review](cdc-verification.md).

# CC · Arc03 slice 01 proposed completion

Source frozen for independent review. Exclude this report from the source candidate.

## Files

- README.md
- crates/mt/src/oth/mod.rs
- crates/mt/src/oth/voicing_space.rs
- crates/mt/tests/voicing_space.rs
- crates/mt/examples/voicing_space.rs

## Design

The selected quintal root and its quartal dual use the existing root constructors.
A provider projection identifies each chord and family, with a checked first section
for the roots. A cyclic action and torsor give relative successor coordinates.
Native quartal rank counts predecessors and is converted explicitly.
Only common octave translation is removed from a full ordered tuple.
Signed realization and MIDI placement retain the requested bass. RegisteredScale
moves preserve the full signed displacement and octave carry. Supplied stacks
retain their identity in VoicingOrigin even when they occupy another selected rank.

## Evidence

Focused tests pass on stable and 1.91.0. They cover 228 chords, 456 fibres,
1,824 states, 7,296 relative moves, all 252 legal traversals of each kind,
and the 13 independent quartal selection differences. Their successor-rank
histogram is 0, 2, 9, 2. The tests compare against an independent adjacent
semitone walk and cover octave shifts, mismatched fibres and bounds.

The focused rustdoc example and packaged example pass on both compilers.
Clippy with warnings denied passes on both compilers. Stable cargo fmt
--all -- --check passes. The final example change was checked by the
1.91.0 Clippy run and both example runs.

## Decisions

Finite displacement is always a successor count modulo four. The example
shows the changed zero and the distinction between placing the opening
at its original bass and moving three signed degrees from the new zero.
The independent quartal selection is kept as an explicit stack origin.
No dependency, CLI, Git or remote changes were made.

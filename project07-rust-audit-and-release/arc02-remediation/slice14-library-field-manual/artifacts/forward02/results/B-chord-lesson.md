# B — One chord, several representations

Use `notebook/src/bin/b.rs` with the independent manifest/lock in `notebook`. The successful complete output is `B-output.txt`. No optional library features are enabled.

```sh
cd /private/tmp/mt-rs-slice14-forward-02/results/notebook
RUSTUP_TOOLCHAIN=1.100.1 CARGO_TARGET_DIR=/private/tmp/mt-rs-slice14-forward-02-target cargo run --offline --locked --manifest-path /private/tmp/mt-rs-slice14-forward-02/results/notebook/Cargo.toml --bin b
```

## Start with four cards labelled C, G, D and A

Arrange the same cards in several useful ways:

| Representation | Actual value | What it retains |
| --- | --- | --- |
| Unordered `PcChord` | `[0,2,7,9]` | Four distinct sorted PCs |
| Chosen quintal `PcStack` | `[0,7,2,9]`, steps `[7,7,7]` | Named ordered walk C–G–D–A |
| Dual fourth reading | `[9,2,7,0]`, steps `[5,5,5]` | A–D–G–C, same set |
| C3 fifth realization | `[48,55,62,69]` | Ascending physical MIDI voices |
| A3 fourth realization | `[57,62,67,72]` | An explicitly chosen ascending fourth realization |
| Reverse physical traversal of the fifth realization | `[69,62,55,48]`, gaps `[-7,-7,-7]` | Descending performance of those same pitches |

Reversing physical pitches does not produce ascending fourths. Modular duality reverses a selected PC walk and complements reversed intervals: `(a,b,c)` becomes `(12-c,12-b,12-a)`. The fourth realization above chooses octave lifts explicitly. Root factory octave 3 is scientific octave 3: C3 is MIDI 48.

Now begin a different stack on C using fourths `[5,5,5]`. Its ordered PCs are `[0,5,10,3]` (C–F–Bb–Eb), with set `[0,3,5,10]`. Starting with C and swapping fifths for fourths changes the set; dualizing the original selected fifth walk starts on A.

Include altered steps so the class is not mistaken for only perfect fifths: a quintal recipe `[6,7,8]` from C returns `[0,6,1,9]` (C–F#–C#–A). Its dual `[9,1,6,0]` has fourth-family steps `[4,5,6]`. These are semitone families (quintal 6–8, quartal 4–6), not a guarantee of written interval-letter quality.

## Selection is an additional choice

For set `[0,1,6,7]`, the actual selections are:

| Policy | Walk |
| --- | --- |
| Canonical fifth selection | `[0,6,1,7]` (C–F#–C#–G) |
| Independently canonical fourth selection | `[1,7,0,6]` (C#–G–C–F#) |
| Convert the selected fifth to fourths | `[7,1,6,0]` (G–C#–F#–C) |

Canonical fourth selection and selected-fifth conversion both preserve the set, but choose different walks. A `quartal` import re-exports the same shared `PcChord` type; its method semantics do not change with the import. Keep a `PcStack` when a particular traversal matters.

## Four successor steps through the cyclic scale

The root's sorted chord scale has PCs `[0,2,7,9]` and cyclic gaps `[2,5,2,3]`, including the last A→C gap. Each `t1` moves every voice to its next scale member. The actual physical results are:

| Step | Physical tuple | Per-voice increment from previous tuple | L1 edge cost |
| --- | --- | --- | --- |
| 0 | `[48,55,62,69]` | — | — |
| 1 | `[50,57,67,72]` | `[2,2,5,3]` | 12 |
| 2 | `[55,60,69,74]` | `[5,3,2,2]` | 12 |
| 3 | `[57,62,72,79]` | `[2,2,3,5]` | 12 |
| 4 | `[60,67,74,81]` | `[3,5,2,2]` | 12 |

After all four steps every voice has risen twelve semitones. One step has total movement twelve distributed among four voices. All five tuples project to the same PC set: graph distance from the original node is 0 despite the physical movement. The fourth forward edge costs 12; the distance from step 3 directly back to the original root is 36, a different comparison.

Graph distance counts shortest unweighted edges between legal OTH sets. An edge retains three PCs and moves the differing PC by one modulo-12 semitone. The run also shows `[0,2,7,8]` one graph edge from `[0,2,7,9]`. That count supplies no register or instrument assignment.

Physical L1 adds absolute semitone changes of the ascending voice positions. Minimum assignment on these ascending four-voice carriers agrees with positional L1; the run observes 12 for root→first successor. Generic `minimal_movement` accepts symbolic Notes in arbitrary original order and can reassign destination voices. Its teaching example starts `[G4,C4,E4]`, ends with input order `[F4,A4,C4]`, and returns G4→A4 `+2`, C4→C4 `0`, E4→F4 `+1`, total distance 3, in original source order. It does not enforce instrument identity or counterpoint rules.

## Set class is another abstraction

For the original set the run returns normal order `[7,9,0,2]`, prime form `[0,2,5,7]`, interval vector `[0,2,1,0,3,0]`, and Forte `4-23`. The vector counts six unordered pairs by interval classes 1–6; it does not list adjacent fifth-stack steps. Prime form forgets transposition/inversion identity and cannot recover root, spelling, walk or register. The normal-order deeper tie rule belongs to this implementation; consult guide 08 before treating another source's convention as interchangeable.

## Finite boundary and reproducibility

Taking a predecessor of the low physical root `[0,7,14,21]` fails `MidiPitchOutOfRange { voice:0, pitch:-3 }`. This is a finite physical boundary, not the absence of its abstract PC set. A raw recipe step 19 fails `IllegalStep { kind:Quintal, index:0, semitones:19 }`; it is not silently reduced to 7.

Two initial compile failures are retained. I first tried to import `pc_chord_step_sequence` through the public root, then through the private `modes` module. Current `quintal/mod.rs` does not publicly export that helper. The final consumer uses public `chord_scale(...).steps()` for the requested cyclic scale instead. Neither the product nor its exports were changed.

Guides used: representations, sets/stacks (05), physical geometry (06, relevant example), modes (07, cyclic-gap explanation) and set class (08), plus generic assignment (09). Source checked: quintal module exports, stack, base-space and distance definitions, modes owner, and voice-leading public definitions. Guide-linked tests are maintenance navigation; no full source test suite is claimed.

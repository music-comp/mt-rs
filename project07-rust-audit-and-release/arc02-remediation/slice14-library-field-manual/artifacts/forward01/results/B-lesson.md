# B — One chord in several representations

Run `consumer/src/bin/b_representations.rs`. Ask learners first which information they wish to preserve: membership, named traversal, written spelling, physical register or motion. These values are related but not interchangeable.

## Start with C–G–D–A

| View | Observed value | Meaning |
| --- | --- | --- |
| PcChord | `[0,2,7,9]` | Sorted four-distinct-PC membership; original order/root lost |
| Chosen quintal PcStack | `[0,7,2,9]`, steps `[7,7,7]` | C–G–D–A selected upward modular walk |
| Its paired quartal dual | `[9,2,7,0]`, steps `[5,5,5]` | A–D–G–C, same PC set |
| Registered fifths | `[48,55,62,69]` | C3–G3–D4–A4 |
| Registered paired fourths | `[57,62,67,72]` | A3–D4–G4–C5 |
| Reverse physical traversal | `[69,62,55,48]`, gaps `[-7,-7,-7]` | Same physical notes visited downward |
| Cyclic scale | PCs `[0,2,7,9]`, gaps `[2,5,2,3]` | Sorted scalar neighbors, including octave wrap |

Duality reverses a selected PC walk and complements the reversed modular steps. Reversing physical notes retains their actual register and produces negative gaps. To play the dual upward requires an explicit octave lift/voicing choice; it is not obtained by calling a descending array “ascending fourths”. Public root constructors use scientific octaves: 3 means a bottom in MIDI's 48–59 block; 4 means 60–71.

A C-rooted fourth stack is `[0,5,10,3]` (C–F–Bb–Eb), with set `[0,3,5,10]`, which differs from the original set. A shared root name does not imply shared content.

An altered quintal recipe `[6,7,8]` from C yields `[0,6,1,9]`; its dual is `[9,1,6,0]` with steps `[4,5,6]`. This shows the actual quintal family 6–8 and quartal family 4–6, beyond entirely perfect stacks. These are semitone families rather than letter-aware interval qualities.

## Selection policy matters

For witness set `[0,1,6,7]`, the program obtains:

- Canonical fifth selection `[0,6,1,7]`.
- Independently canonical fourth selection `[1,7,0,6]`.
- Fourth dual of that selected fifth `[7,1,6,0]`.

Both canonical selectors choose their own lexical minimum among legal walks. Conversion preserves the already selected fifth traversal before reversing it. Projecting a chosen walk to a set discards its root/order; retain PcStack if that information matters. The shared PcChord type's behavior does not change when imported through `quartal`.

## Four successor steps

`t1` moves every voice to its next pitch class in the periodic four-PC scale and sorts the resulting physical tuple. From the fifth realization:

| Step | Ascending MIDI | Movement from prior step | Graph distance from original set |
| --- | --- | ---: | ---: |
| U0 | `[48,55,62,69]` | — | 0 |
| U1 | `[50,57,67,72]` | 12 | 0 |
| U2 | `[55,60,69,74]` | 12 | 0 |
| U3 | `[57,62,72,79]` | 12 | 0 |
| U4 | `[60,67,74,81]` | 12 | 0 |

Four steps raise every original voice by twelve semitones; a single step does not. The convenience inversion cycle contains U0–U3, not U4. Returning U3 directly to U0 costs 36, whereas continuing U3→U4 costs 12. All these tuples project to the same set, hence zero graph distance.

## Set class and distances

The set-class result is normal order `[7,9,0,2]`, prime form `[0,2,5,7]`, interval vector `[0,2,1,0,3,0]`, Forte `4-23`. The vector counts unordered pairs at interval classes 1–6 and sums to six; it does not count stack steps. Normal order compacts the original PCs under this implementation's left-to-right complete-offset tie rule; prime form additionally removes transposition/inversion identity. Neither reconstructs register, spelling or the chosen fifth walk.

Graph distance counts legal atomic one-semitone PC-set edges, with modulo-12 wrap, over BaseSpace. There is no register or instrumental voice assignment. The graph distance from `[0,2,7,9]` to `[0,2,6,8]` is 2; their selected C3 roots also happen to have physical L1 2. That coincidence does not identify the metrics. The cyclic movement above is a stronger counterexample: physical movement 12 at graph distance zero.

Physical L1 sums the differences of corresponding ascending MIDI ranks. On valid VoicedChords this equals the minimum assignment metric, as shown at each step. Generic `minimal_movement` supports arbitrary Note slices and reports in original source order. The program's G4/C4/E4→F4/A4/C4 example pairs G4→A4 (+2), C4→C4 (0), E4→F4 (+1), total 3. Prescribed instruments or counterpoint restrictions need an additional model; a cheapest assignment can change destination identity.

## Finite boundary

`t_minus1([0,7,14,21])` fails with `MidiPitchOutOfRange { voice:0, pitch:-3 }`. There is no clamping, wrap, rescue octave or partial tuple. Raw recipe step 19 fails `IllegalStep { kind:Quintal, index:0, semitones:19 }`; it is not normalized to 7.

Sources used: sets/stacks, geometry, modes introduction, set-class and assignment guides; actual `quintal/fiber.rs`, `quintal/distance.rs`, module exports; complete raw B output.

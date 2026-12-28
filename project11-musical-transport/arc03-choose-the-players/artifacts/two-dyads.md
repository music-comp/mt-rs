# Two dyads and the gap between them

28 December 2026 · Arc03 research note · [Executable check](population.rs) · [Results](population.txt) · [Listening study](README.md)

## A way to play every selected voicing

Repeat the four pitch classes of an OTH chord upwards. Start counting at the bass, using zero. For the collection C D G A, starting on C3 gives this line.

| Index | 0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 |
|---|---|---|---|---|---|---|---|---|
| Sound | C3 | D3 | G3 | A3 | C4 | D4 | G4 | A4 |
| Quintal | C3 | | G3 | | | D4 | | A4 |
| Quartal | C3 | | G3 | A3 | | D4 | | |

For **every one of the 228 legal pitch sets**, and any bass in that set, the selected quintal family uses indices **0, 2, 5, 7**. The quartal family uses **0, 2, 3, 5**. The successive gaps in degrees are 2–3–2 and 2–1–2. Each outer pair spans two degrees. The middle gap distinguishes the families.

Hold the lower pair. Move each upper player down two degrees of this four-note collection. Both players move down, the two upper pitch classes exchange places and the sum of the four pitches falls by exactly twelve semitones. The sounding intervals of the individual players can differ. In the example D4 descends five semitones to A3 and A4 descends seven to D4. This is the comparison between bars 1 and 8 of [Call This Zero](README.md).

## Why the same two patterns always work

Use the current mt-rs four-note, twelve-tone definition. Give a legal quintal stack upward gaps a, b, c in {6, 7, 8}. Measure from its bottom pitch, temporarily 0. All four pitch classes are distinct. Consequently a + b and b + c exceed 12. Equality would repeat a pitch class. The total S = a + b + c is strictly below 24 for the same reason.

The four residues above the bass fall in this order.

```text
0 < a + b − 12 < a < S − 12 < 12
```

The second stack member is therefore at index 2, the third is index 1 plus one period of four degrees, and the fourth is index 3 plus one period. That is **0, 2, 5, 7**.

For the reversed dual the upward gaps are d = 12 − c, e = 12 − b, f = 12 − a. The total T = 36 − S exceeds 12. Both d + e and e + f are below 12. Thus

```text
0 < T − 12 < d < d + e < 12
```

Its indices are **0, 2, 3, 5**. Every legal quartal stack reverses to a legal quintal stack, so the argument includes independently selected quartal roots.

Write the increasing registered members as pᵢ, with pᵢ₊₄ = pᵢ + 12. A scalar successor increments all four indices and a predecessor decrements them. Neither changes the gaps. Four steps in either direction enumerate all four bass classes and return to the same finite state one octave away. This proves both necessity and sufficiency for either selected family, including altered stacks and rotations. Native quartal rank counts predecessors. A common successor coordinate for quartal rank k is −k modulo four.

## The dyadic reading

Reduce the indices modulo four. The quintal order becomes [0, 2, 1, 3] and the quartal order becomes [0, 2, 3, 1]. In both, the lower pair takes the even ranks above the bass and the upper pair takes the odd ranks. These are the same opposite-rank pairs that mt-rs already uses to build the formal edges of `DyadSpace`.

One scalar successor adds one to every index, exchanging the two dyads between lower and upper players. A family switch at the same bass preserves which pair is below and which is above. An origin change can leave every sounding note alone. These are three musically different operations.

The [dyad client](pairs.rs) verified the existing graph edge and the one-step exchange on all 1,824 states, then checked both directions of the fixed-bass operation at each of the 912 chord and bass combinations. See the [recorded result](pairs.txt).

## Three consequences

**1. A different legal root is a change of origin within a family.** For a fixed family and bass there is exactly one pattern. Two legal roots on the same pitch set must therefore give members of the same four-state family, regardless of which traversal is selected first. Testing all 12⁴ entered tuples per family yielded 252 legal stacks per family. Of the 228 pitch sets, 204 have one legal root and 24 have two, in each family. Choosing the least quartal traversal independently disagrees with taking the dual of the least quintal traversal in 13 cases. Their successor ranks relative to that dual are 1 in two cases, 2 in nine and 3 in two. This distinction belongs in the musical description even though the finite family is unchanged.

**2. Holding the bass fixes the lower dyad.** For a fixed bass pᵢ the upper pair changes from (pᵢ₊₅, pᵢ₊₇) to (pᵢ₊₃, pᵢ₊₅). In actual pitch coordinates the operation takes [w, x, y, z] to [w, x, z − 12, y]. This is an involution on the two families if the reverse direction uses [w, x, u, v] ↦ [w, x, v, u + 12]. Changing families at fixed bass is different from reversing the selected root stack to choose the dual root, which generally changes the bass. Lowering just one player and sorting would also conceal an exchange of player assignments.

**3. The quartal family has exactly two more placements in a contiguous register.** Suppose the closed register window contains N pitches of the four-class collection. Each possible starting index determines exactly one placement per family if the top fits. The counts are max(0, N − 7) and max(0, N − 5). For N ≥ 7 the difference is exactly two. This statement assumes one shared window, no extra instrument restrictions and ascending sounding pitches. A smaller window can change the difference.

| N in MIDI 0–127 | Pitch sets | Quintal per set | Quartal per set |
|---|---:|---:|---:|
| 42 | 93 | 35 | 37 |
| 43 | 118 | 36 | 38 |
| 44 | 17 | 37 | 39 |
| **Total placements** | **228** | **8,132** | **8,588** |

## Evidence and limits

The [Rust client](population.rs) first constructs expected states using pre-Arc03 public APIs. It then compares both projections on **all 10,668,000 strictly ascending four-key MIDI tuples**. Exactly 2,944,777 use a legal four-class set. Only 16,720 belong to the selected families. All 1,824 finite shapes appear, and the two families are disjoint. The client separately enumerates the degree patterns from a sorted list of available pitches, verifies each count and checks every one of the 8,132 fixed-bass exchanges. The [two compiler runs](replay.md) use actual extracted packages.

The pattern proof uses pitch order and register. It makes no claim about perceived harmonic function. It applies to the current gap sets, cardinality and octave convention. Other OTH extensions would need their own argument.

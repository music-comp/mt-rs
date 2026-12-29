# When a chord comes home on another bass

[Play Home on D](README.md) · [All-root check](census.rs) · [Results](census.txt) · [Arc04’s six-step argument](../../arc04-take-two-routes/artifacts/six-steps.md)

Give a quartet C3 G3 D4 A4. Ask just one player at a time to move by one semitone into a vacant pitch class. Twelve rising moves can bring back exactly C, D, G and A, this time sounding D3 A3 G4 C5. The initial pitches are back as a set of classes. The bass player has moved up a whole tone and the clarinet up a fourth.

A closed progression gives a rule for rearranging the four possible voicings in each family. Compose such progressions, reverse them or stand still. The permutations obtained form the **holonomy group** at that opening chord. This study distinguishes a return of the pitch-class set, a return of the selected finite state and a return of the exact four pitches.

## What the players can predict

Count an ascending common-tone move as +1 and a descending move as −1, including B to C and C to B across octaves. For a walk P write S(P) for the total. Every selected voicing contains one representative of each pitch class. The voice which changes on any edge must carry the unique departing class to the unique entering one. Thus the sign depends on the directed edge alone.

For a closed walk the sum of the four registered pitches is unchanged modulo twelve. Consequently

```text
w(P) = S(P) / 12
```

is an integer. By the [two degree patterns](../../arc03-choose-the-players/artifacts/two-dyads.md), every registered voicing of one selected family is a signed scalar shift of any other above the same chord. One scalar successor takes the four players collectively across each of the four gaps of the repeating collection exactly once. Their sum rises by twelve semitones. The actual return is therefore **exactly w(P) scalar steps**, in either family. This conclusion uses the existing OTH membership and common-tone rule.

For the opening in this study, one step gives the semitone vector [2, 2, 5, 3]. Those four numbers change with the chord, family and starting voicing. Their sum does not.

## Two families, one rotation

Label each family by its successive ascending positions. If r is the label of a state, a closed walk sends r to r + w(P) modulo four. The **same** integer acts on both families. It cannot rotate one independently of the other. Quartal native numbers count predecessors, so in native notation an ascending step subtracts one from the quartal rank.

| Signed scalar steps | Quintal native rank from 0 | Quartal native rank from 0 | Sounding quintal return from C3 G3 D4 A4 |
|---:|---:|---:|---|
| 0 | 0 | 0 | C3 G3 D4 A4 |
| 1 | 1 | 3 | D3 A3 G4 C5 |
| 2 | 2 | 2 | G3 C4 A4 D5 |
| 3 | 3 | 1 | A3 D4 C5 G5 |
| 4 | 0 | 0 | C4 G4 D5 A5 |

A loop of signed sum +12 exists, as the [score](notes.txt) shows. Repetition and reversal supply every integer. The catalogue graph is connected. To obtain a one-step loop at another chord, follow a route to the opening, play the loop and retrace that route. The outward and inward contributions cancel. Thus the finite common-tone group is the diagonal cyclic group **C₄** at every chord. Under fixed-index transport every edge preserves the local rank. Its finite return group contains only the identity. Its registered behaviour uses the explicitly chosen normalized-bass policy.

### Why a finite identity can still move every player

On an ideal keyboard extending indefinitely in both directions, the common-tone return transformations form a copy of the additive integers. Reducing w modulo four forgets the common octave. The kernel consists of the multiples of four, each block of four adding one octave to every part. The resulting sequence of groups is exact.

```text
0 → 4ℤ → ℤ → ℤ/4ℤ → 0
```

The middle group describes the *actions on registered voicings*. Many different walks give the same action. Neither the set of walks nor the finite collection of MIDI keys is this group. The Rust client checks signed arithmetic and can enforce bounds at every intermediate stop. A mathematically valid inverse can run out of playable range.

## What changes when labels or trees change?

Call a local old-to-new labelling g. To move a label along an edge, undo the source labelling, apply the original map, then apply the target labelling. Intermediate changes cancel on a loop. Only the starting chord’s relabelling survives, giving g P g⁻¹ there. Tree frames use this freedom to make the maps on tree edges identity in their local coordinates. Players still execute the same physical moves.

For an ascending rotation P = [1, 2, 3, 0] and g = [1, 2, 0, 3], write each permutation as its images of 0, 1, 2, 3. Then g P g⁻¹ = [3, 2, 0, 1], while g⁻¹ P g = [1, 3, 0, 2]. This three-cycle makes a reversed convention visible. Relabelling by a rotation alone would conceal the mistake.

A spanning tree uses 227 of the 600 edges. Each of the other 373 gives a fundamental walk from the root by following the tree to one endpoint, crossing the edge and returning along the tree. The resulting generators depend on the tree. The group they generate is independent of that choice.

## The census

The [mt-only Rust client](census.rs) chose each of the 228 chords in turn as the root of the provider’s breadth-first construction. It verified every group element, every fundamental walk on all eight states and the actual registered endpoint for both rules. Across 85,044 walks that is 680,352 state checks per rule. The [counts](census.txt) are for this particular enumeration and tie-breaking order.

- There were 227 distinct undirected tree edge sets. The choices {0,1,4,6} and {0,1,4,7} produced the same one. A change of root alone is insufficient evidence of a different tree.
- Each basis included between 42 and 61 walks that changed the selected state. In total 11,697 walks moved one scalar degree and 73,347 returned exactly. Reversal exchanges the signs. The orientations chosen for the non-tree edges have no perceptual significance.
- At C–D–G–A the 373 walks split into 56 ascending, two descending and 315 exact returns. The study uses one rising and one falling walk with disjoint interiors.
- In these bases every walk had at most 16 edges. Its signed sum is a multiple of twelve, so only −12, 0 and +12 occur. Longer closed walks can realise all other integer returns.

The analysis concerns these legal stacks and these motion rules. It makes no prediction about a listener’s sense of arrival or resolution.

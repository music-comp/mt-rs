# Why six steps each way suffice

[Play the study](README.md) · [Rust client](listen.rs) · [Results](notes.txt) · [Arc03’s two degree patterns](../../arc03-choose-the-players/artifacts/two-dyads.md)

Can two equally long routes from the same four sounding notes reach the same chord with different players on the bass? With the common-tone rule, **six moves per route is the earliest this can happen**. This is a minimum over possible examples. Some pairs of chords require longer routes or admit no such pair at a specified length.

## Count the four players together

Let H be the sum of the four registered pitches in semitones, using the same origin for all four. Each common-tone edge moves one player up or down a semitone. Consequently a path of length n changes H by an integer between −n and n. For two paths from the same starting tuple the difference between final sums has absolute value at most the sum of their lengths.

At the common destination, both arrivals belong to the same selected family. By Arc03, every registered voicing in that family is a scalar shift of any other, allowing signed steps and whole octaves. In particular, all four pitch classes occur once in each voicing.

Now send each player up one step of the destination’s four-class scale. Collectively the players traverse every gap in one octave exactly once, so H increases by **12**. Moving down one step decreases H by 12. Thus the exact number of scalar steps from the second arrival to the first is

```text
k = (H(first) − H(second)) / 12.
```

Keep the sign and the entire integer. In a quartal family the positive direction still means ascending scalar steps. Native quartal rank counts in the other direction. Fixed-index transport follows a different motion rule and does not give the one-semitone bound.

## What equality sounds like

For two different arrivals, |k| ≥ 1. If both paths have length n, then 2n ≥ 12. At equality one path has to rise at every step and the other has to fall at every step. The *Four Returns* midpoint gives an actual instance. All pitches below are at concert pitch.

| Stage | Bassoon | Viola | Clarinet | Flute | H |
|---|---|---|---|---|---:|
| Opening | C3 | G3 | D4 | A4 | 234 |
| Six rising edges | C3 | A♭3 | F4 | B4 | 240 |
| Six falling edges | B2 | F3 | C4 | A♭4 | 228 |
| Change from lower to higher | +1 | +3 | +5 | +3 | +12 |

Both arrivals have the same four pitch classes. Each player ascends **one degree** when passing from the lower voicing to the higher. The bassoon only needs a semitone. The clarinet needs a fourth. Together the four players supply the octave.

There is a useful stronger constraint. On common-tone paths with the same start and destination family, the same count of rising and falling steps gives exactly the same registered arrival, whatever the order of the moves. This says nothing about which intermediate chords are legal or comfortable. The proof assumes a fixed initial registered tuple, no extra in-fibre steps or resets, a single selected family and unrestricted comparison of the actual arrivals. A performance bound may rule out a path.

## Reproducible checks

The [client](listen.rs) checked one scalar successor above each of the 1,824 selected states. It verified both six-edge routes for all eight starting states over C–D–G–A using actual public connections. In every case it compared the computed destination map and its inverse to the separately calculated scalar step. The [slice review](../slice01-harmonic-connection/cdc-verification.md) supplies the all-edge checks. No search routine, preferred fingering or listening judgement enters the lower-bound argument.

## The bass and the B–C boundary

Why do we need a different octave correction for different voicings of one edge? Write a sounding tuple as its normalized representative plus an integer number of octaves. Arc03 normalizes the bass into 0 through 11. So the integer changes precisely when the moving player is the bass **and** crosses between B and C.

The first example is right in the second phrase. At bar 13 the bassoon takes C3 to B2. Its physical motion is −1. The normalized bass moves from 0 to 11, so the octave coordinate has to fall by one. A voicing of the same edge with C in an upper part needs no such correction.

Transposing every legal chord by a semitone preserves adjacency, directing an upward edge to another upward edge. Each of the twelve adjacent pitch-class pairs therefore has 600 / 12 = 50 upward edges, and 50 in reverse. Exactly 100 of the 1,200 directed edges cross this boundary. For any such edge there is one state per family with the moving pitch in the bass. Two states need the octave change and six do not. The reverse journey uses the new state to undo the correction.

The [Rust check](seam.rs) on all 9,600 cases per rule found **100 positive, 100 negative and 9,400 zero** common-tone corrections. Under the explicit normalized-bass policy, all 9,600 fixed-index corrections are zero. That policy preserves the octave coordinate even when the bass pitch changes. The [counts](seam.txt) concern this choice of representative. Moving the boundary changes where these corrections occur.

## Why Four Returns counted 290 edges

The [original DM-08 calculation](https://github.com/music-comp/discrete-maths/blob/planning/project01-extract-general-maths/backlog.md#dm-08--carry-an-integer-displacement-along-a-finite-connection) chose a sounding seed in each family and its next three ascending scalar shifts. Arc03 places the bass of each representative in 0 through 11. These choices put the octave boundary at different ranks.

Suppose the old source representative is bₓ octaves higher than the normalized one and the matched old destination is bᵧ octaves higher. The same edge has offset c + bₓ − bᵧ in the old convention when its normalized offset is c. Evaluate bᵧ at the **arriving** rank.

On {0,1,4,7} → {0,1,4,8}, the four quintal successor ranks arrive at [1,2,3,0]. The old offsets are [0,0,0,1]. The bass-normalized offsets are all zero. The chord change moves G to A♭, so it cannot take the bass across B–C.

| Does the octave adjustment depend on the starting rank? | Directed edges |
|---|---:|
| Neither convention | 874 |
| Only bass-normalized | 36 |
| Only the original seeds | 226 |
| Both | 64 |

That gives 290 in the original convention and 100 in the new one. The [two-convention client](representatives.rs) reads every original seed, reconstructs its rising representatives, checks every forward tuple and reverses each offset at its destination rank. The [two compiler runs](representatives.txt) gave the same answers in all 9,600 cases.

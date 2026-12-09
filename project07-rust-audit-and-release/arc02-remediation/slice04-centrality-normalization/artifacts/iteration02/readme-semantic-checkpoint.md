# README semantic checkpoint — corrective iteration 02

Date: 2026-12-09.

## Assignment, ownership, and identity

Root explicitly transferred the bounded README edit to `/root/cc04_recovery` after reviewing phase-0 intake SHA256 `9be197bd7188bc465dacab3efcd670f8b1943f68e29eaa2a488170224c1adb4d`, snapshot `3b1571a4cbf05662ea7ac3c99df127a5d2cbff80`. Governing immutable prompt: `cc-prompt-iteration02.md`, SHA256 `54a4114e1454e04e40989be2fb7d844ea1e936757bd2d0e6bf2bfb85242c15c1`. This edit follows the explicit root message; no exact wall-clock transfer instant is asserted.

Frozen C2 base identity: accepted HEAD `89a727e7455292b350a92fdb9b397129194b61ee`, C2 source tree SHA256 `bdefc7b141455706a162f41d144f96b88286b101d1a86a564d7fd0c88b5efe16`, seven-path overlay patch SHA256 `3461b6f32843e8bfd814fdc0c9ff4ba95356581b32330bdab7b554bf9986787f`. C2 README SHA256 `99ccff9fef5450d53e83a88d2804199cedf728317a090b6f7f7d195cd635666b`; current README SHA256 `5b0afd9c51da99a7bc7ae27ed27b45f2fc128b6eb51202d72f7787d5f118365c`. Cargo.lock SHA256 remains `bd95283d10270f39e6711b8757e9b982cfcc0b4626337aa0d661ecac6693bedd`.

All 165 source manifest entries were rechecked against frozen C2: reconstructed C2 README matches its pinned hash; the other 164 current source files match pinned byte counts and SHA256 values exactly; mismatch list is empty. The only C2-to-current product change is the authorized README comment block and immediate migration-policy sentence below. No Rust executable statement, assertion, test, fixture, other README fence/topic, or other source file changed. The C2/current prose and code excerpts below are read from the actual final file, not reconstructed from the proposed patch.

## Actual surrounding migration paragraph

~~~~text
### Quintal Voice-Leading Geometry

Betweenness centrality uses unordered endpoint pairs. For each pair `{s, t}`
and interior chord `v`, the raw score `B(v)` adds the fraction of shortest
`s`-to-`t` paths that pass through `v`; the normalized score is
`b(v) = B(v) / C(n-1, 2)`. In the 0.7.0 migration, these normalized values
are half the doubled values returned by the previous implementation.

Only the numeric normalization changes: the canonical graph, public API shape, ranking and tie policies are preserved.
~~~~

## Actual complete geometry Rust fence

~~~~text
```rust
use music_comp_mt::quintal::{
    BaseSpace, PcChord, VoicedChord, Orbit, betweenness_centrality,
    enumerate_all, classify_orbit, distance, diameter, center,
    saddle_chords, count_geodesics, geodesic_distribution,
    render_chord_dashed, render_pcset_dashed,
    chord_scale, inversion_cycle, l1_distance, t1,
    verify_universal_l1_law, verify_all_orbits_self_dual,
};

// The 228-chord base space
let space = BaseSpace::new();
assert_eq!(space.len(), 228);
assert_eq!(diameter(&space), 8);
assert_eq!(center(&space).len(), 54);

// Orbit classification
let cgda = PcChord::new([0, 2, 7, 9]).unwrap();  // C-G-D-A
assert_eq!(classify_orbit(&cgda), Some(Orbit::Q777));   // "major analogue"

// Geodesic distances
let saddle = PcChord::new([0, 2, 6, 8]).unwrap();
assert_eq!(distance(&space, &cgda, &saddle), Some(2));

// 6 saddle chords with highest betweenness centrality
// (legacy `crossroads_chords` is still available as a deprecated alias)
assert_eq!(saddle_chords(&space).len(), 6);
// For each unordered endpoint pair {s, t}, s != t and v != s and v != t,
// sigma(s,t) counts shortest paths and sigma(s,t;v) those through v.
// Raw B(v) sums sigma(s,t;v) / sigma(s,t) over those pairs.
// Two tied shortest paths with only one through v contribute 1/2.
// Public normalized b(v) = B(v) / C(n-1,2).
// Brandes accumulates 2B(v), so its divisor is (n-1)(n-2).
// At n=228, C(n-1,2)=25,651 and (n-1)(n-2)=51,302.
let centrality = betweenness_centrality(&space);
assert!((centrality[&saddle] - 0.045638334234672145).abs() < 1e-12);

// Single-source geodesic-distribution profile (one BFS pass).
// `per_chord` excludes the source itself — one row per *other* chord.
// For the include-source view, use `distances_and_geodesic_counts`.
let dist = geodesic_distribution(&space, &cgda).unwrap();
assert_eq!(dist.reachable_chords, 227);                  // |B| − 1
assert_eq!(dist.eccentricity, 7);
assert_eq!(dist.per_chord.len(), 227);                   // source excluded
let bucket_counts: Vec<usize> = dist.buckets.iter().map(|b| b.chords_at_d).collect();
assert_eq!(bucket_counts, vec![8, 18, 36, 45, 66, 44, 10]);  // §6 paper table

// Two paired chord-rendering helpers — pick by identity you want.
assert_eq!(render_chord_dashed(&cgda), "C–G–D–A");        // root chord (stack) form
assert_eq!(render_pcset_dashed(&cgda), "C–D–G–A");        // pcset (ascending) form

// Tymoczko inversion cycle: C3-G3-D4-A4
let root = VoicedChord::new([48, 55, 62, 69]).unwrap();
let cs = chord_scale(&root).unwrap();
assert_eq!(cs.steps(), [2, 5, 2, 3]);  // chord-scale step sizes

let cycle = inversion_cycle(&root).unwrap();
assert_eq!(cycle[1].pitches(), [50, 57, 67, 72]);  // 1st inversion

// Universal L1 Law: [12, 12, 12, 36] for every chord
assert!(verify_universal_l1_law(&space).is_ok());

// All 14 orbits are self-dual under quartal/quintal duality
assert!(verify_all_orbits_self_dual(&space));
```
~~~~

The inside-fence comment block appears immediately before `let centrality = betweenness_centrality(&space);`. The existing saddle-count and score assertions remain present unchanged. The policy sentence is directly after the existing old doubled-to-half migration sentence. The complete actual fence and paragraph, read together, state unordered endpoint pairs, endpoint exclusion, fractional weighting, the 1/2 tied-path example, raw B, normalized b, ordered 2B divisor and both n=228 denominators, plus preserved graph/API/ranking/tie policies.

## Entire C2-to-current README diff

~~~~diff
--- C2/README.md
+++ current/README.md
@@ -236,6 +236,8 @@
 `b(v) = B(v) / C(n-1, 2)`. In the 0.7.0 migration, these normalized values
 are half the doubled values returned by the previous implementation.
 
+Only the numeric normalization changes: the canonical graph, public API shape, ranking and tie policies are preserved.
+
 ```rust
 use music_comp_mt::quintal::{
     BaseSpace, PcChord, VoicedChord, Orbit, betweenness_centrality,
@@ -263,6 +265,13 @@
 // 6 saddle chords with highest betweenness centrality
 // (legacy `crossroads_chords` is still available as a deprecated alias)
 assert_eq!(saddle_chords(&space).len(), 6);
+// For each unordered endpoint pair {s, t}, s != t and v != s and v != t,
+// sigma(s,t) counts shortest paths and sigma(s,t;v) those through v.
+// Raw B(v) sums sigma(s,t;v) / sigma(s,t) over those pairs.
+// Two tied shortest paths with only one through v contribute 1/2.
+// Public normalized b(v) = B(v) / C(n-1,2).
+// Brandes accumulates 2B(v), so its divisor is (n-1)(n-2).
+// At n=228, C(n-1,2)=25,651 and (n-1)(n-2)=51,302.
 let centrality = betweenness_centrality(&space);
 assert!((centrality[&saddle] - 0.045638334234672145).abs() < 1e-12);
~~~~

The unified diff was computed from the final README after removing only the two inserted text edits in memory; that reconstructed C2 text hashes exactly to the root-pinned README. The diff contains no other changes.

## Validation boundary and stop

No Cargo, rustc, make, formatter, example, coverage, native test, docs or other build command has been run since the edit. No README fence has been compiled or executed in this phase. Root retains all build/native/public-validation ownership; validation must use absolute `CARGO_TARGET_DIR=/Users/oubiwann/lab/music-comp/mt-rs/.worktrees/release-0.7.x/target` only after root reads this checkpoint and explicitly releases validation. The old `SOURCE/.7/target` remains root-owned and untouched. No product edits occurred after producing these excerpts/diff.

**Stop:** the README edit is frozen for root semantic readback. I make no further source or build changes until root's subsequent validation-release message. This checkpoint does not claim native success, independent acceptance or release readiness.

fn main() -> Result<(), Box<dyn std::error::Error>> {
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

Ok(())
}

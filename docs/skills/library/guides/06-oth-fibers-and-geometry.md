# Move physical voices and navigate the OTH graph

Start with C–G–D–A. Raising each voice to the next member of its chord
keeps the pitch-class set fixed. Moving just A to A♭ changes the set.
Which kind of movement do you want to measure? Review [sets and stacks](05-oth-sets-and-stacks.md)
for the difference between a set and a voicing, or [modes](07-oth-modes-and-functional-views.md)
for the orbit labels.

## Choose the space before choosing the distance

A fiber groups voicings that project to the same chord.
A move within that fiber can cost several semitones while the
distance between the two pitch-class sets stays zero.

| Task | Input and operation | What the result measures or retains |
| --- | --- | --- |
| Change every voice within its cyclic four-PC scale | `VoicedChord`, `t1` or `t_minus1` | Absolute ascending MIDI voices, with checked finite bounds |
| Compare two physical voicings | `l1_distance` | Sum of absolute differences between corresponding stored voices |
| Compare PC sets without register | `BaseSpace`, `distance` | Number of legal single-semitone PC-set edges |
| List equivalent PC sets under T/I | `orbit` | Deduplicated, sorted PC sets, without physical register or a chosen stack root |
| Reverse a selected harmonic stack | `PcStack::dual` | Reversed PC traversal with reversed complementary modular steps |
| Reverse a raw interval tuple | `reverse_interval_structure` | Tuple order only, with the same interval domain |

`PcChord::new` accepts any four distinct PCs in `0..=11`, canonicalizing their order. Of the 495 possible sets, this implementation's `[6,8]` quintal-stack test selects 228 for `BaseSpace`. A valid `PcChord` need not be a graph vertex. Conversely, `VoicedChord` permits repeated PCs such as `[0,12,24,36]`; that physical value cannot project to four distinct PCs and cannot support these cyclic-scale operations.

The graph has no register or assigned voice identities. The provider stores the indexed adjacency and computes distance labels with unit-cost Dijkstra. BFS order determines predecessor order for paths and checked counts. An edge preserves three PCs and moves the remaining PC by one semitone modulo twelve, with both sets legal. Crossing PC 11/0 is allowed. It does not require the selected physical roots of the two sets to differ in only one stored voice.

Sources: [set and voice invariants](../../../../crates/mt/src/quintal/types.rs#L38), [legality and graph construction](../../../../crates/mt/src/quintal/base_space.rs#L7), [positional physical distance](../../../../crates/mt/src/quintal/fiber.rs#L231). Tests: `test_enumerate_all_count`, `test_adjacency_mod12_wrap`, and `test_total_degree_sum_even` in [test_base_space.rs](../../../../crates/mt/tests/quintal/test_base_space.rs); projection and finite errors in [test_stack_contract.rs](../../../../crates/mt/tests/quintal/test_stack_contract.rs#L324).

## Move through a checked physical fiber

For C–G–D–A, the selected upward fifth stack is `[0,7,2,9]`; its sorted set is `[0,2,7,9]`. The cyclic scale's four gaps are `[2,5,2,3]`, summing to twelve. These are neither the three stack steps `[7,7,7]` nor every physical gap in an inversion.

`t1` moves **every** voice to the next PC in the periodic scale, then sorts the physical results. `t_minus1` moves every voice to its predecessor. Neither operation merely raises the bottom note or lowers the top note by an octave. Four successor steps collectively raise every voice by twelve, when all required values fit MIDI. The returned `inversion_cycle` contains only the root and three successors.

Try moving forwards and backwards. Watch what happens at the MIDI limits.

```rust
use music_comp_mt::quartal::{
    quartal_inversion_cycle, t_quartal, t_quartal_reverse, QuartalVoicedChord,
};
use music_comp_mt::quintal::{
    chord_scale, fiber_class, inversion_cycle, inversion_l1_distances, inversions_in_base,
    l1_distance, project, quintal_root, t1, t1_reversal_equivalence, t_minus1,
    FiberClass, PcChord, QuintalError, VoicedChord,
};
use music_comp_mt::voice_leading::min_voiced_chord_l1;

fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let set = PcChord::new([0, 2, 7, 9])?;
    // Signed scientific octave 3 retains the explicit MIDI-48 reference seed.
    let root = quintal_root(&set, 3)?;
    assert_eq!(root.pitches(), [48, 55, 62, 69]);
    assert_eq!(quintal_root(&set, 4)?.pitches(), [60, 67, 74, 81]);
    assert_eq!(quintal_root(&set, -1)?.pitches(), [0, 7, 14, 21]);
    let scale = chord_scale(&root)?;
    assert_eq!(scale.pcs(), [0, 2, 7, 9]);
    assert_eq!(scale.steps(), [2, 5, 2, 3]);

    let up = inversion_cycle(&root)?;
    assert_eq!(up.map(|v| v.pitches()), [
        [48, 55, 62, 69], [50, 57, 67, 72],
        [55, 60, 69, 74], [57, 62, 72, 79],
    ]);
    assert_eq!(up[1].adjacent_intervals_upward(), [7, 10, 5]);
    assert_eq!(inversion_l1_distances(&root)?, [12, 12, 12, 36]);
    let u4 = t1(&up[3])?;
    assert_eq!(u4.pitches(), [60, 67, 74, 81]);
    assert_eq!(l1_distance(&up[3], &u4), 12);
    assert_eq!(l1_distance(&up[3], &root), 36);
    assert_eq!(project(&u4)?, set);
    assert_ne!(u4, root);
    assert_eq!(min_voiced_chord_l1(&root, &up[1]), 12);

    let wrapped = QuartalVoicedChord::from_voiced(root);
    assert_eq!(wrapped.adjacent_intervals_upward(), [7, 7, 7]);
    let down = quartal_inversion_cycle(&wrapped)?;
    assert_eq!(down.map(|v| v.pitches()), [
        [48, 55, 62, 69], [45, 50, 60, 67],
        [43, 48, 57, 62], [38, 45, 55, 60],
    ]);
    assert_eq!(t_quartal(&wrapped)?.pitches(), t_minus1(&root)?.pitches());
    assert_eq!(t_quartal_reverse(&wrapped)?.pitches(), t1(&root)?.pitches());
    assert!(t1_reversal_equivalence(&root)?);

    assert_eq!(inversions_in_base(&root)?, vec![0]);
    assert_eq!(fiber_class(&set), Some(FiberClass::ClassA));
    let saddle_set = PcChord::new([0, 2, 6, 8])?;
    let saddle = VoicedChord::new([48, 54, 62, 68])?;
    assert_eq!(inversions_in_base(&saddle)?, vec![0, 2]);
    assert_eq!(fiber_class(&saddle_set), Some(FiberClass::ClassB));

    let low = VoicedChord::new([0, 7, 14, 21])?;
    assert_eq!(t_minus1(&low), Err(QuintalError::MidiPitchOutOfRange {
        voice: 0, pitch: -3,
    }));
    assert_eq!(low.pitches(), [0, 7, 14, 21]);
    let repeated_pcs = VoicedChord::new([0, 12, 24, 36])?;
    assert_eq!(chord_scale(&repeated_pcs), Err(QuintalError::DuplicatePitchClasses));
    Ok(())
}
```

Root constructors take a signed `i8` scientific octave: C4 is MIDI 60 and octave −1 covers root PCs at MIDI 0–11. To preserve a historical numeric block 4 seed at MIDI 48, use scientific octave 3; widen before subtracting when migrating an old unsigned value. Explicit absolute-MIDI arrays keep their values.

The final 36 is the distance from the third successor **back to the original root**. It is not the cost of a fourth forward step. For this seed, `U3 → U4` has voice increments `[3,5,2,2]`, totaling twelve; `U4 − U0` is `[12,12,12,12]`.

`QuartalVoicedChord` wraps the same ascending physical carrier; its marker selects the opposite fiber direction and does not enforce fourth-sized physical gaps. For a common safe seed, `D0 = U0` and `Dk = U(4−k) − [12;4]` for `k=1..3`. The reversal checker tests those actual tuples, not just equal PC projections. Required range failure returns a typed error; it does not check an unused fourth step, clamp a pitch or return a partial cycle.

`l1_distance` pairs the ascending arrays by rank. In one-dimensional absolute distance, uncrossing a crossed assignment cannot increase total movement, so this pairing is already minimal. `min_voiced_chord_l1` has the same result for valid `VoicedChord` inputs because it delegates to the same positional adapter; an independent test checks all 24 permutations. Neither function searches for a different octave placement. For general symbolic Note assignment, use [assignment and harmonization](09-assignment-and-harmonization.md).

`inversions_in_base` counts cycle members whose **physical adjacent gaps** all lie in `6..=8`; it does not ask whether their shared PC set belongs to `BaseSpace`—all four project to the same set. `fiber_class` constructs a safe reference quintal voicing, returning Class A for one such member, Class B for two, and `None` for an illegal set or unexpected count. Use this actual count predicate when interpreting the class; it is distinct from a claim about every possible physical spacing.

Sources: [cyclic action](../../../../crates/mt/src/quintal/fiber.rs#L189), [quartal action](../../../../crates/mt/src/quartal/voicing.rs#L106), [raw tuple reversal](../../../../crates/mt/src/quintal/duality.rs#L19), [physical reversal check](../../../../crates/mt/src/quintal/duality.rs#L47), [class computation](../../../../crates/mt/src/quintal/verification.rs#L117), [physical assignment](../../../../crates/mt/src/voice_leading/min_l1.rs), [scientific root](../../../../crates/mt/src/quintal/constructors.rs#L79). Read `test_l1_cycle_cost_72` in [test_fiber.rs](../../../../crates/mt/tests/quintal/test_fiber.rs#L181), `reversal_checkers_compare_only_the_required_finite_cycles` in [test_duality.rs](../../../../crates/mt/tests/quintal/test_duality.rs#L92), and class cases in [test_verification.rs](../../../../crates/mt/tests/quintal/test_verification.rs#L56).

## Separate T/I equivalence from stack duality

PC transposition adds `n mod 12`; PC inversion maps `x` to `−x mod 12`. `invert_transpose` performs inversion followed by transposition. These operations return sorted sets. They preserve the implemented legality and adjacency relation, but they do not retain a spelled root, a selected traversal or a physical register. A T/I orbit contains sets, whereas a four-element fiber cycle contains physical voicings over one set. The classifier indexes the complete images of the 14 named representatives once and skips unrecognized sets in grouped results.

The stack dual is a different operation: reverse the chosen ordered PCs and switch kind. Its upward steps become `(12−i3, 12−i2, 12−i1)`. Independently selecting the lexicographically smallest quartal stack can choose another root. The `[0,1,6,7]` witness prevents a symmetric perfect-stack example from hiding that difference.

Compare the dual of a chosen stack with a stack selected independently.

```rust
use music_comp_mt::quartal::{
    pc_chord_quartal_intervals, quartal_root, quintal_to_quartal_structure,
    QuartalIntervalStructure, QuartalOrbit,
};
use music_comp_mt::quintal::{
    classify_all, classify_orbit, invert, invert_transpose, orbit, reverse_interval_structure,
    transpose, BaseSpace, IntervalStructure, Orbit, PcChord, PcStack, StackKind,
};

fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let set = PcChord::new([0, 2, 7, 9])?;
    assert_eq!(transpose(&set, 7).pcs(), [2, 4, 7, 9]);
    assert_eq!(transpose(&set, 255), transpose(&set, 3));
    assert_eq!(invert(&set).pcs(), [0, 3, 5, 10]);
    assert_eq!(invert(&invert(&set)), set);
    assert_eq!(invert_transpose(&set, 7), transpose(&invert(&set), 7));
    assert_eq!(orbit(&set).len(), 12);
    assert_eq!(classify_orbit(&set), Some(Orbit::Q777));
    assert_eq!(classify_all(BaseSpace::new().chords()).len(), 14);
    assert_eq!(QuartalOrbit::from_quintal(&Orbit::Q777), QuartalOrbit::Q555);

    let witness = PcChord::new([0, 1, 6, 7])?;
    let selected = witness.quintal_stack().ok_or("no quintal stack")?;
    let independent = witness.quartal_stack().ok_or("no quartal stack")?;
    let paired = witness.quartal_stack_from_quintal().ok_or("no paired stack")?;
    assert_eq!(selected.pitch_classes_in_stack_order(), [0, 6, 1, 7]);
    assert_eq!(independent.pitch_classes_in_stack_order(), [1, 7, 0, 6]);
    assert_eq!(paired.pitch_classes_in_stack_order(), [7, 1, 6, 0]);
    assert_eq!(paired, selected.dual());
    assert_eq!(paired.dual(), selected);
    assert_ne!(independent, paired);
    assert_eq!(witness.interval_structure(), Some(IntervalStructure(6, 7, 6)));
    assert_eq!(pc_chord_quartal_intervals(&witness),
        Some(QuartalIntervalStructure(6, 5, 6)));
    assert_eq!(quartal_root(&witness, 3)?.pitches(), [55, 61, 66, 72]);

    let altered = PcStack::from_intervals(StackKind::Quintal, 0, [6, 7, 8])?;
    assert_eq!(altered.dual().intervals_upward_mod12(), [4, 5, 6]);
    assert_eq!(quintal_to_quartal_structure(&IntervalStructure(7, 7, 8)),
        QuartalIntervalStructure(4, 5, 5));
    assert_eq!(reverse_interval_structure(&IntervalStructure(7, 7, 8)),
        IntervalStructure(8, 7, 7));
    Ok(())
}
```

The quartal import of `PcChord` is the shared type. Its legacy `interval_structure()` still reports the selected **quintal** traversal. Use the explicit stack method or `pc_chord_quartal_intervals` for the named quartal reading. That helper and `quartal_root` use the selected-quintal dual; the quartal renderer uses independent quartal selection. These policies differ for 13 of the 228 sets. See the prior [sets and stacks guide](05-oth-sets-and-stacks.md) for construction and rendering tasks.

Sources: [T/I operations](../../../../crates/mt/src/quintal/group.rs#L18), [classification](../../../../crates/mt/src/quintal/orbit.rs#L188), [selection policies](../../../../crates/mt/src/quintal/types.rs#L103), [dual operation](../../../../crates/mt/src/quintal/stack.rs#L202), [quartal helper](../../../../crates/mt/src/quartal/conversion.rs#L11). Tests: group/classification cases in [test_orbit.rs](../../../../crates/mt/tests/quintal/test_orbit.rs), `exhaustive_stack_selection_matches_independent_495_set_oracle` and altered-step cases in [test_stack_contract.rs](../../../../crates/mt/tests/quintal/test_stack_contract.rs#L145).

## Find all shortest PC routes, then decide how to voice them

From `[0,2,7,9]` to the saddle set `[0,2,6,8]`, the graph distance is two. Either replace 7 with 6 first, or replace 9 with 8 first. Both intermediate sets are legal, yielding two shortest paths and two passing chords. A passing chord lies on at least one shortest path and excludes the endpoints; it need not lie on every shortest path.

Check that both orders of moving the two pitches give shortest routes.

```rust
use music_comp_mt::quintal::{
    all_distances_from, center, count_geodesics, diameter, distance,
    distances_and_geodesic_counts, eccentricity, geodesic_distribution, geodesics,
    is_adjacent, passing_chords, BaseSpace, PcChord,
};

fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let graph = BaseSpace::new();
    let a = PcChord::new([0, 2, 7, 9])?;
    let b = PcChord::new([0, 2, 6, 8])?;
    let m1 = PcChord::new([0, 2, 6, 9])?;
    let m2 = PcChord::new([0, 2, 7, 8])?;
    assert_eq!(graph.len(), 228);
    assert!(graph.is_connected());
    assert_eq!(graph.degree_distribution().into_iter().collect::<Vec<_>>(),
        [(4, 90), (5, 48), (6, 60), (8, 30)]);
    let degree_sum: usize = graph.chords().iter()
        .map(|c| graph.degree(c).ok_or("member has no degree"))
        .collect::<Result<Vec<_>, _>>()?.into_iter().sum();
    assert_eq!(degree_sum / 2, 600);
    assert_eq!(diameter(&graph), 8);
    assert_eq!(eccentricity(&graph, &a), Some(7));
    assert_eq!(center(&graph).len(), 54);
    assert!(center(&graph).contains(&a));

    assert_eq!(distance(&graph, &a, &b), Some(2));
    assert_eq!(count_geodesics(&graph, &a, &b), 2);
    let mut actual = geodesics(&graph, &a, &b);
    actual.sort();
    let mut expected = vec![vec![a, m1, b], vec![a, m2, b]];
    expected.sort();
    assert_eq!(actual, expected);
    assert!(actual.iter().all(|p| p.windows(2).all(|w| is_adjacent(&w[0], &w[1]))));
    assert_eq!(passing_chords(&graph, &a, &b), vec![m1, m2]);
    assert_eq!(geodesics(&graph, &a, &a), vec![vec![a]]);
    assert_eq!(count_geodesics(&graph, &a, &a), 1);
    assert!(passing_chords(&graph, &a, &a).is_empty());

    let counts = distances_and_geodesic_counts(&graph, &a).ok_or("missing source")?;
    assert_eq!(counts.distances.len(), 228);
    assert_eq!(counts.distances[&a], 0);
    assert_eq!(counts.geodesic_counts[&a], 1);
    let profile = geodesic_distribution(&graph, &a).ok_or("missing profile")?;
    assert_eq!(profile.reachable_chords, 227);
    assert_eq!(profile.per_chord.len(), 227);
    assert_eq!(profile.buckets.iter().map(|r| (r.distance, r.chords_at_d))
        .collect::<Vec<_>>(), [(1, 8), (2, 18), (3, 36), (4, 45), (5, 66), (6, 44), (7, 10)]);

    let absent = PcChord::new([0, 1, 2, 3])?;
    assert_eq!(graph.chord_index(&absent), None);
    assert_eq!(distance(&graph, &a, &absent), None);
    assert_eq!(count_geodesics(&graph, &absent, &absent), 0);
    assert!(geodesics(&graph, &a, &absent).is_empty());
    assert!(all_distances_from(&graph, &absent).is_empty());
    assert!(geodesic_distribution(&graph, &absent).is_none());
    Ok(())
}
```

Distance counts edges; an enumerated path contains distance plus one vertices. `geodesics` materializes all such paths; use `count_geodesics` if identities are unnecessary. The pair-count API returns `usize`, while the distribution maps expose `u64` counts derived from the same provider traversal. This finite canonical graph is their intended population, not a promise of unbounded graph arithmetic.

`distances_and_geodesic_counts` includes the source at distance zero with count one. `geodesic_distribution` excludes it from both buckets and `per_chord`. Read `bucket.distance` instead of assuming dense vector indices. `per_chord` sorts by distance ascending, path count descending, then PCs ascending; each bucket's tying maximum chords sort by PCs. The raw HashMaps have no iteration-order contract. An absent vertex is checked before the equal-endpoint shortcut, so even `count_geodesics(absent, absent)` is zero.

The canonical graph has diameter eight, radius seven and 54 center vertices. These properties belong to this exact legality/adjacency definition. `BaseSpace` has no public arbitrary-graph constructor; its `serde` ingestion checks the exact canonical indexed vertices and adjacency rows, rejecting even an isomorphic reindexing. Serializing a report with public fields, such as `GeodesicDistribution`, does not provide the same validation: those report types derive their serde implementation.

Sources: [metric adapters](../../../../crates/mt/src/quintal/distance.rs), [path and count adapters](../../../../crates/mt/src/quintal/geodesics.rs), [distribution](../../../../crates/mt/src/quintal/geodesics.rs), [canonical graph wire](../../../../crates/mt/src/quintal/base_space.rs). Tests: full metrics in [test_distance.rs](../../../../crates/mt/tests/quintal/test_distance.rs), count/path/endpoint/profile cases in [test_geodesics.rs](../../../../crates/mt/tests/quintal/test_geodesics.rs), and canonical-wire rejection in [test_base_space.rs](../../../../crates/mt/tests/quintal/test_base_space.rs#L236).

A graph geodesic does not solve the physical voicing problem. The [geodesic example](../../../../crates/mt/examples/geodesic.rs) greedily picks an intermediate voicing relative to the previous one from a bounded register/root-or-inversion search, then appends the fixed final endpoint. Ranking these rendered paths by their resulting L1 totals does not prove a globally minimal MIDI realization. A zero-edge graph path returns one physical chord/cost 0 only when the requested endpoint MIDI tuples are identical. Different registered endpoints on that same set fail with ZeroEdgeEndpointMismatch before destination opening; graph distance zero does not arrange a register change. See [CLI and MIDI examples](11-cli-and-midi-examples.md) for finite argument, error and export semantics.

## Interpret normalized centrality and finite verification

Betweenness asks how frequently a vertex lies on shortest paths between other vertices. Each unordered endpoint pair contributes the fraction of its shortest paths that pass through the vertex, excluding the vertex itself as an endpoint. Normalize that raw sum by `C(n−1,2)`. At 228 vertices the denominator is 25,651.

The provider uses distance labels and BFS predecessor order to build a shortest-path DAG. Checked counts support the reverse Brandes reduction, which accumulates both endpoint directions, so this implementation divides the doubled sum by `(n−1)(n−2) = 51,302`. The 0.7 correction halves the former doubled normalized values; it does not change the graph or ranking. This is a structural routing score, not a measured preference, consonance or compositional recommendation.

Compare normalized scores and check which claims each verifier tests.

```rust
use music_comp_mt::quartal::{
    quartal_orbits_by_betweenness, quartal_saddle_chords, verify_quartal_fiber_classes,
    verify_quartal_universal_l1_law, QuartalIntervalStructure, QuartalOrbit,
};
use music_comp_mt::quintal::{
    betweenness_centrality, classify_orbit, saddle_chords, verify_all_orbits_self_dual,
    verify_fiber_classes, verify_universal_l1_law, BaseSpace, FiberClass, Orbit, PcChord,
};

fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let graph = BaseSpace::new();
    let saddle_set = PcChord::new([0, 2, 6, 8])?;
    let scores = betweenness_centrality(&graph);
    assert!((scores[&saddle_set] - 0.045638334234672145).abs() < 1e-12);
    let total: f64 = scores.values().sum();
    assert!((total - 94_686.0 / 25_651.0).abs() < 1e-10);
    let saddles = saddle_chords(&graph);
    assert_eq!(saddles.len(), 6);
    assert!(saddles.iter().all(|c| classify_orbit(c) == Some(Orbit::Q686)));
    let quartal = quartal_saddle_chords(&graph);
    assert_eq!(quartal.len(), 6);
    assert!(quartal.iter().all(|(_, s)| *s == QuartalIntervalStructure(6, 4, 6)));
    let ranked = quartal_orbits_by_betweenness(&graph);
    assert_eq!(ranked.len(), 14);
    assert_eq!(ranked[0].0, QuartalOrbit::Q646);

    assert!(verify_universal_l1_law(&graph).is_ok());
    assert!(verify_quartal_universal_l1_law(&graph).is_ok());
    let classes = verify_fiber_classes(&graph);
    assert_eq!(classes, verify_quartal_fiber_classes(&graph));
    assert_eq!(classes.len(), 14);
    assert_eq!(classes.values().filter(|&&c| c == FiberClass::ClassB).count(), 3);
    assert_eq!(classes[&Orbit::Q676], FiberClass::ClassB);
    assert_eq!(classes[&Orbit::Q686], FiberClass::ClassB);
    assert_eq!(classes[&Orbit::Q688], FiberClass::ClassB);
    assert!(verify_all_orbits_self_dual(&graph));
    Ok(())
}
```

`saddle_chords` selects the top six scores; exact score ties are ordered by ascending pitch-class tuple. `quartal_saddle_chords` pairs the same PC sets with their selected-quintal-dual quartal intervals. `quartal_orbits_by_betweenness` aggregates the maximum member score for each mapped quartal orbit, then sorts descending with explicit enum-order ties. Maximum degree and maximum betweenness are different: Q777, Q787 and Q686 all have degree eight, while Q686 has the highest score.

The universal-L1 verifiers enumerate the canonical 228 sets, build a safe reference quintal voicing from MIDI 48, and check each required finite cycle; the quartal counterpart wraps that carrier and traverses the opposite direction. They return `Err(Vec<PcChord>)` for the offending sets, not a typed physical-operation error. The fiber-class map chooses a representative per orbit and uses the existing quintal physical-gap predicate even on the quartal traversal. Its keys remain `quintal::Orbit`. It is not a classification of independent quartal-root stacks by fourth-sized gaps.

`verify_all_orbits_self_dual` checks a same-kind T/I property under **raw quintal tuple reversal**; the quartal export is that same function. Palindromic tuples pass immediately. Other tuples require a matching reversed interval structure in the same classified orbit. It is not a physical equality test or a conversion of tuples to quartal steps.

Sources: [normalized score adapter](../../../../crates/mt/src/quintal/centrality.rs), [quartal ranking](../../../../crates/mt/src/quartal/centrality.rs#L94), [quintal L1 verifier](../../../../crates/mt/src/quintal/verification.rs#L137) and [fiber-class verifier](../../../../crates/mt/src/quintal/verification.rs#L161), [quartal verifiers](../../../../crates/mt/src/quartal/verification.rs#L31), [same-kind self-duality](../../../../crates/mt/src/quintal/duality.rs#L105). Tests: `centrality_all_scores_match_independent_oracle` and `centrality_unordered_distance_identity` in [test_centrality.rs](../../../../crates/mt/tests/quintal/test_centrality.rs#L47), the [228-score fixture](../../../../crates/mt/tests/quintal/centrality_expected.json), [quartal centrality](../../../../crates/mt/tests/quartal/test_centrality.rs), and [quartal verifier agreement](../../../../crates/mt/tests/quartal/test_verification.rs#L57).

## Teach and extend within the evidence

A useful teaching sequence is to compare the same seed through set, stack, physical voices and scale gaps; make one `t1` step; compare its L1 cost with a PC edge; then find the two shortest routes above. Ask what each operation forgot before interpreting its output. This makes “same chord” a precise question rather than a source of hidden assumptions.

The [ridge exploration](../../../../crates/mt/examples/oth_ridge_verify.rs#L131) deliberately checks hypotheses that need not all pass. Its “unique max-inversion-stability” check is false: Q676, Q686 and Q688 tie at two inversions in the base. All three are Class B. The printed [FAIL] is the expected result of this deliberately false hypothesis. Its PC-versus-voicing section searches selected/reference constructions, three interval-tuple rotations and scientific registers 2–4; that is a bounded witness search, not exhaustive enumeration of every physical voicing. A failed search there cannot establish an unrestricted necessity theorem. The separate [fiber-orbit test](../../../../crates/mt/tests/quintal/test_fiber_orbits.rs#L74) enumerates all legal stack permutations and fingerprints their four voice-order-PC tuples; its eight distinct tuples are within that construction/modulo-octave population, not all possible physical spacings of a set. Preserve these limits and truthful failed hypotheses when updating examples.

For maintenance, change the representation owner before its wrappers. Changing legality or adjacency reaches enumeration, graph metrics, T/I classification, geodesics, scores, quartal relabeling, mode/parent metadata and harmonization consumers. Changing a finite step reaches both directions, full cycles, tuple checks, verification, candidate generation and examples. Follow their actual calls and rerun meaningful error/endpoint cases as well as successful examples. Shared quartal graph functions are re-exports, while quartal action and labeled queries are wrappers; update the actual owner rather than duplicating an algorithm. Consult [maintenance and release](12-maintenance-and-release.md) for the final accepted feature, test and release workflow.

# Read OTH modes, parent scales and functional views

Use this guide to ask which cyclic gap patterns an OTH orbit yields, which named scales contain a four-PC target, or how the library assigns region/pathway labels. For constructing and selecting stacks, use [sets and stacks](05-oth-sets-and-stacks.md); for physical cycles and PC graph distance, use [fibers and geometry](06-oth-fibers-and-geometry.md). These are distinct questions even when their arrays sometimes coincide.

Programs G07-1 through G07-3 and G07-5 use the empty default library feature set. G07-4 requires the library's `serde` feature **and** a consumer dependency on `serde_json`; it does not require `midi`. The Rust import is `music_comp_mt`, from Cargo package `music-comp-mt`; version and feature instructions belong in [orientation](01-orientation.md).

## Start with the orbit and its actual representative

The library's 228 legal four-PC sets form 14 T/I orbits. An `Orbit` label names one representative's three quintal stack steps, not every member's independently selected stack recipe. `classify_orbit` looks up the target in a once-built index of the representatives' complete T/I images. It returns `None` for an unrecognized set. `classify_all` skips those sets instead of returning an error. The underlying `group::orbit` works on any valid four-PC set; the named 14-orbit classification is limited to the legal OTH population.

Orbit size is the number of distinct indexed sets. Degree is checked across each orbit against the canonical BaseSpace graph on the first degree request. A shared degree does not imply a shared orbit.

The quartal label is the reversed complement of that representative's quintal tuple. It denotes the same orbit of **sets**, not an assertion that independent quartal selection for every member chooses that exact traversal. The quartal enum delegates size and degree to its mapped quintal orbit.

| Quintal label | Quartal label | Sets in orbit | Graph degree | Assigned region |
| --- | --- | ---: | ---: | --- |
| Q777 | Q555 | 12 | 8 | Summit |
| Q767 | Q565 | 12 | 4 | Valley |
| Q787 | Q545 | 12 | 8 | Plateau |
| Q676 | Q656 | 6 | 4 | Narrows |
| Q686 | Q646 | 6 | 8 | Saddle |
| Q878 | Q454 | 12 | 4 | Valley |
| Q868 | Q464 | 12 | 4 | Valley |
| Q776 | Q655 | 24 | 5 | Slope |
| Q877 | Q554 | 24 | 6 | Plateau |
| Q867 | Q564 | 24 | 4 | Slope |
| Q876 | Q654 | 24 | 5 | Slope |
| Q788 | Q445 | 24 | 4 | Precipice |
| Q786 | Q645 | 24 | 6 | Slope |
| Q688 | Q446 | 12 | 6 | Precipice |

“Major”, “minor”, “diminished” and “augmented” are the API's analogies for Q777, Q787, Q676 and Q686. They do not identify those four-PC sets as ordinary tertian triads. Similarly, landform names are the project's functional vocabulary. A declared “maximum stability” comment is not evidence of universal perceptual stability.

Sources: [quintal orbit labels and metadata](../../../../crates/mt/src/quintal/orbit.rs#L25), [quartal bijection](../../../../crates/mt/src/quartal/orbit.rs#L131), [region mapping](../../../../crates/mt/src/quintal/functional.rs#L47). Tests: `test_orbit_sizes_match`, `test_orbit_degrees_match`, `test_orbit_representative_roundtrip` in [test_orbit.rs](../../../../crates/mt/tests/quintal/test_orbit.rs); [quartal orbit identity](../../../../crates/mt/tests/quartal/test_quartal_quintal_identity.rs#L34) and [all region mappings](../../../../crates/mt/tests/quartal/test_functional.rs#L14).

## Rotate the scale gaps, not the harmonic stack

For Q777, stack its representative `[7,7,7]` from PC 0, then forget stack order: the sorted set is `[0,2,7,9]`. Its cyclic gaps are `[2,5,2,3]`. `OthMode::new(orbit, rotation)` left-rotates **those four gaps**, for rotations 0–3, and accumulates from PC 0 to produce `pcs_from_c`. The final fourth gap closes the octave; it does not contribute a fifth PC.

| Q777 rotation | Four scale gaps | Normalized-C PCs |
| ---: | --- | --- |
| 0 | `[2,5,2,3]` | `[0,2,7,9]` |
| 1 | `[5,2,3,2]` | `[0,5,7,10]` |
| 2 | `[2,3,2,5]` | `[0,2,5,7]` |
| 3 | `[3,2,5,2]` | `[0,3,5,10]` |

Program G07-1 — mode construction, deduplication and quartal delegation:

```rust
use music_comp_mt::quartal::{quartal_orbit_modes, QuartalOrbit};
use music_comp_mt::quintal::{
    all_modes, modes_by_opening_interval, orbit_modes, orbit_step_sequence,
    ModeError, Orbit, OthMode,
};
use music_comp_mt::set_class::PitchClassSet;

fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    assert_eq!(orbit_step_sequence(&Orbit::Q777), [2, 5, 2, 3]);
    let expected = [
        ([2, 5, 2, 3], [0, 2, 7, 9]),
        ([5, 2, 3, 2], [0, 5, 7, 10]),
        ([2, 3, 2, 5], [0, 2, 5, 7]),
        ([3, 2, 5, 2], [0, 3, 5, 10]),
    ];
    for (rotation, (steps, pcs)) in expected.into_iter().enumerate() {
        let mode = OthMode::new(Orbit::Q777, rotation as u8)?;
        assert_eq!(mode.steps(), steps);
        assert_eq!(mode.pcs_from_c(), pcs);
        assert_eq!(mode.opening_interval(), steps[0]);
    }
    assert_eq!(OthMode::new(Orbit::Q777, 4), Err(ModeError::InvalidRotation(4)));
    let summit = orbit_modes(&Orbit::Q777);
    assert_eq!(summit.distinct_count(), 4);
    assert_eq!(summit.forte_number(), Some("4-23".to_string()));
    assert!(summit.parent_scales().is_empty());
    assert_eq!(quartal_orbit_modes(&QuartalOrbit::Q555), summit);
    assert_eq!(quartal_orbit_modes(&QuartalOrbit::Q555).orbit(), Orbit::Q777);

    let r0 = OthMode::new(Orbit::Q686, 0)?;
    let r2 = OthMode::new(Orbit::Q686, 2)?;
    assert_eq!(r0.steps(), [2, 4, 2, 4]);
    assert_eq!(r0.steps(), r2.steps());
    assert_ne!(r0, r2); // The requested rotation remains part of a standalone mode.
    assert_eq!(orbit_modes(&Orbit::Q686).distinct_count(), 2);
    assert_eq!(orbit_modes(&Orbit::Q676).distinct_count(), 2);
    assert_eq!(all_modes().len(), 14);
    assert_eq!(all_modes().iter().map(|m| m.modes().len()).sum::<usize>(), 52);
    assert!(modes_by_opening_interval(0).is_empty());

    let set = PitchClassSet::new(&[0, 2, 7, 9]);
    assert_eq!(set.normal_form(), vec![7, 9, 0, 2]);
    assert_eq!(set.prime_form(), vec![0, 2, 5, 7]);
    Ok(())
}
```

There are 56 valid `(orbit, rotation)` requests. `orbit_modes` deduplicates by the four-step array, retaining the first rotation that produces it: Q676 and Q686 each contribute two modes; the other twelve contribute four, totaling 52. Standalone `OthMode` preserves rotation identity even when its steps repeat. `modes_by_opening_interval` filters those canonical distinct modes by the first gap, not by a stack interval. It accepts any `u8` and returns an empty vector when none match.

`quartal_orbit_modes` maps to the quintal orbit and returns the same `OrbitModes` snapshot, including its quintal `orbit()` identity. It does not reverse the scale gaps, select a quartal traversal or return a separate quartal-mode record.

Normal order, prime form and mode normalization answer different questions. In the example, normal order chooses a compact cyclic order in the **original** PCs; prime form chooses a normalized T/I representative; each OTH mode chooses a particular cyclic gap rotation of the designated orbit representative. A coincident `[0,2,5,7]` does not make the three algorithms interchangeable. Do not use a mode's PC array as a selected harmonic stack or a MIDI voice tuple.

Sources: [OthMode factory](../../../../crates/mt/src/quintal/modes.rs#L147), [gap construction](../../../../crates/mt/src/quintal/modes.rs#L235), [distinct modes](../../../../crates/mt/src/quintal/modes.rs#L616) and [opening-interval filter](../../../../crates/mt/src/quintal/modes.rs#L646), [quartal delegation](../../../../crates/mt/src/quartal/modes.rs#L1), [normal form](../../../../crates/mt/src/set_class/mod.rs#L69) and [prime form](../../../../crates/mt/src/set_class/mod.rs#L74), [Forte lookup](../../../../crates/mt/src/set_class/forte.rs#L1). Tests: `metadata_mode_all_56_rotations_derive_independent_arrays`, `test_total_distinct_modes`, and `test_orbit_modes_forte_number_summit` in [test_modes.rs](../../../../crates/mt/tests/quintal/test_modes.rs#L380); [all quartal mapped modes](../../../../crates/mt/tests/quartal/test_modes.rs#L16).

## Interpret the fiber connection and the provisional clusters

A `ChordScale` always sorts PCs, so projecting a fiber inversion back to that set erases the rotation. The mode verifier recovers a starting position from the lowest physical voice's PC, then rotates the sorted scale's gaps from that position. It checks each orbit's **dense reference voicing** `[48+pc0,48+pc1,48+pc2,48+pc3]` and its successor steps. MIDI 48 is an absolute reference pitch, C3; it is not an octave-argument convention.

This is a bass-relative scalar view. It does not say an arbitrary spread physical voicing stores its voices in cyclic PC order. For instance, physical C–G–D–A has voice-order PCs `[0,7,2,9]`, while the scale walk from its bass is `[0,2,7,9]`. For a physical construction task, retain its actual voices and use [the fiber guide](06-oth-fibers-and-geometry.md).

Step-vocabulary clusters are mechanical, provisional groupings. Rules apply in this order: a gap of six gives `ContainsTritoneStep`; otherwise all-even gaps give `EvenStepsOnly`; otherwise a gap of one gives `ContainsSemitone`; otherwise `NoSemitoneNoTritone`. These refer to scale gaps, so Q676's stack containing six does not put its `[1,5,1,5]` scale gaps into the tritone-step cluster.

Program G07-2 — a scoped verifier and a deliberately false uniqueness claim:

```rust
use music_comp_mt::quintal::{
    modes_in_cluster, orbit_step_sequence, step_size_multiset, step_vocabulary_cluster,
    verify_fiber_mode_connection, verify_multiset_uniqueness,
    ModeError, Orbit, StepVocabularyCluster,
};

fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    verify_fiber_mode_connection()?;
    assert_eq!(step_vocabulary_cluster(&Orbit::Q676),
        StepVocabularyCluster::ContainsSemitone);
    assert_eq!(step_vocabulary_cluster(&Orbit::Q686),
        StepVocabularyCluster::EvenStepsOnly);
    assert_eq!(step_vocabulary_cluster(&Orbit::Q767),
        StepVocabularyCluster::ContainsTritoneStep);
    let even = modes_in_cluster(StepVocabularyCluster::EvenStepsOnly);
    assert!(even.iter().any(|m| m.orbit() == Orbit::Q686));
    assert_eq!(step_size_multiset(&orbit_step_sequence(&Orbit::Q777)), [2, 2, 3, 5]);
    assert_eq!(step_size_multiset(&orbit_step_sequence(&Orbit::Q877)), [2, 2, 3, 5]);
    assert_eq!(verify_multiset_uniqueness(), Err(ModeError::MultisetCollision {
        a: Orbit::Q777, b: Orbit::Q877, multiset: [2, 2, 3, 5],
    }));
    Ok(())
}
```

A sorted gap multiset forgets cyclic order. Several different orbits share one; `verify_multiset_uniqueness` returns the first collision in declaration-pair order, currently Q777/Q877. An `Err` here is a truthful result, not permission to rewrite the expectation into a passing uniqueness theorem. `ModeError::InvalidStepSum` exists as an error variant, but these mode factories derive their steps from the fixed valid representative recipes; they do not expose an arbitrary-step constructor or routinely emit that variant.

Source: [cluster rules](../../../../crates/mt/src/quintal/modes.rs#L278), [multiset verification](../../../../crates/mt/src/quintal/modes.rs#L662) and [fiber-mode verification](../../../../crates/mt/src/quintal/modes.rs#L689). Tests: `test_cluster_narrows_contains_semitone`, `test_multiset_collisions_exist`, `test_verify_fiber_mode_connection_passes`, and exact wire collision witnesses in [test_modes.rs](../../../../crates/mt/tests/quintal/test_modes.rs#L316). These checks establish properties of this finite implementation population, not a complete theory of scalar affinity.

## Find named parent scales by containment

`parent_scales(&[u8;4])` validates the raw target as four distinct PCs, then searches named templates at all twelve roots for set containment. It accepts valid non-OTH targets too; `[0,1,2,3]` is valid input whose result is empty. It does not normalize raw 12/255 into PCs, accept duplicate targets, or return every conceivable scale.

The search includes major/minor pentatonic, Ionian diatonic, melodic minor, harmonic minor, whole tone, blues, and both octatonic templates. The standalone `ParentScale` factory also accepts Chromatic, but Chromatic is deliberately absent from this search. A diatonic root denotes the tonic of the Ionian template; it is not an argument selecting another diatonic Mode.

Program G07-3 — exact containment, coverage and invalid targets:

```rust
use music_comp_mt::quintal::{
    all_parent_scales, orbit_modes, parent_scales, Orbit, ParentScale,
    ParentScaleError, QuintalError,
};
use music_comp_mt::scale::ScaleType;

fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let parents = parent_scales(&[0, 2, 7, 9])?;
    assert_eq!(parents.len(), 13);
    assert_eq!(parents[0].scale_type(), ScaleType::PentatonicMajor);
    assert_eq!(parents[0].root(), 0);
    assert_eq!(parents[0].pcs(), &[0, 2, 4, 7, 9]);
    assert_eq!(parents[0].coverage_ratio(), (4, 5));
    assert_eq!(parents[1].root(), 5);
    assert_eq!(parents[2].scale_type(), ScaleType::PentatonicMinor);
    assert_eq!(parents[2].root(), 2);
    assert_eq!(parents[1].pcs(), parents[2].pcs()); // Named identities differ.
    assert!(parents.iter().all(|p| [0, 2, 7, 9].iter().all(|pc| p.pcs().contains(pc))));
    assert!(parents.iter().all(|p| p.scale_type() != ScaleType::Chromatic));
    assert!(parent_scales(&[0, 1, 2, 3])?.is_empty());
    assert_eq!(parent_scales(&[0, 0, 2, 7]),
        Err(ParentScaleError::InvalidTarget(QuintalError::DuplicatePitchClasses)));
    assert_eq!(parent_scales(&[0, 1, 2, 255]),
        Err(ParentScaleError::InvalidTarget(QuintalError::PitchClassOutOfRange(255))));

    let named = ParentScale::new(ScaleType::PentatonicMajor, 1, vec![10, 8, 5, 3, 1])?;
    assert_eq!(named.pcs(), &[1, 3, 5, 8, 10]);
    assert!(![0, 2, 7, 9].iter().all(|pc| named.pcs().contains(pc)));
    // A valid named scale alone does not claim to contain the target above.
    let chromatic = ParentScale::new(ScaleType::Chromatic, 7, (0..12).collect())?;
    assert_eq!(chromatic.root(), 7);
    assert_eq!(chromatic.coverage_ratio(), (4, 12));
    assert_eq!(all_parent_scales().len(), 14);
    assert!(orbit_modes(&Orbit::Q777).parent_scales().is_empty());
    Ok(())
}
```

Coverage is the exact **unreduced** pair `(4, cardinality)` and a display `f32` quotient. Smaller parents appear first, then `ScaleType` declaration order and root. Stable ties retain the historical template order; two octatonic patterns can share a type/root but have different sets. Different named roots can yield the same whole-tone set, and differently named pentatonic scales can share a set. Do not collapse these identities merely because PCs match. This is a containment/ranking query, not a suitability score or a proof that the target “comes from” one chosen scale.

`ParentScale::new` checks root, cardinality, PC range, duplicates and named pattern, in that order. It accepts unordered input and stores sorted PCs. `OrbitModes::parent_scales()` is empty in canonical generation; `all_modes` does not silently perform the separate parent queries. `all_parent_scales` applies them to each designated orbit representative. A transposed target needs its own query rather than the representative's unchanged root labels.

Sources: [ParentScale factory and caches](../../../../crates/mt/src/quintal/modes.rs#L378), [template library](../../../../crates/mt/src/quintal/modes.rs#L747) and [parent query](../../../../crates/mt/src/quintal/modes.rs#L810), [OrbitModes parent getter](../../../../crates/mt/src/quintal/modes.rs#L550). Tests: `metadata_parent_factory_checks_precedence_and_patterns`, `metadata_parent_query_validates_raw_non_oth_targets_and_octatonic_tie`, and complete ordered fixtures in [test_modes.rs](../../../../crates/mt/tests/quintal/test_modes.rs#L437).

## Preserve derived metadata when exchanging JSON

With `serde`, `OthMode` input must contain exactly the derived steps and normalized PCs for its orbit/rotation. `ParentScale` wire input must already be sorted and carry the exact named pattern, cardinality and unreduced `(4, cardinality)` coverage fields. A mathematically equal fraction such as `(8,10)` is rejected.

`OrbitModes` validates its orbit's multiset, cluster and canonical distinct-mode list exactly, including order. Its optional parent subset must contain the designated representative and must not repeat a type/root/PC identity. It need not be the full parent search result. Accepted subsets are sorted by cardinality, type, root and PCs. The factory and this nested-wire containment check have different responsibilities.

Program G07-4 — a valid snapshot and rejection of invented derived facts:

```rust
use music_comp_mt::quintal::{orbit_modes, Orbit, OrbitModes, OthMode, ParentScale};
use music_comp_mt::scale::ScaleType;
use serde_json::json;

fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let mode = OthMode::new(Orbit::Q777, 0)?;
    let mut mode_wire = serde_json::to_value(mode)?;
    assert_eq!(serde_json::from_value::<OthMode>(mode_wire.clone())?, mode);
    mode_wire["steps"] = json!([1, 2, 3, 6]);
    assert!(serde_json::from_value::<OthMode>(mode_wire).is_err());

    let parent = ParentScale::new(ScaleType::PentatonicMajor, 0, vec![9, 0, 7, 2, 4])?;
    let mut parent_wire = serde_json::to_value(&parent)?;
    assert_eq!(serde_json::from_value::<ParentScale>(parent_wire.clone())?, parent);
    parent_wire["coverage_num"] = json!(8);
    parent_wire["coverage_den"] = json!(10);
    assert!(serde_json::from_value::<ParentScale>(parent_wire).is_err());

    let mut snapshot = serde_json::to_value(orbit_modes(&Orbit::Q777))?;
    snapshot["parent_scales"] = json!([serde_json::to_value(&parent)?]);
    let restored: OrbitModes = serde_json::from_value(snapshot.clone())?;
    assert_eq!(restored.parent_scales(), &[parent]);
    assert_eq!(restored.modes().len(), 4);
    let valid_parent = snapshot["parent_scales"][0].clone();
    snapshot["parent_scales"] = json!([valid_parent.clone(), valid_parent]);
    assert!(serde_json::from_value::<OrbitModes>(snapshot).is_err());
    Ok(())
}
```

These validated metadata types reject unknown fields, missing fields, duplicate keys and wrong lengths/types. Do not infer that every serde type in the crate has this policy: passive reports and other modules have different contracts. Prefer constructing named facts through their factories and use canonical serialized output as the exchange shape. See [representations](02-representations.md) and [core and parsing](03-core-and-parsing.md) for their separate wire boundaries.

Sources: [OthMode wire](../../../../crates/mt/src/quintal/modes.rs#L198), [ParentScale wire](../../../../crates/mt/src/quintal/modes.rs#L473), [OrbitModes wire](../../../../crates/mt/src/quintal/modes.rs#L557). Tests: `metadata_serde_checks_mode_parent_and_orbit_snapshots`, `metadata_serde_requires_exact_orbit_modes_and_duplicate_key_rejection`, and `metadata_serde_parent_factory_and_containment_have_separate_boundaries` in [test_modes.rs](../../../../crates/mt/tests/quintal/test_modes.rs#L713).

## Read region pathways separately from graph or physical optimization

`Pathway::Cadence` means Saddle → Slope → Summit. `Departure` means Summit → Plateau → Slope → Saddle. These are literal sequences of the assigned region labels. They do not construct PC chords, require adjacency or assert a particular voice-leading cost. A quartal pathway query returns the same regions paired with the quartal orbit alternatives at each stop, in enum declaration order. One stop can have several orbit options.

The shared `FunctionalRegion` and `Pathway` types are re-exported through quartal. `QuartalOrbit::functional_region` delegates to the one quintal region mapping. Thus Q877 and its quartal label Q554 are both Plateau, even though they have degree six while another Plateau orbit has degree eight.

Program G07-5 — region grammar and a checked harmonization view:

```rust
use music_comp_mt::harmonize::{
    classify_trajectory, match_functional_pathways, Harmonization, Trajectory,
};
use music_comp_mt::quartal::{
    quartal_orbits_in, quartal_pathway_stops, FunctionalRegion, Pathway, QuartalOrbit,
};
use music_comp_mt::quintal::{quintal_root, PcChord, VoicedChord};

fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    assert_eq!(QuartalOrbit::Q554.functional_region(), FunctionalRegion::Plateau);
    assert_eq!(quartal_orbits_in(FunctionalRegion::Slope), vec![
        QuartalOrbit::Q655, QuartalOrbit::Q564, QuartalOrbit::Q654, QuartalOrbit::Q645,
    ]);
    assert_eq!(Pathway::Cadence.region_sequence(), &[
        FunctionalRegion::Saddle, FunctionalRegion::Slope, FunctionalRegion::Summit,
    ]);
    let stops = quartal_pathway_stops(Pathway::Cadence);
    assert_eq!(stops.len(), 3);
    assert_eq!(stops[0], (FunctionalRegion::Saddle, vec![QuartalOrbit::Q646]));
    assert_eq!(stops[2], (FunctionalRegion::Summit, vec![QuartalOrbit::Q555]));

    // Construction validates every OTH chord and derives movement caches.
    let chords: Vec<VoicedChord> = [
        [0, 2, 6, 8], // Q686: Saddle, degree 8
        [0, 3, 7, 9], // Q786: Slope, degree 6
        [0, 2, 7, 9], // Q777: Summit, degree 8
    ].into_iter().map(|pcs| {
        PcChord::new(pcs).and_then(|set| quintal_root(&set, 3))
    }).collect::<Result<_, _>>()?;
    assert_eq!(chords.iter().map(VoicedChord::pitches).collect::<Vec<_>>(), vec![
        [48, 54, 62, 68], [48, 55, 63, 69], [48, 55, 62, 69],
    ]);
    let view = Harmonization::new(chords)?;
    assert_eq!(view.per_step_movements(), &[3, 1]);
    assert_eq!(view.total_movement(), 4_u64);
    let matches = match_functional_pathways(&view);
    assert_eq!(matches.len(), 1);
    assert_eq!(matches[0].pathway, Pathway::Cadence);
    assert_eq!((matches[0].start_position, matches[0].end_position), (0, 2));
    assert_eq!(classify_trajectory(&view), Trajectory::Mixed);
    Ok(())
}
```

`match_functional_pathways` projects each physical chord to its region and matches **contiguous** windows. It returns overlapping and repeated occurrences separately, with zero-based inclusive endpoints. Result order is pathway declaration order, then increasing start position within that pathway; it is not a merged chronological sort across pathway types. Its implementation defensively represents failed projection or classification as `None`, preventing that window from matching. Public `Harmonization` construction already rejects these invalid chords before this view runs.

`classify_trajectory` instead looks at graph-degree sequences. Constant degrees and singletons give Traverse; nondecreasing but nonconstant gives Ascent; nonincreasing but nonconstant gives Descent; everything else gives Mixed. These names do not describe soprano pitch, bass pitch, register, loudness or perceptual tension. The Cadence example is Mixed because its degrees are `[8,6,8]`, even though its region pattern matches exactly.

`Harmonization::new` accepts a nonempty progression of ascending physical chords whose projections are legal OTH sets. It derives `u32` edge costs and a `u64` total checked by the discrete-maths provider; the immutable getters expose those facts. Empty progressions return `HarmonizationError::EmptyProgression`, so the internal empty-degree case is not a separately constructible public result. Invalid projection or orbit classification is rejected at construction or checked serde ingestion. `classify_trajectory` relies on that invariant rather than admitting caller-forged fields. The factory accepts arbitrary legal physical spacings; a constructed result does not claim it was chosen optimally by the harmonizer. The full result errors, finite candidate search and optimizer belong in [assignment and harmonization](09-assignment-and-harmonization.md).

Sources: [pathway grammar](../../../../crates/mt/src/quintal/functional.rs#L64), [quartal region](../../../../crates/mt/src/quartal/functional.rs#L54) and [stops](../../../../crates/mt/src/quartal/functional.rs#L108), [matcher](../../../../crates/mt/src/harmonize/functional.rs#L41) and [trajectory](../../../../crates/mt/src/harmonize/functional.rs#L107), [checked result and getters](../../../../crates/mt/src/harmonize/mod.rs#L258). Tests: exact [quartal functional views](../../../../crates/mt/tests/quartal/test_functional.rs), and inline `test_match_cadence`, `test_match_no_pathway`, `test_trajectory_ascent`, `test_trajectory_descent`, `test_trajectory_traverse`, `test_trajectory_mixed` in [harmonize/functional.rs](../../../../crates/mt/src/harmonize/functional.rs#L144). Inspect the current inline helpers and separate result-cache/optimality regressions; a label test alone does not prove optimality.

## Teach and maintain the distinctions

For teaching, begin with one sorted four-PC set and rotate its gap sequence by hand. Compare that with the same set's selected quintal stack, independent quartal stack and paired dual. Then ask a parent-containment question and a functional-label question: neither changes the input set or chooses a physical voicing. Let students predict the deliberate Q777/Q877 multiset collision before calling the verifier.

For maintenance, a new or changed representative reaches mode gaps, deduplication, Forte lookup, cluster assignment, parent queries, serde snapshots and quartal mappings. A template change reaches factory pattern validation and ordered parent search; it can change duplicate-identity/tie behavior even when raw containment still succeeds. A functional-region change reaches both perspectives, pathway matching, trajectories only if degree also changes, and example consumers. Keep the shared owner and thin wrappers coherent; avoid adding separate quartal snapshots that silently disagree with `quartal_orbit_modes`.

Protect semantic tests: all 56 standalone rotations, all 52 canonical distinct modes, exact parent fixture order and duplicate identities, derived-wire rejection, asymmetric quartal labels, pathway positions and rejection of invalid result construction/wires. These are different proof obligations. A passing JSON round trip does not prove a correct parent relationship; a matching Cadence label does not prove graph adjacency, optimal cost or a listener response. Reconcile all complete guide programs on the actual final source, then follow [maintenance and release](12-maintenance-and-release.md) for its accepted workflow and independent review requirements.

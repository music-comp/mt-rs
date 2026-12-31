use music_comp_mt::{
    chord::{Chord, Construction, PitchContent, Stack, StackStep, ToRecipe},
    harmony::{
        diatonic_sevenths, diatonic_triads, one_class_apart, semitone_apart, ChordSpace,
        CommonPracticeSpace, DiatonicRelation::*, GraphError, HarmonicCatalogue, HarmonicSpace,
        NonDiatonicMode,
    },
    neo_riemannian::{transform, triad_space, NROperation::*},
    note::Pitch,
    oth::{DyadPair, DyadSpace, OthSymbol, PcDyad, VoicingSpace},
    quartal,
    quintal::{BaseSpace, VoicedChord},
    scale::Mode,
    set_class::PitchClassSet,
};
use strum::IntoEnumIterator;

fn pitch(name: &str) -> Pitch {
    name.parse().unwrap()
}

#[test]
fn same_key_different_questions() {
    for (rule, degrees, edges) in [
        (OneClassApart, vec![3, 6], 7),
        (Semitone, vec![3], 2),
        (RootFifth, vec![4, 5], 6),
    ] {
        let key = CommonPracticeSpace::triads(pitch("C"), Mode::Ionian, rule).unwrap();
        assert_eq!(key.relation(), rule);
        assert_eq!(key.graph().edge_count(), edges);
        let neighbours = key.neighbours_at(0).unwrap();
        assert_eq!(
            neighbours.iter().map(|d| d.degree).collect::<Vec<_>>(),
            degrees
        );
        assert!(key.degree(0).is_none());
        assert!(key.degree(8).is_none());
        assert!(key.neighbours_at(7).is_none());
        assert_eq!(key.indices_of_content(&Chord::default()), [0]);
        let strict = key.connect_by(semitone_apart);
        assert!(std::ptr::eq(strict.members()[0], key.degree(1).unwrap()));
        assert_eq!(strict.graph().distance(0, 2), Ok(Some(1)));
        assert_eq!(strict.graph().distance(0, 5), Ok(None));
        assert_eq!(key.graph().edge_count(), edges);
    }
}

#[test]
fn all_modes_retain_the_existing_degree_recipes_or_report_unsupported_input() {
    for mode in Mode::iter() {
        for tonic in [pitch("Db"), pitch("A")] {
            let triads = CommonPracticeSpace::triads(tonic, mode, OneClassApart);
            let sevenths = CommonPracticeSpace::sevenths(tonic, mode, OneClassApart);
            if !mode.is_diatonic() {
                assert_eq!(triads.unwrap_err(), NonDiatonicMode(mode));
                assert_eq!(sevenths.unwrap_err(), NonDiatonicMode(mode));
                continue;
            }
            for (key, expected, size) in [
                (triads.unwrap(), diatonic_triads(tonic, mode), 3),
                (sevenths.unwrap(), diatonic_sevenths(tonic, mode), 4),
            ] {
                assert_eq!((key.tonic(), key.mode()), (tonic, mode));
                assert_eq!(key.members(), expected);
                assert_eq!(key.graph().vertex_count(), 7);
                assert_eq!(key.graph().edge_count(), 7);
                assert!(key.graph().is_connected());
                for d in key.members() {
                    assert_eq!(d.cardinality(), size);
                    assert_eq!(d.chord.stack().construction(), Construction::Tertian);
                    assert_eq!(key.degree(d.degree), Some(d));
                }
            }
        }
    }
}

#[test]
fn distinct_constructions_retain_their_own_neighbours() {
    let pair: DyadPair = "C[5]|D[5]".parse().unwrap();
    let chain: OthSymbol = "C<5>".parse().unwrap();
    let custom = Stack::new(pitch("C"), [StackStep::new(1, 2), StackStep::fourth(5)]).unwrap();
    let space = ChordSpace::from_relation(
        [pair.to_recipe([3, 4]), chain.to_recipe(3), custom.recipe(3)],
        |a, b| a.as_stack().is_some() && b.as_stack().is_some(),
    );
    assert_eq!(space.indices_of_content(&chain), [0, 1]);
    assert!(space.neighbours_at(0).unwrap().is_empty());
    assert_eq!(space.neighbours_at(1).unwrap(), [&space.members()[2]]);
    assert!(space.members()[0].as_stack().is_none());
    assert_eq!(space.members()[2].as_stack().unwrap(), (custom, 3));
    let readings = space.connect_by(|a, b| a.same_content(b));
    assert_eq!(readings.graph().neighbors(0).unwrap(), [1]);
    assert_eq!(readings.graph().edge_count(), 1);
}

#[test]
fn doubled_voices_and_different_sizes() {
    let played = VoicedChord::new([48, 52, 55, 60]).unwrap();
    let triad = Chord::default();
    let em = PitchClassSet::new(&[4, 7, 11]);
    let fifth = PcDyad::new([0, 7]).unwrap();
    let borrowed: [&dyn PitchContent; 4] = [&triad, &played, &em, &fifth];
    let space = ChordSpace::from_relation(borrowed, semitone_apart);
    assert_eq!(space.indices_of_content(&played), [0, 1]);
    assert_eq!(space.graph().neighbors(2).unwrap(), [0, 1]);
    assert_eq!(space.graph().shortest_paths(0, 1).unwrap(), [[0, 2, 1]]);
    assert_eq!(triad.pitch_class_set().single_exchange(&em), Some((0, 11)));
    assert_eq!(em.single_exchange(&triad.pitch_class_set()), Some((11, 0)));
    assert_eq!(space.connect_by(one_class_apart).graph().degree(3), Some(0));
}

#[test]
fn edges_are_checked_and_isolates_survive() {
    let a = PcDyad::new([0, 7]).unwrap();
    let empty = ChordSpace::<PcDyad>::from_edges([], &[]).unwrap();
    assert!(empty.members().is_empty());
    assert!(empty.neighbours_at(0).is_none());
    let sparse = ChordSpace::from_edges([a; 3], &[(1, 0), (0, 1)]).unwrap();
    assert_eq!(sparse.graph().edge_count(), 1);
    assert!(sparse.neighbours_at(2).unwrap().is_empty());
    assert_eq!(sparse.indices_of_content(&a), [0, 1, 2]);
    assert_eq!(
        ChordSpace::from_edges([a], &[(0, 0)]).unwrap_err(),
        GraphError::SelfLoop { vertex: 0 }
    );
    assert!(matches!(
        ChordSpace::from_edges([a], &[(0, 1)]),
        Err(GraphError::VertexOutOfRange { vertex: 1, .. })
    ));
}

#[test]
fn all_plr_edges_are_reversible_and_retain_the_transformed_chord() {
    let space = triad_space();
    assert_eq!(space.graph().vertex_count(), 24);
    assert_eq!(space.graph().edge_count(), 36);
    assert!(space.graph().is_connected());
    for (i, source) in space.members().iter().enumerate() {
        let neighbours = space.neighbours_at(i).unwrap();
        assert_eq!(neighbours.len(), 3);
        for op in [P, L, R] {
            let target = transform(source, op).unwrap();
            assert!(neighbours.contains(&&target));
            assert_eq!(transform(&target, op).unwrap(), *source);
        }
    }
}

fn values<S: HarmonicSpace>(space: &S, i: usize) -> Vec<S::Member>
where
    S::Member: Copy,
{
    space
        .neighbours_at(i)
        .unwrap()
        .into_iter()
        .copied()
        .collect()
}

#[test]
fn formal_pairing_and_held_motion_stay_distinct() {
    let pairs = DyadSpace::new();
    assert_eq!(pairs.graph().edge_count(), 228);
    assert_eq!(pairs.members(), pairs.dyads());
    for (i, &a) in pairs.members().iter().enumerate() {
        assert_eq!(values(&pairs, i), pairs.neighbours(a));
        let held = pairs.holding(a);
        assert_eq!(held.members(), pairs.neighbours(a));
        let moves = held.connect_by(semitone_apart);
        for (j, &b) in held.members().iter().enumerate() {
            assert!(pairs.chord(a, b).is_some());
            assert_eq!(values(&held, j), held.neighbours(b).unwrap());
            assert_eq!(held.graph().neighbors(j), moves.graph().neighbors(j));
        }
    }
}

#[test]
fn both_oth_families_and_the_cross_system_pivot() {
    let base = BaseSpace::new();
    let fourths = quartal::base_space();
    let moves = base.connect_by(semitone_apart);
    assert_eq!(base.members().len(), 228);
    for (i, chord) in base.chords().iter().enumerate() {
        assert_eq!(base.graph().neighbors(i), base.neighbors(chord));
        assert_eq!(moves.graph().neighbors(i), fourths.neighbors(chord));
        assert_eq!(moves.graph().neighbors(i), base.neighbors(chord));
    }
    let degrees = CommonPracticeSpace::sevenths(pitch("C"), Mode::Ionian, OneClassApart).unwrap();
    assert!(base
        .indices_of_content(degrees.degree(1).unwrap())
        .is_empty());
    let dm7 = degrees.degree(2).unwrap();
    assert_eq!(base.indices_of_content(dm7), [20]);
    let diatonic = degrees.connect_by(semitone_apart);
    assert_eq!(diatonic.graph().neighbors(1).unwrap(), [6]);
    let leading = degrees.degree(7).unwrap();
    assert_eq!(
        dm7.pitch_class_set()
            .single_exchange(&leading.pitch_class_set()),
        Some((0, 11))
    );
    let neighbours = base.neighbours_at(20).unwrap();
    assert_eq!(neighbours.len(), 8);
    assert_eq!(
        neighbours
            .iter()
            .filter(|n| n.same_content(leading))
            .count(),
        1
    );
    let voices = VoicingSpace::new();
    assert_eq!(voices.members().len(), 1824);
    let matches = voices.indices_of_content(dm7);
    assert_eq!(matches.len(), 8);
    for i in matches {
        assert_eq!(voices.members()[i].chord(), base.members()[20]);
    }
}

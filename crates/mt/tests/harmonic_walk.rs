use music_comp_mt::{
    chord::{Chord, Number, Quality},
    harmony::{
        ChordSpace, CommonPracticeSpace, DiatonicRelation, Graph, HarmonicCatalogue, HarmonicSpace,
        HarmonicWalk, WalkError, WalkStep,
    },
    scale::Mode,
};

fn fixture() -> ChordSpace<Chord> {
    let c = Chord::default();
    let d = Chord::new("D".parse().unwrap(), Quality::Minor, Number::Seventh);
    ChordSpace::from_edges([c.clone(), c.clone(), c, d], &[(2, 0), (1, 0)]).unwrap()
}

#[test]
fn ordered_occurrences_and_explicit_holds() {
    let mut walk = HarmonicWalk::new(fixture(), 0).unwrap();
    assert_eq!(walk.start_index(), 0);
    assert_eq!(walk.current_index(), 0);
    assert_eq!(walk.indices(), [0]);
    assert!(walk.steps().is_empty());
    assert_eq!(walk.choices(), [1, 2]);
    assert!(std::ptr::eq(walk.current(), &walk.space().members()[0]));
    assert!(!std::ptr::eq(
        &walk.space().members()[0],
        &walk.space().members()[2]
    ));
    assert_eq!(walk.space().members()[0], walk.space().members()[2]);

    assert_eq!(walk.advance_to(2).unwrap(), WalkStep { from: 0, to: 2 });
    assert!(std::ptr::eq(walk.current(), &walk.space().members()[2]));
    walk.advance_to(0).unwrap();
    walk.advance_to(1).unwrap();
    assert!(walk.hold().is_hold());
    assert_eq!(walk.indices(), [0, 2, 0, 1, 1]);
    assert_eq!(
        walk.steps(),
        [
            WalkStep { from: 0, to: 2 },
            WalkStep { from: 2, to: 0 },
            WalkStep { from: 0, to: 1 },
            WalkStep { from: 1, to: 1 },
        ]
    );
    assert!(!walk.steps()[0].is_hold());
    assert_eq!(walk.indices().len(), walk.steps().len() + 1);
    for (indices, step) in walk.indices().windows(2).zip(walk.steps()) {
        assert_eq!((indices[0], indices[1]), (step.from, step.to));
    }
}

#[test]
fn rejected_moves_leave_all_observations_unchanged() {
    let mut walk = HarmonicWalk::new(fixture(), 0).unwrap();
    walk.advance_to(2).unwrap();
    let snapshot = |w: &HarmonicWalk<ChordSpace<Chord>>| {
        (
            w.start_index(),
            w.current_index(),
            w.indices().to_vec(),
            w.steps().to_vec(),
            w.choices().to_vec(),
            w.current().clone(),
            (0..w.space().graph().vertex_count())
                .map(|i| w.space().graph().neighbors(i).unwrap().to_vec())
                .collect::<Vec<_>>(),
        )
    };
    let before = snapshot(&walk);
    for (destination, expected) in [
        (4, WalkError::InvalidIndex { index: 4, len: 4 }),
        (
            usize::MAX,
            WalkError::InvalidIndex {
                index: usize::MAX,
                len: 4,
            },
        ),
        (3, WalkError::NotAdjacent { from: 2, to: 3 }),
        (2, WalkError::NotAdjacent { from: 2, to: 2 }),
    ] {
        assert_eq!(walk.advance_to(destination), Err(expected));
        assert_eq!(snapshot(&walk), before);
    }
}

#[test]
fn isolated_and_invalid_starts() {
    let empty = ChordSpace::<Chord>::from_edges([], &[]).unwrap();
    assert_eq!(
        HarmonicWalk::new(empty, 0).unwrap_err(),
        WalkError::InvalidIndex { index: 0, len: 0 }
    );
    for start in [4, usize::MAX] {
        assert_eq!(
            HarmonicWalk::new(fixture(), start).unwrap_err(),
            WalkError::InvalidIndex {
                index: start,
                len: 4
            }
        );
    }
    let mut isolated = HarmonicWalk::new(fixture(), 3).unwrap();
    assert!(isolated.choices().is_empty());
    assert_eq!(
        isolated.advance_to(0),
        Err(WalkError::NotAdjacent { from: 3, to: 0 })
    );
    assert_eq!(isolated.hold(), WalkStep { from: 3, to: 3 });
    assert_eq!(isolated.indices(), [3, 3]);
}

#[derive(Debug)]
struct Malformed {
    members: Vec<Chord>,
    graph: Graph,
}

impl HarmonicCatalogue for Malformed {
    type Member = Chord;
    fn members(&self) -> &[Chord] {
        &self.members
    }
}

impl HarmonicSpace for Malformed {
    fn graph(&self) -> &Graph {
        &self.graph
    }
}

#[test]
fn malformed_space_is_rejected_before_start_validation() {
    let space = Malformed {
        members: vec![Chord::default()],
        graph: Graph::new(2, &[]).unwrap(),
    };
    assert_eq!(
        HarmonicWalk::new(space, usize::MAX).unwrap_err(),
        WalkError::MismatchedSpace {
            members: 1,
            vertices: 2
        }
    );
}

#[test]
fn common_practice_retains_recipe_and_relation() {
    let space = CommonPracticeSpace::sevenths(
        "C".parse().unwrap(),
        Mode::Ionian,
        DiatonicRelation::OneClassApart,
    )
    .unwrap();
    let mut walk = HarmonicWalk::new(space, 1).unwrap();
    assert_eq!(walk.current().root.to_string(), "D");
    for (index, root) in [(3, "F"), (5, "A"), (3, "F")] {
        walk.advance_to(index).unwrap();
        assert_eq!(walk.current().root.to_string(), root);
        assert!(std::ptr::eq(
            walk.current(),
            walk.space().degree(index as u8 + 1).unwrap()
        ));
    }
    walk.hold();
    assert_eq!(walk.indices(), [1, 3, 5, 3, 3]);
    assert_eq!(walk.space().relation(), DiatonicRelation::OneClassApart);
}

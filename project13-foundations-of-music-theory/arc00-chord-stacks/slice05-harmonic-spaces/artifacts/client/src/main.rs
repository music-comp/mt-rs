//! Compare the packaged branch with published 0.9.0 in one application.
use music_comp_mt::{
    chord::{PitchContent, Stack, StackStep},
    harmony::{ChordSpace, HarmonicCatalogue, HarmonicSpace},
    oth::DyadSpace,
    quintal::BaseSpace,
    set_class::PitchClassSet,
};

// A downstream musical object that neither clones nor implements Eq.
struct Reading(&'static str, Stack);

impl PitchContent for Reading {
    fn pitch_class_set(&self) -> PitchClassSet {
        self.1.pitch_class_set()
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let old = released::quintal::BaseSpace::new();
    let base = BaseSpace::new();
    assert_eq!(serde_json::to_vec(&old)?, serde_json::to_vec(&base)?);
    assert_eq!(base.members().len(), old.len());
    for (i, chord) in old.chords().iter().enumerate() {
        assert_eq!(chord.pcs(), base.members()[i].pcs());
        assert_eq!(old.neighbors(chord), base.graph().neighbors(i));
    }
    println!(
        "{} tetrads, all indexed neighbours and BaseSpace JSON agree.",
        base.len()
    );

    let formal = DyadSpace::new();
    let original = released::oth::DyadSpace::new();
    assert_eq!(formal.members().len(), original.dyads().len());
    for (i, &a) in original.dyads().iter().enumerate() {
        let b = formal.members()[i];
        assert_eq!(a.pcs(), b.pcs());
        let before = original.holding(a);
        let now = formal.holding(b);
        let neighbours = formal.neighbours_at(i).unwrap();
        assert_eq!(original.neighbours(a).len(), neighbours.len());
        assert_eq!(before.partners().len(), now.members().len());
        for (j, partner) in original.neighbours(a).into_iter().enumerate() {
            let other = *neighbours[j];
            assert_eq!(partner.pcs(), other.pcs());
            assert_eq!(partner.pcs(), now.members()[j].pcs());
            assert_eq!(
                original.chord(a, partner).unwrap().pcs(),
                formal.chord(b, other).unwrap().pcs()
            );
            let previous: Vec<_> = before
                .neighbours(partner)?
                .iter()
                .map(|p| p.pcs())
                .collect();
            let current: Vec<_> = now
                .neighbours_at(j)
                .unwrap()
                .iter()
                .map(|p| p.pcs())
                .collect();
            assert_eq!(previous, current);
        }
    }
    println!(
        "{} formal dyads, {} pairing labels and all held neighbourhoods agree.",
        formal.members().len(),
        formal.graph().edge_count()
    );

    let readings = [
        Reading(
            "up by fifths",
            Stack::new("C".parse()?, [StackStep::fifth(7); 3])?,
        ),
        Reading(
            "up by fourths",
            Stack::new("A".parse()?, [StackStep::fourth(5); 3])?,
        ),
    ];
    let space = ChordSpace::from_relation(readings, |a, b| a.same_content(b));
    let alternate = space.connect_by(|a, b| a.1.construction() == b.1.construction());
    assert_eq!(alternate.graph().edge_count(), 0);
    assert_eq!(space.graph().edge_count(), 1);
    println!(
        "Same pitch classes, different constructions. {} and {}.",
        space.members()[0].0,
        space.neighbours_at(0).unwrap()[0].0
    );
    Ok(())
}

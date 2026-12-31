//! Which chords are next to C major?
//! Run `cargo run --locked -p music-comp-mt --example neighbours_of_c`.
//! No extra features required.
use music_comp_mt::{
    chord::{Chord, PitchContent},
    harmony::{
        semitone_apart, CommonPracticeSpace, DiatonicRelation, HarmonicCatalogue, HarmonicSpace,
    },
    neo_riemannian,
    note::Pitch,
    quintal::BaseSpace,
    scale::Mode,
};

// The tonic has one reading in each of these vocabularies.
fn show<S: HarmonicSpace>(label: &str, space: &S, name: impl Fn(&S::Member) -> String) {
    let matches = space.indices_of_content(&Chord::default());
    let [tonic] = matches.as_slice() else {
        panic!("expected one C major triad")
    };
    let neighbours = space.neighbours_at(*tonic).unwrap();
    let names = neighbours.into_iter().map(name).collect::<Vec<_>>();
    println!("{label:32} {}", names.join(", "));
}

fn name(chord: &Chord) -> String {
    format!("{} {}", chord.root(), chord.quality())
}

// List the actual exchanges, using canonical pitch-class names for both catalogues.
fn show_moves(label: &str, space: &impl HarmonicSpace, source: &dyn PitchContent) {
    let [index] = *space.indices_of_content(source).as_slice() else {
        panic!("expected one reading of the source")
    };
    let before = source.pitch_class_set();
    let moves: Vec<_> = space
        .neighbours_at(index)
        .unwrap()
        .into_iter()
        .map(|next| {
            let (from, to) = before.single_exchange(&next.pitch_class_set()).unwrap();
            format!("{}→{}", Pitch::from_u8(from), Pitch::from_u8(to))
        })
        .collect();
    println!("{label:32} {}  {}", moves.len(), moves.join(", "));
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let c = "C".parse()?;
    let key = CommonPracticeSpace::triads(c, Mode::Ionian, DiatonicRelation::OneClassApart)?;
    show("Keep two pitch classes", &key, |d| name(&d.chord));

    // Keep the very same chords. Require a semitone for the changed class.
    let steps = key.connect_by(semitone_apart);
    show("Move one class a semitone", &steps, |d| name(&d.chord));

    let fifths = CommonPracticeSpace::triads(c, Mode::Ionian, DiatonicRelation::RootFifth)?;
    show("Move the root by a fifth", &fifths, |d| name(&d.chord));

    // Change the vocabulary too. Is C minor available now?
    let across_keys = neo_riemannian::triad_space();
    show("Apply P, L or R across keys", &across_keys, name);

    // Hold both the pitch classes and the move fixed. Change only the catalogue.
    let sevenths = CommonPracticeSpace::sevenths(c, Mode::Ionian, DiatonicRelation::Semitone)?;
    let dm7 = sevenths.degree(2).unwrap();
    println!("One semitone from D–F–A–C");
    show_moves("  Diatonic sevenths in C major", &sevenths, dm7);
    show_moves("  OTH tetrads", &BaseSpace::new(), dm7);
    Ok(())
}

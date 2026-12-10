use music_comp_mt::chord::{Chord, Number, Quality};
use music_comp_mt::neo_riemannian::{transform, transform_chain, NROperation};
use music_comp_mt::note::{NoteLetter, Pitch};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let c_major = Chord::new(Pitch::new(NoteLetter::C, 0), Quality::Major, Number::Triad);
    let parallel = transform(&c_major, NROperation::P)?;
    let relative = transform(&c_major, NROperation::R)?;
    let leading = transform(&c_major, NROperation::L)?;
    assert_eq!((parallel.root(), parallel.quality()), (Pitch::new(NoteLetter::C, 0), Quality::Minor));
    assert_eq!((relative.root(), relative.quality()), (Pitch::new(NoteLetter::A, 0), Quality::Minor));
    assert_eq!((leading.root(), leading.quality()), (Pitch::new(NoteLetter::E, 0), Quality::Minor));
    let path = transform_chain(&c_major, &[NROperation::P, NROperation::R, NROperation::L])?;
    assert_eq!(path.len(), 4);
    assert_eq!(path[0], c_major);
    let seventh = Chord::new(Pitch::new(NoteLetter::C, 0), Quality::Major, Number::Seventh);
    assert!(transform(&seventh, NROperation::P).is_err());
    assert_eq!(transform_chain(&seventh, &[])?, vec![seventh]);
    Ok(())
}

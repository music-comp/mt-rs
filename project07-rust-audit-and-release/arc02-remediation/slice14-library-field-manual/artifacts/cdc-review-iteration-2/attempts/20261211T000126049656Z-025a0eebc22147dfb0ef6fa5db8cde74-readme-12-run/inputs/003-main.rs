use std::error::Error;
use music_comp_mt::chord::{Chord, Number, Quality};
use music_comp_mt::neo_riemannian::{transform, transform_chain, NROperation};
use music_comp_mt::note::{Pitch, PitchSymbol::*};

fn main() -> Result<(), Box<dyn Error>> {
let c_major = Chord::new(Pitch::from(C), Quality::Major, Number::Triad);

// P (Parallel): C major → C minor
let c_minor = transform(&c_major, NROperation::P)?;

// R (Relative): C major → A minor
let a_minor = transform(&c_major, NROperation::R)?;

// Chain operations: C major → P → R → L
let path = transform_chain(&c_major, &[NROperation::P, NROperation::R, NROperation::L])?;
assert_eq!(c_minor.root(), Pitch::from(C));
assert_eq!(a_minor.root(), Pitch::from(A));
assert_eq!(path.len(), 4);
Ok(())
}

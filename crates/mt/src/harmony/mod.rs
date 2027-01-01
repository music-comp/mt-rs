//! Diatonic chords, key comparisons and finite harmonic spaces.
//!
//! [HarmonicCatalogue] describes which musical objects are available.
//! [HarmonicSpace] adds a rule connecting them. Import both traits to
//! inspect members, compare content and follow connections.
//!
//! - Use [CommonPracticeSpace] for degrees in a key, or
//!   [crate::neo_riemannian::triad_space] for P, L and R across keys.
//! - [crate::oth::DyadSpace] connects compatible pairs.
//!   [crate::oth::HeldDyadSpace] and [crate::quintal::BaseSpace] describe
//!   one-semitone motion among partners and tetrads respectively.
//! - Build [ChordSpace] from your own constructions and rules. Use
//!   [HarmonicCatalogue::connect_by] to change the rule while keeping the
//!   same members and indices.

mod common_practice;
mod common_tones;
mod compatibility;
mod diatonic;
mod pivot;
mod space;
mod walk;

pub use common_practice::{CommonPracticeSpace, DiatonicRelation, NonDiatonicMode};
pub use common_tones::common_tones;
pub use compatibility::compatible_scales;
pub use diatonic::{diatonic_sevenths, diatonic_triads, DiatonicChord};
pub use pivot::{pivot_chords, PivotChord};
pub(crate) use space::is_semitone_exchange;
pub use space::{
    one_class_apart, semitone_apart, ChordSpace, Graph, GraphError, HarmonicCatalogue,
    HarmonicSpace,
};
pub use walk::{HarmonicWalk, WalkError, WalkStep};

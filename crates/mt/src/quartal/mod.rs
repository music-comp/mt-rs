//! Quartal stack selection and fiber direction for the shared 228-set space.
//!
//! A quartal `PcStack` stores positive upward modular steps in `{4,5,6}`.
//! `QuartalVoicedChord` marks a fiber direction while preserving ascending
//! physical MIDI voices; it does not imply fourth-sized gaps at every
//! inversion. Independent quartal set selection and dualizing a selected
//! quintal stack are separate policies.

mod centrality;
mod constructors;
mod conversion;
mod display;
mod duality;
mod error;
mod functional;
mod interval;
mod modes;
mod orbit;
mod types;
mod verification;
mod voicing;

pub use crate::quintal::{PcStack, StackError, StackKind};
pub use centrality::{quartal_orbits_by_betweenness, quartal_saddle_chords};
pub use constructors::{
    from_stacked_fourths, from_stacked_fourths_voiced, pure_quartal_stack, pure_quartal_tetrad,
    quartal_neighbors, quartal_root,
};
pub use conversion::pc_chord_quartal_intervals;
pub use display::{
    pc_to_note_name, render_pcset_dashed, render_quartal_chord_dashed, render_quartal_is,
};
pub use duality::{
    orbit_self_duality, reverse_interval_structure, t_quartal_reversal_equivalence,
    verify_all_orbits_self_dual,
};
pub use error::QuartalError;
pub use functional::{quartal_orbits_in, quartal_pathway_stops, FunctionalRegion, Pathway};
pub use interval::{
    quartal_to_quintal_interval, quartal_to_quintal_structure, quintal_to_quartal_interval,
    quintal_to_quartal_structure,
};
pub use modes::quartal_orbit_modes;
pub use orbit::QuartalOrbit;
pub use types::{QuartalIntervalStructure, QuartalVoicedChord};
pub use verification::{verify_quartal_fiber_classes, verify_quartal_universal_l1_law};
pub use voicing::{quartal_inversion_cycle, quartal_l1_distances, t_quartal, t_quartal_reverse};

/// Create a new [`BaseSpace`] — the shared 228-chord base space.
///
/// This is the same base space used by the quintal perspective. Its 228
/// `PcChord` sets and adjacency structure are perspective-independent; the
/// available quintal and quartal stack orders are separate named views.
pub fn base_space() -> BaseSpace {
    BaseSpace::new()
}

// Re-export shared infrastructure from quintal — the base space, fiber
// classes, and graph-theoretic tools are perspective-independent.
#[allow(deprecated)]
pub use crate::quintal::crossroads_chords;
pub use crate::quintal::{all_distances_from, center, diameter, distance, eccentricity};
pub use crate::quintal::{betweenness_centrality, saddle_chords};
pub use crate::quintal::{count_geodesics, geodesics, passing_chords};
pub use crate::quintal::{enumerate_all, is_adjacent};
pub use crate::quintal::{BaseSpace, FiberClass, PcChord};
pub use crate::voice_leading::min_voiced_chord_l1;

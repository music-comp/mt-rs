//! Melody harmonization with voice-led OTH chord progressions.
//!
//! Given a melody (a sequence of pitches or pitch classes), this module
//! finds the top-K chord progressions whose top voices trace out that
//! melody, ranked by least total semitone movement across all voice parts.
//! Candidate chords are drawn from the full 228-chord Open Tone Harmony
//! base space in both quintal and quartal voicings.
//!
//! # Conceptual model
//!
//! Each melody note pins the **top voice** of a four-note voiced chord.
//! For every pitch class in the melody, each legal set contributes at most
//! one selected inversion per requested perspective. The two selected cycles
//! have modular root steps in pitch-class space of {6, 7, 8} for quintal and
//! {4, 5, 6} for quartal. These selected root steps do not describe every
//! physical inversion's adjacent MIDI gaps. Seventy-six candidates per
//! perspective, or 152 together, are abstract maxima before finite MIDI
//! placement. A valid target may have fewer playable candidates.
//!
//! ## Input validation and candidate order
//!
//! A nonempty melody is processed in two input-order passes. First, every raw
//! value is checked (`PitchClasses` must be in `0..=11`; absolute `Pitches`
//! must be in `0..=127`) before any target arithmetic. Only after that whole
//! pass succeeds are signed `i16` targets computed in input order:
//! `12 * (octave + 1) + pitch_class + top_voice_offset` for pitch classes and
//! `pitch + top_voice_offset` for absolute pitches. Thus a later invalid raw
//! value is reported before an earlier target that would overflow MIDI range.
//! After all targets are valid, `k == 0` returns an empty list without
//! enumerating candidates. For `k > 0`, the first target layer with no finite
//! playable placement returns [`HarmonizeError::NoCandidatesForPosition`].
//!
//! Candidate indices follow the surviving canonical candidate order: legal
//! OTH pitch-class sets in `BaseSpace` order, the quintal candidate before its
//! paired quartal candidate for each set, with only unplayable finite
//! placements omitted. Equal-cost paths use colexicographic order: compare
//! their candidate-index sequences from the last melody position backward,
//! taking the first differing index in that surviving order. Edge cost is the
//! assignment-optimal L1 voice-leading distance
//! ([`crate::voice_leading::min_voiced_chord_l1`]).
//!
//! # Quick example
//!
//! ```
//! use music_comp_mt::harmonize::{harmonize_melody, HarmonizeOptions, MelodyInput};
//!
//! // Harmonize C–E–G (as pitch classes) with default options.
//! let results = harmonize_melody(
//!     MelodyInput::PitchClasses(vec![0, 4, 7]),
//!     HarmonizeOptions::default(),
//! )?;
//!
//! // Default K=10: up to 10 progressions, sorted by ascending movement.
//! assert!(results.len() <= 10);
//! assert!(results[0].total_movement() <= results.last().unwrap().total_movement());
//!
//! // Every chord's top voice matches the melody target.
//! for chord in results[0].chords() {
//!     assert!(chord.pitches()[3] <= 127);
//! }
//! # Ok::<(), music_comp_mt::harmonize::HarmonizeError>(())
//! ```
//!
//! # How it works
//!
//! Internally, [`harmonize_melody`] runs three stages:
//!
//! 1. **Validate and canonicalize** — reject an empty melody; validate every
//!    raw input in input order before computing any target; then compute the
//!    signed `i16` target pitches in input order using the configured offset
//!    (and octave for pitch-class input).
//! 2. **Enumerate candidates** — only when `k > 0`, find selected-cycle chords
//!    whose top voice matches each valid target, omitting only finite MIDI
//!    placements that cannot fit.
//! 3. **Top-K Viterbi** — rank paths by checked total L1 voice-leading cost,
//!    retaining the stable colex order for ties.
//!
//! # When to use this
//!
//! - **Composers** exploring voice-led harmonizations of a melodic line
//!   within the OTH sound world.
//! - **Music theorists** investigating minimal-movement paths through the
//!   228-chord quintal/quartal space.
//! - **ML and algorithmic composition** pipelines that need a ranked list
//!   of harmonization candidates as training data or generation seeds.
//!
//! # See also
//!
//! - [`crate::quintal::BaseSpace`] — the 228-chord candidate pool.
//! - [`crate::quintal::Orbit`] — the 14 T/I orbit classification.
//! - [`crate::voice_leading::min_voiced_chord_l1`] — the edge-weight function.
//! - [`crate::quintal::quintal_root`] / [`crate::quartal::quartal_root`] —
//!   canonical voicing constructors used internally.

pub(crate) mod candidates;
pub(crate) mod canonicalize;
pub mod functional;
mod viterbi;

pub use functional::{classify_trajectory, match_functional_pathways, MatchedPathway, Trajectory};

use crate::quintal::{QuintalError, VoicedChord};

/// Input melody: either pitch classes (octave-free) or absolute MIDI pitches.
///
/// Use [`MelodyInput::PitchClasses`] when you have scale degrees or pitch
/// classes without a specific octave — the octave is supplied via
/// [`HarmonizeOptions::melody_octave`]. Use [`MelodyInput::Pitches`] when
/// you already have concrete MIDI pitch numbers.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[non_exhaustive]
pub enum MelodyInput {
    /// Pitch classes in `0..=11` (C=0, C#=1, ..., B=11).
    ///
    /// The actual octave placement is determined by
    /// [`HarmonizeOptions::melody_octave`].
    PitchClasses(Vec<u8>),

    /// Absolute MIDI pitches in `0..=127` (Middle C = 60, A4 = 69).
    Pitches(Vec<u8>),
}

/// Which voicing perspective(s) to draw candidates from.
///
/// The OTH base space has two selected inversion cycles per chord. Their
/// modular root steps in pitch-class space are `{6, 7, 8}` for quintal and
/// `{4, 5, 6}` for quartal. These are selected root steps, not limits on the
/// adjacent physical MIDI intervals in a returned voicing. This enum controls
/// which selected cycles contribute candidates.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[non_exhaustive]
pub enum DualityScope {
    /// Draw candidates only from the selected quintal cycles (at most 76 per position).
    QuintalOnly,
    /// Draw candidates only from the selected derived-quartal cycles (at most 76 per position).
    QuartalOnly,
    /// Draw from both selected cycles (at most 152 per position).
    #[default]
    Both,
}

/// Configuration for [`harmonize_melody`].
///
/// Use struct-update syntax to override only the fields you need:
///
/// ```
/// use music_comp_mt::harmonize::{HarmonizeOptions, DualityScope};
///
/// let opts = HarmonizeOptions {
///     k: 5,
///     duality: DualityScope::QuintalOnly,
///     ..Default::default()
/// };
/// assert_eq!(opts.k, 5);
/// assert_eq!(opts.top_voice_offset, -12); // unchanged default
/// ```
#[derive(Debug, Clone)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct HarmonizeOptions {
    /// Semitone offset from each melody pitch to that chord's top voice.
    /// Negative pulls the harmony below the melody. Default: -12 (one octave).
    pub top_voice_offset: i8,
    /// Used only with [`MelodyInput::PitchClasses`]: the scientific octave to
    /// place the implied melody in before applying `top_voice_offset`. Default: 5.
    pub melody_octave: i8,
    /// Voicing perspective(s) to draw from. Default: [`DualityScope::Both`].
    pub duality: DualityScope,
    /// Number of distinct progressions to return, ordered by ascending total
    /// movement. Default: 10.
    pub k: usize,
}

impl Default for HarmonizeOptions {
    fn default() -> Self {
        HarmonizeOptions {
            top_voice_offset: -12,
            melody_octave: 5,
            duality: DualityScope::Both,
            k: 10,
        }
    }
}

/// A validated OTH chord progression with derived voice-leading statistics.
///
/// Each result contains one strictly ascending [`VoicedChord`] per position.
/// Its private `u32` edge costs and `u64` total are derived from those chords;
/// callers read them through immutable getters. The public factory accepts any
/// nonempty progression of legal OTH sets with arbitrary strictly ascending
/// physical spacings; harmonizer results use only the two selected inversion
/// cycles.
///
/// With the optional `serde` feature, the wire object has exactly these fields
/// in order: `chords`, `per_step_movements`, `total_movement`. Deserialization
/// rebuilds the value through the checked factory, recomputes both caches, and
/// rejects invalid/empty/non-OTH chords, missing, unknown, or duplicate fields,
/// wrong primitive types, values outside the `u32`/`u64` wire types, and any
/// supplied edge or total that differs from the recomputed value. Serde on the
/// separate error types preserves passive diagnostic payloads; those records
/// report errors rather than validating or repairing the original request.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct Harmonization {
    chords: Vec<VoicedChord>,

    per_step_movements: Vec<u32>,

    total_movement: u64,
}

impl Harmonization {
    /// Construct a result from a nonempty sequence of legal ascending OTH chords.
    ///
    /// The fixed four-voice assignment metric derives each edge cost, and a
    /// checked sum derives the total. Arbitrary legal physical spacings are
    /// accepted; membership in the harmonizer's selected cycles is not required.
    ///
    /// # Errors
    ///
    /// Returns [`HarmonizationError::EmptyProgression`] for no chords,
    /// [`HarmonizationError::Projection`] when a physical chord cannot be
    /// projected to four distinct pitch classes,
    /// [`HarmonizationError::NotOthChord`] when a projected set is outside
    /// the canonical OTH family, or [`HarmonizationError::MovementOverflow`]
    /// if the checked total cannot fit in `u64`.
    pub fn new(chords: Vec<VoicedChord>) -> Result<Self, HarmonizationError> {
        if chords.is_empty() {
            return Err(HarmonizationError::EmptyProgression);
        }

        for (position, chord) in chords.iter().enumerate() {
            let pitch_class_chord = chord
                .to_pc_chord()
                .map_err(|source| HarmonizationError::Projection { position, source })?;
            if crate::quintal::classify_orbit(&pitch_class_chord).is_none() {
                return Err(HarmonizationError::NotOthChord { position });
            }
        }

        let mut per_step_movements = Vec::with_capacity(chords.len().saturating_sub(1));
        let mut total_movement = 0u64;
        for (edge, pair) in chords.windows(2).enumerate() {
            let distance = crate::voice_leading::min_voiced_chord_l1(&pair[0], &pair[1]);
            total_movement = checked_add_movement(total_movement, distance, edge + 1)?;
            per_step_movements.push(distance);
        }

        Ok(Self {
            chords,
            per_step_movements,
            total_movement,
        })
    }

    /// Borrow the validated progression in melody-position order.
    pub fn chords(&self) -> &[VoicedChord] {
        &self.chords
    }

    /// Borrow the derived four-voice L1 cost for each adjacent chord pair.
    pub fn per_step_movements(&self) -> &[u32] {
        &self.per_step_movements
    }

    /// Return the checked sum of all per-step costs.
    pub fn total_movement(&self) -> u64 {
        self.total_movement
    }
}

#[cfg(feature = "serde")]
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct HarmonizationWire {
    chords: Vec<VoicedChord>,
    per_step_movements: Vec<u32>,
    total_movement: u64,
}

#[cfg(feature = "serde")]
impl<'de> serde::Deserialize<'de> for Harmonization {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        use serde::de::Error as _;

        let wire = <HarmonizationWire as serde::Deserialize>::deserialize(deserializer)?;
        let result = Self::new(wire.chords).map_err(D::Error::custom)?;
        if result.per_step_movements != wire.per_step_movements {
            return Err(D::Error::custom(
                "harmonization per-step movement cache does not match its chords",
            ));
        }
        if result.total_movement != wire.total_movement {
            return Err(D::Error::custom(
                "harmonization total movement cache does not match its chords",
            ));
        }
        Ok(result)
    }
}

/// Errors returned when constructing or validating a [`Harmonization`].
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum HarmonizationError {
    /// A progression must contain at least one chord.
    #[error("harmonization must contain at least one chord")]
    EmptyProgression,

    /// A chord failed conversion to its four-note pitch-class set.
    #[error("harmonization chord at position {position} could not be projected: {source}")]
    Projection {
        /// The chord's index in the input progression.
        position: usize,
        /// The underlying checked projection error.
        #[source]
        source: QuintalError,
    },

    /// A chord's pitch-class set is outside the canonical OTH family.
    #[error("harmonization chord at position {position} is not a canonical OTH chord")]
    NotOthChord {
        /// The chord's index in the input progression.
        position: usize,
    },

    /// The accumulated movement cost exceeds the `u64` total domain.
    #[error("movement total overflow at position {position}")]
    MovementOverflow {
        /// The destination chord index for the overflowing edge.
        position: usize,
    },
}

fn checked_add_movement(
    total: u64,
    distance: u32,
    position: usize,
) -> Result<u64, HarmonizationError> {
    music_comp_discrete_maths::optimisation::add_cost(total, u64::from(distance))
        .map_err(|_| HarmonizationError::MovementOverflow { position })
}

/// Errors returned by [`harmonize_melody`].
#[derive(Debug, thiserror::Error)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[non_exhaustive]
pub enum HarmonizeError {
    /// The input melody was empty. At least one note is required.
    #[error("melody must contain at least one note")]
    EmptyMelody,

    /// A pitch class in [`MelodyInput::PitchClasses`] was outside `0..=11`.
    #[error("melody pitch class {0} is outside the valid range 0..=11")]
    InvalidPitchClass(u8),

    /// An absolute MIDI request was outside the raw input range `0..=127`.
    #[error("raw midi pitch {pitch} at position {position} is outside the valid range 0..=127")]
    InvalidMidiPitch { position: usize, pitch: u8 },

    /// The computed target MIDI pitch (melody note + `top_voice_offset`) fell
    /// outside the playable range `0..=127`. The `target_midi` field contains
    /// the actual computed value (which may be negative or above 127).
    #[error(
        "target MIDI pitch {target_midi} at position {position} is out of \
         the playable range after applying top_voice_offset"
    )]
    TargetMidiOutOfRange { position: usize, target_midi: i16 },

    /// A selected cycle recipe has a different top pitch class than its target.
    #[error(
        "candidate top pitch class {actual_top_pitch_class} does not match target MIDI pitch {target_midi} at position {position}"
    )]
    CandidatePitchClassMismatch {
        position: usize,
        target_midi: u8,
        actual_top_pitch_class: u8,
    },

    /// A checked quintal root or cycle operation failed at this melody position.
    #[error("quintal operation failed at position {position}: {source}")]
    QuintalOperation {
        position: usize,
        #[source]
        source: QuintalError,
    },

    /// A checked quartal root or cycle operation failed at this melody position.
    #[error("quartal operation failed at position {position}: {source}")]
    QuartalOperation {
        position: usize,
        #[source]
        source: crate::quartal::QuartalError,
    },

    /// Construction or checked path-cost accumulation failed.
    #[error("harmonization result is invalid: {source}")]
    InvalidHarmonization {
        #[from]
        source: HarmonizationError,
    },

    /// No selected cycle recipe at this position has a playable finite MIDI placement.
    #[error(
        "no playable candidate placement for melody position {position} (top pitch {top_midi})"
    )]
    NoCandidatesForPosition { position: usize, top_midi: u8 },
}

/// Harmonize a melody with the top-K voice-led OTH chord progressions.
///
/// Each returned [`Harmonization`] has, for every melody position,
/// a [`VoicedChord`] whose top voice
/// (`pitches[3]`) equals the melody pitch at that position plus
/// [`HarmonizeOptions::top_voice_offset`]. Progressions are ranked by
/// ascending [`Harmonization::total_movement`].
///
/// The function first rejects an empty melody. It then validates every raw
/// input value in input order (`PitchClasses` in `0..=11`, absolute `Pitches`
/// in `0..=127`) before doing any target arithmetic. Consequently, a later
/// invalid raw value is returned before an earlier position whose offset
/// would make its target unplayable. After all raw values pass, it computes
/// signed `i16` target pitches in input order: `12 * (melody_octave + 1) +
/// pitch_class + top_voice_offset` for pitch classes, and `pitch +
/// top_voice_offset` for absolute pitches. A target outside `0..=127` is
/// returned only after the complete raw-validation pass. Once every target is
/// valid, `k == 0` returns an empty list without candidate enumeration. Only
/// for `k > 0` are candidate layers enumerated; the first target with no
/// playable finite placement returns `NoCandidatesForPosition`.
///
/// # Examples
///
/// ```
/// use music_comp_mt::harmonize::{harmonize_melody, HarmonizeOptions, MelodyInput};
///
/// let result = harmonize_melody(
///     MelodyInput::PitchClasses(vec![0, 4, 7]),
///     HarmonizeOptions::default(),
/// )?;
/// assert!(!result.is_empty());
/// # Ok::<(), music_comp_mt::harmonize::HarmonizeError>(())
/// ```
///
/// # Errors
///
/// - [`HarmonizeError::EmptyMelody`] — the input melody contains no notes.
/// - [`HarmonizeError::InvalidPitchClass`] — a [`MelodyInput::PitchClasses`]
///   entry is outside `0..=11`.
/// - [`HarmonizeError::InvalidMidiPitch`] — a raw absolute MIDI request is
///   outside `0..=127`, even if an offset would otherwise bring it into range.
/// - [`HarmonizeError::TargetMidiOutOfRange`] — the computed target MIDI pitch
///   (melody note + `top_voice_offset`) fell outside `0..=127`.
/// - [`HarmonizeError::QuintalOperation`] / [`HarmonizeError::QuartalOperation`]
///   — a checked reference operation failed; its typed source is preserved.
/// - [`HarmonizeError::CandidatePitchClassMismatch`] — a selected recipe did
///   not have the requested top pitch class.
/// - [`HarmonizeError::InvalidHarmonization`] — checked result construction or
///   movement accumulation failed; the typed result error is preserved.
/// - [`HarmonizeError::NoCandidatesForPosition`] — no selected cycle recipe
///   has a playable finite MIDI placement for this target and perspective.
///
/// # OTH framing
///
/// The returned progressions draw exclusively from the 228-chord OTH base
/// space. Each chord is a four-note quintal or quartal voicing; the
/// progression minimizes total semitone movement across all four voices.
///
/// ```
/// use music_comp_mt::harmonize::{
///     harmonize_melody, DualityScope, HarmonizeOptions, MelodyInput,
/// };
///
/// // Two-note melody: C then E (as MIDI, octave 5).
/// let results = harmonize_melody(
///     MelodyInput::Pitches(vec![72, 76]),
///     HarmonizeOptions { k: 3, ..Default::default() },
/// )?;
///
/// assert_eq!(results.len(), 3);
/// // Each result has exactly 2 chords (one per melody note).
/// for r in &results {
///     assert_eq!(r.chords().len(), 2);
///     assert_eq!(r.per_step_movements().len(), 1);
///     assert_eq!(r.total_movement(), u64::from(r.per_step_movements()[0]));
/// }
/// // Results are sorted by ascending movement.
/// assert!(results[0].total_movement() <= results[2].total_movement());
/// # Ok::<(), music_comp_mt::harmonize::HarmonizeError>(())
/// ```
///
/// The result's chord and cost storage is private so callers cannot forge or
/// mutate the dependent cost cache:
///
/// ```compile_fail
/// use music_comp_mt::harmonize::Harmonization;
/// use music_comp_mt::quintal::VoicedChord;
/// let chord = VoicedChord::new([48, 55, 62, 69]).unwrap();
/// let _ = Harmonization {
///     chords: vec![chord],
///     per_step_movements: vec![],
///     total_movement: 0,
/// };
/// ```
///
/// ```compile_fail
/// use music_comp_mt::harmonize::Harmonization;
/// use music_comp_mt::quintal::VoicedChord;
/// let mut result = Harmonization::new(vec![VoicedChord::new([48, 55, 62, 69]).unwrap()]).unwrap();
/// result.total_movement = 0;
/// ```
///
/// ```compile_fail
/// use music_comp_mt::harmonize::Harmonization;
/// use music_comp_mt::quintal::VoicedChord;
/// let mut result = Harmonization::new(vec![VoicedChord::new([48, 55, 62, 69]).unwrap()]).unwrap();
/// let replacement = VoicedChord::new([50, 57, 64, 71]).unwrap();
/// result.chords()[0] = replacement;
/// ```
///
/// `HarmonizeError` is non-exhaustive so downstream matches keep a future
/// fallback arm:
///
/// ```compile_fail
/// use music_comp_mt::harmonize::{harmonize_melody, HarmonizeError, HarmonizeOptions, MelodyInput};
/// let error = harmonize_melody(MelodyInput::PitchClasses(vec![]), HarmonizeOptions::default()).unwrap_err();
/// match error {
///     HarmonizeError::EmptyMelody => {}
///     HarmonizeError::InvalidPitchClass(_) => {}
///     HarmonizeError::InvalidMidiPitch { .. } => {}
///     HarmonizeError::TargetMidiOutOfRange { .. } => {}
///     HarmonizeError::CandidatePitchClassMismatch { .. } => {}
///     HarmonizeError::QuintalOperation { .. } => {}
///     HarmonizeError::QuartalOperation { .. } => {}
///     HarmonizeError::InvalidHarmonization { .. } => {}
///     HarmonizeError::NoCandidatesForPosition { .. } => {}
/// }
/// ```
///
/// `HarmonizationError` is also non-exhaustive:
///
/// ```compile_fail
/// use music_comp_mt::harmonize::{Harmonization, HarmonizationError};
/// let error = Harmonization::new(vec![]).unwrap_err();
/// match error {
///     HarmonizationError::EmptyProgression => {}
///     HarmonizationError::Projection { .. } => {}
///     HarmonizationError::NotOthChord { .. } => {}
///     HarmonizationError::MovementOverflow { .. } => {}
/// }
/// ```
pub fn harmonize_melody(
    melody: MelodyInput,
    options: HarmonizeOptions,
) -> Result<Vec<Harmonization>, HarmonizeError> {
    let targets = canonicalize::canonicalize_melody(&melody, &options)?;

    if options.k == 0 {
        return Ok(Vec::new());
    }

    let space = crate::quintal::BaseSpace::new();
    let index = candidates::CandidateIndex::new(&space);

    let mut layers: Vec<Vec<VoicedChord>> = Vec::with_capacity(targets.len());
    for (pos, &target) in targets.iter().enumerate() {
        let cands = candidates::candidates_for_top(target, options.duality, &index, pos)?;
        if cands.is_empty() {
            return Err(HarmonizeError::NoCandidatesForPosition {
                position: pos,
                top_midi: target,
            });
        }
        layers.push(cands);
    }

    viterbi::top_k_viterbi(&layers, options.k)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::quintal::VoicedChord;

    #[test]
    fn harmonization_contract_harmonization_factory_derives_costs_for_any_legal_physical_spacing() {
        let a = VoicedChord::new([48, 55, 62, 69]).unwrap();
        let b = VoicedChord::new([50, 57, 64, 71]).unwrap();
        let result = Harmonization::new(vec![a, b]).unwrap();
        assert_eq!(result.chords(), &[a, b]);
        assert_eq!(result.per_step_movements(), &[8]);
        assert_eq!(result.total_movement(), 8);

        let broader_spacing = VoicedChord::new([48, 55, 74, 81]).unwrap();
        let single = Harmonization::new(vec![broader_spacing]).unwrap();
        assert_eq!(single.chords(), &[broader_spacing]);
        assert!(single.per_step_movements().is_empty());
        assert_eq!(single.total_movement(), 0);
    }

    #[test]
    fn harmonization_contract_harmonization_factory_rejects_empty_duplicate_pc_and_non_oth_inputs()
    {
        assert_eq!(
            Harmonization::new(vec![]),
            Err(HarmonizationError::EmptyProgression)
        );
        let duplicate_pc = VoicedChord::new([0, 12, 24, 36]).unwrap();
        assert!(matches!(
            Harmonization::new(vec![duplicate_pc]),
            Err(HarmonizationError::Projection {
                position: 0,
                source: QuintalError::DuplicatePitchClasses
            })
        ));
        let non_oth = VoicedChord::new([60, 61, 62, 63]).unwrap();
        assert_eq!(
            Harmonization::new(vec![non_oth]),
            Err(HarmonizationError::NotOthChord { position: 0 })
        );
        let valid = VoicedChord::new([48, 55, 62, 69]).unwrap();
        assert!(matches!(
            Harmonization::new(vec![valid, duplicate_pc, non_oth]),
            Err(HarmonizationError::Projection {
                position: 1,
                source: QuintalError::DuplicatePitchClasses
            })
        ));
        assert!(matches!(
            Harmonization::new(vec![valid, non_oth, duplicate_pc]),
            Err(HarmonizationError::NotOthChord { position: 1 })
        ));
    }

    #[test]
    fn harmonization_contract_checked_movement_addition_uses_full_u64_domain() {
        assert_eq!(checked_add_movement(u64::MAX - 1, 1, 2), Ok(u64::MAX));
        assert_eq!(checked_add_movement(u64::MAX, 0, 2), Ok(u64::MAX));
        assert_eq!(
            checked_add_movement(u64::MAX, 1, 2),
            Err(HarmonizationError::MovementOverflow { position: 2 })
        );
    }

    #[test]
    fn harmonization_contract_test_error_display_messages() {
        let cases: Vec<(HarmonizeError, &str)> = vec![
            (
                HarmonizeError::EmptyMelody,
                "melody must contain at least one note",
            ),
            (
                HarmonizeError::InvalidPitchClass(13),
                "melody pitch class 13 is outside the valid range 0..=11",
            ),
            (
                HarmonizeError::TargetMidiOutOfRange {
                    position: 2,
                    target_midi: -7,
                },
                "target MIDI pitch -7 at position 2 is out of the playable range after applying top_voice_offset",
            ),
            (
                HarmonizeError::NoCandidatesForPosition {
                    position: 0,
                    top_midi: 60,
                },
                "no playable candidate placement for melody position 0 (top pitch 60)",
            ),
        ];
        for (err, expected) in cases {
            assert_eq!(err.to_string(), expected, "Display mismatch for {:?}", err);
        }
    }
}

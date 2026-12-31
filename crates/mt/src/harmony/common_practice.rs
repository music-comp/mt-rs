use super::{
    diatonic_sevenths, diatonic_triads, one_class_apart, semitone_apart, ChordSpace, DiatonicChord,
    Graph, HarmonicCatalogue, HarmonicSpace,
};
use crate::{note::Pitch, scale::Mode};
use music_comp_discrete_maths::cyclic::forward_distance;

/// An explicit choice of neighbourhood for a collection of scale degrees.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DiatonicRelation {
    /// Two common pitch classes for triads, three for seventh chords.
    OneClassApart,
    /// One pitch-class replacement by a semitone in either direction.
    Semitone,
    /// Root pitch classes a perfect fifth apart in either direction.
    /// Excludes a diminished fifth such as B–F.
    RootFifth,
}

impl DiatonicRelation {
    /// Test the selected relation without checking membership in a key.
    pub fn connects(self, a: &DiatonicChord, b: &DiatonicChord) -> bool {
        match self {
            Self::OneClassApart => one_class_apart(a, b),
            Self::Semitone => semitone_apart(a, b),
            Self::RootFifth => matches!(
                forward_distance(12, a.root.as_u8().into(), b.root.as_u8().into()),
                Ok(5 | 7)
            ),
        }
    }
}

/// The requested mode lies outside the seven diatonic modes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("{0} is outside the seven diatonic modes")]
pub struct NonDiatonicMode(pub Mode);

/// The diatonic part of common-practice harmony, one tonic, mode and
/// chord size at a time. Vertices retain the generated [DiatonicChord]s
/// in degree order. Index 0 is degree 1. Use [Self::degree] for 1-based input.
///
/// Choose Ionian for major and Aeolian for natural minor. The other five
/// diatonic modes are available for comparison. No raised leading tone is
/// added in minor. The relation is symmetric and implies no cadence, key
/// change, preferred progression or particular realisation of the voices.
///
/// ```
/// use music_comp_mt::{harmony::{CommonPracticeSpace, DiatonicRelation, HarmonicSpace}, scale::Mode};
/// let key = CommonPracticeSpace::triads("C".parse()?, Mode::Ionian, DiatonicRelation::OneClassApart)?;
/// let roots: Vec<_> = key.neighbours_at(0).unwrap().iter().map(|c| c.root.to_string()).collect();
/// assert_eq!(roots, ["E", "A"]);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug, Clone)]
pub struct CommonPracticeSpace {
    chords: ChordSpace<DiatonicChord>,
    mode: Mode,
    relation: DiatonicRelation,
}

impl CommonPracticeSpace {
    /// Build the seven [diatonic_triads] including diminished triads.
    ///
    /// # Errors
    /// Returns [NonDiatonicMode] for modes outside [Mode::is_diatonic].
    pub fn triads(
        tonic: Pitch,
        mode: Mode,
        relation: DiatonicRelation,
    ) -> Result<Self, NonDiatonicMode> {
        Self::build(diatonic_triads(tonic, mode), mode, relation)
    }

    /// Build the seven [diatonic_sevenths]. These tertian tetrads do
    /// not change the basic chord of the common-practice system.
    ///
    /// # Errors
    /// Returns [NonDiatonicMode] for modes outside [Mode::is_diatonic].
    pub fn sevenths(
        tonic: Pitch,
        mode: Mode,
        relation: DiatonicRelation,
    ) -> Result<Self, NonDiatonicMode> {
        Self::build(diatonic_sevenths(tonic, mode), mode, relation)
    }

    fn build(
        members: Vec<DiatonicChord>,
        mode: Mode,
        relation: DiatonicRelation,
    ) -> Result<Self, NonDiatonicMode> {
        if members.is_empty() {
            return Err(NonDiatonicMode(mode));
        }
        Ok(Self {
            chords: ChordSpace::from_relation(members, |a, b| relation.connects(a, b)),
            mode,
            relation,
        })
    }

    /// The supplied spelled tonic.
    pub fn tonic(&self) -> Pitch {
        self.members()[0].root
    }

    /// The supplied scale mode.
    pub fn mode(&self) -> Mode {
        self.mode
    }

    /// The rule used to connect degrees.
    pub fn relation(&self) -> DiatonicRelation {
        self.relation
    }

    /// Borrow the chord on a scale degree, or `None` outside 1 through 7.
    pub fn degree(&self, degree: u8) -> Option<&DiatonicChord> {
        self.members().get(usize::from(degree.checked_sub(1)?))
    }
}

impl HarmonicCatalogue for CommonPracticeSpace {
    type Member = DiatonicChord;
    fn members(&self) -> &[DiatonicChord] {
        self.chords.members()
    }
}

impl HarmonicSpace for CommonPracticeSpace {
    fn graph(&self) -> &Graph {
        self.chords.graph()
    }
}

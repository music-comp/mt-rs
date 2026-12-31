use crate::chord::{Chord, Number, Quality};
use crate::harmony::ChordSpace;
use crate::note::{transpose_pitch_class, Pitch};

/// A neo-Riemannian operation on a triad.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum NROperation {
    /// Parallel: flip major↔minor by moving the third.
    P,
    /// Relative: move to relative major/minor.
    R,
    /// Leading-tone exchange: move the root (major) or fifth (minor) by semitone.
    L,
}

/// Error for invalid neo-Riemannian operations.
#[derive(Debug)]
pub struct NRError(pub String);

impl std::error::Error for NRError {}

impl std::fmt::Display for NRError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// Apply a single neo-Riemannian transformation to a major or minor triad.
///
/// - **P** (Parallel): Same root, flip quality (C major → C minor)
/// - **R** (Relative): C major → A minor, A minor → C major
/// - **L** (Leading-tone): C major → E minor, E minor → C major
///
/// # Errors
///
/// Returns `NRError` with the message `Neo-Riemannian operations only apply
/// to major/minor triads` when `chord` is not a major or minor triad.
pub fn transform(chord: &Chord, op: NROperation) -> Result<Chord, NRError> {
    if chord.number() != Number::Triad
        || !matches!(chord.quality(), Quality::Major | Quality::Minor)
    {
        return Err(NRError(
            "Neo-Riemannian operations only apply to major/minor triads".into(),
        ));
    }

    let root_pc = chord.root().as_u8();
    let (new_root_pc, new_quality) = match (chord.quality(), op) {
        // P: same root, flip quality
        (Quality::Major, NROperation::P) => (root_pc, Quality::Minor),
        (Quality::Minor, NROperation::P) => (root_pc, Quality::Major),

        // R: major → relative minor (root down minor 3rd = +9)
        //    minor → relative major (root up minor 3rd = +3)
        (Quality::Major, NROperation::R) => (transpose_pitch_class(root_pc, 9), Quality::Minor),
        (Quality::Minor, NROperation::R) => (transpose_pitch_class(root_pc, 3), Quality::Major),

        // L: major → move root down semitone → new chord rooted on major 3rd
        //    minor → move 5th up semitone → new chord rooted on (root+8)%12
        (Quality::Major, NROperation::L) => (transpose_pitch_class(root_pc, 4), Quality::Minor),
        (Quality::Minor, NROperation::L) => (transpose_pitch_class(root_pc, 8), Quality::Major),

        _ => unreachable!(),
    };

    Ok(Chord::new(
        Pitch::from_u8(new_root_pc),
        new_quality,
        Number::Triad,
    ))
}

/// Connect all 24 major and minor triads by individual P, L and R operations.
/// Roots follow pitch-class order from C, major before minor at each root,
/// with the canonical spellings of [Pitch::from_u8]. Use [transform] to
/// select a particular operation. All three operations are involutions.
///
/// This vocabulary spans keys. For degrees in one key including its
/// diminished triad, see [crate::harmony::CommonPracticeSpace].
pub fn triad_space() -> ChordSpace<Chord> {
    let chords: Vec<_> = (0..12)
        .flat_map(|pc| {
            [Quality::Major, Quality::Minor]
                .map(|quality| Chord::new(Pitch::from_u8(pc), quality, Number::Triad))
        })
        .collect();
    let mut edges = Vec::new();
    for (i, source) in chords.iter().enumerate() {
        // Each operation exchanges qualities. Visit each edge from its major end.
        if source.quality() == Quality::Major {
            for op in [NROperation::P, NROperation::L, NROperation::R] {
                let target = transform(source, op).expect("major triad");
                let j = chords
                    .iter()
                    .position(|chord| *chord == target)
                    .expect("canonical minor triad");
                edges.push((i, j));
            }
        }
    }
    ChordSpace::from_edges(chords, &edges).expect("distinct major and minor endpoints")
}

/// Apply a chain of neo-Riemannian transformations.
/// Returns each intermediate chord (first element is the input).
///
/// # Errors
///
/// Returns the first `NRError` produced by [`transform`]. Earlier intermediate
/// chords are not returned when an operation in the chain fails. An empty
/// chain succeeds with a clone of the input and does not validate it.
pub fn transform_chain(chord: &Chord, ops: &[NROperation]) -> Result<Vec<Chord>, NRError> {
    music_comp_discrete_maths::finite::try_chain(chord.clone(), ops.iter().copied(), transform)
        .map_err(|failure| failure.error)
}

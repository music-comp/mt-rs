use crate::chord::{Chord, Number, Quality, Stack, StackStep};
use crate::note::Pitch;
use crate::scale::{Direction, Mode, RegisteredScale, Scale, ScaleType};
use music_comp_discrete_maths::traversal::differences;

/// A chord built on a scale degree with its diatonic context.
/// Deserialisation checks the degree range and agreement with the embedded
/// chord. The original scale is unavailable for verifying membership.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct DiatonicChord {
    /// Scale degree (1-7).
    pub degree: u8,
    /// Root pitch of the chord.
    pub root: Pitch,
    /// Chord quality (determined by stacking thirds from the scale).
    pub quality: Quality,
    /// Chord number (Triad or Seventh).
    pub number: Number,
    /// The chord itself.
    pub chord: Chord,
}

/// Generate diatonic triads for each degree of the given scale.
/// Only works with diatonic (7-note) modes; returns empty for others.
pub fn diatonic_triads(tonic: Pitch, mode: Mode) -> Vec<DiatonicChord> {
    build_diatonic_chords(tonic, mode, false)
}

/// Generate a tertian tetrad (seventh chord) on each degree of the given scale.
/// Only works with diatonic (7-note) modes; returns empty for others.
pub fn diatonic_sevenths(tonic: Pitch, mode: Mode) -> Vec<DiatonicChord> {
    build_diatonic_chords(tonic, mode, true)
}

fn build_diatonic_chords(tonic: Pitch, mode: Mode, sevenths: bool) -> Vec<DiatonicChord> {
    if !mode.is_diatonic() {
        return vec![];
    }

    let scale_type = ScaleType::from_mode(mode);
    let scale = match Scale::new(scale_type, tonic, 4, Some(mode), Direction::Ascending) {
        Ok(s) => s,
        Err(_) => return vec![],
    };

    let scale_notes = scale.spelled_tones();
    let degrees = &scale_notes[..7]; // omit the terminal tonic
    let registered = RegisteredScale::new(degrees.iter().map(Pitch::as_u8), tonic.as_u8().into())
        .expect("seven distinct diatonic degrees");
    let mut chords = Vec::with_capacity(7);
    for (degree_idx, &root) in degrees.iter().enumerate() {
        let start = i64::from(root.as_u8());
        let targets = [2, 4, 6].map(|offset| {
            registered
                .shift(start, offset)
                .expect("root is a scale member")
                .coordinate
        });
        let steps = differences(start, targets)
            .expect("diatonic thirds")
            .map(|gap| StackStep::third(gap as i16));
        let count = if sevenths { 3 } else { 2 };
        let stack = Stack::new(root, steps.into_iter().take(count)).expect("at least two thirds");
        let chord = Chord::diatonic(stack).expect("catalogue covers the seven diatonic modes");
        let quality = chord.quality();
        let number = chord.number();
        chords.push(DiatonicChord {
            degree: (degree_idx + 1) as u8,
            root,
            quality,
            number,
            chord,
        });
    }

    chords
}

#[cfg(feature = "serde")]
impl<'de> serde::Deserialize<'de> for DiatonicChord {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(serde::Deserialize)]
        struct Wire {
            degree: u8,
            root: Pitch,
            quality: Quality,
            number: Number,
            chord: Chord,
        }
        let Wire {
            degree,
            root,
            quality,
            number,
            chord,
        } = Wire::deserialize(deserializer)?;
        if !(1..=7).contains(&degree)
            || (root, quality, number) != (chord.root(), chord.quality(), chord.number())
        {
            return Err(serde::de::Error::custom(
                "invalid degree or inconsistent diatonic chord",
            ));
        }
        Ok(Self {
            degree,
            root,
            quality,
            number,
            chord,
        })
    }
}

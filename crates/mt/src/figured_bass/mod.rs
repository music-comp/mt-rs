use crate::chord::{Recipe, StackStep, Voice};
use crate::note::{Note, NoteLetter, Pitch};
use crate::scale::{Direction, Mode, Scale, ScaleType};

/// A single numeric figured-bass entry.
///
/// `interval` is the whole positive interval number above the bass, including
/// compound intervals such as 10 or 53. `accidental` is a signed semitone
/// delta from the key and mode default for the target note letter; it is not
/// a glyph code. A decoded interval of zero is rejected by [`realize`].
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Figure {
    /// Whole interval number above the bass, from 1 through 255.
    pub interval: u8,
    /// Signed semitone delta from the target letter's key and mode default.
    pub accidental: i8,
}

/// A passive report containing a bass note and its realized upper voices.
///
/// A value constructed by [`realize`] has voices in numeric figure order, and
/// each voice sounds strictly above its bass. The public editable fields and
/// optional serde representation do not certify those properties for an
/// arbitrary constructed or deserialized value.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Realization {
    /// The original bass note, preserved with its spelling and octave.
    pub bass: Note,
    /// Upper notes in ascending numeric interval order, not sound order.
    pub upper_voices: Vec<Note>,
}

/// A figured-bass request failed validation or could not be realized exactly.
///
/// Indices are zero-based. For [`Self::InvalidInterval`] and
/// [`Self::DuplicateInterval`], `figure_index` refers to the original
/// unsorted request list. Physical errors identify the resolved numeric
/// interval, including an interval implied by shorthand expansion.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum FiguredBassError {
    /// The bass and figure lists have different lengths.
    #[error("bass note count {bass_notes} does not match figure count {figures}")]
    LengthMismatch { bass_notes: usize, figures: usize },
    /// The key mode does not define a supported seven-letter figured-bass map.
    #[error("unsupported figured-bass key mode {0}")]
    UnsupportedKeyMode(Mode),
    /// A raw request contains interval zero.
    #[error("figure {figure_index} at bass index {bass_index} has invalid interval {interval}")]
    InvalidInterval {
        bass_index: usize,
        figure_index: usize,
        interval: u8,
    },
    /// A raw request repeats an interval number.
    #[error("figure {figure_index} at bass index {bass_index} repeats interval {interval}")]
    DuplicateInterval {
        bass_index: usize,
        figure_index: usize,
        interval: u8,
    },
    /// The final target-letter accidental cannot be represented by `Pitch`.
    #[error(
        "interval {interval} at bass index {bass_index} resolves to accidental {accidental}, outside -128..=127"
    )]
    AccidentalOutOfRange {
        bass_index: usize,
        interval: u8,
        accidental: i16,
    },
    /// The target note's written octave cannot be represented by `Note`.
    #[error(
        "interval {interval} at bass index {bass_index} resolves to written octave {octave}, outside 0..=255"
    )]
    OctaveOutOfRange {
        bass_index: usize,
        interval: u8,
        octave: u16,
    },
    /// The exact written target does not sound strictly above its bass.
    #[error(
        "interval {interval} at bass index {bass_index} sounds at {upper_semitones}, not above bass sound {bass_semitones}"
    )]
    NotAboveBass {
        bass_index: usize,
        interval: u8,
        bass_semitones: i16,
        upper_semitones: i16,
    },
}

/// Realize numeric figured-bass requests as exact spelled notes.
///
/// The complete distinct interval list selects shorthand as a whole; its
/// numbers are retained even when compound, and explicit accidental deltas
/// remain attached to their figures. Returned notes preserve the bass's
/// spelling and written staff interval and are ordered by numeric interval.
///
/// # Examples
///
/// ```
/// use music_comp_mt::figured_bass::{realize, Figure};
/// use music_comp_mt::note::{Note, NoteLetter, Pitch};
/// use music_comp_mt::scale::Mode;
///
/// let bass = [Note::new(Pitch::new(NoteLetter::G, 0), 3)];
/// let figures = vec![vec![Figure { interval: 6, accidental: 0 },
///                       Figure { interval: 4, accidental: 0 }]];
/// let result = realize(&bass, &figures, Pitch::new(NoteLetter::C, 0), Mode::Ionian)?;
/// assert_eq!(result[0].upper_voices, [
///     Note::new(Pitch::new(NoteLetter::C, 0), 4),
///     Note::new(Pitch::new(NoteLetter::E, 0), 4),
/// ]);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
///
/// # Errors
///
/// Returns [`FiguredBassError::LengthMismatch`] before any other validation,
/// then [`FiguredBassError::UnsupportedKeyMode`] for modes without a supported
/// seven-letter pattern. Each list is checked for invalid intervals and
/// duplicates before any list is expanded or any bass position is realized.
/// For a target note, final accidental range is checked before written octave
/// range, which is checked before strict sound-above-bass. No partial result is
/// returned.
///
/// Error indices are zero-based. `figure_index` for
/// [`FiguredBassError::InvalidInterval`] and
/// [`FiguredBassError::DuplicateInterval`] refers to the figure's position in
/// the original, unsorted request list. Physical errors report the resolved
/// numeric interval, including an interval implied by shorthand expansion.
pub fn realize(
    bass_notes: &[Note],
    figures: &[Vec<Figure>],
    key_tonic: Pitch,
    key_mode: Mode,
) -> Result<Vec<Realization>, FiguredBassError> {
    let recipes = recipes(bass_notes, figures, key_tonic, key_mode)?;
    Ok(recipes
        .into_iter()
        .map(|recipe| {
            let mut notes = recipe
                .notes()
                .expect("validated figure spellings and registers")
                .into_iter();
            Realization {
                bass: notes.next().expect("bass starts each recipe"),
                upper_voices: notes.collect(),
            }
        })
        .collect())
}

/// Resolve the key and shorthand as in [realize], retaining every upper
/// voice's directed interval from position zero (the given bass).
/// Replaying with a new bass keeps the resolved intervals. Call this
/// function again to interpret the figures in a new key.
///
/// # Errors
/// Returns the same validation and written register errors as [realize].
pub fn recipes(
    bass_notes: &[Note],
    figures: &[Vec<Figure>],
    key_tonic: Pitch,
    key_mode: Mode,
) -> Result<Vec<Recipe>, FiguredBassError> {
    if bass_notes.len() != figures.len() {
        return Err(FiguredBassError::LengthMismatch {
            bass_notes: bass_notes.len(),
            figures: figures.len(),
        });
    }

    if !supports_key_mode(key_mode) {
        return Err(FiguredBassError::UnsupportedKeyMode(key_mode));
    }

    if bass_notes.is_empty() {
        return Ok(Vec::new());
    }

    for (bass_index, list) in figures.iter().enumerate() {
        for (figure_index, figure) in list.iter().enumerate() {
            if figure.interval == 0 {
                return Err(FiguredBassError::InvalidInterval {
                    bass_index,
                    figure_index,
                    interval: figure.interval,
                });
            }
        }

        let mut seen = [false; 256];
        for (figure_index, figure) in list.iter().enumerate() {
            let interval_index = usize::from(figure.interval);
            if seen[interval_index] {
                return Err(FiguredBassError::DuplicateInterval {
                    bass_index,
                    figure_index,
                    interval: figure.interval,
                });
            }
            seen[interval_index] = true;
        }
    }

    let key_defaults = key_letter_defaults(key_tonic, key_mode);
    let mut results = Vec::with_capacity(bass_notes.len());

    for (bass_index, (bass, figure_list)) in bass_notes.iter().zip(figures).enumerate() {
        let intervals = resolve_figures(figure_list);
        let mut voices = Vec::with_capacity(intervals.len() + 1);
        voices.push(Voice::Start(bass.clone()));
        for (interval, delta) in intervals {
            // Figure intervals are nonzero after validation.
            let (carry, position) = music_comp_discrete_maths::cyclic::translate_with_carry(
                7,
                u32::from(bass.pitch.letter as u8),
                i64::from(interval) - 1,
            )
            .expect("a note letter is canonical");
            let letter_index = u8::try_from(position).expect("a letter index is below seven");
            let octave =
                i32::from(bass.octave) + i32::try_from(carry).expect("a byte figure fits in i32");
            let accidental = key_defaults[usize::from(letter_index)] + i32::from(delta);

            if !(-128..=127).contains(&accidental) {
                return Err(FiguredBassError::AccidentalOutOfRange {
                    bass_index,
                    interval,
                    accidental: accidental as i16,
                });
            }
            if !(0..=255).contains(&octave) {
                return Err(FiguredBassError::OctaveOutOfRange {
                    bass_index,
                    interval,
                    octave: octave as u16,
                });
            }

            let step = StackStep::figure(bass.pitch, interval, accidental as i8);
            if step.semitones <= 0 {
                let bass_semitones = bass.absolute_semitones();
                return Err(FiguredBassError::NotAboveBass {
                    bass_index,
                    interval,
                    bass_semitones,
                    upper_semitones: bass_semitones + step.semitones,
                });
            }
            voices.push(Voice::from_voice(0, step));
        }

        results.push(Recipe::new(voices).expect("all figures refer to the bass"));
    }

    Ok(results)
}

fn supports_key_mode(mode: Mode) -> bool {
    matches!(
        mode,
        Mode::Ionian
            | Mode::Dorian
            | Mode::Phrygian
            | Mode::Lydian
            | Mode::Mixolydian
            | Mode::Aeolian
            | Mode::Locrian
            | Mode::HarmonicMinor
            | Mode::MelodicMinor
    )
}

fn resolve_figures(figures: &[Figure]) -> Vec<(u8, i8)> {
    let mut explicit: Vec<(u8, i8)> = figures
        .iter()
        .map(|figure| (figure.interval, figure.accidental))
        .collect();
    explicit.sort_by_key(|(interval, _)| *interval);

    let numbers: Vec<u8> = explicit.iter().map(|(interval, _)| *interval).collect();
    let explicit_delta = |interval| {
        explicit
            .iter()
            .find(|(number, _)| *number == interval)
            .map(|(_, delta)| *delta)
            .unwrap_or(0)
    };
    let entry = |interval, delta| (interval, delta);

    match numbers.as_slice() {
        [] => vec![entry(3, 0), entry(5, 0)],
        [3] => vec![entry(3, explicit_delta(3)), entry(5, 0)],
        [5] => vec![entry(3, 0), entry(5, explicit_delta(5))],
        [6] | [3, 6] => vec![entry(3, explicit_delta(3)), entry(6, explicit_delta(6))],
        [4, 6] => vec![entry(4, explicit_delta(4)), entry(6, explicit_delta(6))],
        [7] | [3, 5, 7] => vec![
            entry(3, explicit_delta(3)),
            entry(5, explicit_delta(5)),
            entry(7, explicit_delta(7)),
        ],
        [3, 5] => vec![entry(3, explicit_delta(3)), entry(5, explicit_delta(5))],
        [5, 6] | [3, 5, 6] => vec![
            entry(3, explicit_delta(3)),
            entry(5, explicit_delta(5)),
            entry(6, explicit_delta(6)),
        ],
        [3, 4] | [3, 4, 6] => vec![
            entry(3, explicit_delta(3)),
            entry(4, explicit_delta(4)),
            entry(6, explicit_delta(6)),
        ],
        [2] | [2, 4] | [2, 4, 6] => vec![
            entry(2, explicit_delta(2)),
            entry(4, explicit_delta(4)),
            entry(6, explicit_delta(6)),
        ],
        _ => explicit,
    }
}

fn key_letter_defaults(key_tonic: Pitch, mode: Mode) -> [i32; 7] {
    let scale = Scale::new(
        ScaleType::from_mode(mode),
        key_tonic,
        0,
        Some(mode),
        Direction::Ascending,
    )
    .expect("supported figured-bass modes have a compatible seven-step pattern");
    let steps = scale.intervals();
    debug_assert_eq!(steps.len(), 7);

    let anchor_sound = i32::from(Note::new(key_tonic, 0).absolute_semitones());
    let mut defaults = [0; 7];
    let prefixes = scale.absolute_intervals();

    for (degree, prefix) in prefixes.iter().enumerate() {
        let (carry, position) = music_comp_discrete_maths::cyclic::translate_with_carry(
            7,
            u32::from(key_tonic.letter as u8),
            degree as i64,
        )
        .expect("a note letter is canonical");
        let letter_index = u8::try_from(position).expect("a letter index is below seven");
        let natural_octave =
            u8::try_from(carry).expect("a seven-degree scale spans at most one octave");
        let letter = NoteLetter::from_index(letter_index);
        let natural_reference = Note::new(Pitch::new(letter, 0), natural_octave);
        defaults[usize::from(letter_index)] = anchor_sound + i32::from(prefix.semitone_count)
            - i32::from(natural_reference.absolute_semitones());
    }

    defaults
}

#[cfg(test)]
mod tests {
    use super::{key_letter_defaults, resolve_figures, Figure};
    use crate::note::{NoteLetter, Pitch};
    use crate::scale::Mode;

    fn figure(interval: u8, accidental: i8) -> Figure {
        Figure {
            interval,
            accidental,
        }
    }

    #[test]
    fn figured_bass_contract_helper_complete_list_expansion() {
        assert_eq!(resolve_figures(&[]), [(3, 0), (5, 0)]);
        assert_eq!(resolve_figures(&[figure(6, 1)]), [(3, 0), (6, 1)]);
        assert_eq!(
            resolve_figures(&[figure(6, 1), figure(4, -1)]),
            [(4, -1), (6, 1)]
        );
        assert_eq!(
            resolve_figures(&[figure(3, 1), figure(4, -1)]),
            [(3, 1), (4, -1), (6, 0)]
        );
        assert_eq!(resolve_figures(&[figure(53, 0)]), [(53, 0)]);
        assert_eq!(
            resolve_figures(&[figure(10, 0), figure(3, 0)]),
            [(3, 0), (10, 0)]
        );
        assert_eq!(
            resolve_figures(&[figure(10, 0), figure(4, 0), figure(3, 0)]),
            [(3, 0), (4, 0), (10, 0)]
        );
    }

    #[test]
    fn figured_bass_contract_helper_nine_key_letter_maps() {
        let modes = [
            (Mode::Ionian, [0, 0, 0, 0, 0, 0, 0]),
            (Mode::Dorian, [0, 0, -1, 0, 0, 0, -1]),
            (Mode::Phrygian, [0, -1, -1, 0, 0, -1, -1]),
            (Mode::Lydian, [0, 0, 0, 1, 0, 0, 0]),
            (Mode::Mixolydian, [0, 0, 0, 0, 0, 0, -1]),
            (Mode::Aeolian, [0, 0, -1, 0, 0, -1, -1]),
            (Mode::Locrian, [0, -1, -1, 0, -1, -1, -1]),
            (Mode::HarmonicMinor, [0, 0, -1, 0, 0, -1, 0]),
            (Mode::MelodicMinor, [0, 0, -1, 0, 0, 0, 0]),
        ];
        for (mode, expected) in modes {
            assert_eq!(
                key_letter_defaults(Pitch::new(NoteLetter::C, 0), mode),
                expected
            );
        }
    }
}

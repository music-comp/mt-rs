use crate::note::Note;

/// A counterpoint rule violation.
///
/// Values returned by [`check_first_species`] use zero-based positions in the
/// analyzed input and one of its documented rule identifiers. This public
/// record is intentionally passive: callers may construct or deserialize
/// other values without those guarantees.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Violation {
    /// Beat position (0-indexed).
    pub position: usize,
    /// Rule identifier.
    pub rule: String,
    /// Human-readable explanation.
    pub description: String,
}

/// Result of a counterpoint check.
///
/// The checker returns `valid == violations.is_empty()`. This public record
/// remains passive when constructed or deserialized by a caller.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct CounterpointResult {
    pub valid: bool,
    pub violations: Vec<Violation>,
}

/// The input shape prevents a first-species counterpoint check.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum CounterpointError {
    /// The cantus firmus and counterpoint have different note counts.
    #[error("counterpoint length mismatch: cantus firmus has {cantus_firmus} notes, counterpoint has {counterpoint} notes")]
    LengthMismatch {
        cantus_firmus: usize,
        counterpoint: usize,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum IntervalFamily {
    UnisonOctave,
    Third,
    Fifth,
    Sixth,
    Dissonant,
}

#[derive(Debug, Clone, Copy)]
struct VerticalInterval {
    family: IntervalFamily,
    /// Canonical upper-written voice minus lower-written voice, in sound.
    signed_sound: i32,
    /// Canonical upper-written voice minus lower-written voice, in staff steps.
    staff_steps: i32,
}

fn sound(note: &Note) -> i32 {
    i32::from(note.absolute_semitones())
}

fn staff_coordinate(note: &Note) -> i32 {
    7 * i32::from(note.octave) + note.pitch.letter as i32
}

fn interval_family(staff_steps: i32, signed_sound: i32) -> IntervalFamily {
    // vertical_interval orders the written voices before taking the difference.
    let (carry, position) =
        music_comp_discrete_maths::cyclic::translate_with_carry(7, 0, i64::from(staff_steps))
            .expect("zero is canonical for seven letters");
    let q = i32::try_from(carry).expect("staff coordinates fit in i32");
    let r = i32::try_from(position).expect("a letter index is below seven");
    match r {
        0 if signed_sound == 12 * q => IntervalFamily::UnisonOctave,
        4 if signed_sound == 12 * q + 7 => IntervalFamily::Fifth,
        2 if signed_sound == 12 * q + 3 || signed_sound == 12 * q + 4 => IntervalFamily::Third,
        5 if signed_sound == 12 * q + 8 || signed_sound == 12 * q + 9 => IntervalFamily::Sixth,
        _ => IntervalFamily::Dissonant,
    }
}

fn vertical_interval(cantus_firmus: &Note, counterpoint: &Note) -> VerticalInterval {
    let cf_staff = staff_coordinate(cantus_firmus);
    let cp_staff = staff_coordinate(counterpoint);
    let cf_sound = sound(cantus_firmus);
    let cp_sound = sound(counterpoint);
    let (lower_staff, upper_staff, lower_sound, upper_sound) =
        if (cf_staff, cf_sound) <= (cp_staff, cp_sound) {
            (cf_staff, cp_staff, cf_sound, cp_sound)
        } else {
            (cp_staff, cf_staff, cp_sound, cf_sound)
        };
    let staff_steps = upper_staff - lower_staff;
    let signed_sound = upper_sound - lower_sound;
    VerticalInterval {
        family: interval_family(staff_steps, signed_sound),
        signed_sound,
        staff_steps,
    }
}

fn is_consonant(family: IntervalFamily) -> bool {
    family != IntervalFamily::Dissonant
}

fn is_opening(cantus_firmus: &Note, counterpoint: &Note) -> bool {
    let interval = vertical_interval(cantus_firmus, counterpoint);
    match (interval.staff_steps, interval.signed_sound) {
        (0, 0) | (7, 12) => true,
        (4, 7) => sound(counterpoint) > sound(cantus_firmus),
        _ => false,
    }
}

fn is_closing(cantus_firmus: &Note, counterpoint: &Note) -> bool {
    let interval = vertical_interval(cantus_firmus, counterpoint);
    matches!(
        (interval.staff_steps, interval.signed_sound),
        (0, 0) | (7, 12)
    )
}

fn direction(from: i32, to: i32) -> i8 {
    match to.cmp(&from) {
        std::cmp::Ordering::Less => -1,
        std::cmp::Ordering::Equal => 0,
        std::cmp::Ordering::Greater => 1,
    }
}

fn push_violation(
    violations: &mut Vec<Violation>,
    position: usize,
    rule: &str,
    description: String,
) {
    violations.push(Violation {
        position,
        rule: rule.into(),
        description,
    });
}

/// Check equally sized symbolic voices against exactly five first-species
/// predicates: vertical consonance, opening, closing, parallel perfect
/// intervals, and voice crossing. This is a bounded rule check, not a full
/// species-counterpoint style validator.
///
/// Vertical quality uses the complete signed written interval after ordering
/// the notes by staff position and sound. It is not reduced to pitch class or
/// octave family: a written fourth remains dissonant, as do reversed-sound or
/// altered lookalikes. Proper written thirds, sixths, and perfect interval
/// families remain consonant at compound spans.
///
/// The opening accepts a perfect unison, a perfect octave on either side, or
/// a perfect fifth only when the counterpoint sounds above the cantus firmus.
/// The closing accepts only a perfect unison or a single perfect octave on
/// either side. Both endpoint predicates are checked even for a singleton;
/// fifths are not closing intervals, and compound twelfths or fifteenths do
/// not substitute for the required single octave.
///
/// A parallel-perfect finding requires both voices to move in the same
/// nonzero sounding direction and retain the same perfect family, including
/// octave displacement within that family. Stationary, oblique, contrary, or
/// different-family motion is excluded. The check makes no claim about
/// direct or hidden perfect intervals, all-consecutive-perfect rules,
/// antiparallel motion, or other full-style constraints.
///
/// Voice crossing tracks the first strict sounding side of the cantus firmus.
/// Equal-sounding notes touch neither side and do not reset that reference;
/// the detector does not impose a general no-overlap rule.
///
/// Findings are ordered by category: vertical dissonance and crossing in
/// beat order, then opening, closing, and parallel-perfect findings in beat
/// order. Each returned position is the zero-based index in the analyzed
/// input. `CounterpointResult` is passive when externally constructed or
/// deserialized; only a result returned by this function carries these
/// checking guarantees. `valid` means that no one of these five predicates
/// found a violation. A musical violation is still `Ok` with `valid == false`.
/// The only error is unequal input lengths. Notes remain symbolic values and
/// are not constrained to MIDI's playable range; equal empty slices retain
/// their empty-valid-report compatibility.
///
/// # Examples
///
/// ```
/// use music_comp_mt::counterpoint::check_first_species;
/// use music_comp_mt::note::{Note, NoteLetter, Pitch};
///
/// let note = |letter, octave| Note::new(Pitch::new(letter, 0), octave);
/// let cf = [
///     note(NoteLetter::C, 4), note(NoteLetter::D, 4), note(NoteLetter::E, 4),
///     note(NoteLetter::D, 4), note(NoteLetter::C, 4),
/// ];
/// let cp = [
///     note(NoteLetter::C, 5), note(NoteLetter::B, 4), note(NoteLetter::C, 5),
///     note(NoteLetter::B, 4), note(NoteLetter::C, 5),
/// ];
/// let result = check_first_species(&cf, &cp).unwrap();
/// assert!(result.valid);
/// assert!(result.violations.is_empty());
/// ```
///
/// # Errors
///
/// Returns [`CounterpointError::LengthMismatch`] exactly when the input
/// slices have different lengths. Equal-length musical material always
/// returns `Ok`, including passages with rule violations.
pub fn check_first_species(
    cantus_firmus: &[Note],
    counterpoint: &[Note],
) -> Result<CounterpointResult, CounterpointError> {
    if cantus_firmus.len() != counterpoint.len() {
        return Err(CounterpointError::LengthMismatch {
            cantus_firmus: cantus_firmus.len(),
            counterpoint: counterpoint.len(),
        });
    }

    let mut violations = Vec::new();
    let mut fixed_side = None;
    for (position, (cf, cp)) in cantus_firmus.iter().zip(counterpoint).enumerate() {
        let interval = vertical_interval(cf, cp);
        if !is_consonant(interval.family) {
            push_violation(
                &mut violations,
                position,
                "dissonance",
                format!(
                    "Dissonant written interval at position {position} (staff steps {}, signed sound {:+})",
                    interval.staff_steps, interval.signed_sound
                ),
            );
        }

        let side = direction(sound(cf), sound(cp));
        if side != 0 {
            match fixed_side {
                None => fixed_side = Some(side),
                Some(initial_side) if side != initial_side => push_violation(
                    &mut violations,
                    position,
                    "voice_crossing",
                    format!("Voice changed sides relative to its first strict sounding separation at position {position}"),
                ),
                Some(_) => {}
            }
        }
    }

    if let (Some(cf), Some(cp)) = (cantus_firmus.first(), counterpoint.first()) {
        if !is_opening(cf, cp) {
            push_violation(
                &mut violations,
                0,
                "opening",
                "Opening interval must be an allowed perfect consonance".into(),
            );
        }
    }
    if let (Some(cf), Some(cp)) = (cantus_firmus.last(), counterpoint.last()) {
        let position = cantus_firmus.len() - 1;
        if !is_closing(cf, cp) {
            push_violation(
                &mut violations,
                position,
                "closing",
                "Closing interval must be a perfect unison or single octave".into(),
            );
        }
    }

    for position in 1..cantus_firmus.len() {
        let cf_direction = direction(
            sound(&cantus_firmus[position - 1]),
            sound(&cantus_firmus[position]),
        );
        let cp_direction = direction(
            sound(&counterpoint[position - 1]),
            sound(&counterpoint[position]),
        );
        if cf_direction == 0 || cf_direction != cp_direction {
            continue;
        }
        let previous = vertical_interval(&cantus_firmus[position - 1], &counterpoint[position - 1]);
        let current = vertical_interval(&cantus_firmus[position], &counterpoint[position]);
        if previous.family == current.family
            && matches!(
                previous.family,
                IntervalFamily::UnisonOctave | IntervalFamily::Fifth
            )
        {
            push_violation(
                &mut violations,
                position,
                "parallel_perfect",
                format!("Same-direction motion preserves the same perfect interval family at positions {}-{position}", position - 1),
            );
        }
    }

    Ok(CounterpointResult {
        valid: violations.is_empty(),
        violations,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::note::{NoteLetter, Pitch};

    fn n(letter: NoteLetter, accidental: i8, octave: u8) -> Note {
        Note::new(Pitch::new(letter, accidental), octave)
    }

    #[test]
    fn counterpoint_contract_quality_uses_written_interval_and_signed_sound() {
        let cases = [
            (
                n(NoteLetter::C, 0, 4),
                n(NoteLetter::E, 0, 4),
                2,
                4,
                IntervalFamily::Third,
            ),
            (
                n(NoteLetter::C, 0, 4),
                n(NoteLetter::F, -1, 4),
                3,
                4,
                IntervalFamily::Dissonant,
            ),
            (
                n(NoteLetter::C, 0, 4),
                n(NoteLetter::F, 0, 4),
                3,
                5,
                IntervalFamily::Dissonant,
            ),
            (
                n(NoteLetter::C, 0, 4),
                n(NoteLetter::E, 0, 5),
                9,
                16,
                IntervalFamily::Third,
            ),
            (
                n(NoteLetter::C, 0, 4),
                n(NoteLetter::E, 12, 4),
                2,
                16,
                IntervalFamily::Dissonant,
            ),
            (
                n(NoteLetter::C, 0, 4),
                n(NoteLetter::E, -8, 4),
                2,
                -4,
                IntervalFamily::Dissonant,
            ),
            (
                n(NoteLetter::C, 0, 4),
                n(NoteLetter::G, 0, 5),
                11,
                19,
                IntervalFamily::Fifth,
            ),
            (
                n(NoteLetter::C, 0, 4),
                n(NoteLetter::C, 0, 6),
                14,
                24,
                IntervalFamily::UnisonOctave,
            ),
            (
                n(NoteLetter::C, 0, 0),
                n(NoteLetter::E, 0, 255),
                1787,
                3064,
                IntervalFamily::Third,
            ),
            (
                n(NoteLetter::B, 1, 3),
                n(NoteLetter::C, 0, 4),
                1,
                0,
                IntervalFamily::Dissonant,
            ),
            (
                n(NoteLetter::B, 0, 3),
                n(NoteLetter::C, -1, 4),
                1,
                0,
                IntervalFamily::Dissonant,
            ),
        ];
        for (left, right, expected_staff, expected_sound, expected_family) in cases {
            for interval in [
                vertical_interval(&left, &right),
                vertical_interval(&right, &left),
            ] {
                assert_eq!(interval.staff_steps, expected_staff);
                assert_eq!(interval.signed_sound, expected_sound);
                assert_eq!(interval.family, expected_family);
            }
        }
    }

    #[test]
    fn counterpoint_contract_full_span_and_enharmonic_sound_are_safe() {
        let c0 = n(NoteLetter::C, 0, 0);
        let c22 = n(NoteLetter::C, 0, 22);
        let span = vertical_interval(&c0, &c22);
        assert_eq!(span.staff_steps, 154);
        assert_eq!(span.signed_sound, 264);
        assert_eq!(span.family, IntervalFamily::UnisonOctave);
        assert_eq!(sound(&c0), 12);
        assert_eq!(sound(&c22), 276);
        assert_eq!(sound(&n(NoteLetter::C, -1, 4)), 59);
        assert_eq!(sound(&n(NoteLetter::B, 1, 3)), 60);
        assert_eq!(sound(&n(NoteLetter::B, 1, 4)), 72);
        let cf = [n(NoteLetter::C, -1, 4), n(NoteLetter::C, 0, 4)];
        let cp = [n(NoteLetter::B, 0, 3), n(NoteLetter::G, 0, 4)];
        let result = check_first_species(&cf, &cp).unwrap();
        assert!(!result.violations.iter().any(|v| v.rule == "voice_crossing"));
    }

    #[test]
    fn counterpoint_contract_endpoint_roles_and_singletons() {
        let c4 = n(NoteLetter::C, 0, 4);
        assert!(is_opening(&c4, &c4));
        assert!(is_closing(&c4, &c4));
        assert!(is_opening(&c4, &n(NoteLetter::C, 0, 5)));
        assert!(is_opening(&n(NoteLetter::C, 0, 5), &c4));
        assert!(is_opening(&c4, &n(NoteLetter::G, 0, 4)));
        assert!(!is_opening(
            &n(NoteLetter::C, 0, 5),
            &n(NoteLetter::F, 0, 4)
        ));
        assert!(!is_closing(&c4, &n(NoteLetter::G, 0, 4)));
        assert!(!is_closing(&c4, &n(NoteLetter::G, 0, 5)));
        let reversed_written_octave = n(NoteLetter::C, -24, 5);
        let relation = vertical_interval(&c4, &reversed_written_octave);
        assert_eq!(relation.staff_steps, 7);
        assert_eq!(relation.signed_sound, -12);
        assert_eq!(relation.family, IntervalFamily::Dissonant);
        assert_eq!(
            vertical_interval(&reversed_written_octave, &c4).staff_steps,
            relation.staff_steps
        );
        assert_eq!(
            vertical_interval(&reversed_written_octave, &c4).signed_sound,
            relation.signed_sound
        );
        assert_eq!(
            vertical_interval(&reversed_written_octave, &c4).family,
            relation.family
        );
        assert!(!is_opening(&c4, &reversed_written_octave));
        assert!(!is_closing(&c4, &reversed_written_octave));
        assert!(!is_opening(&reversed_written_octave, &c4));
        assert!(!is_closing(&reversed_written_octave, &c4));
        assert_eq!(
            check_first_species(std::slice::from_ref(&c4), &[n(NoteLetter::G, 0, 4)])
                .unwrap()
                .violations
                .iter()
                .map(|v| v.rule.as_str())
                .collect::<Vec<_>>(),
            ["closing"]
        );
        assert_eq!(
            check_first_species(&[n(NoteLetter::C, 0, 5)], &[n(NoteLetter::F, 0, 4)])
                .unwrap()
                .violations
                .iter()
                .map(|v| v.rule.as_str())
                .collect::<Vec<_>>(),
            ["opening", "closing"]
        );
    }

    #[test]
    fn counterpoint_contract_parallel_motion_uses_sound_direction_and_family() {
        let fifths = check_first_species(
            &[n(NoteLetter::C, 0, 4), n(NoteLetter::D, 0, 4)],
            &[n(NoteLetter::G, 0, 4), n(NoteLetter::A, 0, 4)],
        )
        .unwrap();
        assert!(fifths
            .violations
            .iter()
            .any(|v| v.rule == "parallel_perfect"));
        let octave_displacement = check_first_species(
            &[n(NoteLetter::C, 0, 4), n(NoteLetter::D, 0, 4)],
            &[n(NoteLetter::G, 0, 4), n(NoteLetter::A, 0, 5)],
        )
        .unwrap();
        assert!(octave_displacement
            .violations
            .iter()
            .any(|v| v.rule == "parallel_perfect"));
        let oblique = check_first_species(
            &[n(NoteLetter::C, 0, 4), n(NoteLetter::C, 0, 4)],
            &[n(NoteLetter::G, 0, 4), n(NoteLetter::G, 0, 5)],
        )
        .unwrap();
        assert!(!oblique
            .violations
            .iter()
            .any(|v| v.rule == "parallel_perfect"));
    }

    #[test]
    fn counterpoint_contract_length_error_is_typed_and_descriptive() {
        let error = check_first_species(&[n(NoteLetter::C, 0, 4)], &[]).unwrap_err();
        assert_eq!(
            error,
            CounterpointError::LengthMismatch {
                cantus_firmus: 1,
                counterpoint: 0
            }
        );
        assert_eq!(
            error.to_string(),
            "counterpoint length mismatch: cantus firmus has 1 notes, counterpoint has 0 notes"
        );
        assert!(std::error::Error::source(&error).is_none());
        fn assert_send_sync_static<T: Send + Sync + 'static>() {}
        assert_send_sync_static::<CounterpointError>();
        let clone = error.clone();
        assert_eq!(error, clone);
        assert!(format!("{error:?}").contains("LengthMismatch"));
    }

    #[test]
    fn counterpoint_contract_report_order_and_empty_compatibility() {
        let empty = check_first_species(&[], &[]).unwrap();
        assert!(empty.valid && empty.violations.is_empty());
        let ordered = check_first_species(
            &[
                n(NoteLetter::C, 0, 4),
                n(NoteLetter::D, 0, 4),
                n(NoteLetter::E, 0, 4),
            ],
            &[
                n(NoteLetter::G, 0, 4),
                n(NoteLetter::A, 0, 4),
                n(NoteLetter::D, 0, 4),
            ],
        )
        .unwrap();
        assert_eq!(
            ordered
                .violations
                .iter()
                .map(|v| (v.position, v.rule.as_str()))
                .collect::<Vec<_>>(),
            [
                (2, "dissonance"),
                (2, "voice_crossing"),
                (2, "closing"),
                (1, "parallel_perfect")
            ]
        );
        assert!(!ordered.valid);
    }
}

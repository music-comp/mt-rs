use crate::analysis::{roman_numeral, RomanNumeral};
use crate::chord::Chord;
use crate::harmony::diatonic_triads;
use crate::note::Pitch;
use crate::scale::Mode;
use music_comp_discrete_maths::choice::IncidenceIndex;

/// A chord that is diatonic to two different keys.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct PivotChord {
    pub chord: Chord,
    pub roman_in_a: RomanNumeral,
    pub roman_in_b: RomanNumeral,
}

/// Find chords that are diatonic to both keys.
/// Matches by pitch-class set content.
pub fn pivot_chords(
    key_a_tonic: Pitch,
    key_a_mode: Mode,
    key_b_tonic: Pitch,
    key_b_mode: Mode,
) -> Vec<PivotChord> {
    let chords_a = diatonic_triads(key_a_tonic, key_a_mode);
    let chords_b = diatonic_triads(key_b_tonic, key_b_mode);

    let mut results = Vec::new();

    let sets_b = IncidenceIndex::new(chords_b.iter().map(|dc| {
        [crate::set_class::cyclic_set(
            dc.chord.pitch_classes_in_chord_order(),
        )]
    }));
    for dc_a in &chords_a {
        let pcs_a = crate::set_class::cyclic_set(dc_a.chord.pitch_classes_in_chord_order());
        for &position in sets_b.positions(&pcs_a) {
            let dc_b = &chords_b[position];
            if let (Some(rn_a), Some(rn_b)) = (
                roman_numeral(key_a_tonic, key_a_mode, &dc_a.chord),
                roman_numeral(key_b_tonic, key_b_mode, &dc_b.chord),
            ) {
                results.push(PivotChord {
                    chord: dc_a.chord.clone(),
                    roman_in_a: rn_a,
                    roman_in_b: rn_b,
                });
            }
        }
    }

    results
}

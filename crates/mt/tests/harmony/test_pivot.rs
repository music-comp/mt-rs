extern crate music_comp_mt as theory;
use theory::harmony;
use theory::note::{Pitch, PitchSymbol::*};
use theory::scale::Mode;

#[cfg(test)]
mod pivot_tests {
    use super::*;

    #[test]
    fn test_c_major_to_g_major() {
        let pivots =
            harmony::pivot_chords(Pitch::from(C), Mode::Ionian, Pitch::from(G), Mode::Ionian);
        // G major is V in C and I in G
        assert!(pivots
            .iter()
            .any(|p| p.roman_in_a.degree == 5 && p.roman_in_b.degree == 1));
        // C major is I in C and IV in G
        assert!(pivots
            .iter()
            .any(|p| p.roman_in_a.degree == 1 && p.roman_in_b.degree == 4));
    }

    #[test]
    fn test_c_major_to_a_minor() {
        let pivots =
            harmony::pivot_chords(Pitch::from(C), Mode::Ionian, Pitch::from(A), Mode::Aeolian);
        // Relative major/minor share many chords
        assert!(pivots.len() >= 3);
    }

    #[test]
    fn test_distant_keys_fewer_pivots() {
        let close =
            harmony::pivot_chords(Pitch::from(C), Mode::Ionian, Pitch::from(G), Mode::Ionian);
        let distant =
            harmony::pivot_chords(Pitch::from(C), Mode::Ionian, Pitch::from(Fs), Mode::Ionian);
        assert!(close.len() > distant.len());
    }

    #[test]
    fn test_same_key_all_chords_are_pivots() {
        let pivots =
            harmony::pivot_chords(Pitch::from(C), Mode::Ionian, Pitch::from(C), Mode::Ionian);
        assert_eq!(pivots.len(), 7);
    }

    #[test]
    fn indexed_pivots_match_ordered_pair_scan() {
        use music_comp_discrete_maths::finite::CyclicSet;
        use theory::analysis::roman_numeral;
        use theory::harmony::{diatonic_triads, PivotChord};

        let cyclic_set =
            |points: Vec<u8>| CyclicSet::new(12, points.into_iter().map(u32::from)).unwrap();

        for mode_a in [Mode::Ionian, Mode::Aeolian, Mode::Dorian] {
            for mode_b in [Mode::Ionian, Mode::Aeolian, Mode::Dorian] {
                for tonic_a in 0..12 {
                    for tonic_b in 0..12 {
                        let a = Pitch::from_u8(tonic_a);
                        let b = Pitch::from_u8(tonic_b);
                        let mut expected = Vec::new();
                        for left in diatonic_triads(a, mode_a) {
                            let left_set = cyclic_set(left.chord.pitch_classes_in_chord_order());
                            for right in diatonic_triads(b, mode_b) {
                                if left_set
                                    != cyclic_set(right.chord.pitch_classes_in_chord_order())
                                {
                                    continue;
                                }
                                if let (Some(roman_in_a), Some(roman_in_b)) = (
                                    roman_numeral(a, mode_a, &left.chord),
                                    roman_numeral(b, mode_b, &right.chord),
                                ) {
                                    expected.push(PivotChord {
                                        chord: left.chord.clone(),
                                        roman_in_a,
                                        roman_in_b,
                                    });
                                }
                            }
                        }
                        assert_eq!(harmony::pivot_chords(a, mode_a, b, mode_b), expected);
                    }
                }
            }
        }
    }
}

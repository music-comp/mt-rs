use crate::quintal::VoicedChord;
use music_comp_discrete_maths::optimisation::{top_k_layered_paths, LayeredPathError};

use super::{Harmonization, HarmonizationError, HarmonizeError};

pub(crate) fn top_k_viterbi(
    layers: &[Vec<VoicedChord>],
    k: usize,
) -> Result<Vec<Harmonization>, HarmonizeError> {
    let widths: Vec<_> = layers.iter().map(Vec::len).collect();
    let paths = top_k_layered_paths(&widths, k, |layer, from, to| {
        Some(u64::from(crate::voice_leading::min_voiced_chord_l1(
            &layers[layer - 1][from],
            &layers[layer][to],
        )))
    })
    .map_err(|error| match error {
        LayeredPathError::CostOverflow { layer } => {
            HarmonizationError::MovementOverflow { position: layer }
        }
    })?;
    paths
        .iter()
        .map(|path| {
            let chords = path
                .indices()
                .iter()
                .enumerate()
                .map(|(layer, &index)| layers[layer][index])
                .collect();
            let result = Harmonization::new(chords)?;
            debug_assert_eq!(result.total_movement(), path.total_cost());
            Ok(result)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::voice_leading::min_voiced_chord_l1;

    #[test]
    fn harmonization_contract_test_single_layer_single_candidate() {
        let c = VoicedChord::new([48, 55, 62, 69]).unwrap();
        let layers = vec![vec![c]];
        let results = top_k_viterbi(&layers, 1).unwrap();
        eprintln!("single_layer_single: {:?}", results);
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].chords(), &[c]);
        assert_eq!(results[0].per_step_movements(), &[] as &[u32]);
        assert_eq!(results[0].total_movement(), 0);
    }

    #[test]
    fn harmonization_contract_test_two_layers_cheapest_path() {
        let a = VoicedChord::new([48, 55, 62, 69]).unwrap();
        let b = VoicedChord::new([49, 56, 63, 70]).unwrap();
        let c = VoicedChord::new([60, 67, 74, 81]).unwrap();

        // Layer 0: [a, b]. Layer 1: [c].
        // Edge a→c = min_voiced_chord_l1(a, c)
        // Edge b→c = min_voiced_chord_l1(b, c)
        let ac = min_voiced_chord_l1(&a, &c);
        let bc = min_voiced_chord_l1(&b, &c);
        eprintln!("edges: a→c={}, b→c={}", ac, bc);

        let layers = vec![vec![a, b], vec![c]];
        let results = top_k_viterbi(&layers, 2).unwrap();
        eprintln!(
            "two_layers results: {:?}",
            results
                .iter()
                .map(|r| r.total_movement())
                .collect::<Vec<_>>()
        );

        assert_eq!(results.len(), 2);
        assert!(results[0].total_movement() <= results[1].total_movement());
        assert_eq!(results[0].total_movement(), u64::from(ac.min(bc)));
    }

    #[test]
    fn harmonization_contract_test_same_candidates_zero_movement() {
        let c = VoicedChord::new([48, 55, 62, 69]).unwrap();
        // Two layers, same single candidate in each
        let layers = vec![vec![c], vec![c]];
        let results = top_k_viterbi(&layers, 5).unwrap();
        eprintln!("same_candidate: {:?}", results);
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].total_movement(), 0);
        assert_eq!(results[0].chords(), &[c, c]);
    }

    #[test]
    fn harmonization_contract_test_empty_layers_returns_empty() {
        let results = top_k_viterbi(&[], 10).unwrap();
        assert!(results.is_empty());
    }

    #[test]
    fn harmonization_contract_test_k_zero_returns_empty() {
        let c = VoicedChord::new([48, 55, 62, 69]).unwrap();
        let results = top_k_viterbi(&[vec![c]], 0).unwrap();
        assert!(results.is_empty());
    }

    #[test]
    fn harmonization_contract_test_results_sorted_ascending() {
        let a = VoicedChord::new([48, 55, 62, 69]).unwrap();
        let b = VoicedChord::new([49, 56, 63, 70]).unwrap();
        let c = VoicedChord::new([50, 57, 64, 71]).unwrap();
        let layers = vec![vec![a, b, c], vec![a, b, c], vec![a, b, c]];
        let results = top_k_viterbi(&layers, 10).unwrap();
        eprintln!(
            "sorted_check: {:?}",
            results
                .iter()
                .map(|r| r.total_movement())
                .collect::<Vec<_>>()
        );
        for w in results.windows(2) {
            assert!(w[0].total_movement() <= w[1].total_movement());
        }
    }

    #[test]
    fn harmonization_contract_stable_cost_order_preserves_the_colex_ties() {
        let a = VoicedChord::new([48, 55, 62, 69]).unwrap();
        let b = VoicedChord::new([49, 56, 63, 70]).unwrap();
        let c = VoicedChord::new([50, 57, 64, 71]).unwrap();
        let d = VoicedChord::new([51, 58, 65, 72]).unwrap();
        let layers = vec![vec![a, b], vec![c, d], vec![a, b]];
        let expected: [([usize; 3], [u32; 2], u64); 8] = [
            ([1, 0, 1], [4, 4], 8),
            ([1, 0, 0], [4, 8], 12),
            ([0, 0, 1], [8, 4], 12),
            ([0, 0, 0], [8, 8], 16),
            ([1, 1, 1], [8, 8], 16),
            ([1, 1, 0], [8, 12], 20),
            ([0, 1, 1], [12, 8], 20),
            ([0, 1, 0], [12, 12], 24),
        ];
        let results = top_k_viterbi(&layers, 9).unwrap();
        assert_eq!(results.len(), expected.len());
        for (result, (indices, edges, total)) in results.iter().zip(expected) {
            let actual_indices = result
                .chords()
                .iter()
                .enumerate()
                .map(|(layer, chord)| {
                    layers[layer]
                        .iter()
                        .position(|candidate| candidate == chord)
                        .unwrap()
                })
                .collect::<Vec<_>>();
            assert_eq!(actual_indices, indices);
            assert_eq!(result.per_step_movements(), edges.as_slice());
            assert_eq!(result.total_movement(), total);
        }
        assert_eq!(top_k_viterbi(&layers, 1).unwrap().len(), 1);
    }
}

#[cfg(test)]
mod exhaustive_tests {
    use super::*;

    #[test]
    fn complete_paths_match_independent_colex_oracle() {
        let a = VoicedChord::new([48, 55, 62, 69]).unwrap();
        let b = VoicedChord::new([49, 56, 63, 70]).unwrap();
        let c = VoicedChord::new([50, 57, 64, 71]).unwrap();
        let layers = vec![vec![a, b, a], vec![c, a], vec![b, c, b]];
        let mut expected = Vec::new();
        for i in 0..3 {
            for j in 0..2 {
                for k in 0..3 {
                    let chords = [layers[0][i], layers[1][j], layers[2][k]];
                    let cost: u64 = chords
                        .windows(2)
                        .map(|pair| {
                            (0..4)
                                .map(|v| {
                                    u64::from(pair[0].pitches()[v].abs_diff(pair[1].pitches()[v]))
                                })
                                .sum::<u64>()
                        })
                        .sum();
                    expected.push((cost, [k, j, i], chords));
                }
            }
        }
        expected.sort_by_key(|&(cost, reverse, _)| (cost, reverse));
        for k in [0, 1, 5, 18, usize::MAX] {
            let paths = top_k_viterbi(&layers, k).unwrap();
            assert_eq!(paths.len(), k.min(expected.len()));
            for (path, (cost, _, chords)) in paths.iter().zip(&expected) {
                assert_eq!(path.total_movement(), *cost);
                assert_eq!(path.chords(), chords);
            }
        }
        assert!(top_k_viterbi(&[], 2).unwrap().is_empty());
        assert!(top_k_viterbi(&[vec![a], vec![]], 2).unwrap().is_empty());
        assert_eq!(top_k_viterbi(&[vec![a, a]], 2).unwrap().len(), 2);
    }
}

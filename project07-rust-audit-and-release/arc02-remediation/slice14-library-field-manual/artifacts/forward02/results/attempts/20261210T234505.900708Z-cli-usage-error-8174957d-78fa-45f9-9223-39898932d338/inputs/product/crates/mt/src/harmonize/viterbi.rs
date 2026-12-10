use crate::quintal::VoicedChord;
use crate::voice_leading::min_voiced_chord_l1;

use super::{Harmonization, HarmonizeError};

#[derive(Clone)]
struct PathState {
    cost: u64,
    prev_candidate: Option<usize>,
    prev_path: Option<usize>,
}

pub(crate) fn top_k_viterbi(
    layers: &[Vec<VoicedChord>],
    k: usize,
) -> Result<Vec<Harmonization>, HarmonizeError> {
    if layers.is_empty() || k == 0 {
        return Ok(Vec::new());
    }

    let n = layers.len();
    let mut dp: Vec<Vec<Vec<PathState>>> = Vec::with_capacity(n);

    let first_layer: Vec<Vec<PathState>> = layers[0]
        .iter()
        .map(|_| {
            vec![PathState {
                cost: 0,
                prev_candidate: None,
                prev_path: None,
            }]
        })
        .collect();
    dp.push(first_layer);

    for layer_idx in 1..n {
        let mut layer_dp: Vec<Vec<PathState>> = Vec::with_capacity(layers[layer_idx].len());

        for c_new in layers[layer_idx].iter() {
            let mut incoming: Vec<PathState> = Vec::new();

            for (c_prev_idx, c_prev) in layers[layer_idx - 1].iter().enumerate() {
                let edge_cost = min_voiced_chord_l1(c_prev, c_new);

                for (p_idx, p_state) in dp[layer_idx - 1][c_prev_idx].iter().enumerate() {
                    incoming.push(PathState {
                        cost: super::checked_add_movement(p_state.cost, edge_cost, layer_idx)?,
                        prev_candidate: Some(c_prev_idx),
                        prev_path: Some(p_idx),
                    });
                }
            }

            incoming.sort_by_key(|ps| ps.cost);
            incoming.truncate(k);
            layer_dp.push(incoming);
        }

        dp.push(layer_dp);
    }

    let last = n - 1;
    let mut finals: Vec<(u64, usize, usize)> = Vec::new();
    for (c_idx, paths) in dp[last].iter().enumerate() {
        for (p_idx, ps) in paths.iter().enumerate() {
            finals.push((ps.cost, c_idx, p_idx));
        }
    }
    finals.sort_by_key(|&(cost, _, _)| cost);
    finals.truncate(k);

    finals
        .iter()
        .map(
            |&(total_cost, mut c_idx, mut p_idx)| -> Result<_, HarmonizeError> {
                let mut chord_indices: Vec<usize> = Vec::with_capacity(n);
                chord_indices.push(c_idx);

                for layer_idx in (1..n).rev() {
                    let state = &dp[layer_idx][c_idx][p_idx];
                    c_idx = state
                        .prev_candidate
                        .expect("every non-first-layer path state has a previous candidate");
                    p_idx = state
                        .prev_path
                        .expect("every non-first-layer path state has a previous path");
                    chord_indices.push(c_idx);
                }
                chord_indices.reverse();

                let chords: Vec<VoicedChord> = chord_indices
                    .iter()
                    .enumerate()
                    .map(|(layer, &ci)| layers[layer][ci])
                    .collect();

                let result = Harmonization::new(chords)?;
                debug_assert_eq!(result.total_movement(), total_cost);
                Ok(result)
            },
        )
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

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

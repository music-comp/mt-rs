#[cfg(test)]
mod tests {
    use music_comp_mt::harmonize::{harmonize_melody, DualityScope, HarmonizeError, HarmonizeOptions, MelodyInput};

    #[test]
    fn all_384_public_candidate_rows_match_the_independent_literal_fixture() {
        let document: serde_json::Value = serde_json::from_str(include_str!("/Users/oubiwann/lab/music-comp/mt-rs/.worktrees/planning/project07-rust-audit-and-release/arc02-remediation/slice09-finite-harmonization/artifacts/cc09-execution/oracle/candidate-tuples-384.json")).unwrap();
        assert_eq!(document["rows"].as_array().unwrap().len(), 128);
        let scopes = [
            ("quintal", DualityScope::QuintalOnly),
            ("quartal", DualityScope::QuartalOnly),
            ("both", DualityScope::Both),
        ];
        let mut checked = 0usize;
        for row in document["rows"].as_array().unwrap() {
            let target = row["target"].as_u64().unwrap() as u8;
            for (key, duality) in scopes {
                let expected: Vec<[u8; 4]> = row[key].as_array().unwrap().iter().map(|tuple| {
                    let pitches = tuple.as_array().unwrap();
                    [pitches[0].as_u64().unwrap() as u8, pitches[1].as_u64().unwrap() as u8,
                     pitches[2].as_u64().unwrap() as u8, pitches[3].as_u64().unwrap() as u8]
                }).collect();
                for tuple in &expected {
                    assert!(tuple.windows(2).all(|pair| pair[0] < pair[1]), "target={target} {key}: {tuple:?}");
                    assert!(tuple.iter().all(|pitch| *pitch <= 127), "target={target} {key}: {tuple:?}");
                    let pitch_classes: std::collections::BTreeSet<u8> = tuple.iter().map(|pitch| pitch % 12).collect();
                    assert_eq!(pitch_classes.len(), 4, "target={target} {key}: {tuple:?}");
                    assert_eq!(tuple[3], target, "target={target} {key}: {tuple:?}");
                }
                let result = harmonize_melody(MelodyInput::Pitches(vec![target]), HarmonizeOptions {
                    top_voice_offset: 0, duality, k: 200, ..Default::default()
                });
                let actual = match (expected.is_empty(), result) {
                    (true, Err(HarmonizeError::NoCandidatesForPosition { position: 0, top_midi })) => {
                        assert_eq!(top_midi, target); Vec::new()
                    }
                    (_, Ok(values)) => {
                        for value in &values {
                            assert!(value.per_step_movements().is_empty());
                            assert_eq!(value.total_movement(), 0);
                        }
                        values.into_iter().map(|value| value.chords()[0].pitches()).collect()
                    },
                    (false, Err(error)) => panic!("target={target} {key}: unexpected {error}"),
                    (true, Err(error)) => panic!("target={target} {key}: unexpected empty error {error}"),
                };
                assert_eq!(actual, expected, "target={target}, scope={key}");
                checked += 1;
            }
        }
        assert_eq!(checked, 384);
    }

    #[test]
    fn top_fifty_paths_match_full_438976_path_oracle_in_both_scopes() {
        let candidates: serde_json::Value = serde_json::from_str(include_str!("/Users/oubiwann/lab/music-comp/mt-rs/.worktrees/planning/project07-rust-audit-and-release/arc02-remediation/slice09-finite-harmonization/artifacts/cc09-execution/oracle/candidate-tuples-384.json")).unwrap();
        let cases = [
            ("quintal", DualityScope::QuintalOnly, include_str!("/Users/oubiwann/lab/music-comp/mt-rs/.worktrees/planning/project07-rust-audit-and-release/arc02-remediation/slice09-finite-harmonization/artifacts/cc09-execution/oracle/path-oracle-quintal-60-64-67.json")),
            ("quartal", DualityScope::QuartalOnly, include_str!("/Users/oubiwann/lab/music-comp/mt-rs/.worktrees/planning/project07-rust-audit-and-release/arc02-remediation/slice09-finite-harmonization/artifacts/cc09-execution/oracle/path-oracle-quartal-60-64-67.json")),
        ];
        for (scope_name, scope, oracle_text) in cases {
            let oracle: serde_json::Value = serde_json::from_str(oracle_text).unwrap();
            assert_eq!(oracle["complete_path_count"].as_u64(), Some(438_976));
            assert_eq!(oracle["top_k"].as_u64(), Some(50));
            let targets = [60u8, 64, 67];
            let layer_arrays: Vec<Vec<[u8; 4]>> = targets.iter().map(|target| {
                let row = &candidates["rows"][*target as usize];
                row[scope_name].as_array().unwrap().iter().map(|tuple| {
                    let p = tuple.as_array().unwrap();
                    [p[0].as_u64().unwrap() as u8, p[1].as_u64().unwrap() as u8,
                     p[2].as_u64().unwrap() as u8, p[3].as_u64().unwrap() as u8]
                }).collect()
            }).collect();
            assert_eq!(layer_arrays.iter().map(Vec::len).collect::<Vec<_>>(), vec![76, 76, 76]);
            let actual = harmonize_melody(MelodyInput::Pitches(targets.to_vec()), HarmonizeOptions {
                top_voice_offset: 0, duality: scope, k: 50, ..Default::default()
            }).unwrap();
            assert_eq!(actual.len(), 50);
            for (index, (got, expected)) in actual.iter().zip(oracle["top_paths"].as_array().unwrap()).enumerate() {
                let chords: Vec<[u8; 4]> = got.chords().iter().map(|chord| chord.pitches()).collect();
                let expected_chords: Vec<[u8; 4]> = expected["chords"].as_array().unwrap().iter().map(|tuple| {
                    let p = tuple.as_array().unwrap();
                    [p[0].as_u64().unwrap() as u8, p[1].as_u64().unwrap() as u8,
                     p[2].as_u64().unwrap() as u8, p[3].as_u64().unwrap() as u8]
                }).collect();
                let indices: Vec<usize> = chords.iter().zip(&layer_arrays).map(|(chord, layer)| layer.iter().position(|candidate| candidate == chord).unwrap()).collect();
                let expected_indices: Vec<usize> = expected["indices"].as_array().unwrap().iter().map(|v| v.as_u64().unwrap() as usize).collect();
                let per_step: Vec<u32> = got.per_step_movements().to_vec();
                let expected_per_step: Vec<u32> = expected["per_step"].as_array().unwrap().iter().map(|v| v.as_u64().unwrap() as u32).collect();
                assert_eq!(indices, expected_indices, "{scope_name} top path {index} indices");
                assert_eq!(chords, expected_chords, "{scope_name} top path {index} chord tuples");
                assert_eq!(per_step, expected_per_step, "{scope_name} top path {index} edge costs");
                assert_eq!(got.total_movement(), expected["total"].as_u64().unwrap(), "{scope_name} top path {index} total");
            }
            let mut counts = std::collections::BTreeMap::<u64, usize>::new();
            for path in &actual { *counts.entry(path.total_movement()).or_default() += 1; }
            for (cost, count) in oracle["top_cost_counts"].as_object().unwrap() {
                assert_eq!(counts[&cost.parse::<u64>().unwrap()], count.as_u64().unwrap() as usize);
            }
        }
    }


    #[test]
    fn low_layers_match_every_independent_path_and_k_boundary() {
        let candidate_doc: serde_json::Value = serde_json::from_str(include_str!("/Users/oubiwann/lab/music-comp/mt-rs/.worktrees/planning/project07-rust-audit-and-release/arc02-remediation/slice09-finite-harmonization/artifacts/cc09-execution/oracle/candidate-tuples-384.json")).unwrap();
        let oracle_doc: serde_json::Value = serde_json::from_str(include_str!("/Users/oubiwann/lab/music-comp/mt-rs/.worktrees/planning/project07-rust-audit-and-release/arc02-remediation/slice09-finite-harmonization/artifacts/cc09-execution/oracle/low-layer-oracles.json")).unwrap();
        let cases = [
            ("both", DualityScope::Both, vec![13u8, 14]),
            ("quintal", DualityScope::QuintalOnly, vec![18u8, 20]),
        ];
        for (scope_name, scope, targets) in cases {
            let oracle = oracle_doc["cases"].as_array().unwrap().iter().find(|v| v["scope"] == scope_name).unwrap();
            let layers: Vec<Vec<[u8; 4]>> = targets.iter().map(|target| {
                candidate_doc["rows"][*target as usize][scope_name].as_array().unwrap().iter().map(|tuple| {
                    let p=tuple.as_array().unwrap(); [p[0].as_u64().unwrap() as u8,p[1].as_u64().unwrap() as u8,p[2].as_u64().unwrap() as u8,p[3].as_u64().unwrap() as u8]
                }).collect()
            }).collect();
            let all_paths=oracle["ordered_paths"].as_array().unwrap();
            assert_eq!(all_paths.len(), oracle["complete_path_count"].as_u64().unwrap() as usize);
            assert_eq!(layers.iter().map(Vec::len).collect::<Vec<_>>(), oracle["candidate_counts"].as_array().unwrap().iter().map(|x|x.as_u64().unwrap() as usize).collect::<Vec<_>>());
            let count=all_paths.len();
            for k in [1usize,count+1] {
                let actual=harmonize_melody(MelodyInput::Pitches(targets.clone()),HarmonizeOptions{top_voice_offset:0,duality:scope,k,..Default::default()}).unwrap();
                let expected_len=k.min(count); assert_eq!(actual.len(),expected_len);
                for (got,want) in actual.iter().zip(all_paths.iter().take(expected_len)) {
                    let chords:Vec<[u8;4]>=got.chords().iter().map(|c|c.pitches()).collect();
                    let indices:Vec<usize>=chords.iter().zip(&layers).map(|(c,layer)|layer.iter().position(|x|x==c).unwrap()).collect();
                    let want_indices:Vec<usize>=want["indices"].as_array().unwrap().iter().map(|v|v.as_u64().unwrap() as usize).collect();
                    let steps:Vec<u32>=want["per_step"].as_array().unwrap().iter().map(|v|v.as_u64().unwrap() as u32).collect();
                    assert_eq!(indices,want_indices,"{scope_name} k={k}");
                    let want_chords: Vec<[u8;4]> = want["chords"].as_array().unwrap().iter().map(|tuple| {
                        let p=tuple.as_array().unwrap(); [p[0].as_u64().unwrap() as u8,p[1].as_u64().unwrap() as u8,p[2].as_u64().unwrap() as u8,p[3].as_u64().unwrap() as u8]
                    }).collect();
                    assert_eq!(chords,want_chords);
                    assert_eq!(got.per_step_movements(),steps.as_slice());
                    assert_eq!(got.total_movement(),want["total"].as_u64().unwrap());
                }
            }
        }
    }


    #[test]
    fn persist_complete_actual_oracle_payloads_for_debug_and_release_runs() {
        use serde_json::{json, Value};
        use std::{fs, path::Path};
        fn persist(variable: &str, document: &Value) {
            if let Ok(path) = std::env::var(variable) {
                fs::write(Path::new(&path), serde_json::to_vec_pretty(document).unwrap()).unwrap();
            }
        }
        let scopes = [
            ("quintal", DualityScope::QuintalOnly),
            ("quartal", DualityScope::QuartalOnly),
            ("both", DualityScope::Both),
        ];
        let mut tuple_rows = Vec::new();
        for target in 0u8..=127 {
            let mut scope_rows = serde_json::Map::new();
            for (name, duality) in scopes {
                let result = harmonize_melody(MelodyInput::Pitches(vec![target]), HarmonizeOptions {
                    top_voice_offset: 0, duality, k: 200, ..Default::default()
                });
                let record = match result {
                    Ok(values) => json!({
                        "kind": "ok",
                        "tuples": values.iter().map(|value| {
                            assert!(value.per_step_movements().is_empty());
                            assert_eq!(value.total_movement(), 0);
                            value.chords()[0].pitches()
                        }).collect::<Vec<_>>(),
                        "edges": values.iter().map(|value| value.per_step_movements()).collect::<Vec<_>>(),
                        "totals": values.iter().map(|value| value.total_movement()).collect::<Vec<_>>(),
                    }),
                    Err(HarmonizeError::NoCandidatesForPosition { position, top_midi }) => json!({
                        "kind": "error", "variant": "NoCandidatesForPosition", "position": position, "top_midi": top_midi
                    }),
                    Err(error) => panic!("unexpected target={target} scope={name}: {error}"),
                };
                scope_rows.insert(name.to_owned(), record);
            }
            tuple_rows.push(json!({"target": target, "scopes": scope_rows}));
        }
        persist("CC09_TUPLE_REPORT_PATH", &json!({"records": tuple_rows}));

        let mut top_records = Vec::new();
        for (name, duality) in [("quintal", DualityScope::QuintalOnly), ("quartal", DualityScope::QuartalOnly)] {
            let values = harmonize_melody(MelodyInput::Pitches(vec![60, 64, 67]), HarmonizeOptions {
                top_voice_offset: 0, duality, k: 50, ..Default::default()
            }).unwrap();
            top_records.push(json!({"scope": name, "paths": values.iter().map(|value| json!({
                "chords": value.chords().iter().map(|chord| chord.pitches()).collect::<Vec<_>>(),
                "per_step": value.per_step_movements(),
                "total": value.total_movement(),
            })).collect::<Vec<_>>() }));
        }
        persist("CC09_PATH_REPORT_PATH", &json!({"records": top_records}));

        let mut low_records = Vec::new();
        for (name, duality, targets) in [
            ("both", DualityScope::Both, vec![13u8, 14]),
            ("quintal", DualityScope::QuintalOnly, vec![18u8, 20]),
        ] {
            let candidate_doc: Value = serde_json::from_str(include_str!("/Users/oubiwann/lab/music-comp/mt-rs/.worktrees/planning/project07-rust-audit-and-release/arc02-remediation/slice09-finite-harmonization/artifacts/cc09-execution/oracle/candidate-tuples-384.json")).unwrap();
            let layer_sizes: Vec<usize> = targets.iter().map(|target| candidate_doc["rows"][*target as usize][name].as_array().unwrap().len()).collect();
            let count = layer_sizes.iter().product::<usize>();
            let k = count + 1;
            let values = harmonize_melody(MelodyInput::Pitches(targets.clone()), HarmonizeOptions {
                top_voice_offset: 0, duality, k, ..Default::default()
            }).unwrap();
            low_records.push(json!({
                "scope": name, "targets": targets, "layer_sizes": layer_sizes, "k": k,
                "paths": values.iter().map(|value| json!({
                    "chords": value.chords().iter().map(|chord| chord.pitches()).collect::<Vec<_>>(),
                    "per_step": value.per_step_movements(), "total": value.total_movement(),
                })).collect::<Vec<_>>()
            }));
        }
        persist("CC09_LOW_REPORT_PATH", &json!({"records": low_records}));
    }

}

use music_comp_mt::harmonize::{harmonize_melody, DualityScope, HarmonizeError, HarmonizeOptions, MelodyInput};
use serde_json::{json, Value};

fn main() {
    let scopes = [
        ("quintal", DualityScope::QuintalOnly),
        ("quartal", DualityScope::QuartalOnly),
        ("both", DualityScope::Both),
    ];
    let mut tuple_records = Vec::new();
    for target in 0u8..=127 {
        let mut by_scope = serde_json::Map::new();
        for (name, duality) in scopes {
            let outcome = harmonize_melody(MelodyInput::Pitches(vec![target]), HarmonizeOptions {
                top_voice_offset: 0, duality, k: 200, ..Default::default()
            });
            let record = match outcome {
                Ok(values) => json!({
                    "kind": "ok",
                    "tuples": values.iter().map(|r| r.chords()[0].pitches()).collect::<Vec<_>>(),
                    "edges": values.iter().map(|r| r.per_step_movements()).collect::<Vec<_>>(),
                    "totals": values.iter().map(|r| r.total_movement()).collect::<Vec<_>>(),
                }),
                Err(HarmonizeError::NoCandidatesForPosition { position, top_midi }) => json!({
                    "kind": "error", "variant": "NoCandidatesForPosition", "position": position, "top_midi": top_midi
                }),
                Err(error) => panic!("target={target}, scope={name}: {error}"),
            };
            by_scope.insert(name.to_owned(), record);
        }
        tuple_records.push(json!({"target":target,"scopes":by_scope}));
    }
    let mut top_records = Vec::new();
    for (name, duality) in [("quintal", DualityScope::QuintalOnly), ("quartal", DualityScope::QuartalOnly)] {
        let results = harmonize_melody(MelodyInput::Pitches(vec![60,64,67]), HarmonizeOptions {
            top_voice_offset: 0, duality, k: 50, ..Default::default()
        }).unwrap();
        top_records.push(json!({"scope":name,"paths":results.iter().map(|r|json!({
            "chords":r.chords().iter().map(|c|c.pitches()).collect::<Vec<_>>(),
            "per_step":r.per_step_movements(),"total":r.total_movement()
        })).collect::<Vec<_>>() }));
    }
    let candidate_doc: Value=serde_json::from_str(include_str!("/Users/oubiwann/lab/music-comp/mt-rs/.worktrees/planning/project07-rust-audit-and-release/arc02-remediation/slice09-finite-harmonization/artifacts/cc09-execution/oracle/candidate-tuples-384.json")).unwrap();
    let low_oracles: Value=serde_json::from_str(include_str!("/Users/oubiwann/lab/music-comp/mt-rs/.worktrees/planning/project07-rust-audit-and-release/arc02-remediation/slice09-finite-harmonization/artifacts/cc09-execution/oracle/low-layer-oracles.json")).unwrap();
    let mut low_records=Vec::new();
    for (scope,duality,targets) in [("both",DualityScope::Both,vec![13u8,14]),("quintal",DualityScope::QuintalOnly,vec![18u8,20])] {
        let case=low_oracles["cases"].as_array().unwrap().iter().find(|v|v["scope"]==scope).unwrap();
        let count=case["complete_path_count"].as_u64().unwrap() as usize;
        let k=count+1;
        let sizes:Vec<usize>=targets.iter().map(|t|candidate_doc["rows"][*t as usize][scope].as_array().unwrap().len()).collect();
        let results=harmonize_melody(MelodyInput::Pitches(targets.clone()),HarmonizeOptions {
            top_voice_offset:0,duality,k,..Default::default()
        }).unwrap();
        low_records.push(json!({"scope":scope,"targets":targets,"layer_sizes":sizes,"k":k,"paths":results.iter().map(|r|json!({
            "chords":r.chords().iter().map(|c|c.pitches()).collect::<Vec<_>>(),"per_step":r.per_step_movements(),"total":r.total_movement()
        })).collect::<Vec<_>>() }));
    }
    println!("{}",serde_json::to_string(&json!({"tuple_records":tuple_records,"top_records":top_records,"low_records":low_records})).unwrap());
}

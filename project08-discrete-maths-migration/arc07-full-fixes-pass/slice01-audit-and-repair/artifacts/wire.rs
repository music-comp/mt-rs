//! Check both Debug projections, canonical JSON, round trips and error text.
use music_comp_mt::quintal::BaseSpace;
use serde_json::{json, Value};

fn reject(v: &Value) {
    let text = serde_json::to_string(v).unwrap();
    println!("{}", serde_json::from_str::<BaseSpace>(&text).unwrap_err());
}
fn main() {
    let space = BaseSpace::new();
    let text = serde_json::to_string(&space).unwrap();
    println!("{space:?}\n{space:#?}\n{text}");
    let copy: BaseSpace = serde_json::from_str(&text).unwrap();
    assert_eq!(text, serde_json::to_string(&copy).unwrap());
    assert_eq!(format!("{space:#?}"), format!("{copy:#?}"));
    let mut wire: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(wire.as_object().unwrap().len(), 2);
    for (i, chord) in space.chords().iter().enumerate() {
        assert_eq!(wire["chords"][i], json!(chord));
        assert_eq!(wire["adjacency"][i], json!(space.neighbors(chord).unwrap()));
    }
    for k in ["chords", "adjacency"] {
        let mut bad = wire.clone();
        bad.as_object_mut().unwrap().remove(k);
        reject(&bad);
        let mut bad = wire.clone();
        bad[k].as_array_mut().unwrap().swap(0, 1);
        reject(&bad);
        let mut bad = wire.clone();
        bad[k].as_array_mut().unwrap().pop();
        reject(&bad);
        let mut bad = wire.clone();
        bad[k].as_array_mut().unwrap().push(wire[k][0].clone());
        reject(&bad);
    }
    for x in [json!(0), json!(228), json!(wire["adjacency"][0][1])] {
        let mut bad = wire.clone();
        bad["adjacency"][0][0] = x;
        reject(&bad);
    }
    let mut bad = wire.clone();
    bad["adjacency"][0].as_array_mut().unwrap().swap(0, 1);
    reject(&bad);
    let mut bad = wire.clone();
    bad["adjacency"][0].as_array_mut().unwrap().pop();
    reject(&bad);
    wire["extra"] = json!(1);
    reject(&wire);
}

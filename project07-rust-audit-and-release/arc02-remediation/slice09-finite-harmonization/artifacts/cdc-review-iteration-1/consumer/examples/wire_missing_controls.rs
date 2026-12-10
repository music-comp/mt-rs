use music_comp_mt::harmonize::Harmonization;
fn main() {
    let valid = r#"{"chords":[{"pitches":[48,55,62,69]},{"pitches":[50,57,64,71]},{"pitches":[48,55,62,69]}],"per_step_movements":[8,8],"total_movement":16}"#;
    let h: Harmonization = serde_json::from_str(valid).unwrap();
    assert_eq!(h.per_step_movements(), &[8,8]); assert_eq!(h.total_movement(),16);
    let wrong_edge = valid.replace("[8,8]", "[7,9]");
    let non_oth = r#"{"chords":[{"pitches":[60,61,62,63]}],"per_step_movements":[],"total_movement":0}"#;
    let step_width = valid.replace("[8,8]", "[4294967296,8]");
    let total_width = valid.replace(":16}", ":18446744073709551616}");
    for (label, input) in [("same_length_same_sum_wrong_edges",wrong_edge.as_str()),("non_oth",non_oth),("u32_edge_width",step_width.as_str()),("u64_total_width",total_width.as_str())] {
        let error=serde_json::from_str::<Harmonization>(input).unwrap_err(); println!("{label}: {error}");
    }
}

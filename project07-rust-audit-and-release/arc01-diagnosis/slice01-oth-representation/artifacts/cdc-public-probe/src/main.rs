use music_comp_mt::{quartal as r, quintal as q};
use std::panic::{catch_unwind, AssertUnwindSafe};
fn probe<F: FnOnce() -> String>(name: &str, f: F) {
    match catch_unwind(AssertUnwindSafe(f)) { Ok(s) => println!("{name}: {s}"), Err(_) => println!("{name}: PANIC") }
}
fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    let pc=q::PcChord::new([0,2,7,9]).unwrap();
    probe("native_quartal", || {let c=r::from_stacked_fourths_voiced(57,&[5,5,5]).unwrap();format!("pitches={:?} reported={:?}",c.pitches(),c.quartal_interval_structure())});
    probe("asymmetric_native_quartal", || {let c=r::from_stacked_fourths_voiced(48,&[4,5,6]).unwrap();format!("pitches={:?} reported={:?}",c.pitches(),c.quartal_interval_structure())});
    probe("two_quartal_readings", || {let c=q::quintal_root(&pc,4).unwrap();format!("quintal::quartal_reading={:?} quartal::quartal_reading={:?}",q::quartal_reading(&c),r::quartal_reading(&r::to_quartal(&c)))});
    probe("octave_22_quintal", || format!("{:?}",q::quintal_root(&pc,22)));
    probe("octave_22_quartal", || format!("{:?}",r::quartal_root(&pc,22)));
    probe("midi_120_quartal", || format!("{:?}",r::from_stacked_fourths_voiced(120,&[5,5,5])));
    probe("u8_250_quartal", || format!("{:?}",r::from_stacked_fourths_voiced(250,&[5,5,5])));
    probe("tminus_low_register", || {let c=q::quintal_root(&pc,0).unwrap();format!("input={:?} output={:?}",c.pitches,q::t_minus1(&c).pitches)});
    probe("large_transposition", || format!("{:?}",q::transpose(&pc,255)));
    probe("complement_13", || format!("{}",r::quintal_to_quartal_interval(13)));
    probe("serde_unsorted_pcs", || {let c:q::PcChord=serde_json::from_str(r#"{"pcs":[9,7,2,0]}"#).unwrap();format!("{:?}",c)});
    probe("serde_descending_voice", || {let c:q::VoicedChord=serde_json::from_str(r#"{"pitches":[69,62,55,48]}"#).unwrap();format!("{:?}",c.interval_structure())});
    probe("serde_invalid_graph", || {let s:q::BaseSpace=serde_json::from_str(r#"{"chords":[{"pcs":[0,2,7,9]}],"adjacency":[[3]]}"#).unwrap();format!("connected={}",s.is_connected())});
    let space=q::BaseSpace::new();
    let mut centrality:Vec<_>=q::betweenness_centrality(&space).into_iter().collect();centrality.sort_by_key(|x|x.0);
    println!("CENTRALITY_JSON={}",serde_json::to_string(&centrality).unwrap());
    let mut mismatches=0;for c in space.chords(){let v=r::quartal_root(c,4).unwrap();let p=v.pitches();if v.quartal_interval_structure().intervals()!=[p[1]-p[0],p[2]-p[1],p[3]-p[2]]{mismatches+=1;}}
    println!("native_quartal_gap_mismatches={mismatches}/{}",space.len());
}

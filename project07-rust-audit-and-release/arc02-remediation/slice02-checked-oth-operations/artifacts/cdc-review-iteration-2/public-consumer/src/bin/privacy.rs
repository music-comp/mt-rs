use music_comp_mt::{quintal::{PcChord,VoicedChord,ChordScale},quartal::QuartalVoicedChord};
fn main(){
 let pc=PcChord::new([0,2,7,9]).unwrap(); let _=pc.pcs;
 let v=VoicedChord::new([48,55,62,69]).unwrap();let _=v.pitches;
 let q=QuartalVoicedChord::from_voiced(v);let _=q.0;
 let cs=ChordScale::new([0,2,7,9]).unwrap();let _=cs.steps;
}

use music_comp_mt::{quintal::*,quartal::*};
fn main(){
 assert_eq!(VoicedChord::new([128,2,1,0]),Err(QuintalError::MidiPitchOutOfRange{voice:0,pitch:128}));
 assert_eq!(quintal_root(&PcChord::new([0,2,7,9]).unwrap(),22),Err(QuintalError::MidiPitchOutOfRange{voice:0,pitch:264}));
 assert_eq!(from_stacked_fourths_voiced(250,&[5,5,5]),Err(QuartalError::MidiPitchOutOfRange{voice:0,pitch:250}));
 for raw in [r#"{"pcs":[0,2,7,12]}"#,r#"{"pcs":[0,0,2,7]}"#,r#"{"pcs":[0,2,7,9],"extra":0}"#] {assert!(serde_json::from_str::<PcChord>(raw).is_err());}
 for raw in [r#"{"pitches":[0,1,2,255]}"#,r#"{"pitches":[4,3,2,1]}"#,r#"{"pitches":[0,1,2,3],"extra":0}"#] {assert!(serde_json::from_str::<VoicedChord>(raw).is_err());assert!(serde_json::from_str::<QuartalVoicedChord>(raw).is_err());}
 let voice=VoicedChord::new([48,54,60,66]).unwrap();let q=QuartalVoicedChord::from_voiced(voice);
 assert_eq!(serde_json::to_value(q).unwrap(),serde_json::json!({"pitches":[48,54,60,66]}));
 assert_eq!(serde_json::from_value::<QuartalVoicedChord>(serde_json::to_value(q).unwrap()).unwrap(),q);
 assert_eq!(chord_scale(&voice),Err(QuintalError::DuplicatePitchClasses));
 for raw in [r#"{"pcs":[9,0,7,2],"steps":[2,5,2,3]}"#,r#"{"pcs":[0,2,7,9],"steps":[2,5,2,2]}"#,r#"{"pcs":[0,2,7,9],"steps":[2,5,2,3],"extra":0}"#] {assert!(serde_json::from_str::<ChordScale>(raw).is_err());}
 assert_eq!(serde_json::to_value(ChordScale::new([9,0,7,2]).unwrap()).unwrap(),serde_json::json!({"pcs":[0,2,7,9],"steps":[2,5,2,3]}));
 println!("Public storage, precedence, exact wire, unknown-field and indexed-cache contracts passed");
}

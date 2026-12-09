use music_comp_mt::{chord::{Chord,ChordError,Quality,Number},note::{Notes,Note,NoteError,Pitch,NoteLetter},scale::{Scale,ScaleType,Mode,Direction},neo_riemannian::{self,NROperation,NRError},set_class::PitchClassSet};
use std::{error::Error,io};
fn generated<T:Notes<Error=ChordError> + ?Sized>(n:&T)->Result<Vec<Note>,ChordError>{n.notes()}
fn sound(n:&Note)->i32{let natural=match n.pitch.letter { NoteLetter::C=>0,NoteLetter::D=>2,NoteLetter::E=>4,NoteLetter::F=>5,NoteLetter::G=>7,NoteLetter::A=>9,NoteLetter::B=>11 };12*(i32::from(n.octave)+1)+natural+i32::from(n.pitch.accidental)}
struct CustomFailure;
impl Notes for CustomFailure { type Error=io::Error; fn notes(&self)->Result<Vec<Note>,io::Error>{Err(io::Error::new(io::ErrorKind::PermissionDenied,"independent producer"))} }
fn nr(c:&Chord)->Result<Chord,Box<dyn Error>>{Ok(neo_riemannian::transform(c,NROperation::P)?)}
fn chain(c:&Chord)->Result<Vec<Chord>,Box<dyn Error>>{Ok(neo_riemannian::transform_chain(c,&[NROperation::P,NROperation::P])?)}
fn main()->Result<(),Box<dyn Error>>{
 let mut c=Chord::new(Pitch::new(NoteLetter::C,0),Quality::Major,Number::Triad);
 assert_eq!(c.root(),Pitch::new(NoteLetter::C,0));assert_eq!(c.intervals().len(),2);
 let dyn_c:&dyn Notes<Error=ChordError>=&c;assert_eq!(generated(&c)?,generated(dyn_c)?);
 assert_eq!(c.format_notes()?,"Notes:\n  1: C\n  2: E\n  3: G\n");
 c.set_kind(Quality::Diminished,Number::Thirteenth);assert_eq!(c.pitch_classes_in_chord_order(),[0,3,6,9,2,5,9]);
 c.set_inversion(1);assert_eq!(c.pitch_classes_in_chord_order(),[3,6,9,2,5,9,0]);
 let mut low=Chord::with_inversion(Pitch::new(NoteLetter::A,-1),Quality::Minor,Number::Triad,1);low.set_octave(0);
 let ns=low.notes()?;assert_eq!(ns.iter().map(|n|(n.pitch.to_string(),n.octave,sound(n))).collect::<Vec<_>>(),[("Cb".into(),0,11),("Eb".into(),0,15),("Ab".into(),0,20)]);
 c.set_kind(Quality::Major,Number::Triad);c.set_root(Pitch::new(NoteLetter::B,0));c.set_octave(255);c.set_inversion(0);
 let e=generated(&c).unwrap_err();assert!(e.source().unwrap().downcast_ref::<NoteError>().is_some());
 let custom=CustomFailure.format_notes().unwrap_err();assert_eq!(custom.kind(),io::ErrorKind::PermissionDenied);assert_eq!(custom.to_string(),"independent producer");
 let mut scale=Scale::new(ScaleType::Diatonic,Pitch::new(NoteLetter::C,1),4,Some(Mode::Ionian),Direction::Ascending)?;
 assert_eq!(scale.notes()?[6],Note::new(Pitch::new(NoteLetter::B,1),4));assert_eq!(sound(&scale.notes()?[6]),72);
 let before=scale.clone();assert!(scale.set_pattern(ScaleType::Diatonic,Some(Mode::WholeTone),Direction::Descending).is_err());assert_eq!(scale,before);
 assert_eq!(scale.tonic(),Pitch::new(NoteLetter::C,1));assert_eq!(scale.intervals().len(),7);
 scale.set_octave(255);assert!(scale.notes().is_err());assert_eq!(scale.pitch_classes_in_traversal_order(),[1,3,5,6,8,10,0,1]);
 let wire=serde_json::to_value(&scale)?;assert_eq!(serde_json::from_value::<Scale>(wire.clone())?,scale);
 for k in ["tonic","octave","scale_type","mode","intervals","direction"] {let mut bad=wire.clone();bad.as_object_mut().unwrap().remove(k);assert!(serde_json::from_value::<Scale>(bad).is_err());}
 let triad=Chord::new(Pitch::new(NoteLetter::C,0),Quality::Major,Number::Triad);assert_eq!(nr(&triad)?.quality(),Quality::Minor);assert_eq!(chain(&triad)?[2],triad);
 let diminished=Chord::new(Pitch::new(NoteLetter::C,0),Quality::Diminished,Number::Triad);let e=nr(&diminished).unwrap_err();assert!(e.downcast_ref::<NRError>().is_some());
 assert!(serde_json::from_str::<PitchClassSet>(r#"{"pcs":[255]}"#).is_err());assert_eq!(PitchClassSet::new(&[255]),PitchClassSet::new(&[3]));
 let cb=Note::new(Pitch::new(NoteLetter::C,-1),4);assert_eq!(sound(&cb),59);assert_eq!(cb.midi_pitch()?,59);

 for leaf in [NoteError::InvalidPitch,NoteError::MidiPitchOutOfRange{absolute_semitones:-1},NoteError::UnrepresentableNote{pitch:Pitch::new(NoteLetter::C,0),absolute_semitones:0}] {
  let ce:ChordError=leaf.clone().into();assert_eq!(ce,ChordError::Note(leaf.clone()));assert_eq!(ce.source().unwrap().downcast_ref::<NoteError>(),Some(&leaf));
  let se:music_comp_mt::scale::ScaleError=leaf.clone().into();assert_eq!(se,music_comp_mt::scale::ScaleError::Note(leaf.clone()));assert_eq!(se.source().unwrap().downcast_ref::<NoteError>(),Some(&leaf));
 }
 assert_eq!(Chord::from_regex("!"),Err(ChordError::InvalidRegex));
 assert_eq!(Scale::from_regex("!"),Err(music_comp_mt::scale::ScaleError::InvalidRegex));
 println!("public generic/dyn/custom-error, spelling/order, serde, getters/setters and boxed NR assertions passed");Ok(())
}

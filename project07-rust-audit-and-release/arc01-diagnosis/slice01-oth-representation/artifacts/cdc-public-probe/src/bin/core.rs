use music_comp_mt::{note::{Note,Pitch,NoteLetter,parse_midi_pitch},interval::Interval,chord::{Chord,Number},scale::{Scale,ScaleType,Mode,Direction},voice_leading::minimal_movement};
use std::panic::{catch_unwind,AssertUnwindSafe};
fn probe<F:FnOnce()->String>(name:&str,f:F){match catch_unwind(AssertUnwindSafe(f)){Ok(s)=>println!("{name}: {s}"),Err(_)=>println!("{name}: PANIC")}}
fn absolute(n:&Note)->i32{n.octave as i32*12+n.pitch.as_u8() as i32}
fn main(){
 std::panic::set_hook(Box::new(|_|{}));
 let mut failures=vec![];
 for pc in 0..12 {for sc in 0..=24{let note=Note::new(Pitch::from_u8(pc),4);let iv=Interval::from_semitone(sc).unwrap();let got=iv.second_note_down_from(note.clone());if absolute(&got)!=absolute(&note)-sc as i32{failures.push((pc,sc,absolute(&got),absolute(&note)-sc as i32));}}}
 println!("compound_down_mismatches={}/300 first={:?}",failures.len(),&failures[..failures.len().min(20)]);
 probe("pitch_transpose_compound_octaves",||format!("{:?}",Pitch::from_u8(0).transpose_down(&Interval::from_semitone(24).unwrap())));
 probe("long_pitch_parse",||format!("{:?}",Pitch::try_parse(&format!("C{}","#".repeat(128)))));
 probe("large_octave_parse",||format!("{:?}",parse_midi_pitch("C32767")));
 probe("unicode_chord_parse",||format!("{:?}",Chord::from_regex("C♭♭ minor")));
 probe("leading_space_scale",||format!("{:?}",Scale::from_regex(" C♭ major")));
 probe("minor_major_seventh",||format!("{:?}",Chord::from_regex("C minor major seventh")));
 probe("major_seventh_number",||format!("{:?}",Number::from_regex("major seventh")));
 probe("pentatonic_locrian",||format!("{:?}",Scale::new(ScaleType::PentatonicMajor,Pitch::from_u8(0),4,Some(Mode::Locrian),Direction::Ascending)));
 probe("deep_flat_as_pc",||format!("{}",Pitch::new(NoteLetter::C,-13).as_u8()));
 probe("wide_voice_movement",||format!("{:?}",minimal_movement(&[Note::new(Pitch::from_u8(0),0)],&[Note::new(Pitch::from_u8(0),11)])));
}

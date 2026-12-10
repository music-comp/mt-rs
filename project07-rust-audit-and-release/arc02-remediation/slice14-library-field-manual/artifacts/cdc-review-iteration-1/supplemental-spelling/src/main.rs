use music_comp_mt::{chord::{Chord,Quality,Number},note::{Pitch,NoteLetter,Notes}};
fn main()->Result<(),Box<dyn std::error::Error>> {
 let c=Chord::new(Pitch::new(NoteLetter::D,1),Quality::Major,Number::Triad);
 let names:Vec<_>=c.notes()?.iter().map(|n|n.pitch.to_string()).collect();
 assert_eq!(names,["D#","G","A#"]);
 println!("D# major selected spellings: {:?}; middle tone falls back from F## to canonical G",names);
 Ok(())
}

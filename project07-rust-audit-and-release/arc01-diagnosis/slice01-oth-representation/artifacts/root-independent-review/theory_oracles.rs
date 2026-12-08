use music_comp_mt::{counterpoint::check_first_species, figured_bass::{realize, Figure}, note::{Note, Pitch, NoteLetter}, scale::Mode};
fn main() {
    let note = |pc, oct| Note::new(Pitch::from_u8(pc), oct);
    println!("two_voice_fourth: {:?}", check_first_species(&[note(0,4)], &[note(5,4)]));
    for (label, bass, nums) in [("53",0,vec![]),("6",4,vec![6]),("64",7,vec![6,4]),("7",0,vec![7]),("65",4,vec![6,5]),("43",7,vec![4,3]),("42",11,vec![4,2]),("2",11,vec![2]),("10",7,vec![10])] {
        let figures: Vec<_> = nums.into_iter().map(|interval| Figure { interval, accidental:0 }).collect();
        let got = realize(&[note(bass,3)], &[figures], Pitch::from_u8(0), Mode::Ionian);
        println!("figure_{label}: {:?}", got[0].upper_voices.iter().map(|n|(n.pitch.as_u8(),n.octave)).collect::<Vec<_>>());
    }
    let got = realize(&[Note::new(Pitch::new(NoteLetter::F,1),3)], &[vec![Figure { interval:3, accidental:0 }]], Pitch::from_u8(0), Mode::Ionian);
    println!("chromatic_bass_Fsharp_in_C_figure3: {:?}", got[0].upper_voices.iter().map(|n|(n.pitch.as_u8(),n.octave)).collect::<Vec<_>>());
}

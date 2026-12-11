use music_comp_mt::note::{Note, Pitch, PitchSymbol};
fn main() -> Result<(), Box<dyn std::error::Error>> {
 let n=Note::new(Pitch::from(PitchSymbol::C),4);
 assert_eq!(n.midi_pitch()?,60);
 println!("dependency MIDI remains enabled under consumer --no-default-features: {}",n.midi_pitch()?);
 Ok(())
}

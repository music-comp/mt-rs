fn main() -> Result<(), Box<dyn std::error::Error>> {
    assert_eq!(music_comp_mt::note::parse_midi_pitch("C4")?, 60);
    Ok(())
}

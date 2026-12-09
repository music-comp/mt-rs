use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    let path = std::env::args().nth(1).ok_or("SMF path argument is required")?;
    let bytes = std::fs::read(&path)?;
    let smf = midly::Smf::parse(&bytes)?;
    let mut on = Vec::new();
    let mut off = Vec::new();

    for event in smf.tracks.iter().flatten() {
        match &event.kind {
            midly::TrackEventKind::Midi {
                message: midly::MidiMessage::NoteOn { key, vel },
                ..
            } if vel.as_int() > 0 => on.push(key.as_int()),
            midly::TrackEventKind::Midi {
                message: midly::MidiMessage::NoteOff { key, .. },
                ..
            } => off.push(key.as_int()),
            _ => {}
        }
    }

    assert_eq!(on, [60, 67, 74, 81]);
    assert_eq!(off, [60, 67, 74, 81]);
    println!("NoteOn keys: {on:?}");
    println!("NoteOff keys: {off:?}");
    println!("Inspected {} SMF bytes from {path}", bytes.len());
    Ok(())
}

use midly::{Format, MidiMessage, Smf, Timing, TrackEventKind};
use music_comp_mt::harmonize::{
    harmonize_melody, match_functional_pathways, DualityScope, Harmonization,
    HarmonizeOptions, MelodyInput,
};

fn api_results(functional: bool) -> Vec<Harmonization> {
    let melody = vec![60, 62, 64, 62, 67, 69, 72];
    let make = |duality, k| harmonize_melody(
        MelodyInput::Pitches(melody.clone()),
        HarmonizeOptions { duality, k, ..Default::default() },
    ).unwrap();
    let mut both = make(DualityScope::Both, 5);
    let mut quintal = make(DualityScope::QuintalOnly, 3);
    let mut quartal = make(DualityScope::QuartalOnly, 3);
    if functional {
        let sort = |values: &mut Vec<Harmonization>| values.sort_by(|a, b| {
            match_functional_pathways(b).len().cmp(&match_functional_pathways(a).len())
                .then(a.total_movement().cmp(&b.total_movement()))
        });
        sort(&mut both); sort(&mut quintal); sort(&mut quartal);
    }
    let mut all = Vec::new();
    all.extend(both); all.extend(quintal); all.extend(quartal);
    assert_eq!(all.len(), 11);
    all
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let path = &args[1];
    let functional = args[2] == "functional";
    let bytes = std::fs::read(path).unwrap();
    let smf = Smf::parse(&bytes).unwrap();
    assert_eq!(smf.header.format, Format::Parallel);
    assert_eq!(smf.tracks.len(), 3);
    assert!(matches!(smf.header.timing, Timing::Metrical(ticks) if ticks.as_int() == 480));

    let decode = |track: &midly::Track<'_>| {
        let mut tick = 0u64;
        let mut on = Vec::new();
        let mut off = Vec::new();
        for event in track {
            tick += u64::from(event.delta.as_int());
            if let TrackEventKind::Midi { channel, message } = event.kind {
                match message {
                    MidiMessage::NoteOn { key, vel } if vel.as_int() > 0 => {
                        let pitch = key.as_int(); assert!(pitch <= 127);
                        on.push((tick, channel.as_int(), pitch));
                    }
                    MidiMessage::NoteOff { key, .. } => {
                        let pitch = key.as_int(); assert!(pitch <= 127);
                        off.push((tick, channel.as_int(), pitch));
                    }
                    _ => {}
                }
            }
        }
        (tick, on, off)
    };
    let (melody_end, melody_on, melody_off) = decode(&smf.tracks[1]);
    let (harmony_end, harmony_on, harmony_off) = decode(&smf.tracks[2]);
    let melody = [60u8, 62, 64, 62, 67, 69, 72];
    let expected_melody: Vec<_> = (0..11).flat_map(|_| melody).enumerate()
        .map(|(index, pitch)| ((index as u64)*240, 0, pitch)).collect();
    let expected_melody_off: Vec<_> = expected_melody.iter()
        .map(|(tick, channel, pitch)| (tick+240, *channel, *pitch)).collect();
    assert_eq!(melody_on, expected_melody);
    assert_eq!(melody_off, expected_melody_off);

    let mut expected_harmony = Vec::new();
    let mut chord_groups = 0u64;
    for result in api_results(functional) {
        for chord in result.chords() {
            for pitch in chord.pitches() { assert!(pitch <= 127); expected_harmony.push((chord_groups*240, 1, pitch)); }
            chord_groups += 1;
        }
    }
    let expected_harmony_off: Vec<_> = expected_harmony.iter()
        .map(|(tick, channel, pitch)| (tick+240, *channel, *pitch)).collect();
    assert_eq!(chord_groups, 77);
    assert_eq!(harmony_on.len(), 308);
    assert_eq!(harmony_off.len(), 308);
    assert_eq!(harmony_on, expected_harmony);
    assert_eq!(harmony_off, expected_harmony_off);
    let groups: Vec<u64> = (0..77).map(|index| index*240).collect();
    assert!(groups.windows(2).all(|pair| pair[1]-pair[0] == 240));
    assert_eq!(melody_end, 18_480);
    assert_eq!(harmony_end, 18_480);
    println!("decoded {path} ({}) : Parallel, 3 tracks, 480 PPQN, 77 melody note pairs, 308 API-matched harmony note pairs, 77 onset groups at 240 ticks, final tick 18480", if functional {"functional"} else {"movement"});
}

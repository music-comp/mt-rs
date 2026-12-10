use std::{env, fs};
use midly::{Format, MetaMessage, MidiMessage, Smf, Timing, TrackEventKind};

fn main() {
    for name in env::args().skip(1) {
        let bytes = fs::read(&name).unwrap();
        let smf = Smf::parse(&bytes).unwrap();
        println!("FILE {name} bytes={} format={:?} timing={:?} tracks={}", bytes.len(), smf.header.format, smf.header.timing, smf.tracks.len());
        for (track_i, track) in smf.tracks.iter().enumerate() {
            let mut time=0u64; let mut ons=Vec::new(); let mut note_offs=0usize;
            let mut tempos=Vec::new(); let mut signatures=Vec::new(); let mut programs=Vec::new();
            for e in track {
                time += u64::from(e.delta.as_int());
                match e.kind {
                    TrackEventKind::Midi { channel, message: MidiMessage::NoteOn { key, vel } } => ons.push((time,channel.as_int(),key.as_int(),vel.as_int())),
                    TrackEventKind::Midi { message: MidiMessage::NoteOff { .. }, .. } => note_offs+=1,
                    TrackEventKind::Midi { channel, message: MidiMessage::ProgramChange { program } } => programs.push((time,channel.as_int(),program.as_int())),
                    TrackEventKind::Meta(MetaMessage::Tempo(t)) => tempos.push((time,t.as_int())),
                    TrackEventKind::Meta(MetaMessage::TimeSignature(n,d,cc,bb)) => signatures.push((time,n,d,cc,bb)),
                    _=>{}
                }
            }
            println!("TRACK {track_i} events={} end_tick={time} note_on={} note_off={} tempos={tempos:?} signatures={signatures:?} programs={programs:?}",track.len(),ons.len(),note_offs);
            if !ons.is_empty(){
                println!("  note_on first={:?} last={:?}",ons.first().unwrap(),ons.last().unwrap());
                let mut channels=std::collections::BTreeSet::new(); let mut velocities=std::collections::BTreeSet::new(); let mut keys=std::collections::BTreeSet::new(); let mut ticks=std::collections::BTreeSet::new();
                for (t,c,k,v) in &ons { channels.insert(*c); velocities.insert(*v); keys.insert(*k); ticks.insert(*t); }
                println!("  channels={channels:?} velocities={velocities:?} distinct_keys={} distinct_on_ticks={} sorted_keys={keys:?}",keys.len(),ticks.len());
            }
        }
    }
    let _ = (Format::Parallel, Timing::Metrical(midly::num::u15::from(480)));
}

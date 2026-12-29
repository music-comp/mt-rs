use midly::{MidiMessage as M, Smf, TrackEventKind as Kind};
use std::{env, fs, process::Command};
fn main() {
    let a = env::args_os().skip(1).collect::<Vec<_>>();
    let raw = fs::read(&a[2]).unwrap();
    for name in ["pitch", "onset", "cutoff"] {
        let mut smf = Smf::parse(&raw).unwrap();
        let track = &mut smf.tracks[0];
        let mut t = 0;
        let mut changed = false;
        for e in track {
            t += e.delta.as_int();
            if name == "onset" && (t == 26 * 480 || t == 28 * 480) && e.delta.as_int() > 0 {
                let n = e.delta.as_int();
                e.delta = if t == 26 * 480 { n + 1 } else { n - 1 }.into();
                changed = true;
            }
            if name == "cutoff" && t == 52 * 480 && e.delta.as_int() > 0 {
                e.delta = (e.delta.as_int() - 1).into();
                changed = true;
            }
            if name == "pitch"
                && let Kind::Midi { channel, message } = &mut e.kind
                && channel.as_int() == 2
            {
                match message {
                    M::NoteOn { key, .. } if t == 26 * 480 => {
                        *key = 64.into();
                        changed = true;
                    }
                    M::NoteOff { key, .. } if t == 28 * 480 => *key = 64.into(),
                    _ => {}
                }
            }
        }
        assert!(changed);
        let path = format!("wrong-{name}.mid");
        smf.save(&path).unwrap();
        let out = Command::new(&a[3])
            .args(&a[..2])
            .arg(&path)
            .arg("unexpected.wav")
            .output()
            .unwrap();
        assert!(!out.status.success());
        let err = String::from_utf8(out.stderr).unwrap();
        assert!(
            err.contains("assertion") || err.contains("panicked"),
            "{err}"
        );
        println!(
            "rejected {name}: {}",
            err.lines().find(|s| s.contains("assertion")).unwrap()
        );
    }
}

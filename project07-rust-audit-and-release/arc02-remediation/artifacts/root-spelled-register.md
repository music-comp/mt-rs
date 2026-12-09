# Root follow-up: spelled notes versus pitch-class reduction

Observed2026-12-08 America/Chicago by root against immutable release/0.6.x12dc43f2648333edff2a89a9b57052ee8cd56202; no source edits. This is a newly reproduced core-remediation lead, separate from accepted OTHstack slice01. CDC must incorporate/classify it before affected core implementation; it does not invalidate the bounded stack gate or claim a new full audit.

Owning implementations note/mod.rs::Note::midi_pitch and parse_midi_pitch both reduce Pitch through as_u8 before combining the scientific octave. voice_leading/mod.rs::absolute_pitch does likewise. A signed accidental crossing the C/B octave boundary then changes the note by twelve semitones. Note.octave explicitly promises standard notation, with C4=60.

| Input | Actual Note MIDI | Actual parsed MIDI | Required absolute MIDI |
| --- | --- | --- | --- |
| Cb4 |71 |71 |59 |
| B#4 |60 |60 |72 |
| Cbb4 |70 |70 |58 |
| B##4 |61 |61 |73 |
| C4 positive control |60 |60 |60 |

minimal_movement(Cb4,B3) reports movement-12/total12, although the spelled notes sound at the same absolute pitch and required movement is0. Source also truncates unequal voice arrays through min(len): [C4,D4] to[E4] yields one movement4/total4, dropping D4. This latter is an actual supported-code observation under a documented same-length precondition; the next core design must explicitly resolve its invalid-input behavior rather than infer a newly accepted policy here.

The octave/accidental oracle uses the natural letter semitone plus signed accidental plus12*(octave+1), preserving the octave carry before any PC reduction. [Official music21 pitch documentation](https://music21.org/music21docs/moduleReference/modulePitch.html#music21.pitch.Pitch.isEnharmonic) independently explains that octave numbers follow the natural letter: C4 and B#3 are enharmonic, while C4 and B#4 are not. This supports the register distinction; music21's separate out-of-range MIDI policy is not adopted.

Exact external consumer source (default library plus actual midi feature):

```rust
use music_comp_mt::note::{Note, Pitch, NoteLetter, parse_midi_pitch};
use music_comp_mt::voice_leading::minimal_movement;
fn main() {
 for (s,letter,accidental,octave,expected) in [("Cb4",NoteLetter::C,-1,4,59u8),("B#4",NoteLetter::B,1,4,72),("Cbb4",NoteLetter::C,-2,4,58),("B##4",NoteLetter::B,2,4,73),("C4",NoteLetter::C,0,4,60)] {
  let n=Note::new(Pitch::new(letter,accidental),octave);
  println!("{s} Note.midi={} parsed={:?} expected={expected}",n.midi_pitch(),parse_midi_pitch(s));
 }
 let a=Note::new(Pitch::new(NoteLetter::C,-1),4);
 let b=Note::new(Pitch::new(NoteLetter::B,0),3);
 println!("Cb4->B3 {:?} expected0",minimal_movement(&[a],&[b]));
 let c=Note::new(Pitch::new(NoteLetter::C,0),4);
 let d=Note::new(Pitch::new(NoteLetter::D,0),4);
 let e=Note::new(Pitch::new(NoteLetter::E,0),4);
 println!("unequal {:?}",minimal_movement(&[c,d],&[e]));
}
```

Executed cargo run --quiet --offline --locked --manifest-path /tmp/mt-rs-oth-probe/Cargo.toml --bin spelled_register --features music-comp-mt/midi with root-owned CARGO_TARGET_DIR=/tmp/mt-rs-root-review-target; exit0. Manifest dependency path points at immutable .6. The output above is diagnostic evidence of defects, not passing product behavior. Core repair must trace all physical absolute-note consumers and preserve PC-only renderer scope; no request to add letter-aware spelling to OTHPCrenderers follows from this witness.

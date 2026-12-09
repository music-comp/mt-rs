# Root follow-up: note producers and the absolute-register consumer

Observed 2026-12-08 (America/Chicago) by root against immutable `release/0.6.x` at `12dc43f2648333edff2a89a9b57052ee8cd56202`, default library plus the actual MIDI feature. This is additional runtime evidence for RUST-015, following CDC's separate immutable-source trace. It does not affect the bounded accepted OTH stack slice or the active checked-operations assignment.

The existing key-aware Chord/Scale note producers can assign a preferred spelling while retaining or reconstructing the wrong written octave. The old modulo-based MIDI conversion can mask that mistake. A consumer-only formula fix is insufficient: actual structured notes and their derived sounding pitches must agree.

| Producer | Actual stored written notes | Actual old MIDI | Natural-letter absolute values of those fields | Required sounding sequence |
| --- | --- | --- | --- | --- |
| C# major scale, ascending from C#4 | C#4,D#4,E#4,F#4,G#4,A#4,B#5,C#5 |61,63,65,66,68,70,72,73 |61,63,65,66,68,70,84,73 |61,63,65,66,68,70,72,73; B#4 at 72 |
| Gb major scale, ascending from Gb4 | Gb4,Ab4,Bb4,Cb4,Db5,Eb5,F5,Gb5 |66,68,70,71,73,75,77,78 |66,68,70,59,73,75,77,78 |66,68,70,71,73,75,77,78; Cb5 at 71 |
| C# major-seventh chord at default root octave 4 | C#4,E#4,G#4,B#5 |61,65,68,72 |61,65,68,84 |61,65,68,72; B#4 at 72 |
| Cb major triad at default root octave 4 | Cb4,Eb5,Gb5 |71,75,78 |59,75,78 |59,63,66; Cb4,Eb4,Gb4 |

The expected numeric sequences follow tonic absolute pitch plus the existing major scale or chord interval recipes. Written-note fields follow the scientific octave of the natural letter; the primary corroboration is already linked in root-spelled-register.md. No new PC-only renderer spelling feature is proposed. Existing preferred spelling may be retained with a correctly adjusted octave; future core design must settle its exact public behavior explicitly.

Exact external consumer:

```rust
use music_comp_mt::{note::{Note,Notes,Pitch,NoteLetter},scale::{Scale,ScaleType,Mode,Direction},chord::{Chord,Quality,Number}};
fn absolute(n:&Note)->i32{let base=match n.pitch.letter{NoteLetter::C=>0,NoteLetter::D=>2,NoteLetter::E=>4,NoteLetter::F=>5,NoteLetter::G=>7,NoteLetter::A=>9,NoteLetter::B=>11};12*(i32::from(n.octave)+1)+base+i32::from(n.pitch.accidental)}
fn show(label:&str,ns:Vec<Note>){println!("{label} written={:?} old_midi={:?} natural_letter_absolute={:?}",ns.iter().map(|n|format!("{}{}",n.pitch,n.octave)).collect::<Vec<_>>(),ns.iter().map(Note::midi_pitch).collect::<Vec<_>>(),ns.iter().map(absolute).collect::<Vec<_>>());}
fn main(){for(label,root)in[("C# major",Pitch::new(NoteLetter::C,1)),("Gb major",Pitch::new(NoteLetter::G,-1))]{show(label,Scale::new(ScaleType::Diatonic,root,4,Some(Mode::Ionian),Direction::Ascending).unwrap().notes());}show("C# major seventh",Chord::new(Pitch::new(NoteLetter::C,1),Quality::Major,Number::MajorSeventh).notes());show("Cb major triad",Chord::new(Pitch::new(NoteLetter::C,-1),Quality::Major,Number::Triad).notes());}
```

Executed cargo run --quiet --offline --locked --manifest-path /tmp/mt-rs-oth-probe/Cargo.toml --bin spelling_producers --features music-comp-mt/midi with root-owned CARGO_TARGET_DIR=/tmp/mt-rs-root-review-target; exit 0. Manifest points at the immutable 0.6 worktree. The printed natural-letter values use the explicit independent formula in the consumer, not the defective library conversion. These diagnostic differences are not passing product behavior. Both producer fields and final public MIDI/physical consumers need meaningful composition regressions before RUST-015 is closed.

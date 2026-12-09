# Root independent fiber-direction witness

Observed2026-12-08 by root, separate from CC. Immutable source release/0.6.x12dc43f2648333edff2a89a9b57052ee8cd56202. This supplements RUST-001 physical-versus-modular interpretation during remediation; no source change or acceptance claim.

Owning source quintal/fiber.rs::t1/t_minus1 moves every voice to the next/previous chord-scale PC. Active quartal/voicing.rs prose instead describes dropping the highest note or raising the lowest by an octave, and the same four voiced chords reversed. That is false for absolute MIDI tuples. Four steps transpose the whole tuple by an octave; any cycle equivalence must state its actual projection/equivalence relation. The finite prefix arrays differ.

Executed external temporary consumer using dependency path to the immutable0.6 library, default features; root-owned CARGO_TARGET_DIR=/tmp/mt-rs-root-review-target. Command cargo run --quiet --offline --locked --manifest-path /tmp/mt-rs-oth-probe/Cargo.toml --bin fiber_direction exited0. Source:

```rust
use music_comp_mt::quintal::{VoicedChord,t1,t_minus1,inversion_cycle};
fn main(){let c=VoicedChord::new([57,62,67,72]).unwrap();let a=inversion_cycle(&c);let mut d=c;let mut reverse=vec![d.pitches];for _ in 0..3{d=t_minus1(&d);reverse.push(d.pitches);}let mut up=c;for _ in 0..4{up=t1(&up);}println!("input={:?} down={:?} up_cycle={:?} down_cycle={:?} up_four={:?}",c.pitches,t_minus1(&c).pitches,a.map(|v|v.pitches),reverse,up.pitches);}
```

Observed arrays: downward step[55,60,62,69]; forward cycle[[57,62,67,72],[60,67,69,74],[62,69,72,79],[67,72,74,81]]; reverse cycle[[57,62,67,72],[55,60,62,69],[50,57,60,67],[48,55,57,62]]; fourth upward step[69,74,79,84]. Naive drop-top result would instead be[57,60,62,67]. Correct affected active prose in current/checked-operations repair; preserve algorithms. Do not claim the two canonical cycles enumerate every conceivable voicing of the set.

# Root independent reversal-boundary witness

Candidate attempt 1, baseline c5b8af, complete source digest 0212938028606bbffe9291612cea71d155a9a09a4a3865f0dd8dea7e29fd5635. Root actual public consumer, 2026-12-08 America/Chicago. This follows CDC's separately identified extra-step source concern; it is not CDC runtime evidence.

The binding verifier compares U(0..3), D(0..3), with D0=U0 and Dk=U(4-k)-12 for k=1..3. Its implementation additionally calculates and discards U4/D4, so an unused operation can fail after all specified tuples fit. The four-step octave law belongs to its separate check and does not enlarge this verifier's domain.

| Input | All required tuples fit and relation | Actual verifier |
| --- | --- | --- |
| [11,15,17,19] | true | Err MidiPitchOutOfRange voice 0, pitch -1 (unused D4) |
| [108,110,113,116] | true | Err MidiPitchOutOfRange voice 3, pitch 128 (unused U4) |

Independent integer nearest-PC calculation gives these required cycles (no MIDI wrapping):

- Low U: [[11,15,17,19],[15,17,19,23],[17,19,23,27],[19,23,27,29]]. Low D: [[11,15,17,19],[7,11,15,17],[5,7,11,15],[3,5,7,11]].
- High U: [[108,110,113,116],[110,113,116,120],[113,116,120,122],[116,120,122,125]]. High D: [[108,110,113,116],[104,108,110,113],[101,104,108,110],[98,101,104,108]].

Actual command: CARGO_TARGET_DIR=/tmp/mt-rs-root-review-target cargo run --quiet --offline --manifest-path /tmp/mt-rs-checked-review/Cargo.toml --bin reversal_bounds. Exit 0 means the diagnostic ran and asserted representability/relation; the two product Err values above are review failures, not passing verifier behavior. The dependency points to the frozen candidate's crates/mt package. No source, lock or product target was changed.

```rust
use music_comp_mt::quintal::{VoicedChord,inversion_cycle,t_minus1,t1_reversal_equivalence};
fn main(){
    for pitches in [[11,15,17,19],[108,110,113,116]] {
        let chord=VoicedChord::new(pitches).unwrap();
        let up=inversion_cycle(&chord).unwrap();
        let mut down=[chord;4];
        for k in 1..4{down[k]=t_minus1(&down[k-1]).unwrap();}
        let expected=(1..4).all(|k|(0..4).all(|v|i16::from(down[k].pitches()[v])==i16::from(up[4-k].pitches()[v])-12));
        assert!(expected);
        println!("input={pitches:?}; all specified U0..3/D0..3 fit, tuple relation={expected}; actual_verifier={:?}",t1_reversal_equivalence(&chord));
    }
}
```

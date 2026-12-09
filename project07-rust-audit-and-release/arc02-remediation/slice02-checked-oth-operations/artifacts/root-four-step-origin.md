# Root public witness: fourth transition versus cumulative four applications

Actual root execution against frozen candidate 2, tree 56780761849bfa766f4675364bb0665670c806ba17d28277899153f70f51b7a1, 2026-12-08 America/Chicago. This is root evidence, following CDC's independent source identification of the remaining false fourth-step prose. No source/lock/product target change.

Let U(k)=T1^k(r). For r=[48,55,62,69], literal expected values and actual public calls agree:

| Quantity | Value |
| --- | --- |
| U0 | [48,55,62,69] |
| U3 | [57,62,72,79] |
| U4 | [60,67,74,81] |
| One fourth transition U4−U3 | [3,5,2,2], total 12 |
| Four cumulative applications U4−U0 | [12,12,12,12], total 48 |
| Closing distance d(U3,U0) | 36 |

Thus the four-element returned array [U0,U1,U2,U3] has L1 distances [12,12,12,36] when closing to U0. The separately computed next T1 transition has distance12. U4 is one octave above the ORIGINAL r in each voice; the individual fourth transition does not raise every voice by12. Prose and a literal doctest must name the comparison origin explicitly.

Actual command: CARGO_TARGET_DIR=/tmp/mt-rs-root-review-target cargo run --quiet --offline --locked --manifest-path /tmp/mt-rs-checked-review/Cargo.toml --bin four_step_origin. Exit0; all literal assertions passed. The temporary path dependency resolves to the frozen candidate's crates/mt package. The actual emitted values are the table above.

```rust
use music_comp_mt::quintal::{inversion_cycle,inversion_l1_distances,t1,l1_distance,VoicedChord};
fn main(){
    let root=VoicedChord::new([48,55,62,69]).unwrap();
    let cycle=inversion_cycle(&root).unwrap();
    let third=cycle[3];let fourth=t1(&third).unwrap();
    assert_eq!(third.pitches(),[57,62,72,79]);assert_eq!(fourth.pitches(),[60,67,74,81]);
    let fourth_transition:[u8;4]=std::array::from_fn(|v|fourth.pitches()[v]-third.pitches()[v]);
    let cumulative_four:[u8;4]=std::array::from_fn(|v|fourth.pitches()[v]-root.pitches()[v]);
    assert_eq!(fourth_transition,[3,5,2,2]);assert_eq!(cumulative_four,[12,12,12,12]);
    assert_eq!(l1_distance(&third,&fourth),12);assert_eq!(l1_distance(&third,&root),36);
    assert_eq!(inversion_l1_distances(&root),Ok([12,12,12,36]));
    println!("U0={:?}; U3={:?}; U4={:?}",root.pitches(),third.pitches(),fourth.pitches());
    println!("Fourth transition U4-U3={fourth_transition:?}; cumulative U4-U0={cumulative_four:?}");
    println!("Fourth transition L1=12; closing to original U0 L1=36");
}
```

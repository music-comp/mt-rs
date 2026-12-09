use music_comp_mt::quintal::{PcChord, PcStack, StackKind, VoicedChord};
use music_comp_mt::quartal::{from_stacked_fourths_voiced, t_quartal, QuartalOrbit};
use music_comp_mt::quintal::Orbit;
fn main() {
    let fifth = PcStack::new(StackKind::Quintal, [0,6,1,9]).unwrap();
    assert_eq!(fifth.intervals_upward_mod12(), [6,7,8]);
    assert_eq!(fifth.dual().pitch_classes_in_stack_order(), [9,1,6,0]);
    assert_eq!(fifth.dual().intervals_upward_mod12(), [4,5,6]);
    let physical = VoicedChord::new([48,54,61,69]).unwrap();
    assert_eq!(physical.pitch_classes_in_voice_order(), [0,6,1,9]);
    assert_eq!(physical.pitches_descending(), [69,61,54,48]);
    assert_eq!(physical.signed_intervals_descending(), [-8,-7,-6]);
    let fourth = PcStack::from_intervals(StackKind::Quartal, 0, [5,5,5]).unwrap();
    assert_eq!(fourth.pitch_classes_in_stack_order(), [0,5,10,3]);
    assert_eq!(fourth.to_pc_chord().pcs(), [0,3,5,10]);
    let native = from_stacked_fourths_voiced(48, &[4,5,6]).unwrap();
    assert_eq!(native.pitches(), [48,52,57,63]);
    assert_eq!(native.adjacent_intervals_upward(), [4,5,6]);
    let nonroot = t_quartal(&from_stacked_fourths_voiced(57, &[5,5,5]).unwrap());
    assert_eq!(nonroot.pitches(), [55,60,62,69]);
    assert_eq!(nonroot.adjacent_intervals_upward(), [5,2,7]);
    let saddle = PcChord::new([0,2,6,8]).unwrap();
    assert_eq!(saddle.quartal_stack().unwrap().pitch_classes_in_stack_order(), [2,8,0,6]);
    assert_eq!(saddle.quartal_stack_from_quintal().unwrap().pitch_classes_in_stack_order(), [8,2,6,0]);
    assert_eq!(QuartalOrbit::Q555.to_quintal(), Orbit::Q777);
    let mut valid = 0;
    for kind in [StackKind::Quintal, StackKind::Quartal] {
        let lower = if kind == StackKind::Quintal { 6 } else { 4 };
        for root in 0..12u8 {
            for a in lower..=lower+2 {
                for b in lower..=lower+2 {
                    for c in lower..=lower+2 {
                        let expected = [root, (root+a)%12, (root+a+b)%12, (root+a+b+c)%12];
                        let unique = (0..4).all(|i| ((i+1)..4).all(|j| expected[i] != expected[j]));
                        let result = PcStack::from_intervals(kind, root, [a,b,c]);
                        assert_eq!(result.is_ok(), unique);
                        if let Ok(stack) = result {
                            assert_eq!(stack.pitch_classes_in_stack_order(), expected);
                            assert_eq!(stack.intervals_upward_mod12(), [a,b,c]);
                            let json = serde_json::to_value(stack).unwrap();
                            assert_eq!(json["kind"], if kind == StackKind::Quintal { "quintal" } else { "quartal" });
                            assert_eq!(json["pitch_classes_in_stack_order"], serde_json::json!(expected));
                            assert_eq!(serde_json::from_value::<PcStack>(json).unwrap(), stack);
                            assert_eq!(stack.dual().dual(), stack);
                            valid += 1;
                        }
                    }
                }
            }
        }
    }
    println!("PASS physical/asymmetric/native/nonroot/independent-policy hand oracles; {valid} ordered-stack recipe+JSON roundtrips across both kinds and all12roots");
}

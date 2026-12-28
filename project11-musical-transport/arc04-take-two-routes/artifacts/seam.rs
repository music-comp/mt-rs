//! Check the B–C seam directly against signed traces, without provider indices.
use music_comp_mt::{
    oth::{FixedIndexRegister, HarmonicConnection, HarmonicRule, VoicingSpace},
    quintal::{
        BaseSpace,
        StackKind::{Quartal, Quintal},
    },
};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let base = BaseSpace::new();
    let space = VoicingSpace::new();
    let common = HarmonicConnection::new(&base, &space, HarmonicRule::CommonTone)?;
    let fixed = HarmonicConnection::new(&base, &space, HarmonicRule::FixedIndex)?;
    let physical = common.registered()?;
    let indexed = fixed.registered_with(FixedIndexRegister::NormalizedBass)?;
    let mut rising = [0usize; 12];
    let mut falling = [0usize; 12];
    let mut carry = [0usize; 3];
    let mut variable = 0;
    let mut count = 0;
    for (i, j) in base.arcs() {
        let a = base.chords()[i];
        let b = base.chords()[j];
        let mut up = None;
        for pc in 0..12u8 {
            let next = (pc + 1) % 12;
            if a.pcs().contains(&pc)
                && !b.pcs().contains(&pc)
                && b.pcs().contains(&next)
                && !a.pcs().contains(&next)
            {
                assert!(up.replace((pc, 1)).is_none());
                rising[usize::from(pc)] += 1;
            }
            if b.pcs().contains(&pc)
                && !a.pcs().contains(&pc)
                && a.pcs().contains(&next)
                && !b.pcs().contains(&next)
            {
                assert!(up.replace((pc, -1)).is_none());
                falling[usize::from(pc)] += 1;
            }
        }
        let (lower, sign) = up.unwrap();
        let mut changed = 0;
        for family in [Quintal, Quartal] {
            for state in space.states(a, family)? {
                let source = state.normalized();
                let target = physical.trace(source, family, &[b], None)?.pitches()[1];
                let local = space.project_registered(target, family)?.normalized();
                let expected = if lower == 11
                    && ((sign == 1 && source[0] == 11) || (sign == -1 && source[0] == 0))
                {
                    sign
                } else {
                    0
                };
                assert_eq!(target, local.map(|p| p + 12 * expected));
                carry[(expected + 1) as usize] += 1;
                changed += usize::from(expected != 0);
                let other = indexed.trace(source, family, &[b], None)?.pitches()[1];
                assert_eq!(other, space.project_registered(other, family)?.normalized());
                count += 1;
            }
        }
        assert_eq!(changed, if lower == 11 { 2 } else { 0 });
        variable += usize::from(changed != 0);
    }
    assert_eq!(count, 9600);
    assert_eq!(rising, [50; 12]);
    assert_eq!(falling, [50; 12]);
    assert_eq!(variable, 100);
    assert_eq!(carry, [100, 9400, 100]);
    println!("Ascending per semitone from C through B {rising:?}");
    println!("Descending across the same boundaries {falling:?}");
    println!("{variable} directed B–C edges with two nonzero carries each");
    println!("Common-tone carries [-1,0,+1] = {carry:?}. Fixed-index zero carries = {count}.");
    Ok(())
}

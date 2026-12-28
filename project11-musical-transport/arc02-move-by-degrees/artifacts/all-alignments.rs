//! One declared alignment for every ordered pair of nonempty equal-sized collections.
//! Supply the pitches in cyclic order from a chosen registered member. This oracle
//! matches adjacent listed pitches directly, without provider ranks or division by scale size.
use music_comp_mt::scale::RegisteredScale;
struct Reading {
    scale: RegisteredScale,
    high: RegisteredScale,
    pitches: Vec<i64>,
    mask: u16,
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut groups: [Vec<Reading>; 13] = std::array::from_fn(|_| Vec::new());
    for mask in 1_u16..4096 {
        let pcs = (0u8..12)
            .filter(|pc| mask & (1 << pc) != 0)
            .collect::<Vec<_>>();
        let pc = pcs[usize::from(mask) % pcs.len()];
        let root = i64::from(pc) + 12 * (i64::from(mask % 11) - 3);
        let pitches = (root..root + 12)
            .filter(|x| pcs.contains(&(x.rem_euclid(12) as u8)))
            .collect::<Vec<_>>();
        assert_eq!(pitches.len(), pcs.len());
        groups[pcs.len()].push(Reading {
            scale: RegisteredScale::new(pcs.iter().copied(), root)?,
            high: RegisteredScale::new(pcs, root + 12)?,
            pitches,
            mask,
        });
    }
    let (mut pairs, mut notes, mut bad_sizes) = (0u64, 0u64, 0u64);
    for (k, group) in groups.iter().enumerate().skip(1) {
        for a in group {
            for b in group {
                let mapped = a.scale.map_voices(&b.scale, &a.pitches, 0, None)?;
                assert_eq!(mapped.len(), k);
                for ((&x, &y), m) in a.pitches.iter().zip(&b.pitches).zip(&mapped) {
                    assert_eq!(m.coordinate, y);
                    assert_eq!(m.carry, i128::from(y.div_euclid(12) - x.div_euclid(12)));
                    let back = b.scale.map_to(&a.scale, m.coordinate, 0)?;
                    assert_eq!((back.coordinate, back.carry), (x, -m.carry));
                    let lifted = a.scale.map_to(&b.high, x, 0)?;
                    assert_eq!((lifted.coordinate, lifted.carry), (y + 12, m.carry + 1));
                    notes += 1;
                }
                // A further signed octave in degrees must add the same signed twelve.
                let sign = if (a.mask ^ b.mask) & 1 == 0 { 1 } else { -1 };
                let moved = a.scale.map_to(&b.scale, a.pitches[0], sign * k as i64)?;
                assert_eq!(moved.coordinate, b.pitches[0] + sign * 12);
                pairs += 1;
            }
            for other in groups.iter().skip(1).filter(|g| g[0].pitches.len() != k) {
                for b in other {
                    use music_comp_mt::scale::{
                        DegreeError, RegisteredScaleError as Error, VoiceMotionError as Voice,
                    };
                    assert_eq!(
                        a.scale.map_voices(&b.scale, &[], 0, None),
                        Err(Error::Voices(Voice::Map(DegreeError::SizeMismatch)))
                    );
                    bad_sizes += 1;
                }
            }
        }
        println!(
            "{k:2} classes  {:4} collections  {:6} ordered compatible pairs",
            group.len(),
            group.len().pow(2)
        );
    }
    assert_eq!(pairs, 2_704_155);
    assert_eq!(notes, 16_224_936);
    assert_eq!(bad_sizes + pairs, 4095 * 4095);
    println!(
        "{pairs} anchored pairs, {notes} member images with inverse and raised origin, {bad_sizes} incompatible pairs rejected"
    );
    Ok(())
}

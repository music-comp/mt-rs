//! Exhaust every ascending four-pitch MIDI input, including repeated residues.
//! Use the public library and a semitone scan independent of the implementation.
use music_comp_mt::quintal::{
    inversion_cycle, t1, t1_reversal_equivalence, t_minus1, QuintalError as E, VoicedChord,
};
type P = [u8; 4];
fn next(p: P, sign: i16) -> Result<P, E> {
    let mask = p.into_iter().fold(0u16, |bits, x| bits | (1 << (x % 12)));
    if mask.count_ones() != 4 {
        return Err(E::DuplicatePitchClasses);
    }
    let mut result = p;
    for (voice, x) in p.into_iter().enumerate() {
        let mut pitch = i16::from(x) + sign;
        while mask & (1 << pitch.rem_euclid(12)) == 0 {
            pitch += sign;
        }
        if !(0..=127).contains(&pitch) {
            return Err(E::MidiPitchOutOfRange { voice, pitch });
        }
        result[voice] = pitch as u8;
    }
    // A strict successor (or predecessor) is increasing on the lifted periodic set.
    assert!(result.windows(2).all(|pair| pair[0] < pair[1]));
    Ok(result)
}
fn cycle(p: P, sign: i16) -> Result<[P; 4], E> {
    let mut path = [p; 4];
    for i in 1..4 {
        path[i] = next(path[i - 1], sign)?;
    }
    Ok(path)
}
fn main() {
    let mut total = 0u64;
    let mut counts = [[0u64; 6]; 2];
    let mut complete = 0u64;
    let mut edge = 0u64;
    for a in 0..125 {
        for b in a + 1..126 {
            for c in b + 1..127 {
                for d in c + 1..128 {
                    total += 1;
                    let p = [a, b, c, d];
                    let v = VoicedChord::new(p).unwrap();
                    assert_eq!(v.adjacent_intervals_upward(), [b - a, c - b, d - c]);
                    assert_eq!(
                        v.signed_intervals_descending(),
                        [
                            c as i16 - d as i16,
                            b as i16 - c as i16,
                            a as i16 - b as i16
                        ]
                    );
                    for (i, (sign, actual)) in
                        [(1, t1(&v)), (-1, t_minus1(&v))].into_iter().enumerate()
                    {
                        let expected = next(p, sign);
                        assert_eq!(actual.map(|x| x.pitches()), expected, "{p:?} {sign}");
                        let k = match expected {
                            Ok(_) => 0,
                            Err(E::DuplicatePitchClasses) => 1,
                            Err(E::MidiPitchOutOfRange { voice, .. }) => voice + 2,
                            _ => unreachable!(),
                        };
                        counts[i][k] += 1;
                    }
                    let up = cycle(p, 1);
                    assert_eq!(
                        inversion_cycle(&v).map(|vs| vs.map(|x| x.pitches())),
                        up,
                        "{p:?}"
                    );
                    if up.is_ok() && d >= 116 {
                        edge += 1;
                    }
                    let expected = up.and_then(|asc| {
                        cycle(p, -1).map(|desc| {
                            for i in 1..4 {
                                assert_eq!(asc[4 - i], desc[i].map(|x| x + 12));
                            }
                            complete += 1;
                            true
                        })
                    });
                    assert_eq!(t1_reversal_equivalence(&v), expected, "{p:?}");
                }
            }
        }
    }
    assert_eq!(total, 128 * 127 * 126 * 125 / 24u64);
    println!("PASS {total} ascending inputs, {complete} complete bidirectional cycles, {edge} require stopping at three upward steps");
    println!("success, duplicate, out of range by voice, forward then backward {counts:?}");
}

use music_comp_mt::{
    quartal::quartal_root,
    quintal::{PcChord, StackKind, quintal_root},
};

// Derived from the pre-Arc04 root constructors and semitone walking. This
// module never uses HarmonicConnection or the provider's coordinate engine.
pub fn adjacent(mut pitch: i64, pcs: [u8; 4], sign: i64) -> i64 {
    loop {
        pitch = pitch.checked_add(sign).unwrap();
        if pcs.contains(&(pitch.rem_euclid(12) as u8)) {
            return pitch;
        }
    }
}

pub fn scalar(mut pitches: [i64; 4], pcs: [u8; 4], amount: i64) -> [i64; 4] {
    for _ in 0..amount.unsigned_abs() {
        pitches = pitches.map(|p| adjacent(p, pcs, amount.signum()));
    }
    pitches
}

pub fn normalized(pitches: [i64; 4]) -> [i64; 4] {
    let octave = pitches[0].div_euclid(12) * 12;
    pitches.map(|p| p - octave)
}

pub fn representative(chord: PcChord, family: StackKind, successor: usize) -> [i64; 4] {
    let root = match family {
        StackKind::Quintal => quintal_root(&chord, 3).unwrap().pitches().map(i64::from),
        StackKind::Quartal => quartal_root(&chord, 3).unwrap().pitches().map(i64::from),
    };
    normalized(scalar(root, chord.pcs(), successor as i64))
}

pub fn native_rank(family: StackKind, successor: usize) -> u8 {
    if family == StackKind::Quintal {
        successor as u8
    } else {
        ((4 - successor) % 4) as u8
    }
}

pub fn common_tone(pitches: [i64; 4], source: PcChord, target: PcChord) -> [i64; 4] {
    let from: Vec<_> = source
        .pcs()
        .into_iter()
        .filter(|p| !target.pcs().contains(p))
        .collect();
    let to: Vec<_> = target
        .pcs()
        .into_iter()
        .filter(|p| !source.pcs().contains(p))
        .collect();
    assert_eq!((from.len(), to.len()), (1, 1));
    let delta = match (to[0] + 12 - from[0]) % 12 {
        1 => 1,
        11 => -1,
        other => panic!("non-edge difference {other}"),
    };
    let mut moved = pitches;
    let slot = pitches
        .iter()
        .position(|p| p.rem_euclid(12) == i64::from(from[0]))
        .unwrap();
    moved[slot] = moved[slot].checked_add(delta).unwrap();
    assert_eq!(
        moved.iter().zip(pitches).filter(|(a, b)| **a != *b).count(),
        1
    );
    moved
}

pub fn is_edge(source: PcChord, target: PcChord) -> bool {
    let from: Vec<_> = source
        .pcs()
        .into_iter()
        .filter(|p| !target.pcs().contains(p))
        .collect();
    let to: Vec<_> = target
        .pcs()
        .into_iter()
        .filter(|p| !source.pcs().contains(p))
        .collect();
    from.len() == 1 && to.len() == 1 && [1, 11].contains(&((to[0] + 12 - from[0]) % 12))
}

// Attributed route: staged discrete-maths 0.2.0, examples/four_returns/walk.txt,
// preserved original Four Returns study. These are base chords, not replacement
// arrivals: expected sounding motion is computed slot by slot above.
pub const ROUTE: [[u8; 4]; 13] = [
    [0, 2, 7, 9],
    [0, 2, 7, 10],
    [0, 2, 8, 10],
    [0, 3, 8, 10],
    [0, 3, 8, 11],
    [0, 4, 8, 11],
    [0, 5, 8, 11],
    [0, 6, 8, 11],
    [1, 6, 8, 11],
    [0, 1, 6, 8],
    [0, 1, 6, 9],
    [0, 1, 7, 9],
    [0, 2, 7, 9],
];

pub fn play(mut pitches: [i64; 4], route: &[PcChord]) -> Vec<[i64; 4]> {
    let mut trace = vec![pitches];
    for pair in route.windows(2) {
        pitches = common_tone(pitches, pair[0], pair[1]);
        trace.push(pitches);
    }
    trace
}

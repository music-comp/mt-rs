//! Two tunings of E–B. An external check against both unpacked packages.
use music_comp_discrete_maths::{
    group::{FiniteAction, Permutation, PermutationGroup},
    logarithmic::{EqualDivision, log2_ratio},
    ratio::PositiveRatio,
};
use music_comp_mt::{
    acoustics::{HarmonicAnalysis, HarmonicOptions, HarmonicSeries},
    oth::{DyadSpace, PcDyad},
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let root = HarmonicAnalysis::from_note("C3", HarmonicOptions::default())?
        .metadata
        .fundamental
        .frequency_hz;
    let series = HarmonicSeries::new(root, 243)?;
    let grid = EqualDivision::new(root, 2.0, 12)?;
    let ratio = |i: usize| series.partials()[i - 1].reduced_ratio();
    let hz = |i| {
        let (n, d) = ratio(i);
        root * n as f64 / d as f64
    };
    let dyad = |pair: [usize; 2]| -> Result<PcDyad, Box<dyn std::error::Error>> {
        let [a, b] = pair.map(|i| grid.nearest(hz(i)));
        Ok(PcDyad::new([
            a?.index().rem_euclid(12) as u8,
            b?.index().rem_euclid(12) as u8,
        ])?)
    };
    let cg = dyad([1, 3])?;
    let da = dyad([9, 27])?;
    let eb = dyad([5, 15])?;
    let higher = dyad([81, 243])?;
    assert_eq!([cg.pcs(), da.pcs(), eb.pcs()], [[0, 7], [2, 9], [4, 11]]);
    assert_eq!(higher, eb);
    for (lower, upper) in [(5, 81), (15, 243)] {
        let (a, b) = ratio(upper);
        let (c, d) = ratio(lower);
        let delta = PositiveRatio::new(a * d, b * c)?;
        assert_eq!(delta, PositiveRatio::new(81, 80)?);
        let cents = 1200.0 * log2_ratio(hz(upper), hz(lower))?;
        assert!((cents - 21.5062895967).abs() < 1e-9);
        println!("{a}/{b} above {c}/{d} by 81/80 ({cents:.6} cents)");
    }
    let space = DyadSpace::new();
    let bridges = space.common_neighbours(cg, eb);
    assert_eq!(bridges.len(), 7);
    assert!(bridges.contains(&da));
    let opening = space.chord(cg, da).ok_or("missing C reading")?;
    let ending = space.chord(da, eb).ok_or("missing D reading")?;
    let notes = opening.pcs().map(usize::from);
    let target = ending.pcs().map(usize::from);
    let mut sets = Vec::new();
    for n in 0..12 {
        let mut row = notes.map(|x| (x + n) % 12);
        row.sort();
        assert!(!sets.contains(&row));
        sets.push(row);
    }
    let translate = Permutation::new((0..12).map(|x| (x + 1) % 12).collect())?;
    let invert = Permutation::new((0..12).map(|x| (12 - x) % 12).collect())?;
    let group = PermutationGroup::new(12, &[translate, invert], 24)?;
    let action = FiniteAction::new(&group, sets.len(), |g| {
        Permutation::new(
            sets.iter()
                .map(|s| {
                    let mut image = s.map(|x| g.apply(x).unwrap());
                    image.sort();
                    sets.iter().position(|&row| row == image).unwrap()
                })
                .collect(),
        )
        .unwrap()
    })?;
    let pos = sets
        .iter()
        .position(|&s| s == target)
        .ok_or("different orbit")?;
    let traversal = opening
        .quintal_stack()
        .unwrap()
        .pitch_classes_in_stack_order();
    let goal = ending
        .quintal_stack()
        .unwrap()
        .pitch_classes_in_stack_order();
    let mut readings = action
        .transporters(0, pos)?
        .map(|g| traversal.map(|x| g.apply(usize::from(x)).unwrap() as u8))
        .collect::<Vec<_>>();
    readings.sort();
    let mut reversed = goal;
    reversed.reverse();
    assert_eq!(readings, [goal, reversed]);
    assert_eq!(goal, traversal.map(|x| (x + 2) % 12));
    assert_eq!(reversed, traversal.map(|x| 11 - x));
    println!("C–G → D–A → E–B. T2 and I11 give {readings:?} at either tuning.");
    Ok(())
}

use music_comp_mt::quartal::{
    quartal_orbits_by_betweenness, quartal_saddle_chords, verify_quartal_fiber_classes,
    verify_quartal_universal_l1_law, QuartalIntervalStructure, QuartalOrbit,
};
use music_comp_mt::quintal::{
    betweenness_centrality, classify_orbit, saddle_chords, verify_all_orbits_self_dual,
    verify_fiber_classes, verify_universal_l1_law, BaseSpace, FiberClass, Orbit, PcChord,
};

fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let graph = BaseSpace::new();
    let saddle_set = PcChord::new([0, 2, 6, 8])?;
    let scores = betweenness_centrality(&graph);
    assert!((scores[&saddle_set] - 0.045638334234672145).abs() < 1e-12);
    let total: f64 = scores.values().sum();
    assert!((total - 94_686.0 / 25_651.0).abs() < 1e-10);
    let saddles = saddle_chords(&graph);
    assert_eq!(saddles.len(), 6);
    assert!(saddles.iter().all(|c| classify_orbit(c) == Some(Orbit::Q686)));
    let quartal = quartal_saddle_chords(&graph);
    assert_eq!(quartal.len(), 6);
    assert!(quartal.iter().all(|(_, s)| *s == QuartalIntervalStructure(6, 4, 6)));
    let ranked = quartal_orbits_by_betweenness(&graph);
    assert_eq!(ranked.len(), 14);
    assert_eq!(ranked[0].0, QuartalOrbit::Q646);

    assert!(verify_universal_l1_law(&graph).is_ok());
    assert!(verify_quartal_universal_l1_law(&graph).is_ok());
    let classes = verify_fiber_classes(&graph);
    assert_eq!(classes, verify_quartal_fiber_classes(&graph));
    assert_eq!(classes.len(), 14);
    assert_eq!(classes.values().filter(|&&c| c == FiberClass::ClassB).count(), 3);
    assert_eq!(classes[&Orbit::Q676], FiberClass::ClassB);
    assert_eq!(classes[&Orbit::Q686], FiberClass::ClassB);
    assert_eq!(classes[&Orbit::Q688], FiberClass::ClassB);
    assert!(verify_all_orbits_self_dual(&graph));
    Ok(())
}

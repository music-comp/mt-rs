use music_comp_mt::harmonize::{
    classify_trajectory, match_functional_pathways, Harmonization, Trajectory,
};
use music_comp_mt::quartal::{
    quartal_orbits_in, quartal_pathway_stops, FunctionalRegion, Pathway, QuartalOrbit,
};
use music_comp_mt::quintal::{quintal_root, PcChord, VoicedChord};
use music_comp_mt::voice_leading::min_voiced_chord_l1;

fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    assert_eq!(QuartalOrbit::Q554.functional_region(), FunctionalRegion::Plateau);
    assert_eq!(quartal_orbits_in(FunctionalRegion::Slope), vec![
        QuartalOrbit::Q655, QuartalOrbit::Q564, QuartalOrbit::Q654, QuartalOrbit::Q645,
    ]);
    assert_eq!(Pathway::Cadence.region_sequence(), &[
        FunctionalRegion::Saddle, FunctionalRegion::Slope, FunctionalRegion::Summit,
    ]);
    let stops = quartal_pathway_stops(Pathway::Cadence);
    assert_eq!(stops.len(), 3);
    assert_eq!(stops[0], (FunctionalRegion::Saddle, vec![QuartalOrbit::Q646]));
    assert_eq!(stops[2], (FunctionalRegion::Summit, vec![QuartalOrbit::Q555]));

    // At this pin only, Harmonization has public fields. Reconcile after Slice09.
    let chords: Vec<VoicedChord> = [
        [0, 2, 6, 8], // Q686: Saddle, degree 8
        [0, 3, 7, 9], // Q786: Slope, degree 6
        [0, 2, 7, 9], // Q777: Summit, degree 8
    ].into_iter().map(|pcs| {
        PcChord::new(pcs).and_then(|set| quintal_root(&set, 3))
    }).collect::<Result<_, _>>()?;
    assert_eq!(chords.iter().map(VoicedChord::pitches).collect::<Vec<_>>(), vec![
        [48, 54, 62, 68], [48, 55, 63, 69], [48, 55, 62, 69],
    ]);
    let per_step_movements: Vec<u32> = chords.windows(2)
        .map(|w| min_voiced_chord_l1(&w[0], &w[1])).collect();
    let total_movement: u32 = per_step_movements.iter().sum();
    let view = Harmonization { chords, per_step_movements, total_movement };
    assert_eq!(view.per_step_movements, vec![3, 1]);
    assert_eq!(view.total_movement, 4);
    let matches = match_functional_pathways(&view);
    assert_eq!(matches.len(), 1);
    assert_eq!(matches[0].pathway, Pathway::Cadence);
    assert_eq!((matches[0].start_position, matches[0].end_position), (0, 2));
    assert_eq!(classify_trajectory(&view), Trajectory::Mixed);
    Ok(())
}

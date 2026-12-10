use music_comp_mt::quartal::{quartal_orbit_modes, QuartalOrbit};
use music_comp_mt::quintal::{
    all_modes, modes_by_opening_interval, orbit_modes, orbit_step_sequence,
    ModeError, Orbit, OthMode,
};
use music_comp_mt::set_class::PitchClassSet;

fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    assert_eq!(orbit_step_sequence(&Orbit::Q777), [2, 5, 2, 3]);
    let expected = [
        ([2, 5, 2, 3], [0, 2, 7, 9]),
        ([5, 2, 3, 2], [0, 5, 7, 10]),
        ([2, 3, 2, 5], [0, 2, 5, 7]),
        ([3, 2, 5, 2], [0, 3, 5, 10]),
    ];
    for (rotation, (steps, pcs)) in expected.into_iter().enumerate() {
        let mode = OthMode::new(Orbit::Q777, rotation as u8)?;
        assert_eq!(mode.steps(), steps);
        assert_eq!(mode.pcs_from_c(), pcs);
        assert_eq!(mode.opening_interval(), steps[0]);
    }
    assert_eq!(OthMode::new(Orbit::Q777, 4), Err(ModeError::InvalidRotation(4)));
    let summit = orbit_modes(&Orbit::Q777);
    assert_eq!(summit.distinct_count(), 4);
    assert_eq!(summit.forte_number(), Some("4-23".to_string()));
    assert!(summit.parent_scales().is_empty());
    assert_eq!(quartal_orbit_modes(&QuartalOrbit::Q555), summit);
    assert_eq!(quartal_orbit_modes(&QuartalOrbit::Q555).orbit(), Orbit::Q777);

    let r0 = OthMode::new(Orbit::Q686, 0)?;
    let r2 = OthMode::new(Orbit::Q686, 2)?;
    assert_eq!(r0.steps(), [2, 4, 2, 4]);
    assert_eq!(r0.steps(), r2.steps());
    assert_ne!(r0, r2); // The requested rotation remains part of a standalone mode.
    assert_eq!(orbit_modes(&Orbit::Q686).distinct_count(), 2);
    assert_eq!(orbit_modes(&Orbit::Q676).distinct_count(), 2);
    assert_eq!(all_modes().len(), 14);
    assert_eq!(all_modes().iter().map(|m| m.modes().len()).sum::<usize>(), 52);
    assert!(modes_by_opening_interval(0).is_empty());

    let set = PitchClassSet::new(&[0, 2, 7, 9]);
    assert_eq!(set.normal_form(), vec![7, 9, 0, 2]);
    assert_eq!(set.prime_form(), vec![0, 2, 5, 7]);
    Ok(())
}

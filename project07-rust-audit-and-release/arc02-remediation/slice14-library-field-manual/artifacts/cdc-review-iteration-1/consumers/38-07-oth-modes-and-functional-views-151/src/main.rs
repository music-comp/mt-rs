use music_comp_mt::quintal::{
    all_parent_scales, orbit_modes, parent_scales, Orbit, ParentScale,
    ParentScaleError, QuintalError,
};
use music_comp_mt::scale::ScaleType;

fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let parents = parent_scales(&[0, 2, 7, 9])?;
    assert_eq!(parents.len(), 13);
    assert_eq!(parents[0].scale_type(), ScaleType::PentatonicMajor);
    assert_eq!(parents[0].root(), 0);
    assert_eq!(parents[0].pcs(), &[0, 2, 4, 7, 9]);
    assert_eq!(parents[0].coverage_ratio(), (4, 5));
    assert_eq!(parents[1].root(), 5);
    assert_eq!(parents[2].scale_type(), ScaleType::PentatonicMinor);
    assert_eq!(parents[2].root(), 2);
    assert_eq!(parents[1].pcs(), parents[2].pcs()); // Named identities differ.
    assert!(parents.iter().all(|p| [0, 2, 7, 9].iter().all(|pc| p.pcs().contains(pc))));
    assert!(parents.iter().all(|p| p.scale_type() != ScaleType::Chromatic));
    assert!(parent_scales(&[0, 1, 2, 3])?.is_empty());
    assert_eq!(parent_scales(&[0, 0, 2, 7]),
        Err(ParentScaleError::InvalidTarget(QuintalError::DuplicatePitchClasses)));
    assert_eq!(parent_scales(&[0, 1, 2, 255]),
        Err(ParentScaleError::InvalidTarget(QuintalError::PitchClassOutOfRange(255))));

    let named = ParentScale::new(ScaleType::PentatonicMajor, 1, vec![10, 8, 5, 3, 1])?;
    assert_eq!(named.pcs(), &[1, 3, 5, 8, 10]);
    assert!(![0, 2, 7, 9].iter().all(|pc| named.pcs().contains(pc)));
    // A valid named scale alone does not claim to contain the target above.
    let chromatic = ParentScale::new(ScaleType::Chromatic, 7, (0..12).collect())?;
    assert_eq!(chromatic.root(), 7);
    assert_eq!(chromatic.coverage_ratio(), (4, 12));
    assert_eq!(all_parent_scales().len(), 14);
    assert!(orbit_modes(&Orbit::Q777).parent_scales().is_empty());
    Ok(())
}

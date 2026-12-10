use music_comp_mt::quintal::{
    modes_in_cluster, orbit_step_sequence, step_size_multiset, step_vocabulary_cluster,
    verify_fiber_mode_connection, verify_multiset_uniqueness,
    ModeError, Orbit, StepVocabularyCluster,
};

fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    verify_fiber_mode_connection()?;
    assert_eq!(step_vocabulary_cluster(&Orbit::Q676),
        StepVocabularyCluster::ContainsSemitone);
    assert_eq!(step_vocabulary_cluster(&Orbit::Q686),
        StepVocabularyCluster::EvenStepsOnly);
    assert_eq!(step_vocabulary_cluster(&Orbit::Q767),
        StepVocabularyCluster::ContainsTritoneStep);
    let even = modes_in_cluster(StepVocabularyCluster::EvenStepsOnly);
    assert!(even.iter().any(|m| m.orbit() == Orbit::Q686));
    assert_eq!(step_size_multiset(&orbit_step_sequence(&Orbit::Q777)), [2, 2, 3, 5]);
    assert_eq!(step_size_multiset(&orbit_step_sequence(&Orbit::Q877)), [2, 2, 3, 5]);
    assert_eq!(verify_multiset_uniqueness(), Err(ModeError::MultisetCollision {
        a: Orbit::Q777, b: Orbit::Q877, multiset: [2, 2, 3, 5],
    }));
    Ok(())
}

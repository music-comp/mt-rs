use crate::note::Pitch;

/// Find pitch classes present in both inputs.
/// Returns pitches using the spelling from the first argument,
/// in the order they appear in the first argument.
pub fn common_tones(a: &[Pitch], b: &[Pitch]) -> Vec<Pitch> {
    let b_pcs = crate::set_class::cyclic_set(b.iter().map(|p| p.as_u8()));
    a.iter()
        .filter(|p| b_pcs.contains(u32::from(p.as_u8())))
        .copied()
        .collect()
}

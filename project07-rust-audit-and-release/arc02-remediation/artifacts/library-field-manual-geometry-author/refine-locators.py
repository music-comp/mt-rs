import pathlib,subprocess,re
pin='e0d50766ee8ab73ee9eb4afc6329c4f6ee227b4d';root=pathlib.Path('/tmp/mt-rs-manual-geometry-author/guides')
# The original proposed locators are replaced by actual definition/test lines.
fix={
('quintal/types.rs',30):'pub struct PcChord',('quintal/fiber.rs',95):'pub fn chord_scale',
('quartal/voicing.rs',18):'pub fn t_quartal(',('quintal/duality.rs',24):'pub fn t1_reversal_equivalence',
('quintal/verification.rs',133):'pub fn fiber_class',('quintal/test_fiber.rs',177):'fn test_l1_cycle_cost_72',
('quintal/test_duality.rs',94):'fn reversal_checkers_compare_only_the_required_finite_cycles',
('quintal/test_verification.rs',58):'fn test_fiber_class_q777',('quintal/orbit.rs',165):'pub fn classify_orbit',
('quintal/types.rs',95):'pub fn quintal_stack',('quintal/stack.rs',198):'pub fn dual',
('quintal/test_stack_contract.rs',150):'fn exhaustive_stack_selection_matches_independent_495_set_oracle',
('quintal/test_stack_contract.rs',325):'fn checked_storage_keeps_repeated_pitch_classes_physical_only',
('quintal/distance.rs',40):'pub fn distance',('quintal/geodesics.rs',100):'pub fn geodesics',
('quintal/geodesics.rs',234):'pub struct DistAndGeodesicCounts',
('quintal/base_space.rs',76):"impl<'de> Deserialize<'de> for BaseSpace",
('quintal/test_base_space.rs',237):'fn metadata_base_space_serde_accepts_only_canonical_indexed_graph',
('quartal/centrality.rs',52):'pub fn quartal_orbits_by_betweenness',
('quintal/verification.rs',150):'pub fn verify_universal_l1_law',
('quartal/verification.rs',15):'pub fn verify_quartal_universal_l1_law',
('quintal/duality.rs',65):'pub fn orbit_self_duality',
('quintal/test_centrality.rs',49):'fn centrality_all_scores_match_independent_oracle',
('quartal/test_verification.rs',56):'fn test_quartal_verifiers_agree_with_quintal',
('examples/oth_ridge_verify.rs',128):'    // 2. Summit and ridge.',
('quintal/test_fiber_orbits.rs',83):'fn test_exactly_two_orbits_per_pc_chord',
('quartal/orbit.rs',125):'pub fn from_quintal',('quintal/functional.rs',46):'pub fn functional_region',
('quartal/test_functional.rs',15):'fn test_all_14_quartal_orbits_map_to_correct_region',
('quintal/modes.rs',118):'pub struct OthMode',('quintal/modes.rs',220):'pub fn pc_chord_step_sequence',
('quintal/modes.rs',628):'pub fn orbit_modes',('set_class/mod.rs',51):'pub fn normal_form',
('quintal/test_modes.rs',379):'fn metadata_mode_all_56_rotations_derive_independent_arrays',
('quartal/test_modes.rs',15):'fn test_quartal_modes_match_quintal_for_all_orbits',
('quintal/modes.rs',267):'fn step_vocabulary_cluster_from_multiset',
('quintal/modes.rs',685):'pub fn verify_multiset_uniqueness',
('quintal/test_modes.rs',324):'fn test_multiset_collisions_exist',
('quintal/modes.rs',366):'impl ParentScale',('quintal/modes.rs',767):'fn scale_library',
('quintal/modes.rs',553):'pub fn parent_scales(&self)',
('quintal/test_modes.rs',436):'fn metadata_parent_factory_checks_precedence_and_patterns',
('quintal/modes.rs',194):"impl<'de> Deserialize<'de> for OthMode",
('quintal/modes.rs',484):"impl<'de> Deserialize<'de> for ParentScale",
('quintal/modes.rs',567):"impl<'de> Deserialize<'de> for OrbitModes",
('quintal/test_modes.rs',705):'fn metadata_serde_checks_mode_parent_and_orbit_snapshots',
('quintal/functional.rs',61):'pub enum Pathway',('quartal/functional.rs',33):'pub fn functional_region',
('harmonize/mod.rs',176):'pub struct Harmonization',('harmonize/functional.rs',145):'mod tests',
}
for f in root.glob('*.md'):
 text=f.read_text()
 def change(m):
  path=m[1];old=int(m[2]);suffix='/'.join(path.split('/')[-2:]);needle=fix.get((suffix,old))
  if not needle:return m[0]
  lines=subprocess.check_output(['git','show',pin+':'+path],text=True).splitlines()
  matches=[n for n,line in enumerate(lines,1) if needle in line]
  if len(matches)!=1:raise ValueError((path,needle,matches))
  return path+'#L'+str(matches[0])
 text=re.sub(r'(crates/mt/[^)#]+)#L(\d+)',change,text)
 f.write_text(text)
print('Definition/test locators corrected from actual pinned text.')

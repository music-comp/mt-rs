#!/usr/bin/env python3
"""Check the named declarations used by the Guide 06/07/10 line links."""
from pathlib import Path
import re,sys
root=Path(sys.argv[1]).resolve()
symbols={
'positional physical distance':'fn l1_distance(',
'cyclic action':'fn inversion_cycle(',
'quartal action':'fn quartal_inversion_cycle(',
'raw tuple reversal':'fn reverse_interval_structure(',
'physical reversal check':'fn t1_reversal_equivalence(',
'class computation':'fn fiber_class(',
'scientific root':'fn quintal_root(',
'classification':'fn classify_orbit(',
'selection policies':'fn quintal_stack(',
'dual operation':'fn dual(',
'quartal helper':'fn pc_chord_quartal_intervals(',
'quartal ranking':'fn quartal_orbits_by_betweenness(',
'quintal L1 verifier':'fn verify_universal_l1_law(',
'fiber-class verifier':'fn verify_fiber_classes(',
'quartal verifiers':'fn verify_quartal_universal_l1_law(',
'same-kind self-duality':'fn verify_all_orbits_self_dual(',
'quartal bijection':'fn from_quintal(',
'region mapping':'fn functional_region(',
'OthMode factory':'fn new(',
'gap construction':'pc_chord_step_sequence(',
'distinct modes':'fn orbit_modes(',
'opening-interval filter':'fn modes_by_opening_interval(',
'normal form':'fn normal_form(',
'prime form':'fn prime_form(',
'cluster rules':'fn step_vocabulary_cluster(',
'multiset verification':'fn verify_multiset_uniqueness(',
'fiber-mode verification':'fn verify_fiber_mode_connection(',
'ParentScale factory and caches':'fn new(',
'template library':'fn scale_library(',
'parent query':'fn parent_scales(',
'OrbitModes parent getter':'fn parent_scales(',
'OthMode wire':'fn deserialize',
'ParentScale wire':'fn deserialize',
'OrbitModes wire':'fn deserialize',
'pathway grammar':'enum Pathway',
'quartal region':'fn functional_region(',
'stops':'fn quartal_pathway_stops(',
'matcher':'fn match_functional_pathways(',
'trajectory':'fn classify_trajectory(',
'checked result and getters':'fn chords(',
'wide/enharmonic inline regression':'fn counterpoint_contract_full_span_and_enharmonic_sound_are_safe(',
}
scoped={'OthMode wire':'for OthMode','ParentScale wire':'for ParentScale','OrbitModes wire':'for OrbitModes'}
# File-level, example-body, and test-file references use the owning file.
broad={'set and voice invariants','legality and graph construction','T/I operations','ridge exploration','quintal orbit labels and metadata','quartal delegation','Forte lookup','harmonize/functional.rs','figured integration owner','counterpoint integration owner'}
found=set(); total=0
for doc in (root/'docs/skills/library/guides').glob('*.md'):
 for label,path,line in re.findall(r'\[([^\]\n]+)\]\(([^\s)]+)#L(\d+)\)',doc.read_text()):
  target=(doc.parent/path).resolve()
  lines=target.read_text().splitlines(); n=int(line)
  assert 1<=n<=len(lines),(label,n)
  actual=lines[n-1]
  if label in symbols:
   assert symbols[label] in actual,(label,n,actual)
   if label in scoped:
    assert scoped[label] in '\n'.join(lines[max(0,n-4):n]),(label,n)
   found.add(label)
  elif label.startswith('test_') or label.startswith('all quartal') or label in {'quartal orbit identity','all region mappings','quartal verifier agreement','fiber-orbit test'}:
   assert 'fn ' in actual,(label,n,actual)
  else:
   assert label in broad,(label,n,actual)
  total+=1
assert found==set(symbols),(set(symbols)-found)
print(f'{total} line links checked, {len(found)} named declaration types verified')

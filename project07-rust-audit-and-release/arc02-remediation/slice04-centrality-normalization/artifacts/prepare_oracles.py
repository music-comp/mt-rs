"""Revalidate the preserved exact oracle; project a portable float-only fixture.
Planning helper only: no production Rust invocation/import or source mutation.
"""
from pathlib import Path
from fractions import Fraction
from collections import Counter
import hashlib,json,re,runpy,shutil,subprocess,tempfile
HERE=Path(__file__).resolve().parent
ARC=HERE.parent.parent
ORIGINAL=ARC/'artifacts/centrality-prerequisites'
PIN='89a727e7455292b350a92fdb9b397129194b61ee'
expected_bytes=(ORIGINAL/'expected.json').read_bytes()
assert hashlib.sha256(expected_bytes).hexdigest()=='d504d7ad485941d0f18f34e472343926d1e458b5371378fe6890858cf3eb566c'
with tempfile.TemporaryDirectory(prefix='mt-cdc-centrality-math-') as temp:
 script=Path(temp)/'derive_expectations.py';shutil.copyfile(ORIGINAL/'derive_expectations.py',script)
 data=runpy.run_path(str(script))
 assert (Path(temp)/'expected.json').read_bytes()==expected_bytes
oracle=json.loads(expected_bytes)
source=lambda p:subprocess.check_output(['git','show',PIN+':'+p],cwd=HERE,text=True)
recipes=re.findall(r'Orbit::(Q\d+) => IntervalStructure\((\d), (\d), (\d)\)',source('crates/mt/src/quintal/orbit.rs'))
qmap=dict(re.findall(r'Orbit::(Q\d+) => QuartalOrbit::(Q\d+)',source('crates/mt/src/quartal/orbit.rs')))
assert len(recipes)==len(qmap)==14
by_pc={tuple(r['pcs']):r for r in oracle['scores']};partition={};rank=[]
for name,a,b,c in recipes:
 walk=[0]
 for step in map(int,(a,b,c)):walk.append((walk[-1]+step)%12)
 members={tuple(sorted((sign*x+shift)%12 for x in walk)) for sign in [-1,1] for shift in range(12)}
 assert all(pc in by_pc and pc not in partition for pc in members)
 exact={Fraction(by_pc[pc]['normalized']['numerator'],by_pc[pc]['normalized']['denominator']) for pc in members};assert len(exact)==1
 for pc in members:partition[pc]=name
 rank.append({'quartal_orbit':qmap[name],'quintal_orbit':name,'member_count':len(members),'normalized_float':float(next(iter(exact)))})
assert len(partition)==228
rank.sort(key=lambda r:-r['normalized_float'])
fixture={'provenance':{'author':'CDC / OpenAI GPT 6.1 Sol High','projection_date':'2026-12-09','exact_oracle_sha256':hashlib.sha256(expected_bytes).hexdigest(),'derivation_sha256':hashlib.sha256((ORIGINAL/'derive_expectations.py').read_bytes()).hexdigest(),'method':oracle['method'],'construction':'Independent C(12,4) legal-set/permutation and shared-three-PC/single-semitone graph enumeration; no production Rust outputs or Brandes recurrence.','vertices':228,'undirected_edges':600,'unordered_endpoint_denominator':25651},'scores':[{'pcs':r['pcs'],'normalized_float':r['normalized_float']} for r in oracle['scores']]}
encoded='{\n  "provenance": '+json.dumps(fixture['provenance'],sort_keys=True)+',\n  "scores": [\n'+',\n'.join('    '+json.dumps(r,separators=(',',':')) for r in fixture['scores'])+'\n  ]\n}\n'
(HERE/'centrality_expected.json').write_text(encoded)
summit=data['chords'].index((0,2,7,9));dist=data['dists'][summit];counts=data['counts'][summit];max_distance=max(dist)
summary={'date':'2026-12-09','source_pin':PIN,'method':'Fresh pure-Python exact derivation in temporary directory; byte equality to original expected.json, independent T/I enumeration from current declared recipes, not production classifier/centrality or Rust execution','expected_oracle_sha256':hashlib.sha256(expected_bytes).hexdigest(),'compact_fixture_sha256':hashlib.sha256(encoded.encode()).hexdigest(),'compact_fixture_bytes':len(encoded.encode()),'score_count':228,'per_vertex_abs_tolerance':1e-12,'global_sum_abs_tolerance':1e-10,'global_sum':'94686/25651','maximum_normalized_float':oracle['maximum_float'],'saddle_sets':oracle['saddle_sets'],'distinct_score_levels':oracle['distinct_exact_values'],'ranked_quartal_maxima':rank,'farthest_consumer':{'source_pcs':[0,2,7,9],'distribution_including_source':dict(sorted(Counter(dist).items())),'total':228,'maximum_distance':max_distance,'farthest_pcs_and_counts':[{'pcs':list(pc),'geodesics':counts[i]} for i,pc in enumerate(data['chords']) if dist[i]==max_distance],'maximum_geodesics_at_distance6':max(counts[i] for i,d in enumerate(dist) if d==6)}}
(HERE/'oracle-revalidation.json').write_text(json.dumps(summary,indent=2)+'\n')
print(json.dumps(summary,indent=2))

from pathlib import Path
import json,collections,itertools,math
R=Path(__file__).resolve().parent
fpath=next(p for p in sorted((R/'attempts').glob('*-independent-finite/command.json')) if json.loads(p.read_text())['exit']==0).with_name('stdout');f=json.loads(fpath.read_text());legal=[x for x in f['chords'] if x['legal']]
def root(walk):
 out=[48+walk[0]]
 for a,b in zip(walk,walk[1:]):out.append(out[-1]+(b-a)%12)
 return out
def cycle(pitches,pcs,direction):
 out=[pitches]
 for _ in range(3):
  after=[]
  for p in out[-1]:
   i=pcs.index(p%12);targetpc=pcs[(i+direction)%4];distance=(targetpc-p)%12 if direction==1 else (p-targetpc)%12
   after.append(p+direction*distance)
  out.append(sorted(after))
 return out
proof=[]
for p in sorted((R/'attempts').glob('*-independent-harmonization/command.json')):
 c=json.loads(p.read_text())
 if c['exit']:continue
 data=json.loads(p.with_name('stdout').read_text());assert data['raw_before_target_before_k0'];rows=data['whole384_ordered_placements'];assert len(rows)==384;total=0;empty=0
 for row in rows:
  top=row['top'];expected=[]
  for chord in legal:
   pcs=chord['pcs']
   if top%12 not in pcs:continue
   walks=[]
   if row['scope'] in ['Both','QuintalOnly']:walks.append((chord['qstack'],1))
   if row['scope'] in ['Both','QuartalOnly']:walks.append((chord['qdual'],-1))
   for walk,direction in walks:
    voicing=next(x for x in cycle(root(walk),pcs,direction) if x[-1]%12==top%12)
    shifted=[x+top-voicing[-1] for x in voicing]
    if all(0<=x<=127 for x in shifted):expected.append(shifted)
  assert row['placements']==expected,(row['scope'],top,len(row['placements']),len(expected))
  total+=len(expected);empty+=not expected
 proof.append({'attempt':str(p.parent),'rows':384,'every_ordered_candidate_tuple_matches_independent_cycle_math':True,'total_placements':total,'empty_layers':empty});print(c['label'],'PASS384 whole ordered layers',total,'placements;',empty,'empty finite layers')
assert len(proof)==2
# Complete actual CLI geodesic JSON against independently reconstructed graph and BFS path counts.
export=json.loads(next((R/'attempts').glob('*-cli-complete-export/stdout')).read_text());orbits=[o for cl in export['clusters'] for o in cl['orbits']];classification={}
for o in orbits:
 for sign in [-1,1]:
  for t in range(12):classification[tuple(sorted((sign*x+t)%12 for x in o['representative_pcs']))]=o['quintal_label']
nodes=[tuple(x['pcs']) for x in legal];assert len(classification)==228
adj={a:[b for b in nodes if len(set(a)&set(b))==3 and min((next(iter(set(a)-set(b)))-next(iter(set(b)-set(a))))%12,(next(iter(set(b)-set(a)))-next(iter(set(a)-set(b))))%12)==1] for a in nodes}
source=(0,2,7,9);dist={source:0};counts={source:1};q=collections.deque([source])
while q:
 a=q.popleft()
 for b in adj[a]:
  if b not in dist:dist[b]=dist[a]+1;counts[b]=0;q.append(b)
  if dist[b]==dist[a]+1:counts[b]+=counts[a]
p=next((R/'attempts').glob('*-cli-geodesic-json/stdout'));d=json.loads(p.read_text());assert d['source']=={'pcs':list(source)} and d['source_orbit']=='Q777' and d['eccentricity']==max(dist.values())==7 and d['reachable_chords']==227
assert len(d['per_chord'])==227
seen=[]
for x in d['per_chord']:
 chord=tuple(x['chord']['pcs']);assert chord!=source and x['distance']==dist[chord] and x['geodesic_count']==counts[chord] and x['orbit']==classification[chord];seen.append((x['distance'],-x['geodesic_count'],chord))
assert seen==sorted(seen) and len(set(seen))==227
for bucket in d['buckets']:
 layer=[a for a in nodes if dist[a]==bucket['distance']];most=max(counts[a] for a in layer);assert bucket['chords_at_d']==len(layer) and bucket['max_geodesics']==most and abs(bucket['avg_geodesics']-math.fsum(counts[a] for a in layer)/len(layer))<1e-12
 assert bucket['max_chords']==[[{'pcs':list(a)},classification[a]] for a in layer if counts[a]==most]
(R/'placement-and-geodesic-reconciliation.json').write_text(json.dumps({'actor':'Independent A10 CDC','whole384_placements':proof,'complete_actual_cli_geodesic_JSON':{'per_chord':227,'buckets':7,'every_distance_sigma_orbit_and_max_tie_payload_exact':True,'max_geodesics':max(counts.values())},'method':'Derive four finite inversions by moving each absolute voice to next/previous sorted-PC cyclic member; select unique target-PC top then preserve register via whole-octave displacement and finite filtering. Compare every ordered actual public harmonizer tuple. CLI graph edges rebuilt from set differences, counts from fresh BFS, orbit labels from independently applied T/I action on checked recipes.'},indent=2)+'\n')
print('PASS complete227-row/7-bucket CLI geodesic JSON; maximum',max(counts.values()))

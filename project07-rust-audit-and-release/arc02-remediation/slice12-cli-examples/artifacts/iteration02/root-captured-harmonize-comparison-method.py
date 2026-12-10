"""Read captured C2 stdout; no product/native invocation or old-file writes."""
from pathlib import Path
import hashlib,json,re
arc=Path('/Users/oubiwann/lab/music-comp/mt-rs/.worktrees/planning/project07-rust-audit-and-release/arc02-remediation')
mathpath=Path('/tmp/mt-rs-root12-fixed-melody-oracle.json');d=json.loads(mathpath.read_text())
staticpath=arc/'artifacts/cli-package-design-prerequisites/initial12-reviewer-static-intake/static-math.json';static=json.loads(staticpath.read_text())
regions={'Q777':'Summit','Q787':'Plateau','Q877':'Plateau','Q786':'Slope','Q776':'Slope','Q876':'Slope','Q867':'Slope','Q767':'Valley','Q868':'Valley','Q878':'Valley','Q686':'Saddle','Q688':'Precipice','Q788':'Precipice','Q676':'Narrows'}
byset={}
for row in static['rows']:
 pcs=row['representative_pcs']
 for sign in [1,-1]:
  for shift in range(12):
   key=tuple(sorted((sign*x+shift)%12 for x in pcs));old=byset.get(key);assert old is None or old==row['orbit'];byset[key]=row['orbit']
assert len(byset)==228
for section in d['sections']:
 for r in section['paths']:
  r['orbits']=[byset[tuple(sorted(v%12 for v in c))] for c in r['chords']]
  r['regions']=[regions[x] for x in r['orbits']]
  r['pathways']=[]
  for name,p in [('Cadence',['Saddle','Slope','Summit']),('Departure',['Summit','Plateau','Slope','Saddle'])]:
   for i in range(len(r['regions'])-len(p)+1):
    if r['regions'][i:i+len(p)]==p:r['pathways'].append({'name':name,'start':i})
  assert not r['pathways'],'Do not assume zero pathway keys if the finite expectations disagree'
titles={'Both dualities (quintal + quartal), K=5':'both','Quintal only, K=3':'quintal','Quartal only, K=3':'quartal'}
notes={'C':0,'D':2,'E':4,'F':5,'G':7,'A':9,'B':11}
def parse(text):
 answer={};scope=None;result=None
 for line in text.splitlines():
  m=re.fullmatch(r'=== (.+) ===',line)
  if m:scope=titles[m.group(1)];answer[scope]=[];result=None;continue
  m=re.match(r'Progression (\d+) \(total movement: (\d+) semitones(?: \| (.*))?\)$',line)
  if m:
   result={'number':int(m.group(1)),'total':int(m.group(2)),'summary':m.group(3),'chords':[]};answer[scope].append(result);continue
  m=re.search(r'Position (\d+): ([A-G]#?-?\d+(?:–[A-G]#?-?\d+){3})',line)
  if m:
   assert int(m.group(1))==len(result['chords'])+1
   chord=[]
   for token in m.group(2).split('–'):
    n=re.fullmatch(r'([A-G])(#?)(-?\d+)',token);chord.append(12*(int(n.group(3))+1)+notes[n.group(1)]+bool(n.group(2)))
   result['chords'].append(chord);continue
  m=re.match(r'  Step costs: (\[.*\])$',line)
  if m:result['per_step']=json.loads(m.group(1))
 return answer
observations=[]
for profile in ['debug','release']:
 path=arc/f'slice12-cli-examples/artifacts/consumer-proof/iteration01/process-results-{profile}.json';actual=json.loads(path.read_text())
 for case in ['normal-export-harmonize_melody','harmonize-functional-ranking']:
  record=next(r for r in actual['records'] if r['case']==case);assert record['exit']==0 and not record['stderr'];parsed=parse(record['stdout'])
  for s in d['sections']:
   values=parsed[s['scope']];assert len(values)==s['k']
   for n,(v,w) in enumerate(zip(values,s['paths']),1):
    assert v['number']==n
    assert {k:v[k] for k in ['chords','per_step','total']}=={k:w[k] for k in ['chords','per_step','total']},(profile,case,s['scope'],n)
    if case=='harmonize-functional-ranking':assert v['summary']=='no pathways, Mixed'
  observations.append({'profile':profile,'case':case,'captured_result_sha256':hashlib.sha256(path.read_bytes()).hexdigest(),'complete_progressions_compared':11,'complete_chord_tuples':77,'independent_edge_values':66,'all_pathway_count_keys':0,'interpretation':'Actual retained stdout exactly matches independent finite expectations, membership via immutable candidate fixture, costs and colex identities. Fixed input has only equal functional keys; it does not demonstrate nontrivial reordering. This is Root inspection of author-captured execution, not Root native reproduction.'})
d['functional_expected_mapping']=regions;d['canonical_pathways']={'Cadence':['Saddle','Slope','Summit'],'Departure':['Summit','Plateau','Slope','Saddle']};d['functional_limits']='All eleven expected paths have zero canonical matches. Functional mode preserves movement/colex identities for this fixed fixture; do not claim a nontrivial reorder witness or add a public melody option.'
Path('/tmp/mt-rs-root12-fixed-melody-complete-oracle.json').write_text(json.dumps(d,indent=2)+'\n')
Path('/tmp/mt-rs-root12-c2-readback/harmonize-captured-comparison.json').write_text(json.dumps({'method':'Read-only whole captured stdout versus independent finite best-first math','observations':observations},indent=2)+'\n')
print(json.dumps({'observations':observations,'complete_oracle_sha256':hashlib.sha256(Path('/tmp/mt-rs-root12-fixed-melody-complete-oracle.json').read_bytes()).hexdigest()},indent=2))

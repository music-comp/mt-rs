from pathlib import Path
import itertools,json,collections,math,hashlib
R=Path(__file__).resolve().parent
attempts=[]
def normal(s):
 if not s:return []
 candidates=[]
 for root in s:
  offsets=sorted((p-root)%12 for p in s);candidates.append((offsets[-1],offsets,root))
 _,offsets,root=min(candidates);return [(root+x)%12 for x in offsets]
def prime(s):
 if not s:return []
 choices=[]
 for sign in [-1,1]:
  for t in range(12):
   n=normal(sorted({(sign*p+t)%12 for p in s}));choices.append([(x-n[0])%12 for x in n])
 return min(choices)
def neighbors(a,b):
 aa=set(a)-set(b);bb=set(b)-set(a)
 return len(aa)==len(bb)==1 and (next(iter(aa))-next(iter(bb)))%12 in [1,11]
for p in sorted((R/'attempts').glob('*-independent-finite/command.json')):
 c=json.loads(p.read_text())
 if c['exit']!=0:continue
 d=json.loads((p.parent/'stdout').read_text());assert d['pitches_checked']==1792 and d['compound_checked']==75
 assert len(d['sets'])==4096 and len(d['chords'])==495
 for x in d['sets']:
  s=x['pcs'];assert x['normal']==normal(s),(s,x['normal'],normal(s));assert x['prime']==prime(s)
  iv=[0]*6
  for a,b in itertools.combinations(s,2):iv[min(b-a,12-b+a)-1]+=1
  assert x['iv']==iv
  if len(s) not in [3,4]:assert x['forte'] is None
 legal=[]
 for x in d['chords']:
  pcs=x['pcs'];options=[v for v in itertools.permutations(pcs) if all((v[i+1]-v[i])%12 in [6,7,8] for i in range(3))];assert x['legal']==bool(options)
  selected=list(min(options)) if options else None;assert x['qstack']==selected
  assert x['qdual']==(selected[::-1] if selected else None)
  if options:
   legal.append(tuple(pcs))
   for r in x['roots']:
    for key,walk in [('q',selected),('r',selected[::-1])]:
     absolute=[12*(r['octave']+1)+walk[0]]
     for a,b in zip(walk,walk[1:]):absolute.append(absolute[-1]+(b-a)%12)
     expected=absolute if all(0<=v<=127 for v in absolute) else None;assert r[key]==expected,(pcs,r,key,expected)
 assert len(legal)==228
 graph=[[j for j,b in enumerate(legal) if neighbors(a,b)] for a in legal]
 for x in d['chords']:
  expected=[list(legal[j]) for j in graph[legal.index(tuple(x['pcs']))]] if x['legal'] else []
  assert x['neighbors']==expected
 assert sum(map(len,graph))//2==600
 # Count shortest paths using only independently derived graph edges.
 ds=[];sigmas=[]
 for source in range(228):
  dist=[-1]*228;count=[0]*228;dist[source]=0;count[source]=1;q=collections.deque([source])
  while q:
   a=q.popleft()
   for b in graph[a]:
    if dist[b]<0:dist[b]=dist[a]+1;q.append(b)
    if dist[b]==dist[a]+1:count[b]+=count[a]
  ds.append(dist);sigmas.append(count)
 scores=[]
 for v in range(228):
  terms=[]
  for s in range(228):
   for t in range(s+1,228):
    if v not in [s,t] and ds[s][v]+ds[v][t]==ds[s][t]:terms.append(sigmas[s][v]*sigmas[v][t]/sigmas[s][t])
  scores.append(math.fsum(terms)/math.comb(227,2))
 for x in d['chords']:
  if x['legal']:assert abs(x['centrality']-scores[legal.index(tuple(x['pcs']))])<1e-12
 assert max(map(max,ds))==8
 attempts.append({'attempt':str(p.parent),'stdout_sha256':hashlib.sha256((p.parent/'stdout').read_bytes()).hexdigest(),'sets':4096,'pitch_spellings':1792,'compound_attempts':75,'four_pc_sets':495,'legal_sets':228,'edges':600,'all_228_centralities_independent_endpoint_pair_fraction_max_error':max(abs(x['centrality']-scores[legal.index(tuple(x['pcs']))]) for x in d['chords'] if x['legal']),'normal_prime_interval_vector_all_match':True,'all_selected_stacks_and_scientific_roots_match':True})
 print(c['label'],'PASS 4096 sets, 1792 pitches, 75 descents, 495 selectors, 228 graph nodes, all centralities; max error',attempts[-1]['all_228_centralities_independent_endpoint_pair_fraction_max_error'],flush=True)
assert len(attempts)==2
(R/'finite-reconciliation.json').write_text(json.dumps({'actor':'Independent A10 CDC','method':'Own mathematical enumeration from documented contracts, not source test fixture replay. Forte exhaustive fixture retained lower; this probe verifies size boundary plus CLI orbit-specific labels separately.','passed':attempts},indent=2)+'\n')

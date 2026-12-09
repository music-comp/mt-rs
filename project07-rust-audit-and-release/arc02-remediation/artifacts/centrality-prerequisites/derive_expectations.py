"""Exact unordered-endpoint definition, reused from the accepted 004 oracle.
No production import, Brandes recurrence, live .7 read or Rust execution.
"""
from itertools import combinations, permutations
from collections import deque
from fractions import Fraction
from pathlib import Path
import hashlib,json
chords=[c for c in combinations(range(12),4) if any(all((b-a)%12 in (6,7,8) for a,b in zip(w,w[1:])) for w in permutations(c))]
n=len(chords);adj=[[] for _ in chords]
for i,j in combinations(range(n),2):
 a,b=set(chords[i])-set(chords[j]),set(chords[j])-set(chords[i])
 if len(a)==len(b)==1 and (next(iter(a))-next(iter(b)))%12 in (1,11):adj[i].append(j);adj[j].append(i)
dists=[];counts=[]
for s in range(n):
 d=[-1]*n;k=[0]*n;d[s]=0;k[s]=1;queue=deque([s])
 while queue:
  v=queue.popleft()
  for w in adj[v]:
   if d[w]<0:d[w]=d[v]+1;queue.append(w)
   if d[w]==d[v]+1:k[w]+=k[v]
 dists.append(d);counts.append(k)
denominator=(n-1)*(n-2)//2
raw=[]
for v in range(n):
 total=Fraction()
 for s,t in combinations((i for i in range(n) if i!=v),2):
  if dists[s][v]+dists[v][t]==dists[s][t]:total+=Fraction(counts[s][v]*counts[v][t],counts[s][t])
 raw.append(total)
expected=[r/denominator for r in raw]
sum_by_pairs=Fraction(sum(dists[s][t]-1 for s,t in combinations(range(n),2)),denominator)
assert sum(expected)==sum_by_pairs
max_value=max(expected)
def ratio(x):return {'numerator':x.numerator,'denominator':x.denominator}
out={'method':'Unordered s<t, endpoints exclude v; distance additivity identifies through-v shortest paths; exact rational sigma(s,v)*sigma(v,t)/sigma(s,t), normalized by C(n-1,2). No Brandes recurrence.', 'vertices':n,'edges':sum(map(len,adj))//2,'endpoint_denominator':denominator,'diameter':max(map(max,dists)),'max_shortest_path_count':max(map(max,counts)),'sum_normalized':ratio(sum_by_pairs),'maximum_normalized':ratio(max_value),'maximum_float':float(max_value),'maximum_unordered_raw':ratio(max(raw)),'saddle_sets':[c for c,v in zip(chords,expected) if v==max_value],'distinct_exact_values':len(set(expected)),'scores':[{'pcs':c,'unordered_raw':ratio(r),'normalized':ratio(e),'normalized_float':float(e)} for c,r,e in zip(chords,raw,expected)]}
home=Path(__file__).parent
(home/'expected.json').write_text(json.dumps(out,indent=2)+'\n')
print(json.dumps({k:v for k,v in out.items() if k!='scores'},indent=2))
print('expected.json SHA256',hashlib.sha256((home/'expected.json').read_bytes()).hexdigest())

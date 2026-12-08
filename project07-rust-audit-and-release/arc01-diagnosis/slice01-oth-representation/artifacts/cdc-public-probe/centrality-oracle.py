"""Independent unordered-pair path-fraction definition; no Brandes recurrence."""
from itertools import combinations, permutations
from collections import deque
from pathlib import Path
import json,math
chords=[c for c in combinations(range(12),4) if any(all((b-a)%12 in (6,7,8) for a,b in zip(w,w[1:])) for w in permutations(c))]
n=len(chords)
adj=[[] for _ in chords]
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
observed=json.loads(next(x.split('=',1)[1] for x in (Path(__file__).parent/'debug.log').read_text().splitlines() if x.startswith('CENTRALITY_JSON=')))
actual={tuple(c['pcs']):value for c,value in observed}
expected=[]
for v in range(n):
 total=0.0
 for s,t in combinations((i for i in range(n) if i!=v),2):
  if dists[s][v]+dists[v][t]==dists[s][t]:total+=counts[s][v]*counts[v][t]/counts[s][t]
 expected.append(total/math.comb(n-1,2))
ratios=[actual[c]/v for c,v in zip(chords,expected)]
print(json.dumps({'oracle':'sum over unordered endpoint pairs of fraction of shortest paths through vertex, divided by C(n-1,2)','vertices':n,'edges':sum(map(len,adj))//2,'max_api':max(actual.values()),'max_oracle':max(expected),'api_over_oracle_min':min(ratios),'api_over_oracle_max':max(ratios),'all_values_twice_oracle':all(math.isclose(actual[c],2*v,rel_tol=1e-12) for c,v in zip(chords,expected))},indent=2))

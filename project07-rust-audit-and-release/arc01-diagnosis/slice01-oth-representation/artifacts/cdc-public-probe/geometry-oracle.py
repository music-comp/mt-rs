from itertools import combinations,permutations
from collections import deque
from pathlib import Path
import json,sys
chords=[c for c in combinations(range(12),4) if any(all((b-a)%12 in (6,7,8) for a,b in zip(w,w[1:])) for w in permutations(c))]
adj=[[] for _ in chords]
for i,j in combinations(range(len(chords)),2):
 a,b=set(chords[i])-set(chords[j]),set(chords[j])-set(chords[i])
 if len(a)==len(b)==1 and (next(iter(a))-next(iter(b)))%12 in (1,11):adj[i].append(j);adj[j].append(i)
obs=json.loads(next(l.split('=',1)[1] for l in Path(sys.argv[1]).read_text().splitlines() if l.startswith('GRAPH_JSON=')))
assert [tuple(r['pcs']) for r in obs]==chords
maxcount=0;diam=0
for source,row in enumerate(obs):
 d=[-1]*len(chords);d[source]=0;q=deque([source])
 while q:
  v=q.popleft()
  for w in adj[v]:
   if d[w]<0:d[w]=d[v]+1;q.append(w)
 # Independent layer-by-layer endpoint count from predecessor distances,
 # after distances are complete; not the library's combined BFS recurrence.
 counts=[0]*len(chords);counts[source]=1
 for layer in range(1,max(d)+1):
  for target in (i for i,v in enumerate(d) if v==layer):counts[target]=sum(counts[v] for v in adj[target] if d[v]==layer-1)
 assert row['distances']==d
 assert row['counts']==counts
 diam=max(diam,max(d));maxcount=max(maxcount,max(counts))
print(json.dumps({'vertices':len(chords),'edges':sum(map(len,adj))//2,'ordered_pairs_verified':len(chords)**2,'distance_and_path_count_mismatches':0,'diameter':diam,'maximum_geodesic_count':maxcount,'method':'independent legal-set/adjacency enumeration, complete BFS distances then predecessor-layer counts; library distance/count APIs cross-compared in Rust consumer'},indent=2))

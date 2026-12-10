"""Small independent mathematical expectations; no Rust/native execution."""
from itertools import combinations, permutations
from collections import Counter, deque
import json

def steps(walk):
    return [(b-a)%12 for a,b in zip(walk,walk[1:])]
def select(pcs,lo,hi):
    return next((p for p in permutations(sorted(pcs)) if all(lo<=x<=hi for x in steps(p))),None)
def cyclic(pcs):
    return [b-a for a,b in zip(pcs,pcs[1:])]+[pcs[0]+12-pcs[-1]]
def move(v,up=True):
    pcs=sorted({x%12 for x in v}); gap=cyclic(pcs)
    return sorted(x+(gap[pcs.index(x%12)] if up else -gap[(pcs.index(x%12)-1)%4]) for x in v)
sets=[p for p in combinations(range(12),4) if select(p,6,8)]
adj={p:[] for p in sets}
for a,b in combinations(sets,2):
    x=set(a)-set(b);y=set(b)-set(a)
    if len(x)==len(y)==1 and (next(iter(x))-next(iter(y)))%12 in (1,11):
        adj[a].append(b);adj[b].append(a)
a=(0,2,7,9);b=(0,2,6,8)
dist={a:0};sigma={a:1};parents={a:[]};q=deque([a])
while q:
    u=q.popleft()
    for v in adj[u]:
        if v not in dist:
            dist[v]=dist[u]+1;sigma[v]=sigma[u];parents[v]=[u];q.append(v)
        elif dist[v]==dist[u]+1:
            sigma[v]+=sigma[u];parents[v].append(u)
def paths(v):
    return [[a]] if v==a else [p+[v] for u in parents[v] for p in paths(u)]
u=[[48,55,62,69]];d=[u[0]]
for _ in range(4):u.append(move(u[-1]));d.append(move(d[-1],False))
result={
 'evidence':'independent Python combinatorial/arithmetic derivation, not a Rust execution',
 'legal_sets':len(sets),'edges':sum(map(len,adj.values()))//2,
 'degree_distribution':sorted(Counter(map(len,adj.values())).items()),
 'cgda_to_saddle_distance':dist[b],'cgda_to_saddle_paths':paths(b),
 'cgda_to_saddle_passing':sorted(set(p[1] for p in paths(b))),
 'cgda_distance_counts':sorted(Counter(dist.values()).items()),
 'up_five':u,'down_five':d,
 'selection_witness':{'set':[0,1,6,7],'quintal':select([0,1,6,7],6,8),'independent_quartal':select([0,1,6,7],4,6),'paired_quartal':select([0,1,6,7],6,8)[::-1]},
 'q777_modes':[{'rotation':r,'steps':cyclic(list(a))[r:]+cyclic(list(a))[:r],'pcs_from_c':[0]+[sum((cyclic(list(a))[r:]+cyclic(list(a))[:r])[:i]) for i in range(1,4)]} for r in range(4)],
}
def normal_form(pcs):
    pcs=sorted(set(pcs))
    rotations=[pcs[i:]+pcs[:i] for i in range(len(pcs))]
    def offsets(r): return [(p-r[0])%12 for p in r]
    return min(rotations,key=lambda r:(offsets(r)[-1],offsets(r),r[0]))
normal=normal_form(a)
normal_candidates=[normal_form([(sign*p+n)%12 for p in a]) for sign in (1,-1) for n in range(12)]
prime=min([[(x-r[0])%12 for x in r] for r in normal_candidates])
physical=[]
for pcs in [(0,2,6,8),(0,3,7,9),(0,2,7,9)]:
    walk=select(pcs,6,8); intervals=steps(walk)
    physical.append([48+walk[0]]+[48+walk[0]+sum(intervals[:i]) for i in range(1,4)])
costs=[sum(abs(x-y) for x,y in zip(u,v)) for u,v in zip(physical,physical[1:])]
result['cgda_normal_form']=normal
result['cgda_prime_form']=prime
result['historical_functional_program']={'voices':physical,'per_step':costs,'total':sum(costs),'degrees':[8,6,8],'expected_trajectory':'Mixed'}
print(json.dumps(result,indent=2))

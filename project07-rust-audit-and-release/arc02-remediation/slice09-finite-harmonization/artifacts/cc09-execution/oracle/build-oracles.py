"""Independent pure-Python expected candidate tuples and exhaustive path oracles."""
from itertools import combinations, permutations, product
import json
from pathlib import Path

OUT=Path(__file__).resolve().parent
OUT.mkdir(exist_ok=True)

def step(voices, pcs, direction):
    answer=[]
    options=[pc+12*octave for pc in pcs for octave in range(-4,16)]
    for pitch in voices:
        if direction > 0:
            answer.append(min(x for x in options if x>pitch))
        else:
            answer.append(max(x for x in options if x<pitch))
    return tuple(sorted(answer))

recipes=[]
for pcs in combinations(range(12),4):
    stacks=[p for p in permutations(pcs) if all(6 <= (b-a)%12 <= 8 for a,b in zip(p,p[1:]))]
    if not stacks: continue
    quintal=min(stacks)
    for scope,stack,direction in [('quintal',quintal,1),('quartal',quintal[::-1],-1)]:
        root=[48+stack[0]]
        for a,b in zip(stack,stack[1:]): root.append(root[-1]+(b-a)%12)
        cycle=[tuple(root)]
        for _ in range(3): cycle.append(step(cycle[-1],pcs,direction))
        assert len({v[-1]%12 for v in cycle})==4
        recipes.append((pcs,scope,cycle))

rows=[]
for target in range(128):
    by={'quintal':[],'quartal':[]}
    both=[]
    for pcs,scope,cycle in recipes:
        if target%12 not in pcs: continue
        selected=next(v for v in cycle if v[-1]%12==target%12)
        delta=target-selected[-1]
        assert delta%12==0
        placed=tuple(p+delta for p in selected)
        if all(0<=p<=127 for p in placed):
            by[scope].append(list(placed))
            both.append(list(placed))
    assert len(set(tuple(c) for c in both))==len(both)
    row={'target':target,'quintal':by['quintal'],'quartal':by['quartal'],'both':both}
    for s in ('quintal','quartal','both'):
        assert len(row[s])==sum(1 for x in (by[s] if s!='both' else both))
        assert len(row[s])==len(set(tuple(c) for c in row[s]))
        assert all(len(c)==4 and all(0<=x<=127 for x in c) and list(sorted(c))==c and c[-1]==target for c in row[s])
    assert len(both)==len(by['quintal'])+len(by['quartal'])
    rows.append(row)
assert len(recipes)==456 and len(rows)==128
fixture={'source_commit':'3474b61f5b4f53afbee9e0dbc67798dd87d6f8c1','algorithm':'pure Python: lexical 4-PC combinations; lexical minimum modular fifth permutation; reverse for paired quartal root; nearest integer successor/predecessor cycles; finite MIDI placement; preserve enumeration order','rows':rows}
full_path=OUT/'candidate-tuples-384.json'
full_path.write_text(json.dumps(fixture,indent=2)+'\n')
print('recipes',len(recipes),'tuple_sets',sum(len(r[s])>0 for r in rows for s in ('quintal','quartal','both')),'tuples',sum(len(r[s]) for r in rows for s in ('quintal','quartal','both')))

# Validate every supplied expectation row against full-array derivation.
expect=json.loads(Path(__file__).resolve().with_name('candidate-expectations.json').read_text())
assert len(expect['rows'])==128
for got,want in zip(rows,expect['rows']):
    assert got['target']==want['target']
    for scope,first in [('quintal','first_quintal'),('quartal','first_quartal'),('both','first_both')]:
        assert len(got[scope])==want[scope]
        assert got[scope][:1]==want[first]
print('candidate expectation checks',128*3*3,'of which count/first arrays passed')

# Exhaustive path oracle over actual full ordered QuintalOnly layers at [60,64,67].
targets=[60,64,67]
layers=[rows[t]['quintal'] for t in targets]
assert [len(layer) for layer in layers]==[76,76,76]
def edge(a,b): return sum(abs(x-y) for x,y in zip(a,b))
paths=[]
for i,j,k in product(range(76),repeat=3):
    e1=edge(layers[0][i],layers[1][j])
    e2=edge(layers[1][j],layers[2][k])
    paths.append((e1+e2,(i,j,k),(e1,e2)))
assert len(paths)==76**3==438976
paths.sort(key=lambda x:(x[0],tuple(reversed(x[1]))))
assert len({p[1] for p in paths})==438976
assert len({tuple(layers[0][p[1][0]]+layers[1][p[1][1]]+layers[2][p[1][2]]) for p in paths[:50]})==50
top=[]
for total,ix,edges in paths[:50]:
    chords=[layers[n][ix[n]] for n in range(3)]
    top.append({'indices':list(ix),'chords':chords,'per_step':[edges[0],edges[1]],'total':total})
assert [p['total'] for p in top].count(14)==25
assert [p['total'] for p in top].count(15)==25
path_result={'oracle':'complete Cartesian enumeration; edge=sum(abs(aligned voice differences)); sort (total_cost, reversed(candidate_indices))','scope':'quintal','targets':targets,'layer_counts':[len(x) for x in layers],'complete_path_count':len(paths),'top_k':50,'top_cost_counts':{'14':25,'15':25},'top_paths':top}
(OUT/'path-oracle-quintal-60-64-67.json').write_text(json.dumps(path_result,indent=2)+'\n')
print('path_oracle_count',len(paths),'top_costs',[(c,sum(p[0]==c for p in paths[:50])) for c in (14,15)])
print('top50 hashes/unique',len({tuple(p['indices']) for p in top}),len({tuple(x for chord in p['chords'] for x in chord) for p in top}))

# Separate small literal colex example with varied nonzero edge costs and ties.
literal_layers=[
 [[48,55,60,67],[50,57,62,69]],
 [[49,55,61,67],[48,55,60,67],[51,58,63,70]],
 [[48,55,60,67],[52,59,64,71]],
]
small=[]
for ix in product(*(range(len(x)) for x in literal_layers)):
    e=[edge(literal_layers[n][ix[n]],literal_layers[n+1][ix[n+1]]) for n in range(2)]
    small.append((sum(e),ix,tuple(e)))
small.sort(key=lambda x:(x[0],tuple(reversed(x[1]))))
small_doc={'layers':literal_layers,'edge_rule':'sum(abs(aligned voice differences))','sort_key':'(total_cost, reversed_candidate_indices)','all_paths':[{'indices':list(ix),'per_step':list(e),'total':cost} for cost,ix,e in small]}
(OUT/'small-colex-literal-oracle.json').write_text(json.dumps(small_doc,indent=2)+'\n')
print('small_literal_paths',len(small),'cost/index/per-step',[(c,list(ix),list(e)) for c,ix,e in small])

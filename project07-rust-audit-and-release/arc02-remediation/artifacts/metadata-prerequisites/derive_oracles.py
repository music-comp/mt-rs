"""Pinned-source mathematical readiness facts; no library execution or live source reads."""
from pathlib import Path
from itertools import combinations, permutations
import hashlib
import json
import re
import subprocess

REPO = Path('/Users/oubiwann/lab/music-comp/mt-rs')
PIN = 'c5b8af857c3bfff3639cb44eff716b249dd5ce48'
OUT = Path(__file__).resolve().parent

def source(path):
    return subprocess.check_output(['git', 'show', f'{PIN}:{path}'], cwd=REPO, text=True)

paths = ['crates/mt/src/quintal/modes.rs', 'crates/mt/src/quintal/base_space.rs',
         'crates/mt/src/quintal/orbit.rs', 'crates/mt/src/scale/scale_type.rs',
         'crates/mt/src/quartal/modes.rs', 'crates/mt/src/quintal/mod.rs',
         'crates/mt-cli/src/cli.rs']
texts = {p: source(p) for p in paths}
modes = texts[paths[0]]
table = modes.split('fn scale_library()', 1)[1].split('/// Identify all traditional scales', 1)[0]
patterns = [(name, list(map(int, raw.split(',')))) for name, raw in
            re.findall(r'\((\w+), vec!\[([^\]]+)\]\)', table)]
assert len(patterns) == 9 and len(set(n for n, _ in patterns)) == 8
scale_order = [s.strip().strip(',') for s in
               re.search(r'pub enum ScaleType \{([^}]+)\}', texts[paths[3]]).group(1).splitlines() if s.strip()]
recipes = [(name, [int(a), int(b), int(c)]) for name, a, b, c in
           re.findall(r'Orbit::(Q\d+) => IntervalStructure\((\d), (\d), (\d)\)', texts[paths[2]])]
assert len(recipes) == 14

def parent_query(target):
    found = []
    for name, offsets in patterns:
        for root in range(12):
            pcs = sorted({(pc + root) % 12 for pc in offsets})
            if set(target) <= set(pcs):
                found.append(dict(scale_type=name, root=root, cardinality=len(pcs),
                                  pcs=pcs, coverage_num=4, coverage_den=len(pcs)))
    # Exact legacy stable order. Equal cardinality means equal 4/n coverage.
    return sorted(found, key=lambda p: (p['cardinality'], scale_order.index(p['scale_type']), p['root']))

def cluster(steps):
    if 6 in steps: return 'ContainsTritoneStep'
    if all(s % 2 == 0 for s in steps): return 'EvenStepsOnly'
    if 1 in steps: return 'ContainsSemitone'
    return 'NoSemitoneNoTritone'

orbit_facts = []
for name, intervals in recipes:
    walk = [0]
    for iv in intervals: walk.append((walk[-1] + iv) % 12)
    pcs = sorted(walk)
    steps = [pcs[i + 1] - pcs[i] for i in range(3)] + [12 + pcs[0] - pcs[-1]]
    distinct = []
    for rotation in range(4):
        rotated = steps[rotation:] + steps[:rotation]
        if any(m['steps'] == rotated for m in distinct): continue
        cumulative = [0]
        for step in rotated[:3]: cumulative.append(cumulative[-1] + step)
        distinct.append(dict(orbit=name, rotation=rotation, steps=rotated, pcs_from_c=cumulative))
    parents = parent_query(pcs)
    orbit_facts.append(dict(orbit=name, representative_pcs=pcs, step_size_multiset=sorted(steps),
                            step_cluster=cluster(steps), modes=distinct, parent_count=len(parents)))
assert sum(len(o['modes']) for o in orbit_facts) == 52
witnesses = [dict(target=target, ordered_parents=parent_query(target))
             for target in [[0,2,7,9], [0,2,6,8], [0,3,6,9], [1,4,7,10]]]
assert [len(w['ordered_parents']) for w in witnesses] == [13,16,20,20]

legal = [c for c in combinations(range(12), 4)
         if any(all(6 <= (b-a) % 12 <= 8 for a,b in zip(w, w[1:])) for w in permutations(c))]
def adjacent(a, b):
    x, y = set(a)-set(b), set(b)-set(a)
    return len(x) == len(y) == 1 and (next(iter(x))-next(iter(y))) % 12 in [1,11]
adjacency = [[j for j,b in enumerate(legal) if adjacent(a,b)] for a in legal]
assert len(legal) == 228 and sum(map(len, adjacency)) // 2 == 600
assert legal[0] == (0,1,4,6) and adjacency[0] == [1,4,12,114]
multiset_pairs = [(a['orbit'],b['orbit']) for i,a in enumerate(orbit_facts)
                  for b in orbit_facts[i+1:] if a['step_size_multiset'] == b['step_size_multiset']]
result = dict(
    provenance=dict(author='CDC, OpenAI GPT 6.1 Sol High', date='2026-12-08', source_commit=PIN,
                    method='Independent Python arithmetic using source-defined recipes/templates/order. No Rust library or serde was executed. Expected readiness oracles, not accepted candidate results.',
                    source_files=[dict(path=p, sha256=hashlib.sha256(t.encode()).hexdigest(), lines=len(t.splitlines())) for p,t in texts.items()]),
    search_templates=[dict(index=i, scale_type=n, offsets=p, cardinality=len(p)) for i,(n,p) in enumerate(patterns)],
    scale_type_order=scale_order, orbit_facts=orbit_facts, total_distinct_modes=52,
    multiset_collision_pairs=multiset_pairs, parent_query_witnesses=witnesses,
    graph_fixture_coordinates=dict(vertices=228, undirected_edges=600, first_chord=list(legal[0]),
                                   second_chord=list(legal[1]), first_row=adjacency[0],
                                   first_edge=[0,adjacency[0][0]], first_nonedge=[0,2], invalid_index=228),
    valid_wire_examples=dict(
        mode=orbit_facts[0]['modes'][0], parent_scale=witnesses[0]['ordered_parents'][0],
        orbit_modes=dict(orbit='Q777', step_size_multiset=[2,2,3,5], step_cluster='NoSemitoneNoTritone',
                         modes=orbit_facts[0]['modes'], parent_scales=[])))
(OUT/'oracles.json').write_text(json.dumps(result, indent=2)+'\n')
print('Derived 9 templates, 14 orbit facts, 52 modes; parent counts 13/16/20/20; graph coordinates 228/600.')
print('Parent counts by orbit:', [(o['orbit'], o['parent_count']) for o in orbit_facts])
print('Multiset collisions:', multiset_pairs)

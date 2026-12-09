"""Independent expected tuples; this does not import or execute Rust code."""
from itertools import combinations, permutations
from pathlib import Path
import json

def nearest(pitches, pcs, direction):
    # Select the nearest strictly higher/lower congruence class for every voice.
    return sorted(p + direction * min(d for pc in pcs
                  if (d := (direction * (pc - p)) % 12) > 0) for p in pitches)

rows = []
for pcs in combinations(range(12), 4):
    stacks = [s for s in permutations(pcs)
              if all(6 <= (b-a) % 12 <= 8 for a,b in zip(s,s[1:]))]
    if not stacks:
        continue
    stack = min(stacks)
    root = [48 + stack[0]]
    for a,b in zip(stack,stack[1:]):
        root.append(root[-1] + (b-a) % 12)
    up, down = [root], [root]
    for _ in range(4):
        up.append(nearest(up[-1],pcs,1))
        down.append(nearest(down[-1],pcs,-1))
    assert up[4] == [p+12 for p in root]
    assert down[4] == [p-12 for p in root]
    assert all(down[k] == [p-12 for p in up[4-k]] for k in range(1,4))
    rows.append(dict(pcs=list(pcs),stack=list(stack),root=root,up=up,down=down))
assert len(rows) == 228
payload = {'method':'Independent Python integer nearest-successor/predecessor over canonical PC sets. Expected values only; no Rust product calls. Reference block 4, lexicographic fifth stack.','rows':rows}
Path(__file__).with_name('root-public-tuple-expected.json').write_text(
    json.dumps(payload,sort_keys=True,separators=(',',':'))+'\n')

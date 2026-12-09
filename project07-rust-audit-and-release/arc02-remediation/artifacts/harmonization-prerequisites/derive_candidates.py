"""Independent finite candidate expectations; no production calls or Rust build.

Use legal modular permutations and integer nearest successor/predecessor on
the infinite periodic pitch-class scale. Preserve the selected quintal stack
and its reversed quartal dual; do not substitute the independent quartal
canonical selection policy. Only final literal MIDI tuples are range filtered.
"""
from itertools import combinations, permutations
from pathlib import Path
import json


def step(voices, pcs, direction):
    answer = []
    for pitch in voices:
        options = [pc + 12 * octave for pc in pcs for octave in range(-4, 16)]
        answer.append(min(x for x in options if x > pitch) if direction > 0
                      else max(x for x in options if x < pitch))
    return tuple(sorted(answer))


recipes = []
for pcs in combinations(range(12), 4):
    stacks = [p for p in permutations(pcs)
              if all(6 <= (b-a) % 12 <= 8 for a, b in zip(p, p[1:]))]
    if not stacks:
        continue
    fifth = min(stacks)
    for label, stack, direction in [('quintal', fifth, 1),
                                     ('quartal', fifth[::-1], -1)]:
        root = [48 + stack[0]]
        for a, b in zip(stack, stack[1:]):
            root.append(root[-1] + (b-a) % 12)
        cycle = [tuple(root)]
        for _ in range(3):
            cycle.append(step(cycle[-1], pcs, direction))
        assert len({v[-1] % 12 for v in cycle}) == 4
        recipes.append((pcs, label, cycle))

rows = []
for target in range(128):
    by_kind = {'quintal': [], 'quartal': []}
    ordered_both = []
    for pcs, kind, cycle in recipes:
        if target % 12 not in pcs:
            continue
        selected = next(v for v in cycle if v[-1] % 12 == target % 12)
        delta = target - selected[-1]
        assert delta % 12 == 0
        lifted = tuple(p + delta for p in selected)
        if all(0 <= p <= 127 for p in lifted):
            by_kind[kind].append(lifted)
            ordered_both.append(lifted)
    assert len(set(ordered_both)) == len(ordered_both)
    rows.append({'target': target,
                 'quintal': len(by_kind['quintal']),
                 'quartal': len(by_kind['quartal']),
                 'both': len(ordered_both),
                 'first_quintal': by_kind['quintal'][:1],
                 'first_quartal': by_kind['quartal'][:1],
                 'first_both': ordered_both[:1]})

out = {'method': __doc__.strip(), 'sets': len(recipes)//2,
       'rows': rows,
       'first_playable_target': {k: next(r['target'] for r in rows if r[k])
                                 for k in ['quintal', 'quartal', 'both']}}
destination = Path(__file__).with_name('candidate-expectations.json')
destination.write_text(json.dumps(out, indent=2) + '\n')
print(json.dumps({'sets': out['sets'],
                  'first_playable_target': out['first_playable_target'],
                  'selected': [r for r in rows if r['target'] in [0, 13, 14, 17, 18, 20, 22, 23, 60, 127]]}, indent=2))

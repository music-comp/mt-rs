"""Independent finite oracle from the specified modular interval domains.

This uses no mt-rs output to derive expected legal sets or traversal order.
Canonical means lexicographically least complete pitch-class traversal.
"""

from collections import Counter
from itertools import combinations, permutations


legal_sets = {}
stack_counts = Counter()
reverse_failures = []
for pcset in combinations(range(12), 4):
    fifths = sorted(
        walk for walk in permutations(pcset)
        if all(6 <= (b - a) % 12 <= 8 for a, b in zip(walk, walk[1:]))
    )
    fourths = sorted(
        walk for walk in permutations(pcset)
        if all(4 <= (b - a) % 12 <= 6 for a, b in zip(walk, walk[1:]))
    )
    if {tuple(reversed(walk)) for walk in fifths} != set(fourths):
        reverse_failures.append(pcset)
    if fifths:
        legal_sets[pcset] = (fifths, fourths)
        stack_counts[len(fifths)] += 1

different_canonical_choices = sum(
    tuple(reversed(fifths[0])) != fourths[0]
    for fifths, fourths in legal_sets.values()
)
print("Universe: 495 four-element subsets of Z12")
print("Legal quintal and quartal pitch-class sets:", len(legal_sets))
print("Set counts by legal quintal stack count:", dict(sorted(stack_counts.items())))
print("Reverse traversal bijection failures:", len(reverse_failures))
print("Reversed quintal canonical vs independent quartal canonical differences:", different_canonical_choices)

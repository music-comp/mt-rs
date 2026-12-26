# Review iteration 01 · 25 December 2026

Sol identified that the traversal module's old allocation claim became incorrect when the directed path type arrived. Root confirmed the mismatch in candidate 73a54e698f8b838a2f26a90762448aeee7e80d76. The fixed-size output arrays do not remove the need for petgraph's graph and search storage.

Amend the private provider before the release pin. Scope the allocation documentation accurately and give DirectedPaths Debug in line with the other public types. Preserve the implementation and tests, rerun the provider checks and send the replacement SHA. Use only that revision for the adopter, reviews and complete matrix. The original acceptance criteria remain in force.

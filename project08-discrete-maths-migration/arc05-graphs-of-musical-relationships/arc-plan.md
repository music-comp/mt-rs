# Project08 · Arc05 · Graphs of musical relationships

[Project](../project-plan.md) · [Ledger](ledger.md) · [Arc04](../arc04-ordered-stacks-and-voicings/closing-report.md)

## Authority and ownership

On 24 December 2026 Duncan authorised both complete Arc05s locally in Autonomous Mode. The CTO sets technical direction and resolves scope or public-contract changes. Sophie (Astra), VP of Engineering, owns programme and project direction, these arc plans, first handoffs, slice oversight, integration decisions and all repository mutations. CDC (GPT-6.1 Sol High), Director of Engineering, advises on arc design, owns slice planning and project coordination, independently verifies CC's work and the assembled results, and supplies verification and retrospectives. CC (GPT-6 Luna High) implements in isolated exports and can challenge the design directly. Each role can initiate feedback. CDC and Sophie both evaluate proposed changes, recording decisions with the evidence. Preserve issued prompts and allow up to five numbered corrections per slice. Independent acceptance precedes dependent integration. No further contexts, push, publication, tag, merge, version change, project-wide acceptance or Arc06.

The CTO requires petgraph wherever applicable, including compositions for operations without a direct equivalent. Prefer a backend-independent public API in discrete-maths. The priority supersedes the earlier deferral of petgraph. Preserve published mt-rs semantics, including musical selection, pitch order, stable indices, borrowed neighbours, wire shape, ties and errors.

## Starting points

- Provider release/0.1.x at /Users/oubiwann/lab/music-comp/discrete-maths/.worktrees/release-0.1.x in commit `e715c3c16e17875d72904c168fbb3c36b88381e6`.
- Adopter release/0.8.x at /Users/oubiwann/lab/music-comp/mt-rs/.worktrees/release-0.8.x in commit `974b11e5bac1a1e2dd4ea4e0e192449bad2aae9c`.
- Orphan planning worktrees at /Users/oubiwann/lab/music-comp/discrete-maths/.worktrees/planning and /Users/oubiwann/lab/music-comp/mt-rs/.worktrees/planning. Preserve existing Project07 untracked material.
- Musical reference mt-rs 0.7.3 at 2439924. Compare the immediate predecessor too. Use both project proof and review contracts.

## Design and sequencing

Start with an undirected simple graph indexed by the caller's stable positions. Petgraph CSR can expose ordered borrowed neighbours. Evaluate petgraph distance labels and BFS discovery order together, a shortest-path DAG for multiplicities and enumeration, and reverse accumulation for endpoint-excluding betweenness. Retain only the algebra, deterministic ordering and domain decisions that the library cannot express directly. Verify each replacement using independent oracles and compare complete outputs. Review example-level graph operations as well as library code. The graph determines which chords are neighbours. Their labels, orbit assignments and musical interpretation remain in mt-rs.

First prove the provider independently. Then migrate the consuming graph and all views and examples in a compatible paired revision. CDC will refine the slice boundaries before dispatch. Require both compilers, locked native and staged packages, complete musical proof and an independent review of installed children before accepting P05. Assignment and optimal performance paths remain Arc06.

## Version history

- v1.0 · 2026-12-24. Opened the paired local arc for design review.
- v1.1 · 2026-12-24. [Closed locally](closing-report.md) after independent composition review. Arc05 authority ends here.

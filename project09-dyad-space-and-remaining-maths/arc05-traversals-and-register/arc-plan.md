# Arc05 · Stack selection, inversion and register placement

[Project](../project-plan.md) · [Ledger](ledger.md) · [Slice01](slice01-geometry/slice-plan.md)

Preserve every musical choice and error while moving general calculations for both families of stacks, the physical inversion cycles and register placement to the provider.

## One paired increment

[Slice01](slice01-geometry/slice-plan.md) follows one chord from a set of indices through a selected traversal to a physical voicing and its inversions. The paired vertical slice tests these operations in the real consumer. Existing petgraph, cyclic validation, neighbour displacements and Arc04's partial chains provide the foundation. General operations go first, followed by the pinned consumer. Arc06 retains constrained candidate selection and the final survey.

Start at discrete-maths release/0.1.x 1bfa7ed4e06366917add1433532d7e6c285614d9 and mt-rs release/0.8.x 20208ff39f0d3c8e5981d9ac38ea552891f9ca47 with planning tips 0fe25ccb40d20568e657368e8ca00f279c4d353c and f3f78955b117941fa12fb8b8f528260fbe69a765. [Provider CI](https://github.com/music-comp/discrete-maths/actions/runs/51866248659) and [adopter CI](https://github.com/music-comp/mt-rs/actions/runs/51866252735) gate execution. Keep the prior stable and 1.91 feature matrix, isolated dependency patch and staged packages. Check 1.101 as well as the installed stable toolchain. Preserve the earlier musical fixtures, CLI, pin checks, coverage, examples, docs and source links. Track unpatched registry status separately.

## Musical contract

C3 G3 D4 A4 moves to D3 A3 G4 C5 in one successor step. All four notes still project to the same unordered set. Four successor steps give the original pitches an octave higher, if the register permits. A four-member inversion cycle includes the start and requires only three steps. Do not reject a valid cycle just because the next octave is out of range.

Preserve four distinct layers. An ordered physical tuple retains voice identity. Projection retains its order and multiplicity. An unordered set forgets both. A stack is an admissible traversal, with an independent first choice in each family. The selected quartal form differs from the reverse of the selected quintal form on 13 sets. Uniform period translation retains spacing, while shifting one voice by a period generally changes it. A voice crossing a bound must be reported in original order, after cyclic validation. No inference about perception or general gauge transport is needed.

## Authority

Duncan authorised paired Arc05 only, locally in Autonomous Mode with expedited handoffs. OpenAI Codex. The coordinating chat owns programme design, arc plans, initial prompts and canonical integration. GPT-6.1 Sol High directs slice review and independently verifies results. GPT-6 Luna High implements both halves. No substitutions. A fresh Sol context at the arc gate checks the integrated release pair separately from the candidate review. Retain both verification and retrospective at both scales. Escalate material changes or the five-iteration limit. Stop at local Arc05. No further pushes, publication, tags, releases, manifest changes or later arcs. Root owns the canonical worktrees and all external operations. Preserve unrelated Project07 outputs and the historical research. Any provider revision requires repinning and retesting the pair.

## Slice disposition

[Slice01](slice01-geometry/closing-report.md) delivered directed traversals and register geometry in both libraries. [Independent review](slice01-geometry/cdc-verification.md) · [Retrospective](slice01-geometry/cdc-retrospective.md). A four-state inversion cycle stops after three moves. Preserve lexical index order separately from physical voice order. No further implementation slice is needed.

## Local close

[Closing report](closing-report.md) · [Composition review](cdc-verification.md) · [Retrospective](cdc-retrospective.md). Stop at this paired local endpoint.

## Version History

- 2026-12-25 · v1.0 · Open the paired traversal and register increment.
- 2026-12-25 · v1.1 · Record paired Slice01 and the finite-register stopping rule.

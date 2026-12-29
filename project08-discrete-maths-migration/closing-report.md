# Project08 · Adopt discrete-maths in mt-rs

**Accepted and closed on 29 December 2026.** All 9 criteria are complete. [Plan](project-plan.md) · [Ledger](ledger.md) · [Independent review](cdc-verification.md) · [Retrospective](cdc-retrospective.md) · [Paired evidence](https://github.com/music-comp/discrete-maths/tree/planning/project01-extract-general-maths/artifacts/acceptance)

## What changed for a musician

When a player enters D3 A3 G4 C5, both registry installations report C⟨5⟩/D, first inversion, and D7sus4. The musical library still decides which spelling, perspective and voicing a listener or player sees. It delegates cyclic arithmetic, finite transformations, traversals, graph operations, assignment and layered ranking to discrete-maths or existing standard operations. The starting point includes the dyads released in 0.7.3.

## Review across the six arcs

[The six ledger rows](ledger.md) preserve the original source handoffs. [Arc07](arc07-full-fixes-pass/closing-report.md) removed a remaining CLI conversion and corrected guide evidence. [Arc08](arc08-release-documentation/closing-report.md) covers the later reader work. The [consumer comparison](artifacts/acceptance/cc-verification.md) and [correction 1](artifacts/acceptance/cc-correction-01.md) exercise the original 0.7.3 reference `2439924a`, the migration release 0.8.0 `99dfc2d3` with provider 0.1.0 `1f81cad2`, and the continuity release 0.9.0 `f5203814` with provider 0.2.0 `8aa82260`.

| Boundary | Result |
|---|---|
| Pitch and interval | Signed spelling, register extremes and error cases matched. |
| Finite and ordered structures | All 4,096 subsets, 2,016 names and 5,472 orders compared. The same 1,824 orders were accepted. Dyad replay matched independently. |
| Graph and ranking | All 51,984 endpoint pairs and the order of 2,101,092 shortest paths matched. Permutation and complete small harmonisation checks covered ties, invalid inputs and physical placements. |
| CLI, wire and performance | Eight of nine CLI cases matched literally. Export matched after normalising only the release version. New help and harmonics are expected additions. Wire errors and common MIDI scores were compared separately. |
| Original Four Returns | 9,600 directed transports, 49 musical rows, 52 attacks, the complete 698-byte file and the strict reader all passed. The later study is separate evidence. |
| Unpatched delivery | Each workspace resolved one intended registry provider. Both CLI versions installed from crates.io with locked dependencies. The paired archive, notice, package and hosted checks passed. |

Both Rust 1.91.0 and stable passed the locked workspace and isolated feature runs. On Apple Silicon the 90% coverage gate passed at 97.10% and 97.01%. Main and release push workflows passed at both commits, with the newer matrix scoped to Linux. [The release record](backlog.md) preserves the public 0.9.0 handoff. The historical replay used Rust in place of the retired Python helpers, retaining the original comparison files.

## Formal acceptance

- Duncan deferred [MT-05](backlog.md#mt-05--historical-timing-scope) and DM-05 together to discrete-maths Project06 · Rhythm and Musical Time. The deleted timing methods have no active callers.
- [MT-08](artifacts/acceptance/README.md#guide-targets) closed in [0b50f666](https://github.com/music-comp/mt-rs/commit/0b50f66674f48339b1c13230216ac80bb2d8be00) on release/0.9.x. Guides 06 and 07 now point at the intended source lines. All 67 targets matched and all 60 reader checks passed on each compiler.
- Duncan formally accepted Project08 and discrete-maths Project01 on 29 December 2026 after independent review. This completes P09 and closes Project08.

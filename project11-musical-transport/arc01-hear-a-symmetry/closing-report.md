# Arc01 · Hear a symmetry

28 December 2026 · Local acceptance on `uat/discrete-maths-0.2.0`

[Arc plan](arc-plan.md) · [Ledger](ledger.md) · [Independent arc review](cdc-verification.md) · [CDC retrospective](cdc-retrospective.md) · [Two Hands of Nine](artifacts/README.md)

## Musical result

D–A completes C–G and E–B in two different pure stacks. Passing the first completion directly into `ChordAction::stabilizer` gives exactly T₀ and I₉. The first preserves C–G–D–A in order. The second answers A–D–G–C. A player reversal happens to agree here. The same experiment on the second stack separates the operations in bars 16 and 17 of the [quartet](artifacts/Two-Hands-of-Nine.mid).

## Decision

Accept the [one planned slice](slice01-musical-actions/closing-report.md) and its assembled result on mt-rs `a0a13716a61a310be2a3034e6c497c905abc8948` with the extracted discrete-maths 0.2.0 candidate `7d2507691a6cfa6af33d0adceab5d98521df3576`. The coordinator integrated Luna’s work, reviewed the slice and reconciled Sol’s verification with a fresh independent package review.

| Row | Evidence and disposition |
|---|---|
| A1 | All eight [slice rows](slice01-musical-actions/ledger.md) reconciled. The independent reviewer used the final packaged example and a separately written client. |
| A2 | Seven possibilities, one connector with the required pure completions. The [study client](artifacts/listen.rs) uses the returned parents and compares both readings and the D control. |
| A3 | All 495 four-class sets admit all 24 maps. The 228 legal OTH sets have 14 orbits. Of 51,984 ordered pairs, 47,592 have no witness, 3,456 have one, 864 have two and 72 have four. This accounts for 5,472 witnesses. Both the [slice oracle](slice01-musical-actions/artifacts/oracle.rs) and [fresh reviewer](artifacts/composition.rs) check the action. |
| A4 | All 24 player permutations act on three pairings. Each of the nine source and target combinations has eight witnesses. Four permutations fix all pairings, leaving six distinct induced maps. Retain player identities when the effect on pairings agrees. |
| A5 | The [two-compiler rehearsal](artifacts/replay.md) passed the source, package, client, legacy and acoustics checks. Unpacked contents match across toolchains. Coverage for mt-rs is 96.80% with the local path dependency excluded. The stock coverage shortcut needs a registry-resolved recheck. |

## Release checks to retain

- When the mt-rs version is selected, give the README example link a tag-specific URL and exercise it from the crate page. The current link targets the repository tree. In the unpacked library the example lives at `examples/musical_actions.rs`. The example ran on both compilers.
- After the provider is published, remove the temporary path override in a clean checkout and rerun the stock coverage job with a tool that recognises the stable Cargo output layout. Keep the 90% threshold. The [local diagnostic](artifacts/replay.md) records the earlier failures.

## Findings and project handoff

The full `PcChord` domain was a design decision. Keep the narrower OTH selection explicit. Preserve entered order, the chosen dual and rightmost-first composition. The [slice record](slice01-musical-actions/closing-report.md) distinguishes the pre-delivery selector correction from a similar independent-checker mistake. The README and public example changed during integration. The action code and regression tests match the independently reviewed implementation. No unresolved mathematical defect or provider change resulted.

The [project ledger](../ledger.md) carries the evidence forward with all rows still open. The next planned question concerns motion by scale degree and register. Arc02 has not started. The pre-arc pushes and [provider CI](https://github.com/music-comp/discrete-maths/actions/runs/52376416268) precede these local commits. No mt-rs code push, tag, registry upload, release or project-wide acceptance is part of this close.

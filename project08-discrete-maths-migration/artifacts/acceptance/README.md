# Migration review evidence

29 December 2026 · [Assignment](assignment.md) · [Project ledger](../../ledger.md) · [Paired methods and raw results](https://github.com/music-comp/discrete-maths/tree/planning/project01-extract-general-maths/artifacts/acceptance)

[CC’s initial comparison](cc-verification.md) covers the graph, musical API, CLI, exports, wire format and performance. It includes a later musical study. Sol asked for [one correction](cc-prompt-iteration01.md) to cover the earlier musical populations and original research score explicitly. [The addendum](cc-correction-01.md) records its separate controls. The [independent review](../../cdc-verification.md) uses the registry dependency and separate builds. Sophie coordinated, tested the published distributions and copied the handoffs from private scratch. Only the coordinator touched the two planning indexes.

## Guide targets

A link can resolve and still point to the wrong code. I compared actual source text under every numbered guide link using [the archived Rust comparison](https://github.com/music-comp/discrete-maths/blob/planning/project02-remaining-maths/arc06-constrained-choice-and-inventory/slice01-constrained-choice/artifacts/guides.rs). Of the 67 references in the corrected migration tree at `e0481968`, 66 match the 0.8.0 text exactly. The remaining Guide 07 reference now points to the `Orbit` declaration on line 25 in place of its adjacent historical explanation on line 15. Its subject is correct.

From 0.8.0 to 0.9.0 the source shifted under 14 references. All paths still exist. For example, [the accessor link at line 550](https://github.com/music-comp/mt-rs/blob/0.9.0/crates/mt/src/quintal/modes.rs#L550) lands on the mode count. [Line 554](https://github.com/music-comp/mt-rs/blob/0.9.0/crates/mt/src/quintal/modes.rs#L554) is the intended accessor.

| Guide | Source under crates/mt | Published → proposed |
|---|---|---|
| 06 | src/quintal/types.rs | 35 → 38, 100 → 103 |
| 06 | examples/oth_ridge_verify.rs | 132 → 131 |
| 07 | src/quintal/modes.rs | 278 → 279, 378 → 382, 473 → 477, 550 → 554, 557 → 561, 616 → 620, 646 → 650, 662 → 666, 689 → 693, 747 → 751, 810 → 812 |

[MT-08](../../backlog.md#mt-08--restore-14-source-targets-in-field-manual-guides-06-and-07) closed on 29 December 2026 in [0b50f666](https://github.com/music-comp/mt-rs/commit/0b50f66674f48339b1c13230216ac80bb2d8be00) on release/0.9.x. The [patch](MT-08.patch) changed 14 line numbers in seven lines of Markdown. After verifying it in a disposable clone, I applied it to the release branch. The original Rust comparison found 67 references on each side and zero changed targets. I reran the external reader client against the updated checkout and the published mt 0.9.0 package with MIDI and Serde enabled. All 60 tests passed on Rust 1.95.0 and 1.91.0. [GitHub CI](https://github.com/music-comp/mt-rs/actions/runs/52610081620) covers the release commit. The commands below reproduce the original discrepancy and correction from the unmodified tags.

Use the source clones and planning variables described in the paired methods. Run from their scratch parent. The first comparison intentionally stops on the released differences. Run the remaining commands separately, using only the disposable clone for the patch.

```console
rustc --edition 2021 -D warnings "$P/project02-remaining-maths/arc06-constrained-choice-and-inventory/slice01-constrained-choice/artifacts/guides.rs" -o compare-guides
./compare-guides mt08 mt09
```

```console
git clone --no-hardlinks -b 0.9.0 mt09 repaired
git -C repaired apply --check "$Q/project08-discrete-maths-migration/artifacts/acceptance/MT-08.patch"
git -C repaired apply "$Q/project08-discrete-maths-migration/artifacts/acceptance/MT-08.patch"
git -C repaired diff --check
./compare-guides mt08 repaired
```

Future changes to the source text may be legitimate. Review the intended symbols when the comparison flags a difference. The older `Orbit` link is an example.

## Installed command replay

I reran [the nine CLI comparisons](cc-cli.rs) with CC’s 0.7.3 reference binary and the two fresh locked registry installations as previous and current. [The transcript](installed-cli.txt) records eight literal matches including both failures. Each export had 80,122 bytes. [The normalisation assertion](cc-export.rs) required one correct version in each export and equality of everything else. It passed.

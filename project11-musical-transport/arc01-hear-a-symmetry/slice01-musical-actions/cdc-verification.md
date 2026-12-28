# Slice01 · CDC verification

28 December 2026 · Sol · Independent of CC Luna and coordinator integration edits

## Verdict and identities

S1–S8 are independently reproduced and ready for local slice closure. No production review finding remains. This verdict covers source candidate `a0a13716a61a310be2a3034e6c497c905abc8948`, tree `618e9364eeaebbcaf42f3a31f2538dc8676d6048`, and the actual unpacked library built from that candidate. It does not close Arc01's separate fresh composition gate, any project row, hosted CI or release.

The baseline is `f514fb37fee8a8c6b5cd570698ea48548b69eb98`. I first copied CC's explicitly ready export to `sol/review`, then independently extracted the final commit to `sol/final` with `git archive`. The complete initial source delta contained the new action module, its public re-export, integration tests and example. Final integration added README guidance and refined only the example. I read every changed file and compared both snapshots. The action implementation and tests were byte-identical across those snapshots.

The resolved provider is the extracted `music-comp-discrete-maths` 0.2.0 at `/Users/oubiwann/lab/music-comp/mt-rs/.worktrees/uat-discrete-maths-0.2.0/music-comp-discrete-maths-0.2.0`. Its actual `.cargo_vcs_info.json` records `7d2507691a6cfa6af33d0adceab5d98521df3576`. Both source and packaged-client inverse trees resolve one provider at that path. This establishes local candidate identity and resolution, not published-registry availability.

## Independent mathematical checks

`direct.rs` enumerates all four-subsets with nested integer loops. It derives OTH membership independently by enumerating all 24 orders and accepting a path whose three forward modular steps lie in six through eight. It uses neither production catalogue generation nor provider group operations for expected answers. Direct modular formulas and direct relabelling provide the expected T/I and S₄ results.

The mt-only client in `oracle/src/main.rs` compares those results with the real public API. I ran the corrected complete client against CC's submitted snapshot, the exact final source and the actual unpacked final library. The package client passed on stable Rust 1.101.0 and minimum Rust 1.91.0.

The checks cover all 495 valid four-class sets and all 24 maps, ordered inputs in both directions, every valid quintal and quartal ordered stack, signed `i32` constructor limits, range and duplicate errors, complete stabilisers and orbits, all 24 × 24 products and inverses, and the 51,984 ordered OTH catalogue pairs. All returned transporter element lists match, not just their counts.

Observed reference populations are 228 OTH sets, 14 orbits and 5,472 acting-element witnesses. The pair counts are 47,592 with zero witnesses, 3,456 with one, 864 with two and 72 with four. The complete stabiliser of `{0,2,7,9}` is exactly T₀ and I₉.

For slots I independently enumerate all 24 bijections of four integers and relabel each of the three pairings. Every action and all nine complete pairing transporter lists match. Every permutation product and inverse matches direct array composition. The formal pairing stabiliser has eight elements, the kernel four and the image six. Invalid repeated, out-of-range and maximum-size slot images return the typed error.

The connector calculation starts with C–G and E–B and observes seven candidates. It selects D–A through its two pure completions containing the original inputs, carries the actual chord into the action, and obtains C⟨5⟩. I₉ produces `[9,2,7,0]` from `[0,7,2,9]`, exchanges the unordered dyad identities and reverses their ordered positions. The final shipped example independently executes the stronger connector-lineage selection and asserts its uniqueness.

## Compatibility and final-delta checks

The Rust-only `matrix.rs` driver completed all checks successfully on both actual compilers. Stable was `rustc 1.101.0 (4fe83d837 2026-12-22)`. Minimum was `rustc 1.91.0 (f8297e351 2025-10-28)`. Each compiler ran formatting, ten locked test invocations, six warning-denied Clippy states and warning-denied all-feature workspace docs. The test states are default workspace, no defaults, midi, serde and combined workspace features, each in debug and release. Clippy covers workspace default and all features, then the library without defaults, midi, serde and all features, with all targets in every state.

These runs exercise the unchanged legacy OTH, symbol, identification, dyad, inversion, periodic harmonics, acoustics and CLI integration tests as part of the actual workspace. No test failure or ignored test was observed. The detailed outputs are `matrix-{stable,1.91.0}-{label}.log` under the assigned scratch directory.

The complete matrix ran on the reviewed CC snapshot. Its results remain applicable to the final candidate because the full comparison showed that all production code, tests, manifests, locks and dependencies were unchanged. The final README and example delta received fresh review plus fresh formatting, warning-denied all-target all-feature workspace Clippy, warning-denied docs and execution of `musical_actions` on both compilers. Those eight final-pin checks all passed and have `matrix-{toolchain}-final-{label}.log` outputs. The independent oracle also reran freshly against the final pin and the package.

All Cargo checks used offline mode and the approved parent override, with `CARGO_HOME=/private/tmp/mt11arc1.6ajVsb2D/cargo` and CDC-owned target directories. Stable used `RUSTUP_HOME=/private/tmp/dmgroups.E4KfaAGP/current`. Minimum used `RUSTUP_HOME=/private/tmp/dmgroups.E4KfaAGP/rustup` and `RUSTUP_TOOLCHAIN=1.91.0`.

## Actual package check

I consumed the coordinator's real extracted package at `/private/tmp/mt11arc1.6ajVsb2D/stable/dist/music-comp-mt-0.8.0`. Recursive byte comparisons show its entire `src/` and `examples/` plus README equal the final source. The minimum-compiler extraction has identical library source. Its normalized manifest includes the new musical example and test, Rust 1.91.0, the requested `music-comp-discrete-maths = 0.2.0` dependency and no shipped patch or local dependency path.

The external client declares only `music-comp-mt`. Its actual inverse tree is one 0.2.0 provider, one 0.8.0 mt library from the extracted package, then the independent client. The complete direct-oracle comparison passed against these packaged bytes under both compilers. The separate fresh arc reviewer retains responsibility for arc assembly and package composition beyond this slice.

## Findings and corrections

The first independent client run failed at its connector assertion because CDC's selector counted all pure parents of a candidate dyad without relating them to C–G and E–B. It selected C♯–G♯. The submitted implementation had already handled the source relation correctly. I corrected only my checker and reran it completely. This is preserved as a reviewer error, not a failure of the reviewed production candidate.

CC's `cc-return.md` attests the same selector error in an earlier internal draft, found and repaired by a focused test before review. That earlier internal event is not relabelled as independently reproduced implementation history. The coordinator subsequently made the relation more direct in the final example through `lineage.pure_count() == 2` on the actual two completions. I reviewed and executed that final change independently. There was no post-submission production repair iteration and no unresolved scope change.

## Row walk and bubble-up

| Row | Disposition | Independent evidence |
|---|---|---|
| S1 | done | Full 495-set action, raw order validation, both stack domains and signed extrema match direct formulas |
| S2 | done | Every one of 51,984 OTH pair transporter lists and all orbit, stabiliser, product and inverse checks match direct enumeration |
| S3 | done | Every S₄ element, product, inverse, pairing action and transporter agrees with direct relabelling, with 24/8/4/6 totals |
| S4 | done | Actual connector data flows through chord and ordered action in the independent client and final shipped example |
| S5 | done | Source inspection confirms provider `PermutationGroup`, `FiniteAction` and complete transporter reuse, with existing quintal set conversion and unchanged one-way dependency |
| S6 | done | Both full compiler matrices passed, with retained unchanged-code applicability and fresh final-delta checks explicitly separated |
| S7 | done | Real packaged source and example equal the reviewed pin, normalized manifest and single-provider resolution checked, external package client passed on both compilers |
| S8 | done | Complete source scope, eight opening rows, final source identity, CC return, reviewer correction, final delta, package observations and both requested retrospective records reconcile |

The slice delivers the assigned Arc01 increment. No scalar motion, registered transport, search, CLI grammar, dependency switch or release work entered the source delta. The 495-set domain decision resolves an ambiguity without changing the planned musical capability or arc sequence. No additional slice is required by this review. The coordinator should retain that domain decision in the slice close and keep the project ledger open. Fresh Arc01 composition acceptance and the coordinator's canonical close remain separate responsibilities.

The supporting artifacts are the independent Rust oracle sources, external client manifest and lock, Rust matrix driver and relevant matrix logs. They were produced only under the assigned `sol` scratch override. The coordinator owns copying useful evidence into the canonical slice `artifacts/` home and updating replay paths. For a later replay, point `oracle/Cargo.toml` at the unpacked candidate library and retain the approved provider override. This verification and the two retrospective records belong in their first-class planning homes, not the supporting-artifact directory.

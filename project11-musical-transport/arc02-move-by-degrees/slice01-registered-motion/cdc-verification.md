# Slice01 · Independent CDC verification

**Verdict: accepted locally for the slice at `f97ecc4ea15c2dd42a04fb4216e6299572131034`.** No unresolved production finding. S1–S8 have attributable evidence below. Fresh independent Arc02 composition review and coordinator closure remain separate gates; Project11 acceptance and release remain open.

28 December 2026 · CDC Sol · OpenAI Codex, assigned High reasoning. CC Luna authored the production change. Sol wrote only the assigned scratch evidence and independently ran the checks recorded here. The coordinator owns canonical integration, Git and package creation.

## Exact pair and reviewed change

- mt-rs baseline `a0a13716a61a310be2a3034e6c497c905abc8948`; final `f97ecc4ea15c2dd42a04fb4216e6299572131034`, tree `ec8e64327e1b22e2e875d69f9a6a6138a520350b`; UAT worktree `workspace` on `uat/discrete-maths-0.2.0`.
- Provider source `7d2507691a6cfa6af33d0adceab5d98521df3576`, tree `3672b6170f17bfc718697ec7142c0e0a8a2d97ee`. Actual provider is the staged `music-comp-discrete-maths-0.2.0` extraction selected by the external parent Cargo configuration. Its archive SHA-256 is `160cdd3df75d1ac5d15abd7423286b574124d866375ae324bc078a145d6b3dcd`.
- Read every changed file: README registered-motion section, scale re-exports, complete `registered.rs`, complete new integration tests and complete shipped example. Inspected existing `VoicedChord`, `ChordScale`, `t1`, `t_minus1`, inversion cycle, Arc01 actions/example and the provider's complete periodic transposition implementation.
- Five changed files, 466 inserted lines. No production modification outside the planned musical scale surface, tests, example and README. Legacy helpers remain byte-unchanged.

The review followed both repository/worktree Rust-only instructions, collaboration-framework, project-management planning/closing guidance, the change-review method and applicable Rust API/error/invariant guidance. The memory quick pass had no relevant Project11 result and supplied no acceptance evidence.

## Independent public client: S1–S4

`client/src/main.rs` is a standalone Rust binary whose sole direct dependency is public `music-comp-mt`, with default features disabled. It was run first against the final source, then separately against each actual unpacked mt archive. The two package manifests are in `package-client-stable/` and `package-client-msrv/`; the exact same oracle source is retained in each. `clients.rs` records commands and logs under `client-{stable,msrv}-{run,tree,metadata}.log`.

The independent scalar oracle increments or decrements semitones until it meets the next collection member. The independent alignment oracle counts adjacent members from the declared source origin to the input and walks that degree count from the declared target origin. Neither imports the provider nor uses production rank/coordinate calculations as its expected-value engine.

Both archive runs passed:

- All 4,095 nonempty pitch-class subsets, constructed in reverse order and checked for canonical set order and retained registered origin.
- **4,055,040** comparisons of signed degree shifts with repeated adjacent movement, including all collection members at five positive/negative octave positions and offsets −16 through +16. Every result and C-boundary carry agreed; every inverse recovered the input.
- **614,400** anchored maps using independently transposed target sets, deliberately noninitial and differently registered source/target origins, five signed offsets, reverse mappings, a third collection for nontrivial composition, additive carry, and target-origin +12 displacement.
- Ordered unsorted voice tuples with duplicated pitches, nonmember checks, all **495** four-class legacy chord projections, `t1`, `t_minus1` and all four `inversion_cycle` entries.
- Empty/duplicate/out-of-range collections, nonmember origins, incompatible cardinality before membership or bounds (also with empty tuples), invalid bounds, input-bound versus membership versus output-bound ordering and first failing slot. Calls return a `Result`, with no caller mutation or partial result.
- Inclusive endpoints, empty played sequence validation, an out-and-back sequence that passes a net endpoint query but fails intermediate bounds, and a valid three-stop ordered sequence retaining duplicates.
- Chromatic versus scalar results, checked i64 addition and carry at both i64 limits with both signed degree extremes, one-member overflow, extreme origin displacement and successful extreme-origin reverse mapping.
- Actual Arc01 composition: enumerate the seven C–G/E–B connectors, select the unique two-pure-parent connector, pass its actual shared dyad into `space.chord`, retain the actual chosen parent stack, lift its entered order to `[48,55,62,69]`, then derive T1 `[49,56,63,70]`, t1 `[50,57,67,72]`, the inverse and t4 `[60,67,74,81]`. No replacement chord constant enters after connector selection.

## Ownership and compatibility: S5–S6

The private owned `CyclicSet` and origin are validated once. Every scalar/map call borrows a reconstructed `PeriodicScale`; the provider owns rank, degree alignment, carry, bounds and ordered atomic mapping. mt-rs adds twelve-tone validation, musical naming, chromatic movement, a played-stop sequence and the checked MIDI chord bridge. The bridge's strict-order invariant follows because the scalar map is increasing. There is no self-reference, unsafe code, extra maths dependency, copied periodic engine or duplicated graph work. Provider result/error aliases are public through mt-rs and require no direct downstream maths import.

Full matrices passed on stable 1.101.0 and minimum Rust 1.91.0. Each compiler ran default workspace, mt no-default, midi, serde and combined features in **both debug and release**. Per profile, totals were 1,168 for workspace default/combined, 1,065 for mt no-default, 1,071 for midi and 1,088 for serde. These suites include existing CLI, acoustics/harmonics, OTH, actions, inversion and serde/MIDI clients. Each compiler passed formatting, six all-targets locked Clippy feature variants with warnings denied, and warning-denied workspace documentation. Both musical examples also ran on both compilers at the exact final source.

`matrix.rs`, `matrix-*.log`, `final_checks.rs`, `final-recheck-*.log` and `matrix-summary.txt` retain commands and observations. The full stable matrix used the frozen CC snapshot. Byte comparison established that its production code, tests and examples equal final f97ecc4; final differences were two rustdoc paragraphs and a removed trailing README blank line. Exact-final stable fmt, all-features Clippy, warning-denied docs and both examples were rerun. The dedicated minimum-version matrix used final f97ecc4 directly.

**Evidence attribution correction.** The original sequential runner briefly entered the minimum toolchain after finishing stable, overlapping the separately started minimum runner under the same initial log names. `matrix-1.91.0-{fmt,debug-default,debug-none}.log` are preserved but **excluded from acceptance**; the debug-none log is partial. Exact-final replacements are `final-recheck-1.91.0-{fmt,debug-default,debug-none}.log`, each independently completed with exit zero. Other minimum labels were written only by the dedicated final-source runner. Stable labels are unaffected. The original runner was deliberately terminated after its completed stable matrix; its termination is not a failed stable check. `matrix-summary.txt` explicitly marks the excluded logs.

## Actual archive checks: S7

The coordinator created both archives; Sol independently checked and executed their extracted public libraries. `inspect.rs` compared **all 184 source/test/example files plus README** in each extraction against final f97ecc4 byte for byte. The normalized manifest contains no local path or patch; the original manifest requires `music-comp-discrete-maths = "0.2.0"`. The new example is shipped with no extra input. `package-inspection.txt` retains the result.

Independent archive digests:

| mt 0.8.0 archive | SHA-256 |
|---|---|
| Stable | `b6003a152bdd339d773898fafbf0aabd7e231031f2d035d3ec93cf792e9d4732` |
| Minimum | `eb464aea0b53fd00e12a1742782d393f2bbbf5d6de3fb834a852fe9c24a095d8` |

Each independently executed package client used its intended extracted mt library and exactly one staged provider at the recorded path, as shown by actual inverse trees and metadata. This is a local unpublished-pair check. Registry resolution/checksum verification, hosted CI and release authorization are not claimed. Coordinator package creation/CLI replay evidence remains separately attributable.

## Findings, reconciliation and bubble-up: S8

No semantic production defect remained after review. The early snapshot caught a formatting-only final assertion; CC's normal self-check correction preceded the accepted matrix. Initial formatting evidence is retained in `initial-pre-freeze-fmt.log`. Coordinator requested and delivered clearer map/played-order rustdoc and appropriate README placement. Their exact final delta was reviewed and checked.

The reviewer's overlapping-log mistake is explicitly repaired above, without upgrading partial logs into complete evidence. All eight opening ledger rows are accounted for in `done-ledger.md`. No production correction was authored by Sol. The plan remains one usable slice and requires no new arc, scope or provider request. The scalar capability supports later voicing work without asserting later transport or listening results. Canonical artifact integration and the fresh Arc02 package-composition gate belong to the coordinator. This record supports slice closure, not project closure.

Required companion analyses are `cdc-retrospective.md` and `arc-cdc-retrospective.md`. The scratch override was honored: all Sol writes remained under `/private/tmp/mt11arc2.4i6i44j1/sol`; no Git index, commit, publication or remote mutation was performed.

## Durable evidence paths

The coordinator preserved the [client](artifacts/oracle.rs), [results](artifacts/oracle.txt), [matrix summary](artifacts/matrix.txt), [archive inspection](artifacts/package-inspection.txt) and [implementation return](artifacts/cc-return.md). The [replay guide](../artifacts/replay.md) explains how to substitute local paths for the disposable review directories. The coordinator reproduced both reviewer clients from their formatted copies and compared the output.

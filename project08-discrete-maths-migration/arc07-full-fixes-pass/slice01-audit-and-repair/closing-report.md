# Project08 · Arc07 · Full fixes pass · slice01-audit-and-repair

[Plan](slice-plan.md) · [Assignment](cc-prompt.md) · [Ledger](ledger.md) · [CDC verification](cdc-verification.md) · [Retrospective](cdc-retrospective.md)

## Local decision · 24 December 2026

I accepted S01–S05 for the adopter after independent review. This closes the repair slice. Project-wide acceptance, registry delivery and hosted CI on the corrected commits remain open.

| Repository | Entry after GitHub CI | Local candidate |
|---|---|---|
| discrete-maths | 62ab685055a23771f5e443b04b2fdffa5b18e513 | 2f32bf25ec4bca03190626ffd6351d9b56ad703f |
| mt-rs | 201904aa3839ca167e4ec9439985611cf7d9b29a | e0481968d9b093d381e169a0305c89e002a05259 |

Provider change 2f32bf25ec4bca03190626ffd6351d9b56ad703f updates checkout. Consumer 98aeec4c0729dc11f5bea85b951115e65875eef0 covers the CLI, workflow, action, setup and examples. e0481968d9b093d381e169a0305c89e002a05259 corrects the branch recipe and guide targets after review. I checked each patch digest, scope and the final Git trees. Checkout v6 and Codecov v6 address the old action runtime. The main-only coverage upload still has its original condition. It was not exercised. Full job results on the previous revisions are linked from the [arc plan](../arc-plan.md).

The CC intake and proposal below record the state before independent acceptance. The final decision uses the release revisions above and the attached independent checks. The paired projects retain separate ledgers.

## Scope and operation register

The two projects share one set of observations. The provider owns general mathematical laws. The adopter owns musical interpretation and the CLI. The records in each linked report identify the individual callers and inherited witnesses. Site counts within a row follow the original counting rule. An earlier law can serve a later family, so adding the rows would double count work.

| Source and ownership record | Disposition on this pair | Regression evidence |
|---|---|---|
| [01 · Cycles](https://github.com/music-comp/discrete-maths/blob/planning/project01-extract-general-maths/arc01-cyclic-structure/closing-report.md) | Three families, four APIs, five arithmetic sites and one standard rotation. Keep spelling, mode and interval meaning with the music. | Modular extremes, cyclic order, reconstruction and the independent rhythm client. |
| [02 · Coordinates](https://github.com/music-comp/discrete-maths/blob/planning/project01-extract-general-maths/arc02-coordinates-and-intervals/closing-report.md) | Three operations at 28 sites across 24 functions. Two groups use standard operations. Three retain musical policy. The remaining CLI conversion now calls Pitch. | Letter and accidental boundaries, enharmonic and octave cases, spelling and coordinate transcripts. |
| [03 · Finite sets](https://github.com/music-comp/discrete-maths/blob/planning/project01-extract-general-maths/arc03-finite-sets-and-transformations/closing-report.md) | F01–17 at 32 sites, standard D01–05 at 12, retained R01–10 at 22. The provider supplies sets and actions, the adopter labels and selects them. | 4,096 masks, 224 classes, 245,025 exchanges and 21,844 searches. |
| [04 · Ordered stacks](https://github.com/music-comp/discrete-maths/blob/planning/project01-extract-general-maths/arc04-ordered-stacks-and-voicings/closing-report.md) | Eight extracted or adopted operations at 22 sites, two delegated at eight, eight musical rules at 28. Keep physical registers distinct from pitch-class traversal. | All 5,472 orders, 1,824 accepted, plus physical boundary and full MIDI checks. |
| [05 · Graphs](https://github.com/music-comp/discrete-maths/blob/planning/project01-extract-general-maths/arc05-graphs-of-musical-relationships/slice02-graph-adoption/closing-report.md) | Eleven compositions at 13 sites, five delegations at seven, six retained policies at 13. | Every ordered pair, tied route order, count, score bits, missing endpoints and exported examples. |
| [06 · Optimisation](https://github.com/music-comp/discrete-maths/blob/planning/project01-extract-general-maths/arc06-assignment-and-optimal-paths/slice02-optimisation-adoption/closing-report.md) | Four provider laws at seven sites, one delegation and eight retained groups at ten sites. Physical admissibility, rendering and tie policy stay with their musical clients. | Permutation and complete-path oracles, overflow, invalid cases, tied layers and sampled performances. |

I re-enumerated the trees with git ls-tree and joined all names to the [inherited and current path register](https://github.com/music-comp/discrete-maths/blob/planning/project01-extract-general-maths/arc06-assignment-and-optimal-paths/slice02-optimisation-adoption/artifacts/files.md). The original 20c9f2a has 65 Rust files, project reference f56c915 has 153 and both adopter tips have 161. Both provider tips have 13. The only intervening Rust diff was crates/mt-cli/src/cli.rs. No changes to Cargo manifests, locks, licences or notices. The retired MIDI duration and elapsed-time helpers have no current caller. DM-05 and MT-05 preserve that separate design decision.

The provider already uses petgraph 0.8.3 for CSR storage, unit-weight Dijkstra, BFS order and enumeration through a shortest-path DAG. The remaining checked path counts must report the first overflow in traversal order. Enumerating paths to count them can require exponential output. The Brandes accumulation depends on predecessor order and the same counts. Retain that arithmetic over petgraph traversal and keep the adopter responsible for musical neighbours, projection, errors and presentation. The complete score and path transcripts guard this decision.

### Earlier corrections

The scan covered the six preceding arc trees per project, excluding artifact directories from document counts. Provider and consumer respectively had 147 and 98 records, 169 and 87 closed ledger rows, 25 and 17 close reports and the same numbers of retrospectives. There were 24 and 17 separate CDC verification files. The first provider arc also has embedded evidence. I inspected finding markers, outstanding decisions and six numbered correction records (four provider, two adopter). Rechecked shell isolation and the external client, combination and one-exchange boundaries, and the amended graph descriptions in the README and guides against the present implementations. An obsolete explanation of the graph traversal would be a documentation regression even with a passing distance test. No new main commits or open provider issues at entry. The adopter issue tracker was disabled.

## Verification on the release commits

I checked the candidates on Apple silicon with Rust 1.95.0 stable and 1.91.0. Both passed provider fmt, denied Clippy and rustdoc, all tests, release integration suites, package listing, package verification and external clients. Standalone provider line coverage was 830 / 873 (95.07%). The optimisation client checked 7,381 assignment pairs, 39,366 top-k cases, overflow and 100 tied layers. Stable adopter formatting, make lint, make docs and make coverage-check passed. Locked adopter tests used denied warnings. The first row counts workspace test results including doctests. The others exercise the library with defaults, then without defaults and with each feature combination.

| Configuration | Stable | 1.91.0 |
|---|---:|---:|
| all | 1,114 | 1,114 |
| default | 1,018 | 1,018 |
| none | 1,018 | 1,018 |
| midi | 1,024 | 1,024 |
| serde | 1,040 | 1,040 |
| midi,serde | 1,046 | 1,046 |

### MT-01, MT-02 and MT-04

The [symbol check](artifacts/check-symbols-final.py) accepts the adopter checkout as its argument. All 67 line targets passed, including 41 distinct named labels. All 255 local Markdown targets passed the path and range scan. [Examples](artifacts/examples.py) compiled and ran 19 README and 36 guide programs separately on each compiler with warnings denied. Set CARGO_HOME to the private home in the development guide and run python3 examples.py PROVIDER_EXPORT ADOPTER_EXPORT NEW_OUTPUT with dependencies cached. The Guide 12 maintenance client ran separately on 1.91.0. Raw interval reversal and physical-cycle checks have distinct links. The ridge maximum remains two for Q676, Q686 and Q688. The failed uniqueness hypothesis is preserved.

The positive and negative spelling witness passed on the original CLI and after removing its arithmetic. The parser decides which strings are legal. Pitch supplies the pitch class. Only documentation changed after the first adopter integration. See [review correction 01](cc-prompt-iteration-01.md).

### DM-02 and developer setup

The usual 1.91 home lacked rustfmt and Clippy. An isolated toolchain with both installed passed preflight. I ran the documented setup through locked fetch, metadata, normal tree and formatting against clean checkouts. No shared cache links or default toolchain changes. The final checkout action shell selected the exact provider under both compilers and refused to overwrite a patch.

The original concurrent .cargo-ok failure did not recur in four isolated stages. Each cold run fetched into its own empty home. Each warm run copied a finished index, cache and unpacked sources into a new home and used a new target offline. No two writers shared an unpack directory. Reopening the extracted client after the source comparison exposed a separate same-name package collision. The stage now moves the CLI configuration aside and passes the source override through a single cargo --config invocation. Every stage then reopens the client in locked release mode and requires identical metadata. The strict MIDI reader also uses its own home after an unused patch caused a locked check to fail. No product lock was rewritten.

Run [stage-packages.sh](https://github.com/music-comp/discrete-maths/blob/planning/project01-extract-general-maths/arc07-full-fixes-pass/slice01-audit-and-repair/artifacts/stage-packages.sh) from a clean directory outside any Cargo configuration. Set DM and MT to the two repositories. Use a complete toolchain and Python with tomllib and tarfile.data_filter. Repeat for 1.91.0. Read status and run.log in the printed directory after each run.

~~~bash
export RUSTUP_TOOLCHAIN=stable
bash stage-packages.sh "$DM" 2f32bf25ec4bca03190626ffd6351d9b56ad703f "$MT" e0481968d9b093d381e169a0305c89e002a05259
# Set cold to the completed evidence directory from the previous command.
STAGE_CACHE_MODE=warm STAGE_CACHE_SEED="$cold/cargo-home" bash stage-packages.sh "$DM" 2f32bf25ec4bca03190626ffd6351d9b56ad703f "$MT" e0481968d9b093d381e169a0305c89e002a05259
~~~

### DM-04 and MT-03

Ordinary make package-check without an override still reports that music-comp-discrete-maths is absent from the registry. The following checks cover a disposable workspace with an extra provider member and a versioned path on the normal dependency. The original three packaged lock edges match the actual archive checksums before patching. I verified the extracted Rust files against Git, checked both metadata graphs and compared the CLI with the source build. Cold and warm archives were byte-identical within each toolchain. These are staged archive digests only.

| Staged package | Rust files | Stable SHA-256 | 1.91.0 SHA-256 |
|---|---:|---|---|
| music-comp-discrete-maths-0.1.0 | 13 | 3bfdabfcd70220325b0b1b412a8e3df3fa60f36afb8b423d3959bf873d44b472 | 81b37056937737276cec60b839862e011bade07861b0a528c6f9389137aaa8cb |
| music-comp-mt-0.7.3 | 157 | 26abae5e22badef3e9b292f523cb9105a44daea280b62102f75a61442dc740c0 | 990e0777d720ba200467559ca3a3568ad32594053ff7d0019633275210d0ecec |
| music-comp-mt-cli-0.7.3 | 4 | ecd71d3935326af9d2a048af08934aac17cc4901cb48bf280c78e72701255f7e | 96c00ed8056aeac3dc5a6cdcf0ae77ec940f6c9dc0103127baabc81b89b3935e |

### DM-03 · One line of coverage

Stable integrated coverage was 8,587 / 8,929 (96.17%). A matched nonincremental run with debug info disabled gave 8,587 / 8,930 (96.16%). Both passed 90%. Arc05 and Arc06 retain their original results. The same source had one optional, unexecuted coverage region in the consumer for i < j in Graph::edges at graph.rs line 147, columns 37, 38, 41 and 42.

I held source, compiler, target, workspace, features and integration test fixed. [The four-build probe](https://github.com/music-comp/discrete-maths/blob/planning/project01-extract-general-maths/arc07-full-fixes-pass/slice01-audit-and-repair/artifacts/coverage-objects.sh) runs inside a clean mt-rs export with the provider patch. With either zero or full debug information, every provider archive mapped 244 graph lines. Nonincremental builds packed the provider into 16 objects and both linked tests retained 244 lines. Incremental builds produced 142 objects and both linked tests retained 243. This difference is already present with an empty profile, between archive and linked binary. Compare like builds by setting CARGO_INCREMENTAL=0 and CARGO_PROFILE_TEST_DEBUG=0 before make coverage-check.

[Profile inspection](https://github.com/music-comp/discrete-maths/blob/planning/project01-extract-general-maths/arc07-full-fixes-pass/slice01-audit-and-repair/artifacts/coverage.py) takes the llvm-cov-target directory containing mt.profdata. Reversing the nine executable inputs left the result unchanged. The hash diagnostics in the affected exports concern dependency code in memchr, outside graph.rs. I used single-threaded dump output after an initial parallel diagnostic export aborted. The standalone provider exercises the predicate directly.

### Musical evidence

Run [replay.sh](artifacts/replay.sh) with the provider and adopter repository paths. It exports 0.7.3 (2439924a2d72de38eea56ecb2ddf2ac9eab7b3ef), the immediate pair and the candidates. An initial scratch run omitted events.py. The complete bundle passed, including the event reader.

- Every rendition agreed on 228 vertices, 600 edges, 51,984 ordered pairs, 2,101,092 ordered shortest paths, scores and missing endpoints. Graph digest a2e78b85fc5e88ed4774904b3892cf248dc2ae55903cf0ec6dbeb8a24c9c464b. Wire digest c6220afabf58761f97c6f3c96365c831781d66622c2ba7cb0eded277b4978ca6.
- 4,369 assignments, 26,244 physical pairs, 108 melody cases and 228 selected paths agreed. Music digest e05e4109e6345d07bc0068436eff1f54e5860541073c58af726d790f15b01710. Independent enumeration checked 384 candidate lists, 4,389,760 complete musical paths and 4,900 MIDI pairs with every permutation.
- Both geodesic choices, the nine-chord return and two 77-position harmonisations matched. The last three MIDI files also agreed with the pitches and timing in their printed performances. [Hear the nine chords](artifacts/return.mid).
- All 10,668,000 ascending MIDI quartets agreed with the reference including 3,494,016 complete bidirectional cycles. The intervening follow-up changed only Markdown. Source and extracted clients matched the saved controls over 162,663 observation rows, plus 104 CLI lines, 64 dyad lines and 7,018 graph CLI lines. The distance matrix, ridge, geodesic and farthest examples matched, allowing reordering in farthest.
- Four Returns matched all 49 walk rows, the archived MIDI SHA-256 31f20d3ab1f8525f29563d17e6a9db0058760fc38a83de847cec54cec93697a0 and all 52 note attacks (13 per voice). The source and extracted clients both passed. These checks preserve content and leave harmonic interpretation open.


## CC · Intake

### CC intake
Exact private archives: provider 62ab685055a23771f5e443b04b2fdffa5b18e513 and adopter 201904aa3839ca167e4ec9439985611cf7d9b29a. Verified release worktree roots and HEADs, inherited 20c9f2ad846eb3126106c44b4f8b80bb6873fed3, main 2439924a2d72de38eea56ecb2ddf2ac9eab7b3ef. Active stable 1.95.0 and installed 1.91.0. All changes confined to private exports. No live mutations or publication.

#### Provider walk
S01 reconcile historical/current mathematical owners and petgraph operations, past fixes and outstanding scope. S02 independently test arithmetic, degenerate inputs, order/ties and retained examples; regress before repair. S03 inspect checkout runtime and reproducibility, isolated cache and coverage accounting with Sophie. S04 check package contents and external clients, preserve registry boundary. S05 compare assembled pair, historical and immediate baselines and report remaining gates.

#### Adopter walk
S01 map inherited and present musical owners, CLI, examples, tests and documentation. S02 verify all local guide targets and semantics, separate normal/prime form and preserve the three-way ridge tie and deliberately false diagnostic. S03 pin final provider in CI and development instructions, isolate Cargo configuration/cache, preserve normal dependency and lock. S04 compare public API, CLI, wire, graphs, ranked paths, dyads and register/music fixtures. S05 report paired checks and remaining hosted/registry gates separately.

Observed checkout@v4 in provider CI, adopter CI and nested composite; nested pin matches provider baseline. Guide 07 conflates normal_form/prime_form at transpose line 57. Guide 12 invokes nonexistent 1.100.1 as example for minimum compiler. Development guide links registry/git caches into mutable Cargo home. Source and tests still require full inspection. Sophie owns Git integration and historical register; CDC independently reproduces.

## CC · Implementation and proposed evidence

### CC proposed close
No project acceptance. Sophie owns integration and historical register; CDC and Sophie independently reproduce the final committed pair. All source changes are in the supplied patches. No provider Rust change was required by the inspected cases.

#### Findings and dispositions
| Owner | Impact and reproducer | Expected, repair and retest |
|---|---|---|
| Provider | CI checkout v4 selects deprecated Node runtime; inspect workflow action metadata. | Checkout v6, unchanged triggers, permissions and package jobs. YAML parsed; fresh patch applied. |
| Adopter | Same checkout warning in workflow and composite, plus main-only Codecov v4 runtime. Inspect uses and action metadata. | Checkout v6 and Codecov v6 preserve conditions, token and file settings. YAML and composite bash syntax pass. No hosted upload or CI run claimed. |
| Adopter | Guide 07 normal/prime link pointed to transpose at set_class/mod.rs:57. Guide 06 left the max inversion tie implicit. | Separate links to normal_form:69 and prime_form:74. Q676/Q686/Q688 tie at two; retain false uniqueness diagnostic. 12 named target checks and all local Markdown paths pass. |
| Adopter | Named guide links sometimes landed on surrounding code, including factory, filtering and verification references. | Point to actual declarations in Guides 06/07. See check-symbols.py and list-anchors.py. The former checks selected named declarations, the latter inventories all line anchors for inspection. |
| Adopter | Development guide linked mutable shared registry/git caches, risking concurrent unpack failures. Source builds and maintenance external client lacked a scoped provider patch. | Fresh Cargo home/config/target, explicit pinned provider and 1.91 preflight. README, CLAUDE and maintenance route to setup. External client has its own patch and home. Guide 12 client ran on 1.91 with an isolated preseeded cache. Wrong-toolchain preflight initially failed on missing rustfmt in default rustup home; retry used the separate preinstalled toolchain. |
| Adopter | CLI note_name_to_pc duplicated pitch arithmetic. Existing results were correct; duplication could drift. | Preserve exact lexer and use Pitch::new(...).as_u8(). Added exhaustive natural/single ASCII and Unicode accidental and rejected-token witness before refactoring. Baseline 1 passed, after 7 CLI tests passed on each compiler. |
| Adopter | README set-class fragment lacked main and unused results/imports prevented warning-denied external examples. | Make standalone and assert transposition/inversion plus the other demonstrated results. Sophie reports amended examples compiled and ran. |

#### Provider proposed rows
| ID | Proposed disposition and evidence |
|---|---|
| S01 | Reviewed provider cyclic, sequence, finite, traversal, graph and optimisation modules and their tests. Provider operations own the general laws; musical policy stays in adopter. Graph uses petgraph CSR, BFS, Dijkstra, DAG and shortest paths, with checked counting/Brandes composition. Historical reconciliation remains with Sophie. |
| S02 | No new provider runtime defect established. Existing independent arithmetic, boundary, ordering, count and tie tests retained. Focused source checks and compilation pass. Full matrices and paired comparisons remain independent gates. |
| S03 | Checkout v6 and isolated Cargo procedure proposed. Both compilers passed fmt, all-target/all-feature Clippy with warnings denied and rustdoc with warnings denied. Cold/warm and coverage attribution remain Sophie's evidence. |
| S04 | Provider manifest, README, LICENSE, NOTICE and package route inspected. Fresh package and external-client acceptance remains with Sophie and CDC. Registry release remains unverified. |
| S05 | Provider patch applies to exact fresh archive; paired locked metadata resolves to private provider. Independent full pair and release gates remain open. |
| A01 | Proposed review of S01; historical register pending. |
| A02 | Proposed review of S02; full independent witnesses pending. |
| A03 | Proposed review of S03; coverage/cold-warm evidence pending. |
| A04 | Proposed review of S04; archive and external-client evidence pending. |
| A05 | Proposed review of S05; assembled verification pending. |

#### Adopter proposed rows
| ID | Proposed disposition and evidence |
|---|---|
| S01 | Inspected source map, CLI parsing, selected musical adapters and guide targets. CLI pitch arithmetic consolidated. Historical operation map remains with Sophie. |
| S02 | Guide 06/07 corrections and guide 12 setup/client correction; selected symbol assertions and local link scan pass. Ridge hypothesis stays false. |
| S03 | Provider pin 2f32bf25ec4bca03190626ffd6351d9b56ad703f in action and development guide; ordinary 0.1.0 manifest and development lock unchanged. Locked metadata selects private provider. YAML and shell syntax pass. Both compilers pass fmt, denied Clippy and denied rustdoc. |
| S04 | CLI vocabulary 7 tests per compiler; no wire or public signatures changed. Independent API, graph, path, dyad, MIDI, package and 0.7.3 comparison pending. |
| S05 | Fresh patch application passed. Full assembled tests and hosted outcomes remain for independent verification. |
| A01 | Proposed review of S01; historical map pending. |
| A02 | Proposed review of S02; named links and failure hypothesis checked. |
| A03 | Proposed review of S03; package matrix pending. |
| A04 | Proposed review of S04; compatibility replay pending. |
| A05 | Proposed review of S05; independent assembly pending. |

#### Backlog proposals
| ID | Disposition |
|---|---|
| DM-01 | Reviewed provider production and caller adapters; historical reconciliation and independent review pending. |
| DM-02 | Private Cargo cache/config instructions supplied; cold/warm and coverage investigation owned by Sophie. |
| DM-03 | No new measurement asserted; original graph attribution must be reproduced independently. |
| DM-04 | Registry distribution awaits separate release decision. |
| DM-05 | Historical timing remains outside current scope. |
| MT-01 | Corrected separate normal/prime targets and retained physical-distance link; 12 symbol targets checked. |
| MT-02 | Clarified three-way tie at two; deliberately false uniqueness diagnostic retained. |
| MT-03 | Source pin and setup corrected. Unpatched registry package verification awaits publication decision. |
| MT-04 | CLI duplicate arithmetic removed with exhaustive lexical regression. Full compatibility and musical replay pending. |
| MT-05 | Historical timing scope unchanged. |

#### Evidence
provider.patch SHA256 a36d4bda5f7f89db9e5c7b344fd0261a51a4ec161aef39884579400ae51b269f
mt.patch SHA256 cdba2e0782bb6066a82ef8640ae8fa49a625534504bb417f82cdc19471f18a20
Fresh archive apply records are provider-apply.txt and mt-apply.txt. CLI before/after logs, fmt/Clippy/doc logs, workflow-yaml.txt, symbol-check.txt, link-check.txt, metadata.json and guide12-client.log are retained here. The focused commands use offline private cached dependencies, with cargo-home/config.toml selecting the provider export. Guide 12 test uses the pinned provider checkout and an isolated preseeded cache. The first MSRV fmt attempt lacked the component in the default rustup home; the isolated preinstalled toolchain supplied it on retry. No hosted CI, publication, registry availability or full independent acceptance is claimed.

#### Independent review feedback
The complete line-anchor inventory is anchors-final.txt. CDC identified remaining broad or imprecise targets in Guide 06 (physical reversal checker and scientific root), Guide 07 (template library and parent query), and Guide 10 (wide/enharmonic inline regression). Sophie has been notified with exact declaration lines for a separate documentation correction. The README build example also needs an explicit release/0.8.x clone and an instruction to configure the provider inside the setup subshell. These are not included in the digests above.

Negative setup guards were exercised with the actual 2f32bf25 provider against the wrong 62ab685 pin and a synthetic existing .cargo/config.toml. Both were rejected. The separate preinstalled 1.91 toolchain passed fmt and Clippy component preflight.

#### Final integrated retest
Provider 2f32bf25ec4bca03190626ffd6351d9b56ad703f and adopter e0481968d9b093d381e169a0305c89e002a05259. The intermediate adopter 98aeec4c0729dc11f5bea85b951115e65875eef0 was followed by a documentation-only commit addressing the independent review. Final archive link scan passed with zero broken paths. check-symbols-final.py checked 67 line links, including 41 distinct named declaration labels, and checked the remaining file/example/test references by their source context in final-guide-targets.txt. Some broad links remain file-level entry points. The original check-symbols.py initially failed because the tuple-reversal label was renamed; the updated checker passes. Exact final archive CLI tests passed on stable and 1.91.0 in final-cli-stable.log and final-cli-msrv.log. Existing fmt, denied Clippy and rustdoc results apply to unchanged Rust source. Full independent gates remain with Sophie and CDC.

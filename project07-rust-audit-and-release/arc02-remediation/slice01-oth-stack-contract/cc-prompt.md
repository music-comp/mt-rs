# P07-A02-S01 initial CC assignment — explicit OTH stack contract

Status: ready for root snapshot/dispatch, not yet issued. Root approved the concrete design after whole diagnosis acceptance at planning ceb9a76. CDC author: OpenAI GPT6.1 Sol High. Assigned CC: Operator-selected OpenAI GPT6 Luna High, Autonomous Mode. Independent reviewer: CDC, a different context from the implementer. Root coordinates transport, source/index/commits and authorized external actions. No model substitution, extra permission or budget gate is introduced.

Implement the concrete set/stack/physical-voicing contract in oth-contract-design.md. A caller must obtain C–G–D–A order directly, without treating sorted C,D,G,A as a fifth stack or interpreting descending MIDI fifths as upward fourths. Produce a reviewable source candidate, not a release. This first increment addresses RUST-001 and the new validated PcStack part of003; existing finite bounds/metadata serde, centrality and other findings remain explicitly assigned to later increments.

## Source and ownership

Source: /Users/oubiwann/lab/music-comp/mt-rs/.worktrees/release-0.7.x, release/0.7.x at30e9aaf14a8663bb00b085672ca579e27daad944, initially clean. Code equals retained12dc43f except accepted planning cleanup. Root must confirm complete diagnosis acceptance, reviewed design and explicit transfer of .7target ownership from CDC to you in the dispatch message. Recheck branch/HEAD/status before editing; unexpected source drift goes to CDC/root. Do not reset, stage, commit, merge, tag, push or publish. Preserve unrelated worktrees/branches and original ignored main-checkout lock.

Permitted edits: crates/mt/src/quintal and quartal, their corresponding tests/module wiring, crates/mt/src/lib.rs documentation if necessary, README.md active API/migration examples. Do not modify manifests/dependencies/versions/CI/Make, other musical algorithms, archives, external MCP/Lykn repositories or historical references. Any required caller outside this surface needs the concrete source evidence returned to CDC/root before affected edits. No new permanent validator framework or dependency.

Planning home: /Users/oubiwann/lab/music-comp/mt-rs/.worktrees/planning/project07-rust-audit-and-release/arc02-remediation/slice01-oth-stack-contract. You may append intake/execution/results to closing-report.md, add useful raw logs under artifacts/, and update ledger evidence as proposed-done; do not claim independent acceptance. Keep this prompt unchanged after issue; corrections use preserved numbered iterations.

## Required reading and preflight

S means the exact installed root /Users/oubiwann/Library/Application Support/ChatGPT-Profiles/personal/codex-home/skills. P means /Users/oubiwann/lab/music-comp/mt-rs/.worktrees/planning/project07-rust-audit-and-release. Expand these absolute roots in tool calls.

Read in this order before dependent edits; use bounded contiguous reads and recover every truncation. Another context's reading, a summary, hash, grep result or exit0 does not establish full text loading. Record actual source/revision/loaded extents and any gap in closing-report.md under Intake. Required-data results are a separate query coverage claim. Write a concise source-cited contract readback explaining set versus ordered stack versus physical direction, exact schema/errors, two quartal policies, allowed breaks/exclusions and acceptance ownership. Reconcile contradictions before affected work, then proceed under existing authority without asking for an additional approval.

| Material | Scope | Purpose |
| --- | --- | --- |
| This prompt, slice-plan.md, ledger.md, oth-contract-design.md | Required-full | Current assignment and exact API/schema/oracles |
| P/project-plan.md | Required-section: Definition of done and boundaries; Binding Open Tone Harmony acceptance; Workflow, authority and ownership | Binding scope/models/final gates |
| P/arc02-remediation/arc-plan.md and ledger.md | Required-full | Current versus future repairs and ownership |
| P/arc01-diagnosis/slice01-oth-representation/artifacts/2026.12.08-audit-results-rust.md | Required-section: RUST-001/002/003; Things inspected without additional findings and Coherence sections | Defects and preservation/known future work |
| S/collaboration-framework/SKILL.md; S/project-management/guides/README.md; S/project-management/SKILL.md | Required-full | Selected workflow and planning routes |
| S/engineering-methods/guides/01-engineering-methodology.md | Required-section: complete lines1–153 (introduction, SDLC, roles and Two-Contributor Workflow); Autonomous Mode (complete through before Workflow Selection and Transitions); Workflow Selection and Transitions; Codex Interpretation and Authority | Actual role/model/independent gates |
| S/project-management/guides/02-canonical-planning-worktree.md, 04-closing-slices.md, 06-confirmation-protocol.md | Required-full | Artifact homes, preserved prompts, row closure and existing authorization |
| S/work-verification/SKILL.md and guides/01-ledger-discipline.md,02-evidence-strength.md,03-row-closure.md,04-silent-drop-checks.md | Required-full | Evidence strengths/rows |
| S/work-verification/guides/05-independent-verification.md | Required-section: Separation Rule; Autonomous Mode reviewer attribution; Assigned Reviewer Slice Verification | Proposed-done versus independent acceptance |
| S/rust-guidelines/SKILL.md | Required-full | Current2.0.0authority; repository symlink is complementary |
| S/rust-guidelines/guides/11-anti-patterns.md | Required-full, first domain chapter after entrypoint | Rust skill mandatory safety-net reading; apply actual synchronous API/serde boundaries here |
| S/rust-guidelines/guides/05-type-design.md | Required-section TD-03,TD-05,TD-12,TD-14 | Semantic/private small value types/common traits |
| S/rust-guidelines/guides/02-api-design.md | Required-section API-18,20,24,27,39 | Optional serde, inherent public accessors/examples/boundary validation |
| S/rust-guidelines/guides/03-error-handling.md | Required-section EH-01,02,03,04,10,14,19 | Recoverable concrete errors and constructor/panic contracts |
| S/testing/SKILL.md and guides/01-testing-discipline.md,03-validation-gates.md | Required-full | Behavioral oracles/native gates/proportionate proof |
| Source README.md/CLAUDE.md; crates/mt/src/quintal/{types,display,constructors,duality,error,mod}.rs; crates/mt/src/quartal/{types,display,constructors,conversion,duality,voicing,error,mod}.rs | Required-full | Pinned actual implementation and consumer semantics |
| Complete corresponding quintal/quartal test files affected by the API/selection change | Required-full after query | Preserve legitimate behavior, replace wrong semantics |
| Source caller population | Required-data: rg all exact old reading/conversion/interval-alias names, legal_quintal_stacking and renderer/root callsites across crates/README; inspect every hit and full affected function/test bodies | No missed callers or implicit policy selection |
| If new binding local instructions/dependencies appear | Conditional: load complete applicable text before affected edits | No silent conflicting authority |
| Historical project05/06 originals and old audit probe source/logs | Reference-only | Evidence, not current instructions or candidate acceptance |

CDC has already read every current Rust guide and all source, applied the design sections and independent oracles. Your relevant chapter loading supplements that design work; it does not delegate unresolved architecture. Bound shared reads as specified, retain governing requirements and leave implementation/recovery headroom. Required-section S/engineering-methods/guides/07-implementation-prompt-authoring.md: Required reading and CC intake (complete subsection), governing execution intake. Missing required material blocks dependent edits; report the exact route rather than silently sampling.

## Implementation spine and applied decisions

The design's Public API and validation, Selection/compatibility/integration and Discriminating proof sections are binding after root review. CDC applied TD-03/05, API-18/20/24/27/39 and EH-01/03/04/10/14/19 to reproduced source failures; the design gives their strength/rationale. Prefer correct construction and public intermediate traversal over scraping strings. Private helpers/layout and test factoring are local discretion; observable API/schema/errors/selection/removal/direction are not.

1. In new quintal/stack.rs implement StackKind/PcStack/StackError, shared validation/selector, constructors/accessors/dual and validated optional serde. Derive intervals, never store contradictory copies. Prove the asymmetric Croot[6,7,8]case through new/from_intervals, dual, set projection and JSON before generalizing to all sets. This is part of the authorized implementation, not a separate investigation/pilot.
2. In quintal/types.rs expose the specified canonical stack/accessor and physical-voicing APIs. Delegate existing interval_structure/private legal_quintal_stacking to one stack selection path. Reuse the existing four-element permutation domain, eliminating duplicate display selectors rather than adding a generic framework. Keep generic VoicedChord distinct from root-stack legality; existing storage/bounds defects remain later02.
3. In both display.rs use the matching accessor: independent quartal rendering retains its current policy, reverse-selected-quintal remains separate. In root constructors delegate to matching policy without changing MIDIblock semantics. Preserve nonstackable sorted fallback and all existing canonical render strings.
4. In quartal types/conversion/duality/mod and quintal duality/mod implement explicit physical/cycle wrapper replacements, remove precisely the design's listed ambiguous names, and migrate every actual source/test/doc caller. Keep legitimate modular complement/reversal helpers and orbit/fiber verification. Correct misleading physical-fourths prose. Do not blanket-replace string prefixes (quintal_to_quartal_structure and QuartalOrbit::to_quintal remain different, retained operations).
5. Add public integration/serde/oracle regressions in existing test trees, wire any new test module through tests/tests.rs, and update active rustdoc/README side-by-side/migration examples. No external edits or archived-reference rewrite. Preserve correct graph/normal example/harmonization behavior.

Recommended selector pseudocode (not compiled code): validate/canonicalize the input set through current PcChord::new; iterate24lex-ordered permutations; construct PcStack(kind,ordered); choose the first valid. New PcStack stores supplied order and never sorts it. quartal_stack_from_quintal returns canonical quintal dual, not independently selected quartal. Error before object creation; no partial mutation/resource lifecycle. All semantic arithmetic widens before reduction.

## Real tests and native gates

| Rows | Setup/action | Exact oracle/old failure rejected |
| --- | --- | --- |
| S02/S05 | Actual public perfect/altered constructors, independent495-set/permutation enumeration |228legal; tuples/domains/projected set match independent lex policy;13quartal-policy differences; dual involution; nonstackable None/fallback |
| S03 | Actual serde_json valid/invalid ingestion with serde feature | Exact kind/ordered-PC schema, order retained; invalid kind/length/PC/duplicate/steps/unknown fields rejected; no unchecked private derive |
| S04 | Native fourth constructor, generic voice descending helpers, nonroot quartal inversion | Native[4,5,6]physical gaps unchanged; MIDI signed reverse[-8,-7,-6]distinct from modular[4,5,6]; nonroot wrapper remains legal carrier despite non-fourth gaps |
| S06 | Real public doctest/caller migration and renderer/accessor relationship | Sorted pcs never presented as stack order; each renderer follows named policy; no APIalias with conflicting old meaning |
| S07 | Existing graph/source integration/feature suites and native commands |228sets/600edges, safe-register harmonization, current correct normal examples retained; no unselected/ignored-test pass |

From source worktree, with root-transferred .7target, serialize source mutation and Cargo commands:

- cargo fmt --all, then make lint (existing default/all-feature Clippy with warnings denied);
- focused affected integration tests, then cargo test --workspace --all-features --offline;
- isolated library matrix: cargo test -p music-comp-mt --no-default-features --offline, then the same with --features midi, --features serde, --all-features;
- make docs (warnings denied), including actual changed rustdoc examples;
- cargo llvm-cov --workspace --all-features --fail-under-lines 90 (native existing floor, direct command avoids known RUST-013 false-green Make wrapper; option verified from installed help).

Record exact commands/exits/selected counts and meaningful assertions, including failed attempts. No zero-test or exit0-only diagnosis harness counts as acceptance. Baseline native suites/lint/docs and isolated matrix pass; real audit probes demonstrate other open bugs outside this slice. Do not fix or suppress them opportunistically, change valid graph expectations, weaken assertions or mark tests ignored. Current centralized report's historical probe binaries may use removed0.6APIs; preserve those source/logs at their pinned revision, rather than altering baseline evidence or treating them as current product tests. Candidate tests use the new API.

Source manifests/lock remain untouched. Existing cached offline resolution is available; if a needed check fails due actual missing substrate, report exact failure/root owner and continue unrelated authorized work. Do not manufacture success or add an approval flow. Checks needing external mutation remain root-owned.

## Stop conditions and return

Stop affected edits for unexpected source state, contradiction in the reviewed design, required unread/missing normative input, or necessary public API/schema/error/removal/acceptance deviation. Give CDC/root the concrete conflict and proposed narrow resolution; do not silently redesign or shrink scope. User authority covers this implementation after root entry handoff, not external source work or publication. Five actual refinement iterations remain the framework maximum, not reset by context/model changes.

Return a self-reviewed candidate with closing-report.md: exact assignment/source/dirty state; actual intake extents and contract readback; changed paths; perS01–S08 evidence and known future finding boundaries; exact commands/results/coverage; deviations, failed/unrun checks and residual risk. Use artifacts/ only for concrete useful raw evidence, not duplicate source snapshots or ceremonial reports. Update ledger evidence as proposed-done; independent reviewer CDC supplies cdc-verification.md and the closing retrospective after review. Root stages/commits only accepted source. Leave any unsupported claim open.

Author readiness: source/callers inspected against30e9aaf; concrete design resolves object/direction/schema/errors/order/removals; relevant actual Rust/testing guides applied; recipe fits existing modules/features/tests; adversarial expected cases reject current conflation; shared reading categories are bounded and local paths resolve. Root approved the concrete design; this ready initial packet still awaits root snapshot/dispatch. At dispatch record the actual planning commit/working-state identity, current prompt path and source/target ownership in slice-plan.md; no immutable issued prompt is rewritten later.

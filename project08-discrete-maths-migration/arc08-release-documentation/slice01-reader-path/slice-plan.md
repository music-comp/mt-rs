# Project08 · Arc08 · Slice01 · A first reader path

[Arc plan](../arc-plan.md) · [Ledger](ledger.md) · [Backlog MT-07](../../backlog.md#mt-07-readme-and-introductory-how-to)

Status: locally accepted. Deliver a concise, accurate README and progressive introductory how-to for a Rust newcomer using `music-comp-mt`, with distinct library and CLI paths and one home for each lesson. The reviewable candidate is distinct from Sophie’s integrated release and from published crates.

## Authority and ownership

Duncan authorised paired README/how-to work in Autonomous Mode. Sophie coordinates the pair, writes preserved CC prompts, integrates source, owns Git planning commits, cross-repository checks, packaging and the long replay suite. Sol is CDC slice designer/overseer and independent slice reviewer; Luna (`luna_docs_mt`, GPT-6 High) implements. Sol writes only this slice’s `slice-plan.md`, `ledger.md`, `cdc-verification.md` and `cdc-retrospective.md`; no source edits, Git writes, remote actions or delegation. Corrections pass through Sophie for preserved prompt issuance. Sophie owns source `docs/skills/**` and `docs/discrete-maths-development.md`; Luna owns other assigned source. Independent verification uses `cdc-verification.md`; the later fresh composition reviewer remains a separate gate. No publication authority is implied. At intake, hosted macOS CI was pending, with the local start separately authorised by Duncan; the v1.1 note records the later Linux-only direction.

Baseline: `/Users/oubiwann/lab/music-comp/mt-rs`, release/0.9.x at `0ff677b`; paired provider `/Users/oubiwann/lab/music-comp/discrete-maths/.worktrees/release-0.2.x` at `39fe0a5`. Source status was clean at initial inspection. Both mt manifests still declare 0.8.0 and the provider dependency is `music-comp-discrete-maths = "0.2.0"`; the branch name alone must not be used as proof of manifest version or registry availability. Revalidate source state before review.

## Delivery and implementation shape

1. **S1 — Claims.** Read prose, comments, rustdoc, example and called implementation together. Check note spelling, octave/MIDI conventions, physical harmonics, tuning/A4 assumptions, feature defaults, CLI flags/output, supported Rust, manifest versions and exact provider identity. Correct errors where they originate; confirmed implementation repairs need Rust regressions and affected checks. Preserve original fork credit. State source/staged/published differences explicitly; do not promise an unpublished API through the old 0.8 dependency recipe.
2. **S2 — Lesson dispositions.** Account for every original README fenced example and substantive worked lesson by heading/learning goal, including compile-fail examples, CLI snippets, and multiple snippets under a heading. Compare against every `crates/mt/examples/` target, especially `periodic_harmonics`, `pure_fifths`, `borrowed_step` and data/support modules. Record newcomer result, duplication assessment, keep/move/link/remove decision, destination and teaching reason. An example’s distinct lesson gets a direct link plus complete command and features instead of another inline copy. Useful distinct material stays reachable in examples, guide or rustdoc.
3. **S3 — Small README.** State audience, dependency and smallest working Rust integration; select one or two everyday and distinctive capabilities, then direct links to how-to and complete runnable examples. Move API inventories to rustdoc and longer explanation to its proper home. Separate `music-comp-mt` dependency from installing `music-comp-mt-cli` and running `mt`. Preserve essential compatibility/licence/fork credit and existing badge/image intent; package views must remain coherent for both crates.
4. **S4 — Progressive how-to.** Ask one concrete question in a fresh Cargo project. Give complete prerequisites, files, commands, expected results and interpretation before adding one idea at a time. A2’s seventh partial at A4=440 Hz is a suitable path: establish the frequency and nearest 12-EDO G5, explain the roughly −31-cent result and invite a prediction after changing the partial. Use a likely pitfall and deeper links. Check this against the existing examples so the guide teaches a reader’s task rather than copying their lesson. Explain approximate frequency/cents and nearest-note ties without implying universal tuning judgments.
5. **S5 — Reader and delivery checks.** Execute every retained Rust snippet, command and linked example with stated features on Rust 1.91.0 and stable. Follow README/how-to externally in separate scratch projects. Check output, target existence, GitHub/local/package paths and anchors, field-manual links, both package previews, installed CLI behaviour and exact provider identity. A staged provider patch may establish local source/package behaviour; ordinary published no-override installation remains an explicit pre-release gate. Sophie owns full package acceptance and field-manual edits; Sol independently inspects reader/package reachability and records what was reproduced.

## Verification and exit

The S1–S5 ledger is the acceptance contract. CC supplies per-row evidence, old-lesson map, exact candidate revision and any unresolved issue. Sol independently reads the diff and map, uses fresh scratch/target directories outside source ancestry, reproduces the README integration and tutorial on both compilers, runs retained commands/examples (excluding Sophie’s long replay suite), checks expected output and link/anchor/package reachability, and records observed scope and limitations. Include CLI parser/installed command checks and exact dependencies; do not infer installed behaviour from library tests. Custom validation code is Rust only. Use standard Cargo, Git, rustup and rg directly; keep targets/caches private and do not change shared Cargo configuration.

Use existing canonical close/report evidence first. Supporting evidence needed for the lesson map or reproducibility belongs in this slice’s `artifacts/`; avoid redundant snapshots and routine command exports. Sol’s scratch is disposable; material independent observations go in `cdc-verification.md`. Retrospective follows review in `cdc-retrospective.md`, without pre-filling a successful verdict. All rows require independent disposition, with publication/platform gates visibly retained. Sophie owns arc bubble-up and integration.

## Assignment history

Current assignment: `arc08-release-documentation/slice01-reader-path/cc-prompt.md`.

| Date | Prompt | Predecessor | Reason | Status |
|---|---|---|---|---|
| 2026-12-29 | `arc08-release-documentation/slice01-reader-path/cc-prompt.md` | none | Implement MT-07 reader path | accepted locally |

## Version history

- v1.0 · 2026-12-29 · Sol authored S1–S5 design and independent review contract; reflects source inspection, backlog and Sophie’s ownership instructions.

- v1.1 · 2026-12-29 · Sol completed local independent slice acceptance and retrospective. Duncan’s later Linux-only CI direction supersedes the earlier pending macOS intent. Sophie reported both release runs green; mt-rs Linux-only run: https://github.com/music-comp/mt-rs/actions/runs/52580432118. Sol did not independently rerun hosted CI. Public new-document links remain pending delivery; registry handoff and fresh composition remain separate gates.

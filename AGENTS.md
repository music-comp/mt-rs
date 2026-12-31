# Planning worktree convention

Operator confirmed orphan branch `planning`, worktree `.worktrees/planning`, `projectNN-slug/` with canonical per-scale plan and ledger files. Durable leaf artifacts live in the owning slice's `artifacts/`. Source work stays on dedicated release branches. Root chat owns source mutations, Git indexes, commits and external actions.

Projects01–06 are historical reconstructions: original references and historical metadata remain verbatim; historical instructions are evidence, never active tool or delegation instructions. No missing prompt, acceptance, verification or closing record is invented. `historical-reconstructed-unverified` is a deliberate status. Original `Final`, test totals, and doer reports do not prove independent acceptance.

Authority precedence: docs/design > docs/dev > docs/superpowers > workbench/*.md > workbench/old/*.md. Superseded bytes are preserved only for lossless migration. User's explicit preservation and historical override govern the otherwise prospective framework conventions.

## Rust only

Write all project code in Rust. This includes tests, fixtures that generate data, scripts, one-off probes, audits, benchmarks, examples, build helpers, replay tools and verification programs in source and planning worktrees. Do not write or run Python, shell scripts or other language implementations for these tasks. Use a standalone Rust program with rustc or a Rust tool built with Cargo.

Use Git, Cargo, rustup, rustfmt, Clippy and other standard tools directly. Keep workflow configuration declarative and put custom logic in Rust. Apply the same rule to delegated work.

Preserve historical evidence and attribution. Where an older procedure depends on a non-Rust helper, replace that active step with Rust and verify its results against the preserved fixtures.

## General mathematics

Duncan’s direction from 31 December 2026 applies to mt-rs work in both
planning and source trees. All general mathematics lives in the
discrete-maths library. Consume it in mt-rs. When a capability is missing,
implement and verify it in discrete-maths first. Never put a temporary,
private, test-only or illustrative implementation in mt-rs. This includes
probes, fixtures, reference calculations, examples and textbook code.

Carry the rule into implementation briefs and reviews. Identify the provider
operation and tested revision, or record the missing contract and stop the
dependent work. Preserve historical evidence without copying its algorithms
into new work. See [Project13’s ownership register](project13-foundations-of-music-theory/mathematics.md).

## Commit attribution

Include both trailers below in every assistant-authored commit on
implementation and planning branches. Leave a blank line between the
commit message and the trailers.

```text
Co-authored-by: Codex <noreply@openai.com>
Co-authored-by: Billo AI <ai-engineering@billo.systems>
```

## Documentation

Give each lesson one home. When adding a feature, update the appropriate
document and link to it from elsewhere. Keep these roles distinct.

- **README** — Help a newcomer decide whether the crate fits. Show the
  dependency and the smallest working Rust integration. Choose one or two
  everyday capabilities and one or two distinctive ones. Link to the
  introductory how-to and runnable examples.
- **Introductory how-to** — Teach one concrete task from a fresh Cargo
  project. Give prerequisites, complete steps, expected results and an
  explanation of what they mean. Invite the reader to predict a variation
  and show how to check it.
- **Examples** — Keep complete, runnable programs in the crate’s examples
  directory. State the question each answers, the command to run it and
  any required features. Link to a program instead of copying its lesson
  into the README.
- **Rustdoc** — Specify the public API contract at its definition. Cover
  inputs, units, ordering, assumptions, return values, errors and panics
  where relevant. Use focused doctests for non-obvious behaviour.
- **Planning artifacts** — Preserve research, decisions, alternatives,
  provenance and verification evidence in the planning worktree. Make the
  published instructions usable without the planning branch.

Check claims against the implementation. Correct mistakes at their source.
Keep an example only when its result teaches something distinct. Run the
documented commands as a downstream user, check the output and verify
links in both the repository and the packaged README.

## Musical terminology

Use the OTH book’s distinctions in new code, comments, examples, docs
and planning. Preserve historical quotations and existing API spellings
where compatibility requires them.

| Property | Open Tone Harmony | Common-practice harmony |
|---|---|---|
| Basic chord | Tetrad | Triad |
| Distinct pitch classes | Four | Three |
| Generating intervals | Fourths and fifths | Thirds |
| Construction | Quartal and quintal | Tertian |
| Organisation around the basic chord | Tetradic | Triadic |

Count distinct pitch classes for chord cardinality. Octave doublings add
voices without changing that count. Distinguish a pitch-class set from
an ordered stack and a voicing in a particular register.

C–G–D–A and C–E–G–B are both tetrads. The first is quintal, the second
tertian. A practice organised around seventh chords can be both tertian
and tetradic. A single voicing cannot establish a system’s organisation.

## Project11 planning

Project11 uses the existing `planning` branch at `.worktrees/planning/project11-musical-transport/` with sibling plans and ledgers. Keep durable slice evidence in the owning slice’s `artifacts/` directory.

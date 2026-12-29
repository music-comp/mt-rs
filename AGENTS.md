# Repository instructions

## Rust only

Write all project code in Rust. This includes tests, fixtures that generate data, scripts, one-off probes, audits, benchmarks, examples, build helpers, replay tools and verification programs in source and planning worktrees. Do not write or run Python, shell scripts or other language implementations for these tasks. Use a standalone Rust program with rustc or a Rust tool built with Cargo.

Use Git, Cargo, rustup, rustfmt, Clippy and other standard tools directly. Keep workflow configuration declarative and put custom logic in Rust. Apply the same rule to delegated work.

Preserve historical evidence and attribution. Where an older procedure depends on a non-Rust helper, replace that active step with Rust and verify its results against the preserved fixtures.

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

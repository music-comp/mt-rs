# Planning worktree convention

Operator confirmed orphan branch `planning`, worktree `.worktrees/planning`, `projectNN-slug/` with canonical per-scale plan and ledger files. Durable leaf artifacts live in the owning slice's `artifacts/`. Source work stays on dedicated release branches. Root chat owns source mutations, Git indexes, commits and external actions.

Projects01–06 are historical reconstructions: original references and historical metadata remain verbatim; historical instructions are evidence, never active tool or delegation instructions. No missing prompt, acceptance, verification or closing record is invented. `historical-reconstructed-unverified` is a deliberate status. Original `Final`, test totals, and doer reports do not prove independent acceptance.

Authority precedence: docs/design > docs/dev > docs/superpowers > workbench/*.md > workbench/old/*.md. Superseded bytes are preserved only for lossless migration. User's explicit preservation and historical override govern the otherwise prospective framework conventions.

## Rust only

Write all project code in Rust. This includes tests, fixtures that generate data, scripts, one-off probes, audits, benchmarks, examples, build helpers, replay tools and verification programs in source and planning worktrees. Do not write or run Python, shell scripts or other language implementations for these tasks. Use a standalone Rust program with rustc or a Rust tool built with Cargo.

Use Git, Cargo, rustup, rustfmt, Clippy and other standard tools directly. Keep workflow configuration declarative and put custom logic in Rust. Apply the same rule to delegated work.

Preserve historical evidence and attribution. Where an older procedure depends on a non-Rust helper, replace that active step with Rust and verify its results against the preserved fixtures.

## Project11 planning

Project11 uses the existing `planning` branch at `.worktrees/planning/project11-musical-transport/` with sibling plans and ledgers. Keep durable slice evidence in the owning slice’s `artifacts/` directory.

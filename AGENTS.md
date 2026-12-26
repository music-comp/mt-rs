# Repository instructions

## Rust only

Write all project code in Rust. This includes tests, fixtures that generate data, scripts, one-off probes, audits, benchmarks, examples, build helpers, replay tools and verification programs in source and planning worktrees. Do not write or run Python, shell scripts or other language implementations for these tasks. Use a standalone Rust program with rustc or a Rust tool built with Cargo.

Use Git, Cargo, rustup, rustfmt, Clippy and other standard tools directly. Keep workflow configuration declarative and put custom logic in Rust. Apply the same rule to delegated work.

Preserve historical evidence and attribution. Where an older procedure depends on a non-Rust helper, replace that active step with Rust and verify its results against the preserved fixtures.

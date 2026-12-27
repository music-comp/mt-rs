# Hear the register in the numbers

Take a 110 Hz fundamental. Read partials 3, 6 and 12 in the [captured output](series-110.txt). The frequencies double at each step. A player taking each one down to the octave beginning at the fundamental arrives at the same 165 Hz pitch, exactly 3/2 of the fundamental. The series retains all three rows. Try the same calculation with partials 7 and 14. Both land at 192.5 Hz, or 7/4. These are arithmetic relationships in an ideal series.

## Reproduce the comparison

The Rust package runner and lockfile live in the discrete-maths planning tree under `project04-acoustics/arc01-multiples-and-ratios/slice01-multiples-and-ratios/artifacts/`. Follow its README and use the reviewed pins in the [close](../closing-report.md). Run the stable provider first. Reuse that unpacked provider for each consumer toolchain. The following commands use absolute paths for the capitalised names. Run from this directory with `RUSTUP_TOOLCHAIN` explicitly selected and cached dependencies. Use separate fresh output paths for each run.

```text
BUILD/debug/replay MT_OUT consumer MT_WORKTREE DM_OUT/dist/music-comp-discrete-maths-0.1.0 M_ARTIFACTS/m-proof.rs
rustc --edition 2021 feature-replay.rs -o BUILD/feature-replay
BUILD/feature-replay BASELINE_MT_OUT MT_OUT
```

For `BASELINE_MT_OUT`, first run the same runner on the unmodified 0.1.0 and 0.8.0 source commits, with no extra probe. [feature-replay.rs](feature-replay.rs) compares the status, stdout and stderr of eight installed commands and runs the library tests with defaults, no defaults, MIDI only, serde only and both. In `MT_OUT/source`, the stable coverage check is `cargo llvm-cov --workspace --all-features --locked --summary-only --fail-under-lines 90`.

The [series client](m-proof.rs) checks the physical product and exact fraction independently for every row of five maximum-length series, then prints the 16-row example. For [Sol’s independent checks](m-probe.rs) supply that file as the final argument of the consumer command with a new output directory. These programs use public library APIs. No new CLI command is needed to reproduce them.

## Independent feature and recipe checks

The [manifest](Cargo.toml) and lockfile build Sol’s [feature client driver](m-extra.rs) and [development recipe check](m-recipe.rs). Use a separate target directory for the review programs. Give the recipe driver a fresh, absent path and repositories containing the recorded feature branches. Use a fresh consumer run for the feature driver.

```text
cargo build --locked --offline --target-dir REVIEW_BUILD
REVIEW_BUILD/debug/m-recipe RECIPE_OUT DM_REPO MT_REPO e4bae9d9682772cbe9a1b92d96c12d298082ca54
REVIEW_BUILD/debug/m-extra MT_OUT DM_OUT/dist/music-comp-discrete-maths-0.1.0 M_ARTIFACTS/m-probe.rs BASELINE_MT_OUT/installed/bin/mt
```

The coverage results at close used llvm-tools with stable 1.101.0 and cargo-llvm-cov 0.9.4. The installed 0.6.21 missed instrumented code on that compiler. Keep the same coverage tool and scope when comparing the two revisions.

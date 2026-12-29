# Arc08 · Independent verification

On 29 December 2026 Sol [reviewed the final slice](slice01-reader-path/cdc-verification.md). A separate Sol context [tested both libraries together](artifacts/composition-review.md). Sophie independently [checked the extracted packages](artifacts/package-review.md). These checks support [A1–A3](ledger.md) at `3003eda0`.

The independent harmonic comparison at a 110 Hz fundamental matched all seven partials on Rust 1.91.0 and 1.95.0. In particular, the third and seventh harmonics fall on opposite sides of their nearest equal-tempered notes. The two library clients selected one maths package.

The coordinator verified the previous published versions through Cargo and the public sparse index. Direct crates.io page requests returned HTTP 403. Local link and heading checks cover candidate documents. New pages still need public verification after push.

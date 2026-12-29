# MT-07 · Reader documentation

**Verified on GitHub · 29 December 2026 · mt-rs `release/0.9.x` at `3003eda0`.** This closes the documentation pass only. No prior project verdict has changed.

[README](https://github.com/music-comp/mt-rs/blob/release/0.9.x/README.md) · [First project](https://github.com/music-comp/mt-rs/blob/release/0.9.x/docs/getting-started.md) · [Advanced studies](https://github.com/music-comp/mt-rs/blob/release/0.9.x/docs/advanced-studies.md) · [Example decisions](slice01-reader-path/artifacts/example-decisions.md)

The release links above are live. The package previews contain the same README as the public checkout.

The README went from 1,597 lines to 73. A C major triad introduces the library. The guide explains why A2’s seventh partial sits below G5 and tests the sign of the third partial. The [example index](https://github.com/music-comp/mt-rs/blob/release/0.9.x/docs/examples.md) gives each of 15 programs a question and command. Eighteen additional programs, the field manual and staging instructions cover the deeper material.

The [slice proposal](slice01-reader-path/closing-report.md) preceded final teaching edits. The [independent verdict](cdc-verification.md) and [package review](artifacts/package-review.md) cover the final local source pair. No musical behaviour changed. See the [backlog](../backlog.md#mt-07-readme-and-introductory-how-to) for public checks.

The pushed planning baseline is `3cbffd4`. The [Linux CI pass](https://github.com/music-comp/mt-rs/actions/runs/52580432118) covers `f9e22c9f`. No planning workflow applies. The following checks cover the subsequent documentation delivery.

## Public delivery · 29 December 2026

[Linux CI](https://github.com/music-comp/mt-rs/actions/runs/52583583259) passed 4/4 at `3003eda0`. The public HTTPS clone and the GitHub revision embedded in the rendered documentation agreed with the pushed release branch. The planning branch has no push workflow.

Eighteen Markdown pages contained 318 links, including 79 anchors. All 154 distinct destinations and pages resolved. These include the field manual, its topic guides and all linked studies. The check read the README and every Markdown file under docs, resolved relative paths against each source file, and checked rendered headings and source line ranges. Across both repositories there were 171 distinct URLs. The first generic requests to crates.io returned HTTP 403. Requests identifying the checker and accepting HTML returned 200. Registry API responses independently confirmed discrete-maths 0.1.0 and mt-rs 0.8.0.

From fresh GitHub clones, Rust 1.91.0 and 1.95.0 each ran 20 standalone Rust programs, the third-partial variation and all 15 indexed examples. The checks used cached Cargo dependencies. The new README matched the extracted package previews byte for byte on both toolchains. Both isolated CLI installs ran the scale, harmonics and OTH identification commands with the staged maths dependency.

Before release, repeat package, install and application checks using the published maths dependency without a Cargo override. Check registry rendering after publication.

## Explore navigation · 29 December 2026

[Explore](https://github.com/music-comp/mt-rs/blob/release/0.9.x/README.md#explore) now runs from a first project to advanced studies in five link-first bullets. [Linux CI](https://github.com/music-comp/mt-rs/actions/runs/52584597528) passed at `6594ae0e`. Only README.md changed from `3003eda0`. The Rust programs were unchanged.

The final inventory covers 320 links across 18 documents, including 79 anchors. All five links in the list returned HTTP 200. The direct Rust API reference opens the published 0.8.0 documentation. The library and CLI package previews contain the same README. Each CLI lockfile records its own toolchain's library archive checksum. We checked the rendered section and rebuilt the package previews on Rust 1.91.0 and 1.95.0. The packaged READMEs matched the public checkout. Across the two repositories the final set of 174 distinct URLs resolved. Publication checks remain separate.

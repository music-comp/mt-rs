# CDC verification · Reader path

**Local slice acceptance at `3003eda0bf17c265c0f58c0d94f10fe72e0a7a2f`.** Sol independently reviewed Luna’s `c0f59f86` implementation, Sophie’s field-manual/development-recipe updates and final teaching pass on 29 December 2026. All five slice rows are reproduced for the local candidate. This verdict does not establish delivery of unpushed documents, registry publication, hosted CI or the later fresh arc composition gate.

The preserved implementation assignment is `cc-prompt.md`. I authored no source repair or remote mutation. My initial documented Cargo example/install/package-list checks ran from the shared checkout with private targets and nevertheless rewrote Cargo.lock. I reported the mistake to Sophie, left disposition to her and moved all subsequent source-context checks into separate scratch clones. Final shared source status was clean. External README/tutorial checks were always isolated.

## Independent method and observations

Scratch: `/private/tmp/sol-docs-review`; `mt-final` independently clones the reviewed SHA, and `mt-recipe` is a separate pristine recipe clone. Rust 1.91.0 (`f8297e351`) and stable Rust 1.95.0 (`59807616e`) were used with private targets and install prefixes. All custom checks were Rust. Material results are preserved here; scratch programs/logs remain disposable.

### S1 · Claims

Read final README, tutorial, all eighteen advanced studies, example index, development recipe and field-manual targets against source. Both mt manifests remain 0.8.0 during UAT; the README uses the actual public `0ff677bd` source revision plus the root application provider patch to `39fe0a5`, rather than claiming the new API exists in published 0.8. The default feature set is empty and the CLI enables midi/serde. Fork credit remains.

Final interval, spelling/register, pitch-class/set/ordered-stack and exact-ratio versus floating-frequency/cents descriptions agree with the executed assertions. The ridge example’s changed comment correctly limits its independence: it aggregates public library results rather than independently validating their underlying implementations. Its executable code is unchanged. I also ran the added field-manual JSON command `mt harmonics --frequency 110 --reference-pitch 415 --with-midi --max-partial 3 --format json` using the installed stable CLI. Its third row was 330 Hz, F4 at +3.2256 cents under A4=415, with the separate fixed-A440 MIDI projection E4 at +1.9550 cents, reproducing the new explanation. The separately authorised Ubuntu-only workflow change is visible and maintenance prose matches it; I did not claim a hosted CI run.

### S2 · Lesson coverage

A Rust checker loaded the baseline README at `0ff677bd97f293fceab41462f23958ca4fe652f2`, enumerated original opening fences and checked line-number entries in [example-decisions.md](artifacts/example-decisions.md): **50 original fences, zero missing entries**. The transient contributor message saying 44 was a count error, not a missing lesson. Read the destinations, including compile-fail/CLI fences, feature setup, graph/voice-leading/tuning examples and support/data assets. Distinct API lessons have eighteen advanced homes; complete existing programs remain linked with commands.

### S3 · README and installed CLI

Extracted the exact final manifest and Rust block into fresh downstream applications. Both compilers used the documented Git pin/provider patch and printed C, E, G in chord order. The default feature and library-vs-CLI setup distinction is explicit.

Independently installed the CLI with the README’s source-path/config recipe on both compilers, in separate `/private/tmp/sol-docs-review/cli-*` prefixes. On both binaries, `mt scale C Ionian` printed C D E F G A B C; `mt harmonics A2 --max-partial 7` ended at 770 Hz/G5/−31.17 cents; `mt oth identify D3 A3 G4 C5` reported verified spacing, C⟨5⟩/D, Q777, C Lydian and D7sus4. Installation preceded the final prose-only delta; source comparison shows CLI/library runtime unchanged, so those independent observations remain applicable.

### S4 · Literal reader path

On **both compilers**, the exact final tutorial gave `Partial 7: 770 Hz`, `Ratio 7/4`, `G5 -31.17 cents`. Following the final variation literally, selecting index 2 and renaming the variable gave `Partial 3: 330 Hz`, `Ratio 3/2`, `E4 +1.96 cents`. The sign prediction, octave reduction and off-by-one pitfall are explained by the supplied instructions.

The first advanced draft contained two rustdoc-shaped snippets despite promising literal `src/main.rs` programs. I relayed this to Sophie; `3003eda0` corrects them. I then extracted **all eighteen final advanced fences unchanged into real binary files**, checked for complete mains/no hidden rustdoc lines, and executed all eighteen on each compiler using the guide’s Git-pinned application setup. All passed. Together with README/tutorial this reproduces all **20 retained instructional Rust blocks**, independently of rustdoc’s automatic wrapping.

### S5 · Examples, links and packages

Ran all **15 indexed examples** on both compilers with the documented provider configuration, including pure_fifths, two_routes_to_e, periodic_harmonics, borrowed_step and the three release-mode graph commands. Each exited 0. These runs preceded final prose/formatting commits; inspection of the final delta shows no executable example/library change (ridge change is comment-only), so the independent results are retained with their original timing rather than represented as fresh final runs. The long paired replay suite remained with Sophie.

A Rust checker validated final README/docs/field-manual target paths and heading/source-line anchors against the independent clone. Combined paired result: **322 repository targets, 84 anchors, zero failures**; DM contributes 18/five, so this repository contributes 304/79. Pinned source links were checked against Git’s named revision, not assumed current line positions. The exact staged `cargo tree --locked --config 'patch.crates-io.music-comp-discrete-maths.path="…"' -i music-comp-discrete-maths` command succeeded in the pristine recipe clone against the independently generated/extracted provider archive.

Inspected both final Cargo package lists. Independently extracted README bytes from Sophie’s real library and CLI archives in both `m91` and `mstable` package runs: **all four READMEs exactly match the reviewed source**. Absolute release-branch URLs keep guide/example/manual targets coherent in both package views. Full package build/replay results remain Sophie’s distinct evidence.

Public HEAD checks returned 200 for the field manual, docs.rs and original fork. The three new guide/index/study URLs returned 404 while documentation commits remain local. crates.io metadata API GET returned 403 from this environment. Hosted new-doc reachability and ordinary no-override registry installation therefore remain unverified. Sophie explicitly directed local acceptance with these delivery limits and no documentation push planned.

## Bubble-up and retained gates

The local MT-07 reader candidate is delivered; all S1–S5 rows have explicit evidence. CC’s `c0f59f86` close remains an earlier proposed report; this review covers Sophie’s final `3003eda0` integration. The lesson map is the useful supporting slice artifact; no new evidence archive is needed. There is no unresolved source defect requiring a new slice or structural plan change.

Sophie owns final integration/replay/package and arc records. A fresh reviewer owns independent composition. Before publication, expose reviewed docs at their URLs, repeat public link/registry checks without overrides and complete release gates. User’s later Linux-only CI direction supersedes the earlier pending macOS intent; this record does not reinstate that platform gate. See [retrospective](cdc-retrospective.md).

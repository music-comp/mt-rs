# Slice02 · Dyads on the cyclic migration branch

[Plan](slice-plan.md) · [Ledger](ledger.md) · [Independent verification](cdc-verification.md) · [Retrospective](cdc-retrospective.md)

## S01 · Scope and identity

Duncan chose to include 0.7.3. Sophie merged `2439924a2d72de38eea56ecb2ddf2ac9eab7b3ef` into `55e8a3e56ff2d055b46299d49c89d1a2641bab6e`, producing `eac868ecdf78d2d1f202e5c854c2d11157c0e30f` on release/0.8.x. CC's evidence assignment was issued at planning `2ee1f4f2188c61efd6692b22f9cc9bc65d8b1e8e`. The provider stays at `03df7dc76fb8ae556ae3cf762ad037a73bc01314` throughout. Both mt packages retain version 0.7.3. This is local development evidence.

Git merged the only overlapping files, Cargo.lock and crates/mt/Cargo.toml, automatically. A sandboxed merge-tree preview could not create a Git object. The authorised merge itself completed cleanly. The original aggregate patch ID changes because the lockfile context names 0.7.3. Reapplying the transfer to a scratch export initially failed at that one context line. Updating only that unchanged line in the scratch diff made a complete replay possible. The result of diff -rq against a separate export of the merge was empty. The twelve migration paths account for the entire difference from 0.7.3. Cargo metadata and the normal dependency tree confirmed the archived provider at 0.1.0 as the actual direct dependency. The signed translation increment is deliberately outside this pair.

## S02–S03 · Every pitch order

Sophie compiled the [comparison probe](artifacts/compare-dyads.rs) against the default-feature libraries built from unmodified 0.7.3, the merged source and the extracted package. It emits both recognition routes, errors, ASCII and Unicode symbols, Jazz names, ordered parents and shared-dyad lineages. All three 20,736-line streams matched byte for byte. SHA-256 was `df6ec3d38cadf7b1706478d4600b1e9fc334d8093afaf6234da4ae5a6c9ad6cd` on the recorded toolchain. The debug representation is a comparison aid for this pair, with no stability promise across versions.

| Automatic reading | Ordered inputs | Explicit dyad result |
|---|---:|---|
| Stack | 1,824 | Valid pair |
| Dyads | 696 | Same pair |
| Error | 18,216 | Error |

These are all 12⁴ pitch-class words, including repeated notes. The 696 fallback orders comprise 384 on legal sets and 312 outside those sets. The library's tests check pitch spelling, bass, round-trip and invalid cases. They reconstruct the independent adjacency index from stacks and check all 315 disjoint dyad combinations. All 12 focused OTH tests passed.

The source and extracted commands matched the 0.7.3 output on the five [original inputs](../slice01-release-candidate/slice-plan.md) and these three calls. For E–B with C–G, both modes agree on `E[5]|C[5]`, Jazz `Cmaj7/E`, and a first lineage via D–A with pure D and C quintal parents. C–G with B–F♯ gives `C[5]|B[5]` and `Cmaj7(#11,no3)`.

```sh
mt oth identify --dyads C G B 'F#'
mt oth identify --dyads E B C G
mt oth identify E B C G
```

Twelve additional CLI comparisons matched exit status and both output streams across all three versions. These covered E2 B2 C3 G3 and MIDI 40,47,48,55 with and without --dyads, bar 38 in notes and MIDI, the automatic ending and its explicit voiced and MIDI alternatives. An octave-wide error inside the first dyad, a repeated pitch and mixed octave input all failed as expected with empty stdout.

To repeat the exhaustive probe, build each library in its own target directory with `cargo build --locked -p music-comp-mt`. Use the paired temporary Cargo home only for the candidate, as described in its development guide. Set PROBE to the file linked above and REF and PAIR to the two absolute target roots. Run in fresh scratch.

```sh
(
  set -eu
  for side in ref pair; do
    target="$REF"
    if [ "$side" = pair ]; then target="$PAIR"; fi
    rustc --edition 2021 -D warnings -L "dependency=$target/debug/deps" \
      --extern "music_comp_mt=$target/debug/libmusic_comp_mt.rlib" \
      "$PROBE" -o "$side-probe"
    "./$side-probe" > "$side.orders"
  done
  cmp ref.orders pair.orders
)
```

For the staged client, select the compiled rlib in client-target/debug/deps by the music-comp-mt fingerprint whose features are exactly ["default"]. Use that file for --extern and its parent as the dependency search path. Compare the resulting stream with ref.orders.

## S04 · Public behaviour and music

The 25,714-line public transcript matched across unmodified 0.7.3, the migration source and the staged library (SHA-256 `04a5b833b05554352c40ec57eb9a33598360c77fd40cac8adbdfbdecf835126b`). The original harmony and transport probes passed, including 2,016 symbols, 5,472 stack order checks and 9,600 directed transports. The orbit check passed for all 14 orbits. All three builds reproduced the 49-row walk and byte-identical Four Returns MIDI. The strict reader verified 13 attacks per voice, 52 total. The walk hash was `fff984696df138559666f633445ca7e04984794f95c4706a7c2fdb69f016fe29`, and MIDI `31f20d3ab1f8525f29563d17e6a9db0058760fc38a83de847cec54cec93697a0`.

Formatting, make lint, make docs and make coverage-check passed on the export. Line coverage was 7,770/8,048 (96.55%). All ten locked [native test runs](../slice01-release-candidate/closing-report.md) passed with warnings denied on stable 1.95.0 and exact 1.91.0. Each toolchain ran the workspace with all features and the library under default, midi, serde and midi plus serde. The live registry check used a different target and no local override.

## S05 · Package boundary

The [arc reproduction](../closing-report.md#reproduce) succeeded on the exact source pair in a fresh staged workspace under /private/tmp/discrete-maths-stage.EsoPmkez. Sophie verified the SHA-256 of each .crate, the three checksum edges from packaged lockfiles (mt → provider, CLI → mt and provider), and the extracted manifest paths used by both the external client and CLI. Source and extracted CLI outputs are compared above.

| Package | SHA-256 |
|---|---|
| music-comp-discrete-maths 0.1.0 | e0830c33371b839bb6e6c97344e742c2d719504ad886596969c76d99926483cf |
| music-comp-mt 0.7.3 | 13510aad4284335c9c6069484baef49b8e2151a9b40ef7f489fa3316c9dcc5fc |
| music-comp-mt-cli 0.7.3 | 5ee40ba8084014922e79ba8f6e2af4a4e829e8407f080373dd28513b8bbc2fcf |

A separate online, unpatched `make package-check` on the release worktree returned Make 2 and Cargo 101. The crates.io index lacked music-comp-discrete-maths. Retain the registry and hosted CI checks in Project08 P08. No upload was attempted.


## S06 · Ownership and review

Sophie owns the merged tree, this assembly and project follow-up. CC returned the following evidence from independent exports. The [CDC decision](cdc-verification.md) covers the completed pair. Scratch paths identify the original observations.

## Slice02 CC intake

Issued planning 2ee1f4f2188c61efd6692b22f9cc9bc65d8b1e8e. Candidate eac868ecdf78d2d1f202e5c854c2d11157c0e30f has ordered parents 55e8a3e56ff2d055b46299d49c89d1a2641bab6e and 2439924a2d72de38eea56ecb2ddf2ac9eab7b3ef. Provider 03df7dc76fb8ae556ae3cf762ad037a73bc01314. Release checkout clean; main resolves to the second parent.

Read planning root AGENTS, assignment, slice plan/ledger, arc and project plan, framework and Rust skill guidance, candidate manifests, Makefile targets, CLAUDE.md, CI, development guide, dyad implementation/tests and CLI identify. Initial combined skill output was truncated; the applicable routes are framework intake, Rust API/error and Cargo guidance. Source extents and complete file reads can be inspected in the immutable exports. The planning root AGENTS is at the planning worktree root.

Readback S01 checks the ordered merge parents, twelve migration paths, preserved dyad-side paths and the two overlapping manifest/lock paths. S02 compares the 12^4 orders and 315 disjoint dyad pairs with the unmodified 0.7.3 baseline, including formal precedence, spelling and bass. S03 compares real CLI outputs for automatic/explicit forms and stack cases across the baseline and two independent builds. S04–S05 remain Sophie's responsibility. All writes, Cargo configuration and build targets are within this scratch directory. Stop on unexplained differences.

## Project08 Arc01 Slice02 · CC proposed return

CC (GPT-6 Luna High), evidence-only, 2026-12-22. Planning 2ee1f4f2188c61efd6692b22f9cc9bc65d8b1e8e. Candidate eac868ecdf78d2d1f202e5c854c2d11157c0e30f, ordered parents 55e8a3e56ff2d055b46299d49c89d1a2641bab6e and 2439924a2d72de38eea56ecb2ddf2ac9eab7b3ef. Provider 03df7dc76fb8ae556ae3cf762ad037a73bc01314. All execution used fresh immutable Git-archive exports and private Cargo homes/targets. No worktree, index, registry, configuration or remote mutation.

### S01 — exact composition

Proposed pass. intake-identity.log records branch, clean status, HEAD, main and ordered parents. intake-projection.log lists the full changed paths against both parents. projection.py checks the original 12 migration paths and 19 upstream paths against 40a54cb, and checks each non-overlapping tree object against its respective parent. Only Cargo.lock and crates/mt/Cargo.toml overlap. check-identity.py verifies the candidate manifest and lock equal 0.7.3 after removing exactly the provider dependency and lock package/edge. Both crate versions remain 0.7.3. Locked cargo metadata and normal tree resolve the direct mt edge to the exact archived provider, as shown in metadata.json, tree.txt and identity-check.log. Archive member checks confirm no tracked files changed in either candidate export, baseline or provider.

### S02 — dyad semantics

Proposed pass. The dyad implementation and dyad test files match the 0.7.3 baseline byte-for-byte. Both exports passed cargo test -p music-comp-mt --test tests oth::dyads --locked -- --nocapture, four tests each. Those tests cover all 12^4 inputs, including 2,520 admissible orders (1,824 formal, 384 legal dyad, 312 non-legal dyad), spelling and error cases, bass and jazz, precedence, physical spacing, and all 315 disjoint pairs against an independently constructed stack index. The CLI comparison additionally exercised every admissible order in automatic and explicit modes against baseline, comparing exact status, stdout and stderr. All 5,040 comparisons passed with status 0. compare-cli.py and cli-parity.log retain the enumeration, digest and selected cases. This exhaustive CLI pass uses canonical pitch-class spellings without octaves; selected cases additionally cover enharmonic and physical spellings, MIDI and errors.

### S03 — user-facing output

Proposed pass. Separate disposable exports ran make build with default and custom CARGO_TARGET_DIR. Default bin/mt is the expected ../target/bin/mt link and its bytes match the compiled binary. Custom produced its target/bin/mt without a checkout-local shortcut, matching the compiled binary. Baseline was built with cargo build --workspace --locked in an unpatched private home. Five Slice01 cases, E B C G, C G B F#, pure/altered and physical examples, MIDI and invalid inputs were compared in automatic and explicit modes across baseline and both candidate builds. All statuses, stdout and stderr matched. Invalid cases returned nonzero with empty stdout and nonempty stderr. cli-examples.txt contains readable candidate examples. run-native.sh and native.log preserve the build and test commands.

### Limits and handoff

No failures in the assigned checks. An initial combined read command used an incorrect project-local AGENTS path and a combined skill read truncated output. The root planning AGENTS was then read at its actual location and relevant source files were read separately. An intake projection script initially omitted its paths helper and was corrected before successful execution. S04–S05 and assembly remain Sophie's responsibility, with CDC independent review and S06 disposition pending. These checks establish local compatibility only. No package publication, hosted CI or release readiness is asserted. Stop at return.

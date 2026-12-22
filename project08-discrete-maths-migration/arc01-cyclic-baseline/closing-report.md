# Arc01 · Cyclic migration baseline with 0.7.3 dyads

[Project08](../project-plan.md) · [Arc ledger](ledger.md) · [Independent assembly review](cdc-verification.md)

## Pair and branch history

The 0.8.x development baseline is mt-rs `eac868ecdf78d2d1f202e5c854c2d11157c0e30f` on release/0.8.x with music-comp-discrete-maths 0.1.0 at `03df7dc76fb8ae556ae3cf762ad037a73bc01314`. The [provider acceptance](https://github.com/music-comp/discrete-maths/blob/40ee73751cd2a7cee7807ea8dbde3c8a703d4a91/project01-extract-general-maths/arc01-cyclic-structure/closing-report.md) records the mathematical contract, credits and provider CI. Both mt manifests retain the 0.7.3 comparison version.

1. Sophie created the source worktree from `40a54cb62ec55cbb40b934b61bc6ea4488fc3a64` and cherry-picked the four reviewed commits with -x. [Slice01](slice01-release-candidate/closing-report.md) and its [independent verification](slice01-release-candidate/cdc-verification.md) establish the transfer at `55e8a3e56ff2d055b46299d49c89d1a2641bab6e`. It incorporates the main build fix and README. All twelve migration paths matched the original adopter.
2. A status comparison showed that main had advanced independently to `2439924a2d72de38eea56ecb2ddf2ac9eab7b3ef`. Duncan chose to include its dyad feature and verify against unmodified 0.7.3. Sophie merged this commit as the second parent. [Slice02](slice02-dyad-integration/closing-report.md) repeats the proof on the complete tree and [records the independent verdict](slice02-dyad-integration/cdc-verification.md). The older assignment remains unchanged.

## Composition

- **A01 and A02** cover the four patch identities, both projections and build behaviour. Make creates the bin/mt shortcut for a default target and keeps custom targets isolated. Both routes were exercised on disposable snapshots.
- **A03** covers the library, CLI and packages together. The chord reader delegates CY-GAP, both OTH callers use CY-STEPS, scale starts use SQ-PREFIX, OTH modes use the closed-cycle inverse and std supplies rotation. mt-rs retains spelling, notation, bass, error, MIDI and wire policies. The public transcript, 49-row transport and byte-identical MIDI connect those calls to actual musical output.
- **A05** covers all ordered pitch-class inputs, including invalid words. All 2,520 eligible orders preserve explicit pairs. Automatic recognition prefers 1,824 stacks and falls back to 696 dyad readings. Unmodified 0.7.3, the migrated implementation and the staged library agree.
- **A04** preserves this pair as the reference for the next handoff. Sophie owns the next arc plan and first assignment. The accepted provider increment `3c874e91f38fc4f2aff3432ed657dc3ce27821ce` is the next candidate for signed translation. No caller has switched to it in this baseline. Reproduce any later comparison from immutable exports, since both provider revisions identify as 0.1.0.

## Reproduce

Use the [provider planning records at 40ee737](https://github.com/music-comp/discrete-maths/tree/40ee73751cd2a7cee7807ea8dbde3c8a703d4a91/project01-extract-general-maths/arc01-cyclic-structure) for the public probe and package helper. For native checks use the temporary Cargo home in the adopter development guide, each [toolchain and feature combination](slice01-release-candidate/closing-report.md) and the [new dyad comparison](slice02-dyad-integration/closing-report.md). Build the reference in a separate unpatched environment.

For package verification set DM_REPO and MT_REPO to the two local repositories. Run in Bash on macOS with Git, Cargo, Make, Python with tomllib and the tar data extraction filter, and read-only registry access. The earlier helper names the 0.7.2 packages literally. Adapt just those literals in a disposable copy.

```sh
(
  set -euo pipefail
  scratch=$(mktemp -d)
  helper=project01-extract-general-maths/arc01-cyclic-structure/slice04-scale-and-composition/artifacts/stage-packages.sh
  git -C "$DM_REPO" show "40ee73751cd2a7cee7807ea8dbde3c8a703d4a91:$helper" \
    | sed 's/0\.7\.2/0.7.3/g' > "$scratch/stage073.sh"
  bash "$scratch/stage073.sh" \
    "$DM_REPO" 03df7dc76fb8ae556ae3cf762ad037a73bc01314 \
    "$MT_REPO" eac868ecdf78d2d1f202e5c854c2d11157c0e30f
)
```

## Release obligations

Project08 remains active. Duncan and Sophie retain P08 for registry availability, fresh checksum-bearing locks, unpatched packaging and downstream installation, the version decision and hosted checks. The unpatched package gate still reports a missing provider. Existing push triggers name main and release/0.7.x. No 0.8.x hosted result, push, tag, publication or merge into main is claimed. The original adopter and existing Project07 scratch directories remain outside this delivery.

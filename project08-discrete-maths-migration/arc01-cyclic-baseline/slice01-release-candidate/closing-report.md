# Slice01 · Accepted transfer to release/0.8.x

CDC [independently accepted](cdc-verification.md) this transfer on 22 December 2026. [Ledger](ledger.md) · [Retrospective](cdc-retrospective.md). This is the original 0.7.2 transfer. The [0.7.3 follow-up](../slice02-dyad-integration/slice-plan.md) supplies the current comparison.

## Sophie's verification of the applied source

Root context Sophie owned the local transfer and indexes as required by the planning convention. The CC account below is separate. The exact assignment at mt-rs planning `f634b08f1b014cd45034bcbf2db84cebf1caf898` was issued with adopter `55e8a3e56ff2d055b46299d49c89d1a2641bab6e` and provider `03df7dc76fb8ae556ae3cf762ad037a73bc01314`. Source transfer needed no conflict resolution or semantic edit. A status comparison detected independent main drift, documented in the [arc close](../closing-report.md#pair-and-branch-history). Existing Project07 scratch paths were never staged.

**S03–S04.** From fresh exports under `/private/tmp/coordinates.lqdK2fm3`, locked Cargo metadata identified the archived provider as the library's direct dependency. The source CLI matched the five reference identifications. The unchanged public probe compared equal to the 25,714-line predecessor transcript (SHA-256 `04a5b833b05554352c40ec57eb9a33598360c77fd40cac8adbdfbdecf835126b`). The same known Q777/Q877 collision remained observable. Compile the public probe, check-harmony and transport with rustc --edition 2021 against the actual default-feature library rlib and its target/debug/deps, following the [pinned reproduction](https://github.com/music-comp/discrete-maths/blob/40ee73751cd2a7cee7807ea8dbde3c8a703d4a91/project01-extract-general-maths/arc01-cyclic-structure/closing-report.md#independent-composition-reproduction-by-the-manager). The original predecessor run is retained at the pinned close. The fresh candidate passed 2,016 symbol checks, all 5,472 order comparisons, 14 orbit checks and 9,600 directed transports. The 49 musical rows matched. The original render.py and strict reader reproduced 52 attacks. MIDI SHA-256 `31f20d3ab1f8525f29563d17e6a9db0058760fc38a83de847cec54cec93697a0` matched byte for byte.

**S05.** The saved three-package helper completed with exit 0 under normal index access at `/private/tmp/discrete-maths-stage.jyzNhdNP`. I checked the three lock-to-archive hashes separately and inspected the client and CLI metadata for both extracted manifests. Five extracted CLI outputs matched the source. The provider checksum was unchanged. The mt packages include the main README change, so their hashes differ from the prior adopter's.

| Archive | SHA-256 |
|---|---|
| discrete-maths 0.1.0 | e0830c33371b839bb6e6c97344e742c2d719504ad886596969c76d99926483cf |
| mt 0.7.2 | 5403d9185d5ddf4517e7c5b5d5da0873d860ddd56d2b23954fd06b55c6bc8b95 |
| mt CLI 0.7.2 | 575b1a41e367a7dd1e658ee887be3b66a72454c2f47d2be8fe2759009c6bc32f |

Normal unpatched `make package-check` failed with exit 2, Cargo 101, no matching music-comp-discrete-maths in the crates.io index. A registry lock, native unpatched packaging, hosted 0.8.x CI and release decisions remain open. No registry upload, branch push, tag or merge into main occurred. The scratch paths identify observations, not permanent evidence dependencies.

**S04 native matrix.** Both direct source and archive checks ran under independent target directories. The release export used stable rustc 1.95.0 and 1.91.0 on macOS arm64 with the patch in a disposable CARGO_HOME. With CARGO_NET_OFFLINE=true, CARGO_INCREMENTAL=0 and CARGO_PROFILE_TEST_DEBUG=0, make lint, make docs and make coverage-check passed. Line coverage was 7,540/7,815 (96.48%). The ten locked invocations below all passed with warnings denied. The disposable Cargo configuration must remain in scope for the test commands. The unpatched and staged checks used their own clean environments.

```sh
(
  set -eu
  export RUSTFLAGS="-D warnings"
  for toolchain in stable 1.91.0; do
    cargo "+$toolchain" test --workspace --all-features --locked
    cargo "+$toolchain" test -p music-comp-mt --locked
    for features in midi serde midi,serde; do
      cargo "+$toolchain" test -p music-comp-mt --no-default-features --features "$features" --locked
    done
  done
)
```

## Project08 Slice01 · intake
Planning f634b08f1b014cd45034bcbf2db84cebf1caf898, candidate 55e8a3e56ff2d055b46299d49c89d1a2641bab6e, committed main 40a54cb62ec55cbb40b934b61bc6ea4488fc3a64, adopter f2e07bba0cd460184f3bd1da4ebb594b2edda131 and provider 03df7dc76fb8ae556ae3cf762ad037a73bc01314. Main has since advanced to 2439924a2d72de38eea56ecb2ddf2ac9eab7b3ef; this is later dyad drift, outside the original transfer.
Read full root AGENTS, prompt, slice plan/ledger, arc and project plans. Read candidate Makefile variables, clean/prepare/copy/link/build, both manifests, development guide, full CLAUDE.md and CI matrix. Framework intake and Rust command/interface guidance applied. Query logs cover branch/status/worktree inventory, common ancestor, all four trailers, stable patch IDs, full changed paths, whole-tree projections and toolchains. No checkout or index writes.
Readback: S01 compares each original and transferred patch and the full tree, preserving Makefile/README from 40a54cb and all other files from f2e07bb. S02 builds in separate disposable exports because prepare-bin runs clean; only default build links bin/mt. S03 patches only the exact archived provider into a disposable Cargo home, checks actual manifest paths and compares the five note orders and collision. Sophie owns remaining S04–S05 project gates. Stop on identity or scope conflict. All required execution uses immutable Git archive exports.

## Project08 Arc01 Slice01 · CC proposed return

CC (GPT-6 Luna High), evidence-only, 2026-12-22. Planning dispatch f634b08f1b014cd45034bcbf2db84cebf1caf898. Candidate 55e8a3e56ff2d055b46299d49c89d1a2641bab6e on release/0.8.x. Saved main 40a54cb62ec55cbb40b934b61bc6ea4488fc3a64; previous adopter f2e07bba0cd460184f3bd1da4ebb594b2edda131; provider 03df7dc76fb8ae556ae3cf762ad037a73bc01314. All execution used immutable Git-archive exports under this directory. No checkout, index, remote or planning mutation was performed.

### S01 — transfer

Proposed pass. Four -x trailers and stable patch IDs agree, with saved main as merge base. Original → transferred pairs are 717b519 → 11459b2 (246970ea2a26e4287a4d14b648cd1a2db20b5907), 21b2225 → 7419b9b (7f918dc670f775b93bb2959d29e2587be0bb1c04), dbd4879 → a16a894 (76d870e6614ae6027357b90bbdc6df93d3bb1ffe), f2e07bb → 55e8a3e (1a270afae99d73ab56812a67473f146386f9613b). Full paths and commit IDs are in intake-queries.log. Candidate vs saved main changes exactly 12 paths. Candidate vs previous adopter differs only in Makefile and README, both identical to saved main. Both task worktrees remained clean at final read. Main independently advanced to 2439924a2d72de38eea56ecb2ddf2ac9eab7b3ef with dyad work; this later drift is outside the candidate and was not incorporated.

### S02 — actual build routes

Proposed pass. Separate candidate-default and candidate-custom archive directories were used because make build invokes clean through prepare-bin. make build produced executable target/debug/mt and bin/mt → ../target/bin/mt, with identical binary bytes. With CARGO_TARGET_DIR set to this directory's custom-target, make build produced the custom target binary and no bin/mt link in the export. Both commands exited 0. build.log and build-status preserve the run. No tracked archive member changed. export-integrity.log records independent archive-member checks for both exports, the old export and provider.

### S03 — dependency and behavioral parity

Proposed pass. CARGO_HOME points to cargo-home, whose patch maps music-comp-discrete-maths to this directory's provider archive. Locked cargo metadata and cargo tree show the exact provider path and candidate workspace manifests, recorded in metadata.json and tree.txt. cargo build --workspace --locked passed on the candidate. The old build first inherited the patched home and failed 101 because the unused patch would require a lock update. Retried the old export with unpatched old-cargo-home and a separate old-target, exit 0. This was a probe configuration error, preserved in build.log and retry.log.

cli-check.sh executed both actual candidate binaries and the old binary for all five identify inputs, oth verify and oth modes --orbit Q777. All exits were 0 and stdout and stderr compared byte-for-byte. cli-check.log and cli-results/ retain the evidence. The known Q777/Q877 [2, 2, 3, 5] collision remains informational and fiber-mode connection passes.

Two external public API clients used identical main.rs with old and candidate path dependencies, respectively. cargo run --quiet --manifest-path with CARGO_NET_OFFLINE=true and separate homes/targets succeeded. The 64-line transcripts compare byte-identically, including five chord inputs, C Ionian notes and intervals, every orbit and rotation, the collision and fiber result. See api-old.out and api-candidate-default.out and their client source directories. These probes cover the selected public interface, not every possible input.

### Additional native checks

On the candidate export, cargo test --workspace --all-features --locked passed with Rust 1.95.0. cargo +1.91.0 test -p music-comp-mt --locked passed using the separate RUSTUP_HOME /private/tmp/discrete-arc01.xXAbB7/rustup. Commands and result summaries are in retry-status and retry.log. These are CC's limited native checks. Sophie owns the full S04 musical and native matrix, lint, docs, coverage and S05 package proof. No hosted or registry delivery is claimed.

### S04–S06 — ownership and limits

S04 and S05 remain for Sophie's evidence. S06 is a proposed attribution record pending Sophie's assembly and CDC's independent verdict. No source changes were requested or made. The scratch artifacts are retained for review. No unresolved candidate defect was found in CC's checked scope. The initial old-build probe failure and its successful retry are preserved. Stop at this return.

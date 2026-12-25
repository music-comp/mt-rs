# Maintain the musical contract and its evidence

## Start where the information is owned

A music-theory change often crosses several representations. Name the promise before choosing a module: does equality mean spelling, signed sound, pitch class, sorted set, selected stack, ascending MIDI tuple, graph node or a normalized set class? [Representations](02-representations.md) and [OTH sets and stacks](05-oth-sets-and-stacks.md) give explicit counterexamples. A generic “sort the notes first” fix can discard exactly the information the consumer needs.

Use the affected guide's source/test map, then inspect complete current owners and actual callers. The [library root](../../../../crates/mt/src/lib.rs) exposes the public modules. CLI parsing/application/output policy belongs in [crates/mt-cli/src](../../../../crates/mt-cli/src); executable examples live under [crates/mt/examples](../../../../crates/mt/examples). The public integration entrypoint [tests/tests.rs](../../../../crates/mt/tests/tests.rs) wires topic submodules into one test binary; a file inside a topic folder is not automatically a separately named Cargo `--test` target. Private helper contracts often have inline unit tests. [coverage.rs](../../../../crates/mt/tests/coverage.rs) is a distinct integration target and can contain real callers affected by API changes.

For a change, follow the data through construction, mutation, recognition, physical realization, optional serde, caller error handling and user documentation. They can have different valid domains. Core Chord/Scale and result models protect dependent state; passive Note/Pitch/request/report/error records do not all make the same validation promise. Inspect custom deserialization rather than assuming a derive validates the corresponding constructor invariant. Diagnostic deserialization should preserve recorded bad values where that is the owner's contract.

## Choose checks that distinguish the intended behavior

Use literal expected outputs or an independent mathematical derivation. Examples that expose actual distinctions in this repository include:

- Cb4 versus B3: equal signed sound 59 with different spelling/register.
- Sorted C–D–G–A set versus C–G–D–A fifth walk; an altered or ambiguous stack is needed to distinguish selection policies.
- An assignment tie whose original input indices oppose a convenient sorted order.
- Normal-order ties whose left-packing winner differs from a shortcut or another convention.
- A decoded result with wrong individual edge costs but the right edge count and total sum.
- A mutable result binding with an actual assignment through its borrowed getter. A missing slice method can fail for an unrelated reason.

For `compile_fail`, inspect the actual diagnostic when claiming a particular privacy, immutability or exhaustiveness property. For `Result` composition, exercise an actual failure as well as successful `?` compilation. For errors with nested sources, traverse and downcast the decoded value when claiming wire preservation. Preserve failed attempts; a later successful command establishes a new observation.

No fixed test count is an enduring correctness criterion. Record which unit/integration/doc binaries ran, selected families, feature state, toolchain and actual exit. Keep a focused test useful by retaining its positive case and the negative input that rejects a plausible wrong implementation. The topic guides identify repository-specific oracles; they are not permission to create a second production algorithm as its own expected-value generator.

## Native validation from the workspace root

First follow the [scoped dependency setup](../../../../docs/discrete-maths-development.md). Run the source commands inside that Cargo environment.

The tracked root Cargo.lock fixes the reviewed workspace resolution. Use installed required tools and inspect [Makefile](../../../../Makefile), both member manifests and [CI](../../../../.github/workflows/ci.yml) when a tool or target changes. Common checks must not silently install or update dependencies. Deliberate dependency changes deserve their own reviewed lock diff and compatibility evidence.

A focused development check can select the actual combined integration binary:

```sh
cargo test -p music-comp-mt --all-features --locked --test tests harmonization_contract
```

This is a focused result, not a complete repository gate. The normal complete feature checks are:

```sh
cargo test --workspace --all-features --locked
cargo test -p music-comp-mt --no-default-features --locked
cargo test -p music-comp-mt --no-default-features --features midi --locked
cargo test -p music-comp-mt --no-default-features --features serde --locked
cargo test -p music-comp-mt --no-default-features --features midi,serde --locked
make lint
make docs
make coverage-check
```

The four member-selected library invocations avoid feature unification through the CLI's serde dependency. Keep doctests enabled; `--lib` alone omits public integration and doc behavior. `make lint` checks formatting, workspace default/all-feature Clippy and each of the four isolated library all-target feature states with warnings denied. `make docs` builds current rustdoc with warnings denied. The coverage gate calls native llvm-cov directly with `--fail-under-lines 90`, retaining the command's real failure status. Read HEADER and TOTAL together: a row names total and missed values before percentage, so covered=total−missed. Regions, functions and lines are different populations; compute 100 × covered/total to check the reported percentage. Branches may be unmeasured.

The project gate is 90% line coverage. The separate 95% hardening template under `assets/ai` applies only when the current task explicitly assigns that work and its target; it does not expand ordinary maintenance scope. Keep useful root-cause tests and the actual assigned gate distinct from an optional hardening campaign.

The minimum supported compiler is Rust 1.91.0 for both packages. Exact-MSRV checks use `cargo +1.91.0 ...` only after confirming that toolchain is available. Final release verification also uses the actual selected current stable toolchain, recording its identity. A previously installed “stable” version is not proof of today's latest version. CI runs stable tests on Linux/macOS/Windows and exact 1.91.0 on Linux, including isolated feature states and invocation/job-local warnings denial. Static YAML inspection and a local Linux/macOS pass do not establish those remote jobs ran: inspect actual current run/job URLs and outcomes for the reviewed commit.

Public README examples are another consumer surface. Enumerate every complete current Rust-class fence, including directives and required features; compile and execute externally rather than assuming rustdoc tests cover README. Verify the manual's complete programs, feature needs, expected values and source links after API changes. A field manual can still have valid YAML while teaching the wrong operation, so also try real use/learn/teach/maintain tasks with only the skill and ordinary repository context.

### Check an external consumer separately from the source workspace

Source-native checks belong at the actual source checkout's workspace root and use its reviewed lock with `--locked`. For a path-dependency consumer, use a scratch package with its own lock and target. Set `source_root` to the absolute path of the actual source checkout being tested; do not infer it from the current planning, main, or tool directory. An explicit empty `[workspace]` makes the consumer its own workspace even when it is nested under another workspace. Run Cargo with the consumer as its actual current directory and pass its absolute manifest path as well: `CARGO_TARGET_DIR` selects build output, not the manifest or workspace.

This small program checks the public note-producing API:

```sh
set -e
source_root=/absolute/path/to/mt-rs-release-checkout
provider=/absolute/path/to/discrete-maths
consumer=/absolute/path/to/new-scratch-consumer
manifest="$consumer/Cargo.toml"
target="$consumer/target"
test ! -e "$consumer"
test "$(git -C "$provider" rev-parse HEAD)" = a46a747a0a2c6034a7114f6289bcb81bff37591f
test -z "$(git -C "$provider" status --porcelain)"
rustup run 1.91.0 cargo --version
mkdir -p "$consumer/src" "$consumer/cargo-home"
export CARGO_HOME="$consumer/cargo-home"
cat > "$manifest" <<EOF
[package]
name = "mt-rs-maintenance-check"
version = "0.0.0"
edition = "2021"
publish = false

[workspace]

[dependencies]
music-comp-mt = { path = "$source_root/crates/mt", default-features = false }

[patch.crates-io]
music-comp-discrete-maths = { path = "$provider" }
EOF
cat > "$consumer/src/main.rs" <<'EOF'
use std::error::Error;
use music_comp_mt::chord::{Chord, Number, Quality};
use music_comp_mt::note::{Notes, Pitch, PitchSymbol::*};

fn main() -> Result<(), Box<dyn Error>> {
    let chord = Chord::new(Pitch::from(G), Quality::Minor, Number::Triad);
    let notes = chord.notes()?;
    assert_eq!(notes.iter().map(|note| note.pitch.to_string()).collect::<Vec<_>>(),
        ["G", "Bb", "D"]);
    Ok(())
}
EOF
cd "$consumer"
cargo +1.91.0 generate-lockfile --manifest-path "$manifest"
CARGO_TARGET_DIR="$target" cargo +1.91.0 run --locked --manifest-path "$manifest"
```

The first resolution requires registry access. The patch selects the unpublished provider for this external client. Cargo writes the consumer's `Cargo.lock`; keep the source checkout's lock and the ancestor workspace's manifest/lock untouched. If a dependency is not cached, offline resolution stops; it neither promises the same graph as an online resolution nor authorizes an unreviewed source-lock change, tool install, or update.

The library's optional `midi` and `serde` features are explicit consumer choices: add `features = ["midi"]` or `features = ["serde"]` on `music-comp-mt` when that API is needed. `--no-default-features` applies to the selected consumer package; it does not turn off a feature that the consumer explicitly enabled on a dependency. For serde JSON use, the consumer also declares its own `serde_json` dependency. Keep each check attempt separate. Before a diagnostic or retry, copy the exact manifest, consumer source and lock into a new attempt directory; write stdout and stderr to distinct files and record the command and exit status. When a failure is expected, capture it with an `if command; then status=0; else status=$?; fi` branch before writing the status file, so `set -e` cannot skip that record. Restore or correct the input only for a separate retry.

## Debugging and extending a concept

If a conversion fails, first record the original spelling/order/register/request and exact typed error/source chain. Inspect the construction and the consumer separately. A finite-MIDI overflow should not be repaired by clamping, masking, silently changing an octave or selecting a different stack unless that API explicitly promises the policy. A mathematical graph error and a finite physical placement failure are different events.

For a new type or operation, identify the existing public owner and its imports, invariant constructor, serde implementation, call sites and feature boundaries. Keep useful defaults, ordering and tie semantics visible in its docs. Chord/Scale recognition is not a complete inverse of every constructor recipe; mode compatibility, physical representability and theory membership are separate checks. The figured-bass/counterpoint subset should only gain new theoretical rules through an explicit design and new musical witnesses. [The topic guide](10-figured-bass-and-counterpoint.md) defines that current subset.

For performance work, identify the actual dimension and preserve exact tie order/error domains. Generic symbolic assignment and positional distance use the provider’s checked arithmetic, with musical adapters retaining spelling and ascending-voice invariants. Candidate generation and top-K ranking have independent whole-layer/path oracles; graph distances/geodesic counts and floating centrality use different mathematical checks. A faster result with the same cost can still be wrong if the path identity or ordering changes.

When adding or changing a module, update its public export, integration wiring, affected inline/public examples, feature/serde tests and this manual's task route/source map. Keep the manual's precise explanation in one owning guide and link to it; avoid duplicating a stale function list, dependency list or test count in several files. Preserve provenance when a formerly exploratory result becomes an established claim.

## Planning and provenance in an ordinary clone

Historical planning lives on the orphan `planning` branch, with project/arc/slice plans and separate ledgers. A normal source checkout need not have that branch or a planning worktree. Start with read-only inspection:

```sh
git for-each-ref --format='%(refname)' refs/heads refs/remotes
git worktree list
git log --oneline --all -- docs/skills/library README.md
```

Choose an actual listed planning ref: it may be `refs/heads/planning` or a remote-tracking ref such as `refs/remotes/origin/planning`. A normal clone can have the latter without a local planning branch. Use that exact ref with `git ls-tree --name-only` to list its root, and `git show` with `:AGENTS.md` to read its planning instructions. Then select an actual listed project directory and read its `project-plan.md` using the same ref. Do not assume a particular remote name or substitute a fabricated project path. These are read-only inspections; they do not check out another branch.

Worktree layout is a local convenience, not a dependency of ordinary library use. Missing local history is an evidence limitation, not proof the plans never existed. Fetch or create worktrees when the user's current task authorizes it, preserving unrelated checkouts and following the available collaboration framework for new ledgered work.

Reconstructed historical plans can preserve exact old notes without establishing that every past planned feature was implemented or independently accepted. For a historical behavior claim, connect the document to actual commits/tags and tests. For a current claim, inspect the current owning source and relevant evidence. Record what ran, at which source/lock/toolchain/features, versus what was proposed, inferred, retained from an earlier pin or not executed.

## Packages, publication and release identity

Both packages are version 0.7.3. The library package is published before the CLI package because the CLI resolves a compatible 0.7 library with serde through the registry. The root workspace lock, each crate's MIT LICENSE, the full current README, source/test data and example support files are part of the package verification surface. Read current Cargo behavior and native output when changing packaging; do not substitute a file listing for extraction/build verification.

On clean reviewed source, this target performs real workspace package verification without publishing:

```sh
make package-check
```

It invokes `cargo package --workspace --all-features --locked`. Inspect both actual `.crate` archives and their normalized manifests, generated locks, README, license, source/data/example inputs and VCS metadata. Cargo describes the VCS metadata as a best-effort snapshot, so its commit label alone does not prove the archive contains those reviewed bytes; compare the required source and data inputs with the reviewed commit as well ([Cargo package reference](https://doc.rust-lang.org/cargo/commands/cargo-package.html)). The CLI archive must have a registry-shaped library dependency and the expected compatible version/features, not a local-only path/patch. Its generated lock's library checksum is compared with the actual matching library archive produced by the same toolchain. Record exact 1.91 and current-stable archive hashes separately: different Cargo versions need not generate byte-identical archives.

`cargo publish --dry-run` is a separate native operation. A leaf-library dry run can succeed while a CLI dry run still needs the new library to be visible in the registry. The workspace package method verifies the unpublished workspace together. Dirty-candidate or `--no-verify`/`--list` runs have narrower evidence and do not establish clean source package acceptance. The explicit publish dry-run target runs the real commands in dependency order; it is not a routine prerequisite and it never proves a real publication occurred.

Before publication, confirm exact version/commit/lock, current advisories and reachability, all native/CI results, both final clean packages, README/manual routes and release notes. Rebuild packages after the final documentation commit: a pre-documentation package hash is not the final archive's identity. Packaged README links to the checked-in skill must use a verified published source destination when the docs directory is absent inside the crate. Source-relative links and registry README rendering have different bases.

Publishing, tag/branch updates and GitHub release creation are deliberate external actions under the user's authority. Inspect current automation before pushing; use the intended remote explicitly. This repository's broad `make push` utility historically targets several remotes and tags. It is unsuitable when authorization names only one remote. After actual publication, verify registry version/metadata, downloaded archive hash, an external clean consumer and installed CLI version/behavior, then reconcile source/tag/main/GitHub release identities. A Git tag or a green dry run alone does not prove the crate is available and usable.

The 0.7 release includes intentional 0.x API corrections. The OTH octave migration is especially easy to miss: public scientific octave 4 now means C4/MIDI 60; an old numeric block 4 seed preserving physical MIDI 48 becomes scientific 3. Widen before subtracting 1 from an old unsigned block and check the new signed API domain. Absolute MIDI inputs retain their original values. Other breaking changes, checked constructors/errors/getters and wire strictness must be described from the actual final diff, with a migration warning in release notes.

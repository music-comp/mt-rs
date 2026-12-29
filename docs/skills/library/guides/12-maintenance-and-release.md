# Test, package and release mt-rs

## Start where the information is owned

Before changing a conversion, write down what must survive it.
C♭4 and B3 are equal as MIDI pitches and distinct as written notes.
Sorting C–G–D–A retains the pitch classes but loses the generating order.
[Representations](02-representations.md) and [OTH sets and stacks](05-oth-sets-and-stacks.md)
give tests for both distinctions.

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

Run these checks from the [workspace root](../../../discrete-maths-development.md#run-the-release-branch)
using the committed lockfile. See the [Makefile](../../../../Makefile)
for the checks each target runs.

A focused development check can select the actual combined integration binary:

```sh
cargo test -p music-comp-mt --all-features --locked --test tests harmonization_contract
```

This is a focused result, not a complete repository gate. The normal complete feature checks are:

```sh
cargo test --workspace --all-features --locked
cargo test --locked -p music-comp-mt --example pure_fifths --example two_routes_to_e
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

Both packages require Rust 1.91.0. On the 0.9 branch, CI currently runs
stable and 1.91.0 on Linux only. Check the hosted run for the reviewed
commit and record the exact compiler versions used for release verification.

Compile the README and guide programs in fresh applications with the
stated features. Compare the results with the printed notes, assertions
and errors in each lesson. Check links in both GitHub and the packaged
README. Rustdoc alone leaves these Markdown programs untested.

### Check an external consumer separately from the source workspace

Give the test application its own lockfile and target directory.
Use the absolute path to the checkout under review. The empty
`[workspace]` table keeps this package independent of any parent workspace.

Create a separate scratch package with `cargo new --bin mt-rs-maintenance-check`. Replace its manifest with the following, substituting the absolute path to the checkout.

```toml
[package]
name = "mt-rs-maintenance-check"
version = "0.0.0"
edition = "2021"
publish = false

[workspace]

[dependencies]
music-comp-mt = { path = "/absolute/path/to/mt-rs/crates/mt", default-features = false }
```

Use this program as `src/main.rs` to check the public note-producing API.

```rust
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
```

Run these commands from the consumer root with a fresh Cargo home and target directory.

```text
cargo +1.91.0 generate-lockfile
cargo +1.91.0 run --locked
```

Initial resolution requires registry access. Cargo writes the consumer’s own lockfile. Preserve the source workspace lockfile and any ancestor manifest. A missing cached dependency can stop an offline build. Keep each diagnostic attempt separate and record the exact inputs, output and exit status.

Enable `midi` or `serde` on the dependency when needed. The consumer’s `--no-default-features` flag leaves explicitly enabled dependency features active. A JSON consumer also declares `serde_json`.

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

For 0.9.0, check the version in [the library](../../../../crates/mt/Cargo.toml),
[the CLI](../../../../crates/mt-cli/Cargo.toml) and the CLI’s requirement on
`music-comp-mt`. All three should say `0.9.0`. Keep `midi` and `serde`
enabled on that dependency.

[Check the registry dependency](../../../discrete-maths-development.md#registry-handoff)
and verify both packages from a clean checkout.

```sh
make package-check
```

It invokes `cargo package --workspace --all-features --locked`. Inspect both actual `.crate` archives and their normalized manifests, generated locks, README, license, source/data/example inputs and VCS metadata. Cargo describes the VCS metadata as a best-effort snapshot, so its commit label alone does not prove the archive contains those reviewed bytes; compare the required source and data inputs with the reviewed commit as well ([Cargo package reference](https://doc.rust-lang.org/cargo/commands/cargo-package.html)). The CLI archive must have a registry-shaped library dependency and the expected compatible version/features, not a local-only path/patch. Its generated lock's library checksum is compared with the actual matching library archive produced by the same toolchain. Record exact 1.91 and current-stable archive hashes separately: different Cargo versions need not generate byte-identical archives.

`cargo publish --dry-run` is a separate native operation. A leaf-library dry run can succeed while a CLI dry run still needs the new library to be visible in the registry. The workspace package method verifies the unpublished workspace together. Dirty-candidate or `--no-verify`/`--list` runs have narrower evidence and do not establish clean source package acceptance. The explicit publish dry-run target runs the real commands in dependency order; it is not a routine prerequisite and it never proves a real publication occurred.

Before publication, confirm exact version/commit/lock, current advisories and reachability, all native/CI results, both final clean packages, README/manual routes and release notes. Rebuild packages after the final documentation commit: a pre-documentation package hash is not the final archive's identity. Packaged README links to the checked-in skill must use a verified published source destination when the docs directory is absent inside the crate. Source-relative links and registry README rendering have different bases.

Publishing, tag/branch updates and GitHub release creation are deliberate external actions under the user's authority. Inspect current automation before pushing; use the intended remote explicitly. This repository's broad `make push` utility historically targets several remotes and tags. It is unsuitable when authorization names only one remote. After actual publication, verify registry version/metadata, downloaded archive hash, an external clean consumer and installed CLI version/behavior, then reconcile source/tag/main/GitHub release identities. A Git tag or a green dry run alone does not prove the crate is available and usable.

### Migrating older OTH octave numbers

Since 0.7 the public OTH constructors use scientific pitch notation.
C4 is MIDI 60. To preserve the sound of a pre-0.7 block number, widen
the unsigned value before subtracting one, then check the signed octave
range. For example, old C block 4 becomes C3, still MIDI 48. Leave
absolute MIDI inputs unchanged.

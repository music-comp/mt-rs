# Independent CDC review of Project13 Arc00

## Verdict

No blocking defect found in the reviewed Arc00 changes at `80f6dccbbdc43b445b83660a1fa51fca8f7210b9`.

The implementation supports independent and connected voices, preserves the supplied relationships, and adopts their evaluation across the inspected named, diatonic, figured and OTH construction routes. The common catalogue and space interfaces preserve the checked released OTH behaviour. A00-01, A00-02, A00-03, A00-05, A00-06 and A00-07 pass independent review within the limits below. A00-04 remains open for the integration handoff and Duncan's decision. User acceptance, publication approval and project closure remain separate decisions.

No severity-ranked corrective finding is raised. There is no source change requested by this review.

## Reviewed state

- Source clone `/private/tmp/mt13-kickoff.Bcc4cT/cdc00` was clean at opening and after verification.
- Source head was `80f6dccbbdc43b445b83660a1fa51fca8f7210b9`.
- The four reviewed commits after `0b50f66674f48339b1c13230216ac80bb2d8be00` were `7a8753fe`, `a56b437d`, `c21497f7` and `80f6dccb`.
- The isolated planning checkout was clean at `5f020a0e2ef3ba149acda7f66870cd828bb7fcd9`.
- Read both AGENTS.md files, the Project13 plan, mathematics register, Arc00 plan and ledger, all five slice ledgers, the construction audit evidence and the later construction and space reports and clients.
- Used the code-review and Rust guidance, with the identity and shared-rule design guidance.
- Runtime was Rust `1.95.0`, host `aarch64-apple-darwin`. Repeated the four Arc00 integration suites on Rust `1.91.0`.
- All Cargo commands used `--offline --locked`. No network operations, delegation, source edits, Git mutations or external actions were performed.

## Row-by-row result

| Row | Independent verdict | Evidence and boundary |
|---|---|---|
| A00-01 | Pass | `chord_stacks` and `voice_recipes` passed with all features, without default features and on 1.91.0. The tests cover varied sizes, repeats, spelling-sensitive generation, mixed and signed steps, separate system context, invalid references, accidental limits and register failures. `chord/stack.rs:249`, `chord/stack.rs:267`, `chord/recipe.rs:104` and `chord/recipe.rs:276` retain the relevant validation and evaluation boundaries. |
| A00-02 | Pass for the inspected generation routes | Named constructor and setters store shared instructions. Ordered and rooted recognition derive from the same vocabulary. Scale-selected thirds are retained before naming. Figures become intervals from the given bass. DyadPair keeps two independent starts. OTH class and registered construction use the shared fixed-slot evaluator. The independent audit replay passed 35 ordered and 35 original-root recipe recoveries, 1,176 scale-degree comparisons and 456 selected OTH voicing comparisons. |
| A00-03 | Pass | Packaged and verified the crate, then ran the extracted-package clients and all three extracted examples. The named-output replay passed all 24,192 checks against published 0.9.0. The `chord_stacks` example matched the archived C-major result exactly. The provider resolved once at 0.2.0 and its actual source supplies the required operations. |
| A00-04 | Review complete, row remains open | Independent source inspection and replay are complete for this report. No source or integration branch was changed. The root coordinator records the handoff and remaining scope in the [composition report](closing-report.md). Duncan owns acceptance. |
| A00-05 | Pass | The three readings preserve the exact initial voices while producing the three different edited answers. The external client retains a fourth construction that agrees with the chain before and after the edit while keeping distinct instructions. The extracted `which_notes_follow_c` output exactly matches the original study. `chord/recipe.rs:153` rejects an unsupported chain conversion and `chord/recipe.rs:174` permits edits only to independent starts. |
| A00-06 | Pass | `chord_traits` and the extracted external client demonstrate generic access from top-level musical types, borrowed stored recipes, checked content projection and a downstream type's own trait implementation. Content-only observations are not assigned an invented generator. `chord/traits.rs:28` and `chord/traits.rs:78` separate these promises. |
| A00-07 | Pass | `harmonic_spaces` passed all eight tests on both toolchains and with and without default features. The extracted client compares all 228 indexed tetrads and neighbour lists, BaseSpace JSON, 30 formal dyads, 228 pair labels and all held-partner neighbourhoods with released 0.9.0. Generic tests retain repeated occurrences, borrowing and isolates, distinguish invalid endpoints and self-loops, cover all mode variants and all P/L/R neighbours, and preserve the 1,824-state voicing catalogue with eight states for D minor seventh. |

All source anchors in this report are relative to `crates/mt/src/`.

## Construction and space inspection

The substantive difference from the earlier audit is that named recipes now choose written steps before deriving their semitone view. `chord/named.rs:16` owns that vocabulary. `chord/mod.rs:139` exposes the retained instructions, and `chord/mod.rs:170` stores them. Recognition uses the vocabulary for both ordered and rooted lookup. The legacy inverted realisation at `chord/mod.rs:432` remains a separate placement operation and was checked against the released client.

`harmony/diatonic.rs:47` uses registered alternate scale degrees and stores the resulting thirds. `figured_bass/mod.rs:163` supplies the common-bass relationships before rendering. `oth/dyad.rs:191` preserves separate starts for a pair. `quintal/stack.rs:171`, `quintal/constructors.rs:29` and `oth/voicing_space.rs:478` consume the fixed-slot shared evaluator. I found no additional construction bypass in those inspected routes.

`harmony/space.rs:120` and `harmony/space.rs:134` preserve input occurrences and delegate graph construction to the provider. `quintal/base_space.rs:48`, `oth/dyad_space.rs:99` and `oth/held_dyad_space.rs:47` expose the original indexed musical values. `oth/voicing_space.rs:167` exposes a catalogue without inventing a canonical undirected relation. That distinction matches its directed actions and family-specific state semantics.

The new CommonPracticeSpace supplies degree collections and an explicit symmetric relation. It does not infer harmonic function or assert that every seventh chord establishes tetradic organisation. The 24-member P/L/R catalogue is a separate vocabulary. Existing mathematical operations remain in discrete-maths in the changed routes and new tests inspected here.

## Independent command evidence

All commands below were run from the isolated source clone. Each completed with exit status zero.

```text
cargo test --workspace --all-features --offline --locked
cargo test --workspace --offline --locked --quiet
cargo test --offline --locked -p music-comp-mt --no-default-features --test chord_stacks --test voice_recipes --test chord_traits --test harmonic_spaces --quiet
cargo +1.91.0 test --offline --locked -p music-comp-mt --all-features --test chord_stacks --test voice_recipes --test chord_traits --test harmonic_spaces --quiet
cargo package --offline --locked -p music-comp-mt
cargo tree --offline --locked -i music-comp-discrete-maths
git diff --check 0b50f666..HEAD
```

Both workspace test runs passed, including the 78 library doctests and CLI tests. The default workspace run unifies the CLI's serde and midi dependencies. The explicit library-only no-default-features run separately passed 25 Arc00 tests. The 1.91.0 all-feature run passed 27 Arc00 tests.

Package verification extracted and compiled 216 files. The inverted and spelling-sensitive legacy comparison ran from the checkout, while the voice and space clients used the extracted package alongside the registry release.

The following clients each completed successfully.

```text
cargo run --offline --locked --manifest-path .worktrees/planning/project13-foundations-of-music-theory/arc00-chord-stacks/slice01-shared-construction/artifacts/replay/Cargo.toml
cargo run --offline --locked --manifest-path .worktrees/planning/project13-foundations-of-music-theory/arc00-chord-stacks/slice02-construction-audit/artifacts/probe/Cargo.toml
cargo run --offline --locked --manifest-path .worktrees/planning/project13-foundations-of-music-theory/arc00-chord-stacks/slice04-voice-recipes/artifacts/client/Cargo.toml
cargo run --offline --locked --manifest-path .worktrees/planning/project13-foundations-of-music-theory/arc00-chord-stacks/slice05-harmonic-spaces/artifacts/client/Cargo.toml
```

The voice client passed 960 named-chord JSON exchanges. The construction audit also reported the concrete current parse `C<5> -> D7sus4/C -> D Suspended4 Seventh inversion 3`. I independently observed this output. Unsupported compact grammar remains explicitly bounded in the public API.

Ran the voice client with `--example which_notes_follow_c` and `--example chord_stacks`, and the space client with `--example neighbours_of_c`. Their stdout matched the [player study](slice03-shared-language/artifacts/results.txt), [C major study](slice01-shared-construction/artifacts/c-major.txt) and [space study](slice05-harmonic-spaces/artifacts/study.txt). Direct `diff -u` comparisons with Slice03 results, Slice01 C-major output and Slice05 study output were all empty with exit status zero.

## Provider evidence

Cargo resolved a single registry `music-comp-discrete-maths 0.2.0`. Inspected its actual cached source under `/Users/oubiwann/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/music-comp-discrete-maths-0.2.0/`.

The shared evaluator uses `traversal.rs:70` for integration, `traversal.rs:83` for differences and `traversal.rs:104` for cyclic walking. Written spelling and scale-degree movement use cyclic operations and PeriodicScale. The graph wrapper uses `graph.rs:109` for checked edges and `graph.rs:125` for pair evaluation. Set exchange, combinations and rooted signatures are supplied in `finite.rs`. These source checks corroborate the register's ownership claims for the reviewed uses. This review did not rerun the provider's own full test suite or audit every existing arithmetic operation elsewhere in mt-rs.

## Assessment of CC evidence

Read the updated [CC construction report](slice04-voice-recipes/artifacts/cc-construction-check.md). Its construction-route conclusions agree with my source inspection. I independently repeated its construction-audit replay and the relevant tests as part of the wider suites. Its corrected D7sus4/C account matches my observed parse. The CC report is corroborating evidence and was not used as a substitute for independent verification.

## Limits and remaining authority

This is a change-focused review of the four Arc00 commits, the relevant surrounding contracts and the supplied downstream studies. It does not certify every historical grammar interpretation, every possible signed coordinate, every specialist operation or all prior test arithmetic. The compatibility clients establish their enumerated output and wire cases. The strict compact grammar intentionally changes some permissive parser results and is documented and tested, so the legacy output comparisons should not be described as universal parser equivalence.

No fresh Clippy, standalone rustdoc build, cross-platform run or complete provider-suite run was performed in this review. Compiled doctests and package verification passed. No local source or planning changes were made, and this result applies only to the pinned revisions above. Integration, release selection, publication and Duncan's acceptance remain outside this review.

# Slice01 · Independent CDC verification

**31 December 2026 · Pass.** All eight Slice01 criteria pass on the reviewed integrated source and reconciled evidence. No source repair is required. Root may close this slice after preserving the reviewed CC records and this verification in its canonical planning home. This verdict does not close Arc01, accept Arc00 or authorize publication.

CDC reviewed in `/private/tmp/mt13-kickoff.Bcc4cT/cdc01` only. Source was clean at `fccdcf6dacb94017c33e1d7a1eec2c31d039a610`. Private planning was `6f3cad5d4c31dbeeff8114ddeb17aac7974cfefb`. Both AGENTS.md files and the issued open set governed the review. CC authored the candidate and root integrated it with the documented simplification and lesson edits. CDC authored no source repair. This is independent source review and reproduction in the commissioned two-contributor workflow.

## Source review

Inspected the complete six-file diff against `80f6dccbbdc43b445b83660a1fa51fca8f7210b9`. The change stays within assigned note paths, registered-note tests, public comparison tests, runnable lesson and example index. No public API, serde shape, dependency, parser grammar or interval semantics changed. The root simplification in `note_from_spelling_and_absolute` preserves the provider-owned offset operation. The cached PeriodicScale has a stable static collection and no self-referential storage. Fixed periods, canonical starts and bounded parser inputs justify its internal invariant checks.

The coordinate and alteration paths use `PeriodicScale::shift`, `integrate`, `differences` and `translate_with_carry`. Musical lookup tables retain letter offsets and spelling policy. The exhaustive register test explicitly identifies its provider correlation. Independent literal expectations remain in the new public tests and the pre-existing signed/extreme musical regressions. Unrelated historical arithmetic was not rewritten or presented as newly adopted mathematics.

The checkout and fresh downstream client each resolve one registry `music-comp-discrete-maths 0.2.0`. Both lockfiles give checksum `76b42580c97314ec6650fa9f227e53b4877abc92eb74ec38fdcc379320a8aa2c`. The ownership register identifies provider tag `8aa82260acb8352100c041dd85f25df7531a9b37`. No local patch or provider upgrade was used.

## Independent reproduction

All commands below exited zero in the isolated CDC checkout. The local default compiler was Rust 1.95.0 on aarch64-apple-darwin. The feature matrix means default features, `--features midi`, `--features serde` and `--all-features`.

| Command or inspection | Observed result |
|---|---|
| `cargo test --offline --locked -p music-comp-mt --test one_key_two_names` with the feature matrix | Four tests pass in each configuration. Literal fields, ASCII/Unicode spelling, structural versus sound equality, aliases, overflow and pitch-only failure distinctions pass. |
| `cargo test --offline --locked -p music-comp-mt --lib note:: --all-features` | Twenty tests pass, including the exhaustive registered-note population and signed/extreme coordinate regressions. |
| `cargo test --offline --locked -p music-comp-mt --doc` with the feature matrix | Seventy-eight doctests pass in every configuration. |
| `cargo run --offline --locked -p music-comp-mt --example one_key_two_names` | B3, Cb4 and C♭4 retain their entered names and give sound 59. F4 gives 65. B#3, B♯3 and C4 give 60. The prediction, accidental variation, missing-register distinction and canonical B3 information loss are present. |
| `cargo package --offline --locked -p music-comp-mt` | Clean package verifies, with 218 files. No allow-dirty exception was needed. |
| `cargo package --offline --locked -p music-comp-mt --list` | Both the new example and integration test are included. |
| `cargo run --offline --locked --manifest-path target/package/music-comp-mt-0.9.0/Cargo.toml --example one_key_two_names` | Extracted package runs the same lesson. Its VCS metadata identifies the exact integrated commit. |
| Fresh `target/cdc-client` Rust application against the extracted package | All seven literal registered notes, ASCII/Unicode variation, pitch-only and malformed-input limits pass. Initial offline resolution and execution pass. |
| Fresh-client locked Cargo tree and lock inspection | One registry provider with the version and checksum stated above. |
| Preserved `artifacts/release-check` Cargo application in default and midi modes | Every enumerated letter, i8 accidental and u8 octave agrees with registry 0.9.0. Its signed-parser samples, MIDI names and sharp/flat spellings also agree. |
| Direct comparisons of packaged README and example with checkout files | Byte-identical. |
| New example-index link and existing README source targets | Local targets exist. Packaged README retains absolute release-branch URLs and does not imply candidate publication. |

The fresh-client commands were `cargo run --offline --manifest-path target/cdc-client/Cargo.toml` and `cargo tree --offline --locked --manifest-path target/cdc-client/Cargo.toml -i music-comp-discrete-maths`. Its independent Rust literals supply musical expectations rather than another coordinate formula. The release comparison commands use the manifest at `.worktrees/planning/project13-foundations-of-music-theory/arc01-one-key-two-names/slice01-read-and-compare/artifacts/release-check/Cargo.toml`, with and without `--features midi`.

## Evidence reconciliation and row verdicts

Reviewed the completed CC findings, results, ledger and closing report in the isolated `cc01` planning slice. Those records describe baseline `80f6dccb` plus candidate changes and distinguish implementation attestation from independent acceptance. Reviewed root's [integrated replay](artifacts/integration.md), which identifies `fccdcf6d`, its source adjustments, full workspace checks and minimum-toolchain replay. The integrated source was reviewed and independently exercised here rather than inheriting the CC candidate verdict.

| Row | Verdict | Evidence and limits |
|---|---|---|
| S01-01 | pass | Public feature-matrix tests, checkout lesson, packaged lesson and independent literal client reproduce all seven inputs and their distinct identity fields. |
| S01-02 | pass | Public tests distinguish C from C4 and H4, preserving InvalidPitch outcomes and pitch-only Note display. |
| S01-03 | pass | Source/provider trace, locked resolution, twenty affected unit tests and packaged release comparison confirm bounded adoption and retained behavior. Exhaustive provider-consumer checks are not claimed as independent mathematical proofs. |
| S01-04 | pass | Runnable example and focused documentation have one lesson home and retain prediction, explanation, spelling variation and loss case. |
| S01-05 | pass | CC findings account for N01–02, N06–12, N16–17, U01 and L01 without a parity claim. Public tests independently check MIDI 61 as C♯4 and the existing descending spelling route as Db at the same sound. Existing acoustics definitions support the limited N10/N17 contract descriptions. Sorting, duplicate policy, fractional input and requested-destination respelling remain explicit gaps. |
| S01-06 | pass | Independent four-feature tests, four-feature doctests, affected note unit tests and default/midi registry comparison pass. Root's integrated replay separately records full workspace default/all-feature tests, fmt, Clippy, rustdoc and Rust 1.91.0 checks. These latter gates are root-attested evidence, not CDC reruns. CC also records both toolchains and example feature states for its candidate. |
| S01-07 | pass | Independent clean packaging, extracted study, fresh literal consumer, provider check, package identity and static link review pass. No network reachability or publication claim is made. |
| S01-08 | pass | The complete eight-row CC walk, actual integrated diff, independent reproduction and scoped successor handoff reconcile. Root must preserve these records together in the canonical slice home. |

No binding criterion was dropped. The review did not conduct a whole-crate mathematics audit, validate all Tonal contracts or independently rerun the full workspace/MSRV gates. The limits above are explicit and do not invalidate the scoped checks.

## Bubble-up and Slice02 handoff

A01-01 is satisfied by this increment. The opening portions of A01-05, A01-06 and A01-08 are verified. Keep their remaining arc-wide obligations open. A01-02–04 belong to the already planned boundary increment. A01-07 still needs the two increments composed on one integrated revision and arc-level review.

Slice02 extends the same example and public test file. Existing `Pitch` parsing followed by `u8::try_from(registered.octave)` provides checked narrowing without a new public API. Teach B♯2 at 48 versus C4 and B♯3 at 60. Check MIDI edges C-1/G9 and adjacent failures Cb-1/G#9. Show negative and 256 written octaves failing Note narrowing separately from valid parser sound, and preserve signed-parser overflow errors. All expected sounds remain literal musical values.

Arc02 receives B3/F4 and C♭4/F4 with spelling, written register and sound intact. Written inversion remains unresolved there. Root's E𝄫 glyph observation remains an Arc03 syntax consideration, with Ebb and E♭♭ as existing accepted spellings. This slice makes no syntax change or acceptance decision for that successor.

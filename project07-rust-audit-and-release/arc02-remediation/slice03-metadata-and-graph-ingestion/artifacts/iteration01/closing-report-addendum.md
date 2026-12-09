# P07-A02-S03 refinement 1 — candidate attempt 2 close

This is the current refinement addendum to the preserved original assignment close. It records this bounded correction without rewriting the initial assignment, candidate-1 review, failed gate, retrospective, issued prompts, or prior reports. CC's evidence is attested; CDC has not accepted this candidate.

## Assignment and exact return

- Refinement prompt: `cc-prompt-iteration01.md`, issued from planning snapshot `8a9b7dc771d27e03f11ee1dcc28830ae215e50be`, SHA256 `9da3934031c2dbf79566937f295355e67055c6ce52ec51525f5671d5c558451e`. This was refinement 1 of the same five-refinement limit, candidate attempt 2.
- Source: `/Users/oubiwann/lab/music-comp/mt-rs/.worktrees/release-0.7.x`, branch `release/0.7.x`, base `87f3d086df0ca023aa904a87db2cde8c0ff364da`.
- Candidate-1 overlay was preserved, never reset, and fully revalidated before edits: all 164 files matched its sizes and hashes; candidate-1 source tree and patch remain `141fd62f920e7bdae182195208fafafb333a9c19eeb110b8826b7dd674e28c8c` and `ded5e38bba3ad9ff0c7b5e3b6479f546f7a352b30ce3440c026e626151fd6f96`. Ignored `Cargo.lock` is unchanged at SHA256 `bd95283d10270f39e6711b8757e9b982cfcc0b4626337aa0d661ecac6693bedd`.
- Returned candidate has 164 source files; CC path-NUL-raw-SHA256 digest `f23d9621f1af06a985a794a76a226b6bf7feb43799c3b3866d625f48a4ec0751`; worktree patch SHA256 `4aac1feefeaf044ffee9d5d490a9db23ac6473e20f1123444ea516ed53e55b7f`. Root should pin this exact candidate using its standard identity framing before CDC inspection. Identity and all per-file lengths/hashes are in `artifacts/iteration01/candidate-identity.json`.
- At freeze the source worktree contains exactly the same eight modified allowlisted paths as candidate 1, with empty index and no untracked source files. Relative to candidate 1, only these three paths changed:
  - `crates/mt/src/quintal/modes.rs` — ParentScale type/new/root rustdoc only.
  - `crates/mt/tests/quintal/test_modes.rs` — exact target error/source, empty-cardinality check, and new metadata boundary tests.
  - `crates/mt/tests/quintal/test_base_space.rs` — one new metadata graph-shape/duplicate test.

The other five candidate-1 paths remain byte-identical: README, CLI source, quartal modes, quintal BaseSpace implementation, and quintal module re-exports. `artifacts/iteration01/self-review.json` and `candidate1-to-iteration01.diff` record this comparison. No production executable token, API signature, schema, feature, dependency, actual README fence, CLI input, graph algorithm, or source fixture changed.

## Delivered correction

- Parent query regressions now assert exact nested `DuplicatePitchClasses` and `PitchClassOutOfRange(255)` values and downcast their `Error::source()` to the same exact `QuintalError`; the `From` check remains. A valid root-0 empty pentatonic input asserts `WrongCardinality { expected: 5, actual: 0 }`.
- Serde regressions start from canonical valid records and cover all four short/long OthMode dependent arrays, the literal equivalent fractions 8/10, 1/2 and 1/3 against valid pentatonic/octatonic/chromatic parents, four actual multiset-collision orbit pairs with the entire other valid modes vector, a duplicate key in raw JSON from a canonical snapshot, and the pre-existing composite-invalid duplicate input as an ordinary negative.
- Parent factory/containment cases prove that a valid C# pentatonic is independently constructible but is rejected when embedded in canonical Q777; reversed Summit roots 5/0 normalize to 0/5; and two contained Q686 whole-tone parents with the same PCS but roots 2/0 both survive, normalized to 0/2.
- BaseSpace cases add a distinct successfully constructed but non-legal `[0,1,2,3]` vertex; independent one-row removal/addition; both-empty, chords-only-empty and adjacency-only-empty inputs; and a duplicate top-level key with otherwise canonical complete chords and adjacency. The existing sorted symmetric 0/1 isomorphic remap remains unchanged.
- ParentScale public prose now states that Diatonic root denotes the existing Ionian-template tonic; the factory validates the named pattern without asserting containment of an unspecified chord; `parent_scales` and nested `OrbitModes` separately establish target/representative containment; unordered factory input normalizes to the strict sorted wire set and exact unreduced `(4,n)` cache.

All added tests are in the two allowed existing test files and use the `metadata_` selector. No test was weakened. Candidate-1-to-current diff review shows only the exact old target-error assertion strengthening and the assigned additions.

## Fresh gates on returned bytes

All nine required commands ran serially from the source worktree with the candidate-owned target and unchanged lock. Every exit code was 0; there were no failing or unrun assigned gates.

| Command | Result | Preserved output |
| --- | --- | --- |
| `cargo test --workspace --all-features --locked` | 75 library unit + 86 coverage + 681 mt integration + 35 CLI unit + 6 CLI integration + 46 doctests passed | `artifacts/iteration01/workspace-all-features.log` |
| `cargo test -p music-comp-mt --no-default-features --locked` | 70 library unit + 86 coverage + 672 mt integration + 46 doctests passed | `artifacts/iteration01/no-default.log` |
| `cargo test -p music-comp-mt --no-default-features --features midi --locked` | 75 library unit + 86 coverage + 672 mt integration + 46 doctests passed | `artifacts/iteration01/midi.log` |
| `cargo test -p music-comp-mt --no-default-features --features serde --locked` | 70 library unit + 86 coverage + 681 mt integration + 46 doctests passed | `artifacts/iteration01/serde.log` |
| `cargo test -p music-comp-mt --all-features --locked` | 75 library unit + 86 coverage + 681 mt integration + 46 doctests passed | `artifacts/iteration01/mt-all-features.log` |
| `make lint` | Format, default Clippy and all-feature Clippy passed | `artifacts/iteration01/make-lint.log` |
| `make docs` | Library and CLI rustdoc generated; doc warnings denied by native target | `artifacts/iteration01/make-docs.log` |
| `cargo test -p music-comp-mt --all-features --locked metadata_ -- --nocapture` | 11 passed, 670 filtered in debug | `artifacts/iteration01/metadata-debug.log` |
| `cargo test -p music-comp-mt --all-features --locked --release metadata_ -- --nocapture` | 11 passed, 670 filtered in release | `artifacts/iteration01/metadata-release.log` |

Both profile-specific runs select all 11 metadata tests, including all new feature-gated serde tests, with a nonzero population. The workspace/all-feature and serde-only states also select all five new metadata test functions; no-default and MIDI include the exact non-serde factory/error test. The full structured command/output receipts are in `artifacts/iteration01/native-results.json`.

Direct coverage was **not rerun** under this tests/rustdoc-only correction, as the issued prompt allows retention after byte-level equivalence review. Candidate 1 independently reproduced 95.49% lines (95.92% regions, 97.11% functions); this remains candidate-1 evidence only. Candidate-1 README/CLI public runs remain applicable because those input files and production executable bytes are byte-identical. Historical graph geometry remains historical and not a new run; graph production implementation and topology are unchanged. CDC must decide whether this bounded retention rationale is sufficient.

## Last-edit caller projections

After the last source edit, the two exact whole-tracked-source queries were rerun, exit 0, and their complete output bytes and SHA256s retained:

- Metadata expression from `artifacts/queries.json`: 344 hits across the same 8 paths, `metadata-callers.log`, SHA256 `see query-reconciliation.json`.
- Graph expression from `artifacts/queries.json`: 283 hits across the same 38 paths, `graph-callers.log`, SHA256 `see query-reconciliation.json`.

No new caller path appeared; changed hit populations are localized to the permitted tests and four ParentScale rustdoc matches. Baseline replay remains 162/245. CDC's candidate-1 replay observed 302/275. The preserved prior CC current logs say 280/264 and were already found stale by CDC; this candidate records rather than hides that discrepancy. Exact path populations, hit counts, hashes, and the differences from those stale CC logs are in `artifacts/iteration01/query-reconciliation.json`. Original query outputs and CDC disposition artifacts remain intact.

## Nine-row CC proposal

These states are CC attestations, not CDC acceptance. The issued first five columns remain unchanged in the slice ledger.

| ID | Proposed state | Current evidence / remaining limit |
| --- | --- | --- |
| S01 | Proposed done | Pinned 87f/candidate-1 inputs and lock verified; full prompt and correction readback appended before edits; exact candidate-2 identity and current query receipts preserved. CDC to reproduce row and projection reconciliation. |
| S02 | Done, retain candidate-1 independent proof | All 56 rotations/52 modes and debug/release behavior already independently reproduced; current production bytes are unchanged. Candidate-2 workspace and profile gates pass. |
| S03 | Proposed done | Factory pattern/root tests, raw precedence, empty cardinality and exact lossless nested error/source are present and pass fresh feature states. CDC reproduction pending. |
| S04 | Done, retain candidate-1 independent proof | Complete parent ordered witnesses/ties remain; README and CLI bytes are unchanged. CDC may retain original outputs under exact-input review. |
| S05 | Proposed done | Exact wrong-length/equivalent-ratio, whole-vector collision, raw duplicate-key, valid standalone/non-containing and normalized contained-subset cases pass in debug/release and feature tests. CDC reproduction pending. |
| S06 | Proposed done | Added graph legality, independent vector shape, empty arrays and valid duplicate-key cases; old graph matrix/remap is preserved. CDC reproduction pending. |
| S07 | Proposed done | Narrow ParentScale root/factory/containment prose corrected. README/CLI bytes are unchanged, so candidate-1 consumers remain the prior evidence; CDC review pending. |
| S08 | Done, retain candidate-1 coverage proof | All nine fresh assigned commands pass. Candidate-1 95.49% floor is retained by the issued unchanged-executable and unchanged-input rule, not represented as fresh candidate-2 coverage. |
| S09 | Open | This report and candidate identity are ready for root pin. CDC must review returned source/tests, independently reproduce and reconcile all rows, then issue its verification and retrospective. No acceptance/integration/release is claimed. |

## Durable evidence inventory and history

New durable refinement files under `artifacts/iteration01/`: `candidate-identity.json`, `self-review.json`, `candidate1-to-iteration01.diff`, `query-reconciliation.json`, `native-results.json`, the complete two query logs and their stderr receipts, all nine native gate logs, and this closing addendum. Existing `artifacts/cc-intake.md` contains the appended pre-edit refinement reading/readback. The slice `ledger.md` retains the first five columns of all nine rows and now updates only status/evidence/notes. All candidate-1 logs, correction prompt, failed independent gate, retrospective, and reports remain at their original paths.

No generated target binaries or reconstructible compiled public-consumer binaries are included as durable evidence. No Git staging, commit, reset, stash, push, publication, root-main mutation, or external action was performed.

## Bubble-up to the arc

1. **A11 delivery and integration state:** the accepted candidate-1 implementation remains intact, and this refinement supplies the exact portable serde/graph/factory regressions and ParentScale public clarification required by the failed candidate-1 gate. The candidate is frozen on `release/0.7.x` at the identity above. Root owns pinning; CDC acceptance and later integration are still pending.
2. **Unanticipated dependency or scope change:** none. Work stayed in the two existing test files plus ParentScale type/new/root rustdoc. No new API, behavior, dependency, feature, schema, caller, fixture, or test home was introduced.
3. **Specified work and remaining owners:** all nine Slice03 rows are represented above, with S09 open for independent review. S02/S04/S08 retain their prior independent status/evidence where exactly unchanged; S01/S03/S05/S06/S07 are proposed by CC after this correction and remain subject to CDC. Core RUST-003, P02/P08, RUST-004, RUST-011, later examples/package work, Arc02 closure, release and Operator decisions remain with their existing owners.

## Explicit freeze and ownership return

At `2026-12-09`, CC stopped all source mutation and all builds/tests against `.worktrees/release-0.7.x/target`. The source worktree remains at base `87f3d086df0ca023aa904a87db2cde8c0ff364da` plus the exact eight-path overlay; index is empty, no untracked source is present, and the ignored lock is unchanged. Exclusive `.7` source/target ownership is returned to root now for candidate pinning and independent CDC review. CC makes no independent acceptance claim.

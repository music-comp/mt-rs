> Current return: the complete refinement1/candidate2 close appears in the current section below. The preceding candidate1 close is preserved historical attestation; candidate1 was not accepted. Root consolidated the current CC-attested record on 2026-12-09; CDC independently verifies that editorial consolidation. Exact reviewed source is now integrated/pushed as `89a727e7455292b350a92fdb9b397129194b61ee`; the root readback below is distinct from the preserved proposed-close chronology.

# Slice03 closing report — CC candidate, proposed for independent review

Status: CC implementation and self-review complete; source and `.7/target` are frozen and handed back to root for candidate pinning and CDC review. This is an attested proposed disposition, not independent acceptance, integration, release or project closure.

## Assignment and candidate identity

Implemented Project07 / Arc02 / Slice03, criterion A11, under immutable issued assignment `cc-prompt.md` (planning snapshot `3e63f6f610dbd91db74ecb884e174fd4ddae0748`; prompt SHA256 `a97390270c1683b343e2843331fad831006b5d2a4504ba2f95d17df14e4c4d21`). Source checkout: `/Users/oubiwann/lab/music-comp/mt-rs/.worktrees/release-0.7.x`, branch `release/0.7.x`, base HEAD `87f3d086df0ca023aa904a87db2cde8c0ff364da`. Ignored `Cargo.lock` SHA256 remains `bd95283d10270f39e6711b8757e9b982cfcc0b4626337aa0d661ecac6693bedd`.

Final working-tree status contains exactly these eight modified, allowed source paths and no untracked source files:

- `/Users/oubiwann/lab/music-comp/mt-rs/.worktrees/release-0.7.x/crates/mt/src/quintal/modes.rs`
- `/Users/oubiwann/lab/music-comp/mt-rs/.worktrees/release-0.7.x/crates/mt/src/quintal/base_space.rs`
- `/Users/oubiwann/lab/music-comp/mt-rs/.worktrees/release-0.7.x/crates/mt/src/quintal/mod.rs`
- `/Users/oubiwann/lab/music-comp/mt-rs/.worktrees/release-0.7.x/crates/mt/src/quartal/modes.rs`
- `/Users/oubiwann/lab/music-comp/mt-rs/.worktrees/release-0.7.x/crates/mt-cli/src/cli.rs`
- `/Users/oubiwann/lab/music-comp/mt-rs/.worktrees/release-0.7.x/crates/mt/tests/quintal/test_modes.rs`
- `/Users/oubiwann/lab/music-comp/mt-rs/.worktrees/release-0.7.x/crates/mt/tests/quintal/test_base_space.rs`
- `/Users/oubiwann/lab/music-comp/mt-rs/.worktrees/release-0.7.x/README.md`

Per-file hashes, the binary patch hash, and the all-tracked-file worktree digest are recorded in `artifacts/candidate-identity.json`. The digest is `ed3a1ddbfc8a935bc6f03684e8824574f7d16a927fb187b4cfa099ee4ff49a43`; patch SHA256 is `ded5e38bba3ad9ff0c7b5e3b6479f546f7a352b30ce3440c026e626151fd6f96`. Root should independently pin these exact bytes before CDC reads the source.

## Delivered changes

`OthMode::new(Orbit, u8)` now derives both arrays and rejects indices above three with `ModeError::InvalidRotation`. It retains all 56 standalone indices, first-rotation deduplication, 52 canonical modes, and existing display behavior. In particular Q686 rotation 2 is valid, has the same arrays as rotation 0, and displays M3.

`ParentScale::new` validates root, exact `usize` cardinality, raw pitch-class range, duplicates and named pattern in the assigned precedence. It stores no independently writable cache; coverage remains exact unreduced `(4, cardinality)`. Shared search templates preserve default template/root ties, including the root-1 Octatonic tie; Chromatic is a constructor-only pattern. `parent_scales` now validates raw targets and returns `ParentScaleError`, preserving the underlying `QuintalError` source. The two CLI result call sites add context and preserve actual outputs.

OthMode, ParentScale and OrbitModes deserialization validate dependent fields against canonical factories/snapshots. ParentScale's unordered factory and strict sorted wire form are distinct. OrbitModes requires the exact canonical modes vector and keeps an empty or validated non-exhaustive contained parent subset, sorted by the nested-subset key. BaseSpace wire input is returned only when its validated vertices/order and adjacency equal the canonical indexed graph; graph algorithms are unchanged. Quartal docs and README explain normalized sorted-set modal facts, named stack order and physical MIDI direction separately. No dependency, version, schema, public export DTO or parser behavior was added.

New cases stay in existing tests. They cover independent formulas for 56 rotations, all pattern/type/root combinations and precedence, exact ordered 13/16/20/20 parent witnesses and all 14 counts, strict serde positives/negatives and subset identities, all 14 canonical serde snapshots, and canonical graph mutations/round-trip. Existing quartal tests already compare all 14 wrapper mappings.

## Gates and public consumers

All commands below ran from the source checkout with the unchanged lock. The records preserve complete useful output; `metadata_` tests selected six boundary tests in both profiles.

| Command | Result | Evidence |
|---|---|---|
| `cargo test --workspace --all-features --locked` | Exit 0; mt integration 676/676, CLI unit 35/35, CLI integration 6/6, doctests 46/46 | `artifacts/final-workspace-all-features-postcases.log` |
| `cargo test -p music-comp-mt --no-default-features --locked` | Exit 0; 671 integration, 46 doctests; no unused-import warning after scoped import fix | `artifacts/final-mt-no-default-postwarning.log` |
| `cargo test -p music-comp-mt --no-default-features --features midi --locked` | Exit 0; 671 integration, 46 doctests; no unused-import warning | `artifacts/final-mt-midi-postwarning.log` |
| `cargo test -p music-comp-mt --no-default-features --features serde --locked` | Exit 0 after final serde cases; 676 integration, 46 doctests | `artifacts/final-mt-serde-postcases.log` |
| `cargo test -p music-comp-mt --all-features --locked` | Exit 0 after final serde cases; 676 integration, 46 doctests | `artifacts/final-mt-all-features-postcases.log` |
| `make lint` | Exit 0 after final changes; format, default Clippy and all-feature Clippy passed | `artifacts/final-make-lint-postcases.log` |
| `make docs` | Exit 0; generated library and CLI docs with rustdoc warnings denied. Later changes were tests-only. | `artifacts/final-make-docs.log` |
| `cargo llvm-cov --workspace --all-features --locked --summary-only --fail-under-lines 90` | Exit 0; 95.49% lines, 95.92% regions, 97.11% functions; mt integration 676/676, CLI unit 35/35, CLI integration 6/6 | `artifacts/final-coverage-postcases.log` |
| `cargo test -p music-comp-mt --all-features --locked metadata_ -- --nocapture` | Exit 0; 6 selected, 670 filtered | `artifacts/final-metadata-debug-postcases.log` |
| `cargo test -p music-comp-mt --all-features --locked --release metadata_ -- --nocapture` | Exit 0; 6 selected, 670 filtered | `artifacts/final-metadata-release-postcases.log` |

The post-case six-process CLI harness passed `oth modes`, `oth modes --orbit Q686`, Q777 and Q686 parent queries, unfiltered parent counts, and `oth export`. Its artifact checker independently derives and compares all 14 ordered parent lists from the retained pattern templates, each of the 14 records, all 52 modes (rotation, steps, normalized-C PCs, opening interval and sharps-only spelling), counts and DTO keys. It records but does not bless the known `prime_form` label field owned by RUST-011. See `artifacts/cli_consumers.py` and `artifacts/cli-consumers.log`. All five complete actual README fences were separately compiled and run against the current all-feature library; see `artifacts/readme_consumers.py` and `artifacts/readme-smoke/readme-consumers-rustc.log`.

The independent mathematical oracle is retained at `../artifacts/metadata-prerequisites/oracles.json` (its method/provenance is in `derive_oracles.py`). Product source/tests contain no `include_str!`, absolute planning-fixture path or planning artifact dependency; complete numeric witnesses are literal data in an existing allowed test file. Current exact replay-equivalent caller projections are `artifacts/metadata-callers-current.log` (280 hits) and `artifacts/graph-callers-current.log` (264 hits); additions are limited to the authorized source paths and expected tests/docs/caller migrations.

For graph geometry, the accepted predecessor's separate CDC geometry probe parsed all 51,984 ordered-pair distances and 51,984 path counts, recording 228 vertices, 600 edges, diameter 8 and maximum geodesic count 1136. That evidence is historical and is not relabeled as a fresh execution. Current tests freshly round-trip the canonical 228-vertex/600-edge graph, compare degree distribution/connectivity/known distances and reject noncanonical wire inputs. BaseSpace graph construction, distance/geodesic algorithms, order and fixtures were not changed; strict deserialization returns the same canonical `Self::new()` graph. Retaining the historical all-pairs evidence is therefore bounded to that unchanged graph/algorithm dependency, subject to CDC confirming it.

## Failed attempts and repair history

- The first final workspace all-feature run selected 676 mt integration tests; 675 passed and the Q686 Display assertion failed because it omitted the unchanged orbit display's `[augmented]` label. The expected string was corrected; the complete workspace rerun passed. The mismatch and correction are recorded in `artifacts/cc-intake.md`.
- Before the final gate pass, one no-serde feature test compile reported `distance` as an unused import. It is now imported only under `#[cfg(feature="serde")]`; final no-default/MIDI gates passed without that warning.
- The first strengthened CLI oracle-checker attempt hit a Python `NameError` before comparing export records. The partial six-process attempt is retained as `artifacts/cli-consumers-oracle-failed1.log`; corrected code passed all six processes and the oracle comparison.
- The initial README Cargo harness failed to run offline with a lock-update requirement; its log remains `artifacts/readme-smoke/readme-consumers-cargo-attempt.log`. The actual current public fences passed using rustc with the exact current workspace-built all-feature rlib. Earlier harness setup and the first failed focused-test attempts are also recorded in `artifacts/cc-intake.md`; no failed assertion was weakened or silently dropped.

## Proposed nine-row reconciliation

These are CC attestations proposed for CDC reproduction. Full original criterion text and first five ledger columns remain unchanged in `ledger.md`.

| ID | CC proposal | Evidence and limitation |
|---|---|---|
| S01 | Proposed done — attested | Accepted 87f identity/lock; complete required read extents and source-cited contract readback precede edits; full original/current query outputs and dispositions in `artifacts/cc-intake.md` and caller logs. |
| S02 | Proposed done — attested | 56 independent rotation derivations, 52 distinct modes/14 snapshots, Q777/Q686 controls and invalid 4/255, including debug/release run; tests/logs above. |
| S03 | Proposed done — attested | Pattern/type/root sweep, precedence and usize-256 case, raw target source chain, non-OTH target, strict constructor/error behaviors; `test_modes.rs` and final feature/profile gates. |
| S04 | Proposed done — attested | Complete ordered 13/16/20/20 witnesses, exact root-1 Octatonic template tie and 14 counts; test literals and CLI independent oracle comparison. |
| S05 | Proposed done — attested | Real serde tests including factory/wire distinction, Chromatic and both Octatonic wire forms, Q686 rotation 2, all 14 snapshots, mode/parent duplicate/order/containment mutations, unknown/missing/type/cache controls. Independent CDC reproduction pending. |
| S06 | Proposed done — attested | Canonical graph equality and mutation matrix, 228/600 topology, degree/connectivity/known distance plus retained historical all-pairs geometry with explicit unchanged-algorithm rationale. CDC to reproduce/confirm retention. |
| S07 | Proposed done — attested | Both raw query callers migrated; full README fences, six CLI processes, complete 14/52/ordered-parent export oracle check and all-14 quartal mapping preservation. RUST-011 `prime_form` remains its existing owner's finding. |
| S08 | Proposed done — attested | Required workspace/four feature-state TEST gates, lint/docs/direct 90% floor and nonzero debug/release boundaries pass. Exact commands and populations above. |
| S09 | Open — CC close proposed, CDC gate pending | This report, inventory and bubble-up are complete; root owns pin/integration and CDC must independently inspect source, reproduce proof, reconcile all rows and write its verification/retrospective. No independent acceptance is claimed. |

## Durable artifact inventory

Slice-owned planning files updated/created: `ledger.md`, `closing-report.md`, `artifacts/cc-intake.md`. Durable evidence/scripts: `artifacts/candidate-identity.json`; `artifacts/metadata-callers-current.log`, `graph-callers-current.log`; all `artifacts/final-*.log` named in the gate table (including superseded attempt logs with their candidate caveats); `artifacts/cli_consumers.py`, `cli_consumers.py` outputs `cli-consumers-preoracle.log`, `cli-consumers-oracle-failed1.log`, and final `cli-consumers.log`; `artifacts/readme_consumers.py`; `artifacts/readme-smoke/readme-consumers-rustc.log` and its failed Cargo attempt log; baseline `queries.json`, source-revalidation and baseline/current caller logs; root's baseline public consumer/log/readback; and the original accepted metadata oracle. Existing five extracted `readme-smoke/src/*.rs` consumer sources are reconstructible from the README and harness. Do not include `readme-smoke/bin/fence*` compiled local binaries in durable planning inventory or staging.

No source file, prompt, oracle or protected worktree outside this exact assignment was changed. Root alone owns staging, commit and publication.

## Bubble-up to the arc

1. **Assigned capability (A11):** checked OTH mode and parent construction, typed raw-target failures, validated dependent serde and canonical indexed graph deserialization are implemented in the eight-path candidate on `release/0.7.x` based at 87f. Fresh native tests, feature gates, CLI/README consumers and 95.49% direct coverage pass. Candidate remains unpinned and awaits root's exact-byte pin plus CDC independent review.
2. **Unanticipated dependency or scope change:** none in product scope. The required graph all-pairs proof is retained from the accepted predecessor only because the graph creation/order, distance/geodesic algorithms, valid fixture and canonical bytes are unchanged; current wire tests independently show deserialization returns that same canonical graph. This exact retention rationale is exposed for CDC review. Extra time was used to strengthen the required export checker and serde boundary cases, without adding dependencies or source paths.
3. **Scope reconciliation and remaining owners:** all nine assigned rows received an explicit proposed state above; no opening row was silently dropped. S09 remains open until CDC's independent source/test/row review and retrospective. Root owns candidate pin/source integration and Git actions. Existing RUST-003 core and harmonization metadata, RUST-004 centrality, RUST-011 parser/`prime_form` label, and later examples/package items remain with their established arc owners. P08, whole audit/project acceptance, release work and Operator decisions remain open.

**Freeze/return:** CC has stopped all source mutation and `.7/target` build/test activity at the candidate identity recorded in `artifacts/candidate-identity.json`. Exclusive ownership is returned to root for pinning and then CDC review.

## Current return — refinement1 / candidate2

Root integration/readback,2026-12-09: exact independently accepted164-input tree `1a2bc4ecf169205be78de739f3fd3c109a592fcd0dff069da810fd730ab819cb` is committed/pushed as `89a727e7455292b350a92fdb9b397129194b61ee` on release/0.7.x. Clean source, all164 byte hashes and lock `bd95283d10270f39e6711b8757e9b982cfcc0b4626337aa0d661ecac6693bedd` match accepted candidate2; actual GitHub ref readback equals that commit. `artifacts/root-source-integration.json` records transport/CI scope. This accepts no additional finding, package, CI, project, release or Operator criterion.

Root-attributed editorial consolidation,2026-12-09: the full CC-attested current section is promoted below from the original submission preserved byte-for-byte at `artifacts/iteration01/closing-report-addendum.md` and planning `b5153044f2a00e0b61927ad8a96d4359e23db89c`. That artifact is historical submitted evidence, not a second current closing report. Root corrects the submission's mistaken phrase “accepted candidate-1 implementation”: candidate1 passed the named runtime checks but failed the independent nine-row acceptance gate. Root also clarifies that executable tokens, rather than compiled binary bytes or all production source bytes, are unchanged. The historical addendum is excluded from the supporting-artifact inventory of the current first-class close. Headings are nested here and the preserved freeze declaration precedes the three-part bubble-up. No source, test result, criterion, original artifact or independent verdict was changed; CDC reviews these root-authored clerical edits separately before acceptance.

This is the current refinement addendum to the preserved original assignment close. It records this bounded correction without rewriting the initial assignment, candidate-1 review, failed gate, retrospective, issued prompts, or prior reports. CC's evidence is attested; CDC has not accepted this candidate.

### Assignment and exact return

- Refinement prompt: `cc-prompt-iteration01.md`, issued from planning snapshot `8a9b7dc771d27e03f11ee1dcc28830ae215e50be`, SHA256 `9da3934031c2dbf79566937f295355e67055c6ce52ec51525f5671d5c558451e`. This was refinement 1 of the same five-refinement limit, candidate attempt 2.
- Source: `/Users/oubiwann/lab/music-comp/mt-rs/.worktrees/release-0.7.x`, branch `release/0.7.x`, base `87f3d086df0ca023aa904a87db2cde8c0ff364da`.
- Candidate-1 overlay was preserved, never reset, and fully revalidated before edits: all 164 files matched its sizes and hashes; candidate-1 source tree and patch remain `141fd62f920e7bdae182195208fafafb333a9c19eeb110b8826b7dd674e28c8c` and `ded5e38bba3ad9ff0c7b5e3b6479f546f7a352b30ce3440c026e626151fd6f96`. Ignored `Cargo.lock` is unchanged at SHA256 `bd95283d10270f39e6711b8757e9b982cfcc0b4626337aa0d661ecac6693bedd`.
- Returned candidate has 164 source files; CC path-NUL-raw-SHA256 digest `f23d9621f1af06a985a794a76a226b6bf7feb43799c3b3866d625f48a4ec0751`; worktree patch SHA256 `4aac1feefeaf044ffee9d5d490a9db23ac6473e20f1123444ea516ed53e55b7f`. Root should pin this exact candidate using its standard identity framing before CDC inspection. Identity and all per-file lengths/hashes are in `artifacts/iteration01/candidate-identity.json`.
- At freeze the source worktree contains exactly the same eight modified allowlisted paths as candidate 1, with empty index and no untracked source files. Relative to candidate 1, only these three paths changed:
  - `crates/mt/src/quintal/modes.rs` — ParentScale type/new/root rustdoc only.
  - `crates/mt/tests/quintal/test_modes.rs` — exact target error/source, empty-cardinality check, and new metadata boundary tests.
  - `crates/mt/tests/quintal/test_base_space.rs` — one new metadata graph-shape/duplicate test.

The other five candidate-1 paths remain byte-identical: README, CLI source, quartal modes, quintal BaseSpace implementation, and quintal module re-exports. `artifacts/iteration01/self-review.json` and `candidate1-to-iteration01.diff` record this comparison. No production executable token, API signature, schema, feature, dependency, actual README fence, CLI input, graph algorithm, or source fixture changed.

### Delivered correction

- Parent query regressions now assert exact nested `DuplicatePitchClasses` and `PitchClassOutOfRange(255)` values and downcast their `Error::source()` to the same exact `QuintalError`; the `From` check remains. A valid root-0 empty pentatonic input asserts `WrongCardinality { expected: 5, actual: 0 }`.
- Serde regressions start from canonical valid records and cover all four short/long OthMode dependent arrays, the literal equivalent fractions 8/10, 1/2 and 1/3 against valid pentatonic/octatonic/chromatic parents, four actual multiset-collision orbit pairs with the entire other valid modes vector, a duplicate key in raw JSON from a canonical snapshot, and the pre-existing composite-invalid duplicate input as an ordinary negative.
- Parent factory/containment cases prove that a valid C# pentatonic is independently constructible but is rejected when embedded in canonical Q777; reversed Summit roots 5/0 normalize to 0/5; and two contained Q686 whole-tone parents with the same PCS but roots 2/0 both survive, normalized to 0/2.
- BaseSpace cases add a distinct successfully constructed but non-legal `[0,1,2,3]` vertex; independent one-row removal/addition; both-empty, chords-only-empty and adjacency-only-empty inputs; and a duplicate top-level key with otherwise canonical complete chords and adjacency. The existing sorted symmetric 0/1 isomorphic remap remains unchanged.
- ParentScale public prose now states that Diatonic root denotes the existing Ionian-template tonic; the factory validates the named pattern without asserting containment of an unspecified chord; `parent_scales` and nested `OrbitModes` separately establish target/representative containment; unordered factory input normalizes to the strict sorted wire set and exact unreduced `(4,n)` cache.

All added tests are in the two allowed existing test files and use the `metadata_` selector. No test was weakened. Candidate-1-to-current diff review shows only the exact old target-error assertion strengthening and the assigned additions.

### Fresh gates on returned bytes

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

Direct coverage was **not rerun** under this tests/rustdoc-only correction, as the issued prompt allows retention after byte-level equivalence review. Candidate 1 independently reproduced 95.49% lines (95.92% regions, 97.11% functions); this remains candidate-1 evidence only. Candidate-1 README/CLI public runs remain applicable because those input files are byte-identical and production executable tokens are unchanged. Historical graph geometry remains historical and not a new run; graph production implementation and topology are unchanged. CDC must decide whether this bounded retention rationale is sufficient.

### Last-edit caller projections

After the last source edit, the two exact whole-tracked-source queries were rerun, exit 0, and their complete output bytes and SHA256s retained:

- Metadata expression from `artifacts/queries.json`: 344 hits across the same 8 paths, `metadata-callers.log`, SHA256 `see query-reconciliation.json`.
- Graph expression from `artifacts/queries.json`: 283 hits across the same 38 paths, `graph-callers.log`, SHA256 `see query-reconciliation.json`.

No new caller path appeared; changed hit populations are localized to the permitted tests and four ParentScale rustdoc matches. Baseline replay remains 162/245. CDC's candidate-1 replay observed 302/275. The preserved prior CC current logs say 280/264 and were already found stale by CDC; this candidate records rather than hides that discrepancy. Exact path populations, hit counts, hashes, and the differences from those stale CC logs are in `artifacts/iteration01/query-reconciliation.json`. Original query outputs and CDC disposition artifacts remain intact.

### Nine-row CC proposal

These states are CC attestations, not CDC acceptance. The issued first five columns remain unchanged in the slice ledger.

| ID | Proposed state | Current evidence / remaining limit |
| --- | --- | --- |
| S01 | Proposed done | Pinned 87f/candidate-1 inputs and lock verified; full prompt and correction readback appended before edits; exact candidate-2 identity and current query receipts preserved. CDC to reproduce row and projection reconciliation. |
| S02 | Done, retain candidate-1 independent proof | All 56 rotations/52 modes and debug/release behavior already independently reproduced; current production executable tokens are unchanged. Candidate-2 workspace and profile gates pass. |
| S03 | Proposed done | Factory pattern/root tests, raw precedence, empty cardinality and exact lossless nested error/source are present and pass fresh feature states. CDC reproduction pending. |
| S04 | Done, retain candidate-1 independent proof | Complete parent ordered witnesses/ties remain; README and CLI bytes are unchanged. CDC may retain original outputs under exact-input review. |
| S05 | Proposed done | Exact wrong-length/equivalent-ratio, whole-vector collision, raw duplicate-key, valid standalone/non-containing and normalized contained-subset cases pass in debug/release and feature tests. CDC reproduction pending. |
| S06 | Proposed done | Added graph legality, independent vector shape, empty arrays and valid duplicate-key cases; old graph matrix/remap is preserved. CDC reproduction pending. |
| S07 | Proposed done | Narrow ParentScale root/factory/containment prose corrected. README/CLI bytes are unchanged, so candidate-1 consumers remain the prior evidence; CDC review pending. |
| S08 | Done, retain candidate-1 coverage proof | All nine fresh assigned commands pass. Candidate-1 95.49% floor is retained by the issued unchanged-executable and unchanged-input rule, not represented as fresh candidate-2 coverage. |
| S09 | Open | This report and candidate identity are ready for root pin. CDC must review returned source/tests, independently reproduce and reconcile all rows, then issue its verification and retrospective. No acceptance/integration/release is claimed. |

### Durable evidence inventory and history

New durable refinement files under `artifacts/iteration01/`: `candidate-identity.json`, `self-review.json`, `candidate1-to-iteration01.diff`, `query-reconciliation.json`, `native-results.json`, the complete two query logs and their stderr receipts, all nine native gate logs. Existing `artifacts/cc-intake.md` contains the appended pre-edit refinement reading/readback. The slice `ledger.md` retains the first five columns of all nine rows and now updates only status/evidence/notes. All candidate-1 logs, correction prompt, failed independent gate, retrospective, and reports remain at their original paths.

No generated target binaries or reconstructible compiled public-consumer binaries are included as durable evidence. No Git staging, commit, reset, stash, push, publication, root-main mutation, or external action was performed.

### Explicit freeze and ownership return

At `2026-12-09`, CC stopped all source mutation and all builds/tests against `.worktrees/release-0.7.x/target`. The source worktree remains at base `87f3d086df0ca023aa904a87db2cde8c0ff364da` plus the exact eight-path overlay; index is empty, no untracked source is present, and the ignored lock is unchanged. Exclusive `.7` source/target ownership is returned to root now for candidate pinning and independent CDC review. CC makes no independent acceptance claim.

### Bubble-up to the arc

1. **A11 delivery and integration state:** the candidate-1 implementation, which passed runtime checks but failed the independent nine-row acceptance gate, remains intact, and this refinement supplies the exact portable serde/graph/factory regressions and ParentScale public clarification required by the failed candidate-1 gate. The candidate is frozen on `release/0.7.x` at the identity above. Root owns pinning; CDC acceptance and later integration are still pending.
2. **Unanticipated dependency or scope change:** none. Work stayed in the two existing test files plus ParentScale type/new/root rustdoc. No new API, behavior, dependency, feature, schema, caller, fixture, or test home was introduced.
3. **Specified work and remaining owners:** all nine Slice03 rows are represented above, with S09 open for independent review. S02/S04/S08 retain their prior independent status/evidence where exactly unchanged; S01/S03/S05/S06/S07 are proposed by CC after this correction and remain subject to CDC. Core RUST-003, P02/P08, RUST-004, RUST-011, later examples/package work, Arc02 closure, release and Operator decisions remain with their existing owners.

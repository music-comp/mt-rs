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

## Refinement 1 / candidate attempt 2 addendum

The original assignment close above is preserved as history. The current corrective candidate, exact identity, readback, new cases, all nine fresh commands, refreshed projections, retained-evidence limits, nine-row proposal, inventory and three-part Bubble-up are recorded in [artifacts/iteration01/closing-report-addendum.md](artifacts/iteration01/closing-report-addendum.md). Candidate 2 is frozen and returned to root; CDC independent review is pending. This addendum does not claim acceptance or integration.

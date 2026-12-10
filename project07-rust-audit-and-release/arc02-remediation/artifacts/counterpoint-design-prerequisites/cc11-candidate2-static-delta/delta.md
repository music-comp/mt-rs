# Candidate2 static Slice11 intake delta — 2026-12-10

This is a bounded static update to the corrected994 Slice11 intake. It does not issue or refine Slice11. Frozen original and corrected preparation directories were not changed.

## C2 identity and status

I used only `/tmp/mt-rs-root10-candidate2` plus the current published Slice10 planning records (publication identified by Root as `a2feb61`) under `project07-rust-audit-and-release/arc02-remediation/slice10-exact-figured-bass/`. I loaded `artifacts/root-candidate-iteration-2.json` for the full source tuple comparison, read the relevant identity/status/query fields from `artifacts/root-candidate2-readback.json`, and read the C2 independent review assignment, current ledger, `slice-plan.md` current-handoff section, and `closing-report.md` proposed C2 section. The readback JSON’s combined display was clipped; its unneeded remainder is not claimed read. The current records designate C2 stopped, unaccepted, and awaiting full independent CDC review. Root’s candidate JSON records baseline commit `99414b62886a6a4f0dcb4482c72cf6cd4ac967b2`, branch `release/0.7.x`, source tree `d004275c43d3750fd818deaa9103d566b81d183de06372db795fc3c98404cdbd`, overlay patch `4e9b6122531128516619009730508d9f73a1232cab83ea6c812cac2cbcfd5772`, and ignored-lock hash `bd95283d10270f39e6711b8757e9b982cfcc0b4626337aa0d661ecac6693bedd`.

I independently compared the C2 JSON’s full 166 tracked `(path, SHA-256, bytes)` tuples against the immutable snapshot: 166 matched, zero differed, exact path set. Comparing accepted994 and C2 tuple arrays also produced exactly four changed paths, equal to the C2 JSON’s declared list. The snapshot contains 167 files because the separately archived ignored `Cargo.lock` is not a tracked tuple; its bytes match the C2 record’s lock hash. This is not a claim about the live lock. Relative to accepted994, the four changes are README, figured-bass owner, coverage tests, and figured-bass integration tests. Root’s C2 readback and plan distinguish the two figured-bass files changed from C1; the other164 C1 inputs, including README and coverage, remain exact. These figured-bass/coverage changes are protected predecessor scope, outside Slice11’s future three-path allowance. I did not review their implementation; I read their boundaries from the C2 planning records and read the changed public README teaching in full.

The published C2 plan, ledger, proposed closing report, root candidate2 readback, and independent review assignment say the candidate is stopped/unaccepted and awaiting CDC’s full independent gate. Proposed row status is not acceptance; integration remains pending. Root retains pin, Git and integration. CC11 has no Source/native custody.

## Protected owner/API tuple check

I compared both Root candidate JSONs and the actual immutable C2 snapshot for these twelve paths; each path’s SHA-256 and byte count are unchanged from accepted994, with zero tuple mismatches:

- `crates/mt/src/counterpoint/mod.rs`
- `crates/mt/tests/counterpoint/test_counterpoint.rs`
- `crates/mt/tests/counterpoint/mod.rs`
- `crates/mt/src/note/mod.rs`, `crates/mt/src/note/pitch.rs`, `crates/mt/src/note/errors.rs`
- `crates/mt/src/lib.rs`, `crates/mt/tests/tests.rs`
- `Cargo.toml`, `crates/mt/Cargo.toml`, `crates/mt-cli/Cargo.toml`, `Makefile`

The bytes in these counterpoint, Note/Pitch/error, wiring and manifest surfaces therefore match the corrected994 static read. No future signature or behavior is inferred from this equality.

## Complete current README and fence delta

The entire current README is 796 lines with SHA-256 `8024daf0173760813c8b930ec4151218ea9ed774f62f79ab46b1aaf85058909f`. I read all lines in four bounded ranges and every complete Rust-class body/tag. `README-fences.md` records all 17 bodies (15 `rust`, 2 `compile_fail`) and static default-feature needs. This supersedes the corrected994 snapshot’s historical 749-line, SHA-256 `6c07143dd54b98db4dcf8ecc6cac9c48e21ae4a9c4c9e553befa34ee5b749c6f`, 16-fence inventory for describing C2, but it does not prove any fence compiled. Relative to the earlier README, the figured-bass teaching section adds one Rust-class example; it describes the protected Result/error, numeric figure and signed accidental semantics, register/voice ordering, mode limits, and a complete G3 6/4 public example. I preserved all assertions/directives in my reading; no consumer was run.

## Current counterpoint query

Using an explicit complete file list, I queried all 150 `.rs`/`.md` paths in this immutable C2 snapshot with `rg --hidden --no-ignore -n -e 'check_first_species|CounterpointResult|CounterpointError|Violation|counterpoint'`. The full population and output are retained in `snapshot-query-inputs.txt` and `snapshot-query.txt`.

The query returned 50 full path/line/text rows over six paths, with the same path counts as the corrected994 baseline: README3, counterpoint owner26, `lib.rs`1, integration test18, counterpoint module wiring1, and root integration-test wiring1. Comparing exact `(relative path, matched text)` multisets yields equality across all 50 rows. One README row moved from line730 in the 994 snapshot to line777 in C2 because of the new figured-bass teaching; the matched text is unchanged. All other counterpoint rows retain their path, line and text. No new counterpoint caller or `CounterpointError` occurrence appears in this complete lexical query. It is not a compiler call graph or semantic audit of the remaining files.

## Boundary

No live Source, compiler, Cargo, native test, target, lock outside the immutable snapshot, Git, index/ref/remote, or product/planning mutation was performed. C2’s doer logs and README-consumer runs remain attributed Root/CC10 evidence, not this static intake’s execution. C2 remains unaccepted and unintegrated. Root’s actual accepted10 HEAD/current lock/custody reconciliation and formal11 promotion remain held.

# Slice10 CC10 candidate handback — 2026-12-10

## Assignment and candidate state

This is the initial10 assignment, not a numbered refinement. The candidate was developed against Source `release/0.7.x` at initial HEAD `99414b62886a6a4f0dcb4482c72cf6cd4ac967b2`, input-tree pin `1f0a0f6d6cae5bfddece143d463ef1317cf45745892acb87d27b88fbcfbaff92`. Root retains every Git write, index mutation, commit, ref, remote, integration and promotion action. CC10 did not stage or commit.

At stopped handback, the read-only guard recorded branch `release/0.7.x`, HEAD unchanged at `99414b62886a6a4f0dcb4482c72cf6cd4ac967b2`, 166 tracked paths, no staged paths, and exactly these four modified tracked files:

```text
README.md
crates/mt/src/figured_bass/mod.rs
crates/mt/tests/coverage.rs
crates/mt/tests/figured_bass/test_figured_bass.rs
```

Source `Cargo.lock` SHA-256 remained `bd95283d10270f39e6711b8757e9b982cfcc0b4626337aa0d661ecac6693bedd`, equal to the issued separate ignored-lock pin. This observation applies only to Source. The final Source query/classification was not rerun after the final format/edit; the handback does not claim that duty is complete.

The implementation follows the adopted exact-list shorthand, nine-mode wide written-letter defaults, signed relative deltas, passive DTO, seven scalar error families, required validation order, numeric voice order and strict per-tone sound condition. Work was confined to the four paths above. The final focused tests selected 2 unit/helper tests, 2 figured-bass coverage tests and 20 public integration tests in both debug and release profiles. All11 final native command logs report exit0, including the four library feature-profile TEST/doctest runs, lint, docs and direct90% LINE coverage. The raw coverage receipt reports Lines 6676 total,235 missed, therefore6441 covered; the separately calculated percentage is96.47992810065907729179149191% and rounds to96.48% within0.0051 percentage points. See `artifacts/coverage-accounting.txt`.

The final README fence inventory records25 closed fences,17 Rust-class bodies (15 literal `rust`,2 `compile_fail`), with source SHA `8024daf0173760813c8b930ec4151218ea9ed774f62f79ab46b1aaf85058909f`. Both isolated consumers report17/17 passing: all-feature in `artifacts/readme-consumer/` and default-feature dependency in `artifacts/readme-consumer-default/`. The latter uses `default-features = false` and no dependency features. These are candidate receipts pending exact-source and command review; they are not independent acceptance.

## Preserved failures and lock incident

Two ordinary lint self-check failures and their recoveries are retained in `artifacts/attempts/`. The first exposed `needless_range_loop`; the second exposed `single_match` in the required external non-exhaustive-match demonstration. Both were repaired within initial10, both were rerun successfully in the complete final11 set, and neither was a formally numbered refinement. The five-refinement cap is unchanged. The first README consumer attempt also failed before compilation because Cargo treated its nested package as part of the repository workspace; its full failure is `artifacts/readme-consumer/initial-run.log`. Adding an explicit empty workspace to that evidence consumer fixed that setup.

There was a separate working-directory error during README consumer setup. These two exact invocations ran with cwd `/Users/oubiwann/lab/music-comp/mt-rs` (MAIN), not the consumer directory:

```text
CARGO_TARGET_DIR=/private/tmp/mt-rs-cc10-target/readme-consumer cargo generate-lockfile --offline
CARGO_TARGET_DIR=/private/tmp/mt-rs-cc10-target/readme-consumer-default cargo generate-lockfile --offline
```

Both printed `Locking 44 packages to latest compatible versions`. The first preceded the failed `artifacts/readme-consumer/initial-run.log`; its later successful consumer lock was generated in the consumer's own cwd. The second preceded a default consumer `cargo test --doc --locked --offline` failure (exit101 because its own lockfile was absent); the subsequent own-cwd lock generation and final17/17 run are reflected by `artifacts/readme-consumer-default/Cargo.lock` and `run.log`. The failed default run's output was overwritten by the successful run and is not retained as a separate raw log; the failure and its exit were observed in the execution transcript. Exact invocation timestamps were not captured. The available ordering brackets are the planning artifact file mtimes; the generated MAIN lock mtime was independently recorded by Root.

CC10 initially compared only Source's ignored lock and incorrectly treated its unchanged hash as evidence about MAIN. That inference was invalid. Root inspected MAIN and confirmed MAIN's lock had been rewritten to hash `bd95283d10270f39e6711b8757e9b982cfcc0b4626337aa0d661ecac6693bedd` (mtime `2026-12-10T06:57:26.910076Z`), while its preserved original was hash `34d575ac0fc494c0feafe387c42843662f9aab72670e102d1d866274bb5f49d3`. Root saved both exact byte sequences, verified MAIN HEAD and the three pre-existing dirty-document hashes, and restored only MAIN lock bytes to the preserved original hash at `2026-12-10T07:16:56Z`. Its original pre-incident mtime is unknown. Root's durable incident evidence is `artifacts/root-main-lock-incident/{root-incident.json,main-Cargo.lock-after-mistake,main-Cargo.lock-preserved-original}`. CC10 did not inspect or restore MAIN and did not modify it after Root's instruction.

## Scope, review limits and handback

All prior failures remain in their original locations. The README consumer results and final11 native results are author evidence. CC10 proposes S01–S06 as met subject to independent review, S07 as candidate evidence subject to exact-source review, S08 as incomplete because the final current-query/classification and incident review remain outstanding, and S09 open. The ledger retains the first five original columns and records only proposed status/evidence/notes. No row is independently accepted by CC10.

The inventory and custody details precede the required parent reconciliation in `artifacts/cc10-stopped-candidate-inventory.json`. The unique target directory `/private/tmp/mt-rs-cc10-target` is now stopped and returned with Source. No native process remains intentionally running. I explicitly return exclusive Source/native/target custody to Root now; please perform Root's candidate pin and delegate independent review only after reconciling the incident and the incomplete final-query duty.

## Bubble-up to Arc02

1. **Delivery and integration state.** Slice10 has a four-path exact figured-bass candidate at the unchanged Source base HEAD `99414b62886a6a4f0dcb4482c72cf6cd4ac967b2`, not an integrated commit. The author-native and README consumer commands passed as recorded, but CC10 has not accepted the candidate. Independent CDC verification and retrospective remain pending; Root owns pin/integration and later release composition and Operator acceptance.
2. **Unforeseen dependency or scope fact.** Two README evidence-consumer lock-generation commands used MAIN as cwd and rewrote MAIN's ignored `Cargo.lock`. Root restored the original preserved lock bytes and documented its unknown original mtime; no product-source or tracked-scope expansion resulted. This incident requires Root/CDC review and truthful inclusion in the project record before advancement. Root owns the incident decision and any tracked plan amendment; CC10 proposes no amendment or broader scope.
3. **Specified versus delivered scope and remaining ownership.** Product scope remained the four authorized paths and nine original criteria. The final post-format whole-input query/classification duty was not rerun, so S08 evidence is incomplete; final README consumer exact-input correspondence also awaits independent review. All remaining findings belong in the distinct CDC review/retrospective and Root's dated parent reconciliation; candidate integration/source promotion belongs to Root; Arc02 release composition and final Operator acceptance remain open with their existing owners.

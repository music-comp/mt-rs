# Slice 15 CC closing report — proposed handback

Date: 2026-12-09  
Assignment: Root-issued initial Slice 15, prompt SHA-256 `61d067980877330794248fb48f81b7f52ac1a15401ab860b9947abebdc160ffc`  
Base: accepted parser06 Source `cf6d5dd554926b692d4f4f22f234d4321f616f54`, branch `release/0.7.x`  
Current Source: `/Users/oubiwann/lab/music-comp/mt-rs/.worktrees/release-0.7.x`; 15 changed tracked product files listed below. Root owns Git and will pin this candidate before CDC review. No source commit was made by CC. The planning close packet commit remains Root-owned/pending.

## Scope and implementation result

The two public OTH root factories now accept signed scientific octave `i8` labels and compute the selected bottom from `12 * (octave + 1) + pc`, widening before the addition. Quintal selection, derived quartal duality, typed first-invalid error ordering, and raw-MIDI construction retain their existing contracts. Candidate seed3 preserves the former block4 physical tuples. Four examples now use consistent scientific coordinates and signed low-octave search bounds; manual ridge arithmetic widens and validates before narrowing. README and CLAUDE teach C4=MIDI60, −1=MIDI0..11, raw absolute MIDI, selected-bottom meaning, and the old-block `b−1` migration.

The Source change set is exactly the following 15 paths; the allowed quartal constructor integration-test path was inspected and remains unchanged. Per-file hashes identify the handed-back working-tree state for Root's candidate pin.

| SHA-256 | Source path |
| --- | --- |
| `938bc3d2945b27abd7f0ff4c056dde46796bc2413a8fa2f6d3ee1e12ae7f5160` | `CLAUDE.md` |
| `4f8ec23c8b700c10bb28b022b0108d769ea5bb3b224a40b6999a8e97c70b78c5` | `README.md` |
| `0f81cb1de76976100479ea5b17461724800666ba034ff478069e9c7de6cb4de3` | `crates/mt/examples/geodesic.rs` |
| `e496c289aa3b934e4b2c39ba985868f3b8a27e3bcf9fa85a8872011f2a2c04f5` | `crates/mt/examples/harmonize_melody.rs` |
| `c008629ce102074583247c60c478132e284ee35d359603ffa5d65dbb7206bd41` | `crates/mt/examples/orbit_progression.rs` |
| `57460ab4a4799e9296060fe1642774911ae9e39bfd63f833a6e64557facd1907` | `crates/mt/examples/oth_ridge_verify.rs` |
| `430bb1c083e184b8751ed6cc345fa292ad55b4facb1aec5e1adac7414d234123` | `crates/mt/src/harmonize/candidates.rs` |
| `18f81023e8154e96a2dfdd84be33ffd643ab86cfaeb4518527b2814ac7a65ee8` | `crates/mt/src/harmonize/functional.rs` |
| `8e7bcecd0fcde0a953b3b485443c1d35f3c60c6a7faa26cb05b6275a72b72775` | `crates/mt/src/harmonize/mod.rs` |
| `3fbb136ef4bcdab35ec8e7139da65beead4590b60ec971297052cfb10c8a1e6c` | `crates/mt/src/quartal/constructors.rs` |
| `e5c9881481fdeb009054ee9796bcdea35ba2fa9817686c9d5e53fd87bda3b035` | `crates/mt/src/quintal/constructors.rs` |
| `1966f4f95b43a84356ebc6e360477e379bb3c6b40b4a0fa1f5f37f4ebbbe9666` | `crates/mt/tests/quartal/test_quartal_quintal_identity.rs` |
| `1f20e29776c9c30c59495f68e00754ec4b4037f47f292ce0a5c66aa49f9b4709` | `crates/mt/tests/quartal/test_root_constructors.rs` |
| `88ddbcee9bb43ed1b2ad78ca119130557a2e11a5a42c7c47d9aabc78323bdec0` | `crates/mt/tests/quintal/test_constructors.rs` |
| `a8f4da82dc81af9f6205c859be533c99ba84bbb1cff10cd771a84556495ebd1d` | `crates/mt/tests/quintal/test_stack_contract.rs` |

The complete accepted06 manifest population had165 paths; all remain present. Exactly15 hashes differ from that baseline and each changed path is within the issued16-path allowance. Cargo.lock remains at SHA-256 `bd95283d10270f39e6711b8757e9b982cfcc0b4626337aa0d661ecac6693bedd`. CC's final replay of the exact two prompt queries over all150 Rust/Markdown inputs returned105 lines/23 paths and17 lines/10 paths. Full results are in `artifacts/query-rerun.log`; Root's original pre-issue results remain in `artifacts/root-preissue-queries.txt`.

## Validation evidence

All 11 focused scientific contract tests passed in each profile: library5/5, orbit_progression2/2, geodesic2/2, harmonize_melody1/1, and oth_ridge_verify1/1 (5+2+2+1+1=11). Separately, the external README consumer passed15 doctests. Full `cargo test --workspace --all-features --locked` passed982 tests across library89, coverage86, integration715, CLI35, CLI integration11, and doctests46. Isolated library feature states passed: no-default (81/86/701/46), midi (86/86/702/46), serde (84/86/714/46), all-features (89/86/715/46), each in library/coverage/integration/doctest order. `make lint` and `make docs` passed. The direct coverage command exited0 with line coverage95.84%: 6,294 total lines, 6,032 covered,262 missed, exceeding the existing90% floor. Raw logs and actual commands are linked in `artifacts/native-gates.log` and `artifacts/final-selectors.log`.

The external consumer ran every current README Rust fence:15 doctests passed, including two compile-fail examples. It uses the current Source crate with `midi` and `serde`; command/result and the copied consumer inputs live under `artifacts/readme-consumer/`. Its first attempted location inherited the repository workspace and failed; the isolated `/private/tmp` retry first lacked the copied README required by `include_str!`, then passed after the fixture was complete. All three attempts are preserved in `run.log`.

Direct example executions are separate from Cargo test evidence. Orbit C4 printed `C4–G4–D5–A5`; the two-line C−1 run preserved both physical stacks at L1=0. G9 exited nonzero with the expected typed unplayable error naming MIDI127. Both nonzero geodesic routes from Q777/C3 to Q686/C3 and from Q777/C−1 to Q686/C−1 completed at distance2 with the expected endpoints. `harmonize_melody` completed. The release ridge executable exited0 and retained its known research-hypothesis output `[FAIL] Q686 is the *unique* max-inversion-stability orbit` at line102. That printed hypothesis failure is not a process/gate failure and was not changed.

The CLI-produced C4 SMF specimen is83 bytes with SHA-256 `b0df03090025353c1b377e253329ed9075825f98b024e00a190ade2972838d89`; the preserved specimen matches it byte-for-byte. The one-off `midly 0.5.3` consumer source is `artifacts/smf_consumer.rs`. Its captured invocation parsed the actual CLI output path with `Smf::parse` and found NoteOn `[60,67,74,81]` and matching NoteOff keys. Captured stdout uses ASCII hyphen-minus in octave names (`C-1–G-1–D0–A0`) as clarified by Root; arguments used `C-1`.

Failed attempts were retained: the first focused harmonize assertion expected a different orbit display and was corrected; the first lint run caught a redundant `i16::from` conversion and passed after removing it; the external README consumer workspace/README fixture failures were repaired at an isolated consumer path. Full details and chronology are in `artifacts/execution.log`.

## Ledger row walk

The ledger opened with9 rows; this report accounts for all9 exactly once. Status cells remain `open` in the ledger because CDC acceptance is pending; the following are CC doer assessments, not independent acceptance.

| ID | CC assessment | Evidence and remaining condition |
| --- | --- | --- |
| S01 | Proposed done | Signed `i8` factories; exact CGDA, C–F–Bb–Eb, negative and typed-error contracts passed both profiles. CDC to reproduce. |
| S02 | Proposed done | Independent permutation oracle across228 sets ×11 octaves ×both factories (5,016), full256 i8 CGDA sweep, illegal-set precedence and raw-MIDI absolute sweep passed. CDC to reproduce. |
| S03 | Proposed done | Raw absolute-MIDI and unchanged seed-equivalence controls plus workspace/feature tests passed; no candidate pipeline duplication or melody policy/default change. CDC to check guards. |
| S04 | Proposed done | All four example helper selectors passed both profiles; direct C4/C−1/G9/geodesic/harmonize processes and external SMF parsing passed. CDC to reproduce. |
| S05 | Proposed done | Factory method errors/docs, README/CLAUDE teaching, and15 external README doctests passed. CDC to inspect all current fences/docs. |
| S06 | Proposed done | Workspace and isolated feature matrices; 11 focused selector cases per profile (library5, orbit2, geodesic2, melody1, ridge1); lint/docs and95.84% line coverage passed. The separate README consumer passed15 doctests. CDC to reproduce. |
| S07 | Proposed done, Root pin pending | All165 baseline paths present,15 changed paths only inside allowance, lock unchanged, both full queries replayed. Root must pin exact candidate and CDC must inspect method guards. |
| S08 | Proposed done, CDC pending | Nine-row walk, truthful chronology, scope comparison, artifact account and bubble-up are recorded here and in the one execution log. CDC must review this close packet. |
| S09 | Open / assigned CDC | CC did not perform independent review, retrospective, or arc-level record. CDC owns those tasks after Root pins the candidate. |

## Artifact inventory and ownership handback

Slice-produced supporting artifacts are under `artifacts/`: one consolidated `execution.log`; `native-gates.log`; `final-selectors.log`; `query-rerun.log`; eight raw process/consumer logs in `native/`; three byte-preserved specimen files in `specimens/`; `smf_consumer.rs`; and the external README consumer's `Cargo.toml`, `Cargo.lock`, `README.md`, `src/lib.rs`, and complete `run.log`. `root-preissue-queries.txt` is the pre-existing Root-supplied query record, not a CC-produced artifact. The eight raw logs were first written under the CC-created Source path `release-0.7.x/artifacts/native/`, copied byte-for-byte to the slice artifact home, hash-checked, and only that CC-created Source directory was removed; their original paths and all hashes are recorded in `execution.log`. No new product source path was created.

CC has stopped Source/native operations and hands the exact15-file working-tree candidate above to Root for candidate pin and independent CDC transfer. Root retains Git/index/remotes and integration. The implementation did run one inadvertent read-only `git status --short --branch` during inspection; Root was notified, and CC made no staging, index-content, commit, ref, or remote changes. A separate `rg` without explicit workdir read the owner checkout; its results were discarded and not used. CDC owns independent acceptance and retrospective; the ledger therefore remains open. This report does not claim slice acceptance or publication.

## Bubble-up to the arc

### 1. Assigned capability delivered

Slice15's assigned capability is the signed scientific-octave correction for the two OTH root factories and their bounded callers. The working-tree candidate delivers `i8` scientific coordinates, exact selected-stack and first-invalid behavior, the `b−1` migration, same physical scientific3 seed, four caller/example migrations, immediate teaching, and the requested independent numeric/native proof. C4 remains MIDI60; octave−1 covers0..11; raw-MIDI construction is unchanged. The feature/profile/process/SMF evidence above demonstrates the usable improvement. Root still must pin/integrate it, and CDC/Operator acceptance remains pending.

### 2. What implementation revealed

No new arc slice, dependency, or re-sequencing is required by this implementation. The explicit scientific-coordinate and immediate documentation obligations were already present in the Operator amendment and issued plan. The existing release-note handoff remains with Root/Arc03: record that OTH root factories now take signed scientific octaves (C4=MIDI60; −1 covers MIDI0..11), callers migrate old block `b` to `b−1` to retain physical voicing, and absolute-MIDI constructors remain unchanged. The known ridge uniqueness hypothesis still prints one disclosed failure while its executable exits0; that research result is outside this remediation's acceptance contract and should remain visible to later audit work.

### 3. Silent-drop diff: specified versus delivered

Specified: the exact16 existing Source paths, both public factories, coherent seeds/callers/manual arithmetic, immediate README/CLAUDE teaching, current README fences, independent oracle/domain coverage, required native gates, artifact placement, nine-row doer report and final bubble-up. Delivered:15 of those paths changed; `crates/mt/tests/quartal/test_constructors.rs` was correctly left unchanged after inspection. The other15 changed only as scoped; no changed manifest path is outside allowance, no accepted parser06 owner is changed, and the ignored lock hash is identical. All150-input post-edit queries and their full selected results are retained. The external consumer and all listed native gates have results; failed attempts and the ridge hypothesis failure remain disclosed. CC has not silently dropped the assigned source or evidence scope. Independent review/retrospective, Root candidate pin/integration and Operator acceptance remain outstanding gates rather than claims of completion.

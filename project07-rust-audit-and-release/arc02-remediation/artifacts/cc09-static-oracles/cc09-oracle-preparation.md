# CC09 static oracle preparation (continuation)

**Status:** static preparation and independent Python mathematics only. No Slice09 issue, design change, Source mutation, native validation, acceptance, or release claim.

## Read fence and actual extents

I used immutable planning Git object `3474b61f5b4f53afbee9e0dbc67798dd87d6f8c1` only for planning artifacts, and immutable accepted Source `4871c6b139049f1cfab44511aa5a909f176bfcb1` only as permitted by the task and the preserved first preparation. Planning blobs were extracted through `git show <planning-sha>:<path>` to `/tmp/mt-rs-cc09-oracle-inputs/` without changing the planning worktree or Git state.

Actual reads in this continuation:

- `AGENTS.md`: complete 7-line file.
- `project07-rust-audit-and-release/project-plan.md`: complete 123-line file, including current project status, binding scientific-octave and README/manual amendments, ownership/method, and current gates.
- `project07-rust-audit-and-release/ledger.md`: complete 17-line file; P01 is done, P02–P09 remain open with their separate scopes.
- `arc02-remediation/arc-plan.md`: current delivery sequence and documentation/README section (lines 1–42), plus the current late status/bubble-up sections (lines 143–197). This records stable09/A05 after08, accepted Source07 `4871c6b`, the current08 records-only correction, and the planned original07 serde-only import warning reopening before09/A04 closure.
- `arc02-remediation/ledger.md`: complete 20-line file. A05 remains open; A04 composition remains open; A13 has its own current08 owner; A14 is integrated but broader composition and release work remain open.
- `arc02-remediation/harmonization-design.md`: complete 137-line file, including Root's complete adoption/follow-through and the API clarification. The adopted choices include ordered raw validation before offsets/k=0, only finite placement as skippable, preservation of genuine typed errors, private checked result/cache construction, optional diagnostic serde, u64 checked accumulated costs, unchanged stable colex ranking, 384 ordered target/scope candidate comparisons, and the 76^3 oracle at [60,64,67]. The later scientific-octave amendment changes future reference construction to scientific octave 3 while retaining public C4 = MIDI60. New `HarmonizationError` is non-exhaustive. All are adopted design, not implementation or current accepted08 applicability.
- All seven specified `artifacts/harmonization-prerequisites/` blobs were read in full: `root-readback.json` (40 lines), `query.json` (24), `cache-query.json` (22), `callers.log` (217), `cache-callers.log` (35), `derive_candidates.py` (71), and `candidate-expectations.json` (3543). The two caller logs were read as complete bounded line chunks; structured JSON was parsed and checked over every record. The lexical query records 217 symbol lines across eight paths and 35 cached-field lines across six paths; it is lexical evidence, not a semantic call graph.

The old `/tmp/mt-rs-cc09-preparation.md` remains unchanged at SHA256 `7cc3790514480db0b04b28eb90bc52c413948e8cd0c908510a9bf07bd0682224`. Its retained Rust/collaboration guidance reads and accepted07 source-owner reads were not repeated here.

## Immutable planning evidence identities

SHA256 / bytes / lines for the planning blobs read:

| Blob | SHA256 | Bytes / lines |
| --- | --- | ---: |
| `AGENTS.md` | `add33b1880f1d9f07572daae6482be4ccc8de25b48972f5e7973fa64dfff0356` | 1,053 / 7 |
| `project-plan.md` | `5a596d253cc603297f5739ce797b316587dffaa058e6036a1d26dc0a59e58fae` | 27,192 / 123 |
| project `ledger.md` | `8d32a4ed8b9e4f1eb4380f13826fd106e0710e1024fd28985fb601b8e0235ec4` | 5,114 / 17 |
| `arc-plan.md` | `3c290a85ddd21af1fe4403c8a4f40cd23f5950202a89160a87b595b5f3b2e27f` | 40,121 / 197 |
| arc `ledger.md` | `04d3378c652e9c6cfa36189a5cfb5fceab26ea13b5cc904f168bf896dd679b7a` | 6,392 / 20 |
| `harmonization-design.md` | `40c7d5b21c96ab5668d815b2dce4db83a379828c5b736fb9c3bfb01f4a17fe7f` | 28,512 / 137 |
| `root-readback.json` | `f1420ec5cb257051bbab0990a7cdfafba3d300ae4ac9b46aa42703f47c49bf16` | 2,199 / 40 |
| `query.json` | `04e942c2d766cffe511c13824358c90e9d0b090747f6439e5cf6ea37f3484669` | 718 / 24 |
| `cache-query.json` | `8ecb140e45483333c035be810626e7b07f5c9c3871259b795ffa1445dbf37b75` | 505 / 22 |
| `callers.log` | `a6dfd38004995c4dce57b16282d84ed7fe4f497ab21a2cccfe0537b5c910a97b` | 29,243 / 217 |
| `cache-callers.log` | `f6e80cc66fd042fe4b3970d3c6164abadc1d2d727293de651c27ccddfdf22cdd` | 4,838 / 35 |
| `derive_candidates.py` | `3119e8f39665949f83541783b78f0858311407d56bed8681e6b0d5cd9293798f` | 3,008 / 71 |
| `candidate-expectations.json` | `b5d5db7c6c99f7ad93cd9f1a15b676ddde342d76c5351ad0c32e7a02ab103842` | 50,394 / 3,543 |



## Candidate fixture reproduction and full ordered arrays

I copied the complete 71-line pure-Python `derive_candidates.py` to `/tmp/mt-rs-cc09-generator-reproduction/` and ran only that copy. It writes only beside itself. The generated 50,394-byte JSON is byte-identical to the immutable fixture, SHA256 `b5d5db7c6c99f7ad93cd9f1a15b676ddde342d76c5351ad0c32e7a02ab103842`. This reproduces the planning fixture; it is not a product execution.

I separately extended the explicitly permitted mathematical recipe in `/tmp/mt-rs-cc09-build-oracles.py` to retain every tuple, without importing Rust or reading product output. The derivation walks lexical four-PC combinations, selects the lexical minimum legal quintal modular permutation, reverses it for the paired quartal root, walks the stated nearest periodic successor/predecessor cycles, applies the finite MIDI lift, and preserves recipe order. Its concrete output is `/tmp/mt-rs-cc09/candidate-tuples-384.json`, SHA256 `d8991bf69a25d2749147a07c7852f1ce5fc9c649a72cd01350ff7d40680b0e7a` (2,574,258 bytes). It contains all 128 targets × 3 scopes = 384 complete ordered candidate arrays; it retains 456 recipes (228 underlying sets × 2 perspectives), 340 nonempty target/scope arrays, and 33,440 tuple entries across the three scope views.

The full arrays were checked against every supplied expectation row: all 128 targets in order, each scope's count and first tuple, each row's exact keys, the three first-playable targets, Both = Quintal + Quartal counts, strict ascending four-note MIDI tuples with top equal to target, and within-scope uniqueness. All 1,152 scope count/first-tuple comparisons passed. Key independently reproduced fixture values include target14 counts (0,31,31) and first finite Quartal/Both tuple `[0,4,6,14]`; target20 (26,76,102); and every target23–127 (76,76,152). This confirms the candidate recipe/fixture, not current product behavior.

## Exhaustive path oracles

For each single perspective, the independently generated target layers `[60,64,67]` each contain 76 tuples. I enumerated the complete Cartesian product (76³ = 438,976 paths), used aligned four-voice sum of absolute MIDI differences for each edge (equivalent to minimum assignment for strictly ascending equal-length tuples), and sorted by `(total_cost, reversed_candidate_indices)` to encode the adopted stable colex tie rule. The complete calculation uses no DP/product code. Each perspective's top50 has 25 paths at cost14 followed by 25 at cost15, with 50 unique index paths and 50 unique tuple-paths.

- Quintal oracle JSON: `/tmp/mt-rs-cc09/path-oracle-quintal-60-64-67.json`, SHA256 `dcf894480a2a792cb0c6d292f37fdeb565d0c2f0ed67ba52fb3f0ec631a302c1`.
- Quartal oracle JSON: `/tmp/mt-rs-cc09/path-oracle-quartal-60-64-67.json`, SHA256 `365e59e066cf20929e3decb683b2f0488a898714cf1084336d74c8eec5eada88`.
- The first generated alias `/tmp/mt-rs-cc09/path-oracle-60-64-67.json` is identical to the Quintal JSON and has the same SHA; it is redundant scratch output.

A separate small literal 2×3×2 layer enumeration with varied nonzero edge costs and ties is in `/tmp/mt-rs-cc09/small-colex-literal-oracle.json`, SHA256 `913935c6cefeddf646eb305fd9609dc6ed0673d281f23d20d6047f3a569698bc`. Its 12 complete paths are independently ordered by total then reverse indices. The exact rows, including per-edge costs, are preserved in that JSON.

## Limits and handback

This establishes the static mathematical recipe and concrete oracle bytes only. It does not establish that an actual future source candidate uses these arrays, the accepted08 getter/error API, strict serde wire behavior, README fences, DP implementation, lockfile, or current callers. In particular, the original07 serde-only `VoiceMovement` import warning is recorded as a planned reopening before A04 composition; whether it applies to any future candidate must be re-read against actual accepted08 and the repaired07 source. Accepted08 independent acceptance is still outstanding. Root must reconcile accepted08, the actual07 warning/composition follow-through, current full Source/query/fence/lock state, and execution/custody constraints before issuing or transferring09. Unknown context-window headroom remains unproved; no fit claim is made.

No source/planning/Git/index/ref/remote was changed or acquired. No Cargo/compiler/native/tool installation, formal Slice09 directory, issue, implementation, test run, independent acceptance, or release action occurred.

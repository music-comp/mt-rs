# CC12 static intake correction 01 — 2026-12-10 UTC

This correction supplements, and does not replace or edit, the original intake/query evidence in `/tmp/mt-rs-cc12-static-intake`. The original four files still match these SHA-256 identities:

- `intake.md`: `9c3e1ac4e61770157a74d73afee2b1be5484add3bfa5c4a4b01551ba2b2203f4`
- `row24-classifications.tsv`: `6ad82315872bd86b5eaaeedd54b92bd05e942502e08654d8f7f4e20fc209668f`
- `row24-inputs.txt`: `72c3f60437a3cf7e81855f8f5111e4c41017eefdb59a7ba2bd9218008e36408d`
- `row24-query.tsv`: `d3b36e9a38989885d12f7a0fcaaf9d8aa9af796441263415f399ee3911fb6b8f`

## Metadata corrections

- The ledger SHA in the original note has a typo (`…42a`). The frozen packet’s actual ledger SHA is `5bfa2a7515cc1fe58a9e1144bafd8ef92e528e37010e573137c683721dfea42c`.
- The original `27c511…` value was described as an input-tree path-list projection, not as the bytes of `row24-inputs.txt`. The original note does not preserve the projection’s serialization, so I cannot reproduce that value as a file digest. The actual raw-file SHA-256 is `72c3f60437a3cf7e81855f8f5111e4c41017eefdb59a7ba2bd9218008e36408d`. The 150 paths and 250 query results are unchanged; no chronology is inferred.

## Recovered reads and corrected boundaries

These are new reads from the immutable `/tmp/mt-rs-root10-candidate2` snapshot or installed skill, not claims about the original loading event:

- Recovered Rust documentation patterns DC-01, DC-02, and DC-03 in full: installed `rust-guidelines/guides/13-documentation.md` lines 6–92. The original guidance inventory omitted these three required sections; they are now actually read.
- Completed the current public harmonizer orchestration body through its closing return: snapshot `crates/mt/src/harmonize/mod.rs` lines 557–583. The original stated read through 577 stopped inside the loop before `layers.push(cands)` and `viterbi::top_k_viterbi(&layers, options.k)`. The complete function is lines 557–583; its public errors/docs and factory/getters had been read separately.
- Recovered the current `PitchClassSet` methods and actual dependencies at these full extents: `set_class/mod.rs` 1–18 (`new`); 31–106 (`transpose`, `invert`, complete `normal_form` and `prime_form`); 124–129 (`forte_number`); 152–158 (`zero_based`). Historical 31–94 stopped in `prime_form`; 110–117 was inside unrelated `interval_vector`; 139–146 was serde deserialization, not the needed normal-order helper. Forte data/lookup remains `set_class/forte.rs` 1–16 and 31–62. This repairs the actual dependency path for true JSON prime-form output.
- Rechecked every other declared protected-source extent against actual snapshot end lines. Required function bodies were complete except for closing syntax/context recovered here: `quintal/stack.rs` `new` through 130, `dual` through 212, and `PERMUTATIONS_4` through 276; `quintal/base_space.rs` accessor impl context through 167; `quartal/error.rs` conversion impl through 92. The earlier full-text reads covered the preceding bodies; these tails complete the reads. The full `QuintalError` implementation ends at line 49, which had also been read. Other checked ends land at complete required operations or at the explicitly excluded serde/test/deprecated neighbor, with no further missing relevant tail found.

## Scope and wording corrections

- “Public graph/counterpoint source readbacks” overstated this intake. I read the declared public graph bodies and the complete `oth_ridge_verify.rs` example/harness (including its intentional `[FAIL]` witness). I did **not** perform a separate counterpoint-library implementation-body intake; none is claimed here.
- “Stale private 1–304 range” was misleading. Historical `harmonize/mod.rs` lines 1–304 are public façade/options/result/error-adjacent material, not private DP. The excluded private implementation is in separate `harmonize/candidates.rs`, `canonicalize.rs`, and `viterbi.rs` bodies and their tests; I did not inspect them.
- The previous “no body/gap remains” statement is superseded by the concrete gaps above and their now-completed recovery. Actual current snapshot signatures remain read-only evidence, not accepted11/current-release proof.

## Stopped endpoint

This remains a bounded static correction to the intake, not a formal12 refinement or Source/native handoff. The frozen packet, snapshot, query population/results, and original intake files are unchanged. No live Source/target, Cargo, tests, or implementation was touched; current accepted11, formal12, native gates, and acceptance remain unclaimed. Stop pending Root’s actual formal12 prompt and Source/native transfer.

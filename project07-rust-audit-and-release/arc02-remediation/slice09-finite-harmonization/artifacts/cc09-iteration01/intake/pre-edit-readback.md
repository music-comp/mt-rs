# Iteration01 actual intake/readback before edits

{
  "source_head": "e0d50766ee8ab73ee9eb4afc6329c4f6ee227b4d",
  "root_candidate_tree": "6b636cbf60500687b529a77d513cd0f9d99d840a83f3c2d94fe491d83395f0b9",
  "root_candidate_patch": "bac4f03296132fb86fe6445f6b0d861c1e284ff4d081d3af283df8ab883690a1",
  "root_candidate_manifest": {
    "bytes": 29490,
    "sha256": "361abc406bffe01495fee61ce1dda87025b410873f85ff720d45238918f57bc8"
  },
  "source_file_count": 166,
  "c1_status_paths": [
    "README.md",
    "crates/mt/examples/harmonize_melody.rs",
    "crates/mt/src/harmonize/candidates.rs",
    "crates/mt/src/harmonize/canonicalize.rs",
    "crates/mt/src/harmonize/functional.rs",
    "crates/mt/src/harmonize/mod.rs",
    "crates/mt/src/harmonize/viterbi.rs",
    "crates/mt/src/quartal/error.rs",
    "crates/mt/src/quintal/error.rs",
    "crates/mt/src/quintal/stack.rs",
    "crates/mt/tests/harmonize/test_harmonize.rs"
  ],
  "four_refinement_paths": [
    "README.md",
    "crates/mt/src/harmonize/mod.rs",
    "crates/mt/src/harmonize/functional.rs",
    "crates/mt/tests/harmonize/test_harmonize.rs"
  ],
  "lock_sha256": "bd95283d10270f39e6711b8757e9b982cfcc0b4626337aa0d661ecac6693bedd",
  "index_empty": true,
  "c1_review_freeze_comparison": {
    "artifacts/cdc-review-iteration-1/review-freeze.json": {
      "entries": 56,
      "mismatches": [
        "ledger.md",
        "slice-plan.md"
      ],
      "missing": 0
    },
    "artifacts/cdc-review-iteration-1/cdc-review-freeze.json": {
      "entries": 54,
      "mismatches": [
        "slice-plan.md"
      ],
      "missing": 0
    }
  },
  "c1_current_queries": {
    "tracked": 166,
    "rsmd": 150,
    "excluded": 16,
    "symbols_rows": 418,
    "symbols_paths": 8,
    "caches_rows": 71,
    "caches_paths": 6,
    "exact_python_rows": true,
    "unique_path_line_rows": true
  },
  "first5_exact_to_immutable_criteria": true
}

## Binding readback

- I read the complete 55-line/17,922-byte active prompt (`cc-prompt-iteration01.md`, SHA256 `1743b5f4236580e9f89edfc64f3ebb9d14ce8dad3586567d12c59e1e7e1b9b1f`), full current 125-line slice plan in bounded contiguous ranges, all 19 ledger lines and all nine rows, the complete initial 177-line issued prompt, full 63-line CDC verdict, and full 25-line mandatory CDC retrospective. Current plan C1 refinement assignment/history is explicitly Root-authored. The current Rust files were read in full in bounded ranges: `mod.rs` lines 1–632, `functional.rs` lines 1–305, integration `test_harmonize.rs` lines 1–652. I read README lines 610–690 including neighbors and all 16 full Rust-class fence bodies (14 runnable and 2 compile_fail); current whole file is 747 lines/33,293 bytes/SHA256 `6067318c34a728ac4b05e1d529d5ea7746b977bea8daa509614113241f9f595b`. I retained my own complete initial CC guide/domain reads and reloaded consequential API-23/API-39, EH-14, TD-05, DC-05 sections. The Root-transport README consumer manifest/lock/lib/attribution note were each read fully; they are recovered input bytes, not historical execution.
- Root C1 candidate manifest hashes all 166 current source inputs byte-for-byte; HEAD is `e0d50766ee8ab73ee9eb4afc6329c4f6ee227b4d`, root candidate tree `6b636cbf60500687b529a77d513cd0f9d99d840a83f3c2d94fe491d83395f0b9`, patch `bac4f03296132fb86fe6445f6b0d861c1e284ff4d081d3af283df8ab883690a1`, Cargo.lock `bd95283d10270f39e6711b8757e9b982cfcc0b4626337aa0d661ecac6693bedd`, index empty. Initial worktree consists of the eleven C1-modified files, with only four refining here: `mod.rs`, `functional.rs`, `test_harmonize.rs`, and immediate README harmonization prose. The other seven C1 changes remain protected. No new product path, helper API, dependency, lock, CLI, manual or source behavior change is authorized. First-five criteria exactly match immutable `initial-criteria.json`.
- Independent C1 verdict and retro say executable candidate/path behavior passed their limited review but the gate failed due R1 incomplete public/invariant teaching, R2 absent durable same-length/same-sum edge, non-OTH, u32/u64 overflow, decoded-chain and actual boxed-error regressions, R3 a slice `.clear()` compile-fail that fails for mutable or immutable slices, and R4 inaccurate coverage/close/evidence claims. We will change no production algorithm. A [7,9] edge array with total 16 is discriminating because it has the correct edge count and sum for A→B→A but must be compared element-wise with actual [8,8]; the independent Rust consumer currently has only in-memory tuple/path asserts, so this iteration will write actual complete payloads, not just report that its assertions passed. Tests must traverse errors from decoded values because round-tripping JSON alone can preserve serialized bytes while the inspected source was only the pre-serialization instance. The actual `?` probe must propagate invalid raw pitch 128 with k=0, not only success. The getter probe must assign a valid replacement into the returned slice and fail specifically E0594; `.clear()` fails regardless of slice mutability. A newly passing command cannot recreate historical missing stderr/stdout or establish what a previous failed attempt printed: CDC explicitly discloses unsaved transient C1 failures and missing C1 current-release oracle stdout, which remain unavailable unless original files are found. I will preserve this limitation and capture every iteration01 attempt before it starts.
- Root-attested later planning history explains the C1 freeze-file comparison: all frozen file paths exist; the C1 `review-freeze.json` has only ledger/plan hash differences from Root's post-review all-open correction/assignment history, and the CDC freeze has only Root-added `slice-plan.md` history. CDC verdict, retrospective and all other frozen outputs match exact. I preserve the frozen files, current Root-owned plan, and C1 log/report prefixes without rewriting any.

## Source-cited decision

`canonicalize_melody` checks empty input, scans all raw values in input order, then maps to targets (`crates/mt/src/harmonize/canonicalize.rs:4–48`); `harmonize_melody` calls it before the k=0 return (`crates/mt/src/harmonize/mod.rs:399–407`). The behavior is implemented correctly but absent from module/function prose, so the prose must make raw-error precedence over earlier-position target overflow explicit. Candidate enumeration preserves canonical BaseSpace order, adds quintal then paired quartal, and appends only finite placements (`crates/mt/src/harmonize/candidates.rs:10–66`); Viterbi stable ranking is unchanged. Harmonization wire uses typed `Vec<VoicedChord>`, `Vec<u32>`, `u64`, `deny_unknown_fields`, checked `new`, and equality of recomputed caches (`mod.rs:164–275`); missing fields, duplicate names, wrong primitive/overflow behavior need precise public teaching and permanent raw-literal controls. `functional.rs` line 3 and its two `expect` messages at lines 112–115 name `harmonize_melody` as sole producer although the public factory and validated serde path exist. `test_harmonize.rs` lines 442–465 has length/cache negatives but no [7,9]/16, valid non-OTH wire, or numeric-width cases; lines 543–574 inspect original errors instead of decoded sources; lines 640–652 exercise only successful `?`; `mod.rs` lines 471–477 compile-fails `.clear()` with a nondiagnostic method error. These precise gaps map to R1–R4; other C1 algorithm/math evidence remains untouched and receives fresh applicable gates below.

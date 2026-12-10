# CC09 accepted07 README receipt recovery

**Status:** static read recovery only. This corrects the extent claimed in the earlier CC09 preparation; it does not change that note, and does not assert current-source or future-release applicability.

## Immutable input and recovery

I read the omitted tail directly from immutable accepted07 commit `4871c6b139049f1cfab44511aa5a909f176bfcb1` with `git show <commit>:README.md | sed -n '657,724p'`. The complete recovered tail is 68 lines. It contains the Runnable Examples section (three shell command blocks), Building From Source, Project Structure, License, and the named-link definitions. No Rust example fence appears in this tail.

The complete immutable blob identity is SHA256 `db145b8e99a2f0dfadd4bc490942dc1fad4b7c33af7d69176bc90c242589d753`, 31,597 bytes, 724 lines. The earlier unchanged note, `/tmp/mt-rs-cc09-preparation.md`, SHA256 `7cc3790514480db0b04b28eb90bc52c413948e8cd0c908510a9bf07bd0682224`, says its contiguous README reads ended at line656 (1–240, 241–480, 481–656) and nevertheless labels that “all of README.md” and calls the fence bodies fully loaded. I have no record or recollection of another own call reading lines657–724 before this recovery. The earlier whole-file reading claim is therefore unsupported and should be qualified to lines1–656. The earlier file itself is preserved unchanged.

## Whole-file fence reconciliation

I re-read the entire immutable blob as bytes for a mechanical fence projection, paired each triple-backtick opener/closer, and confirmed 24 complete fenced blocks. There are 14 `rust` and two `compile_fail` fences: 16 Rust-class fences total. Their starts are lines 28, 149, 199, 232, 274, 296, 304, 331, 361, 392, 411, 434, 502, 537, 568, and 618; each closes by line655. Thus the earlier 1–656 receipt did cover all 16 Rust-class fences, but did not cover the README tail or establish a full README read.

The remaining eight fences are two `toml`, three `sh` before line657, two `sh` in the recovered tail (lines663–678 and685–693), and one `text` in the tail (lines697–715). The tail also contains prose and named-link definitions outside fences, all of which were read in the recovery call. The full-file projection confirms the prior 16-fence count, while correcting the claimed text extent.

This remains accepted07 static evidence only. It does not prove these fences compile, and does not apply to accepted08 or any later source. Root must reconcile actual current README/source, fences, query and lock at promotion after accepted08 and the planned original07 warning/composition follow-through. No live Source, planning body, Cargo/compiler/native/target, Git mutation, formal09 issue or acceptance was involved.

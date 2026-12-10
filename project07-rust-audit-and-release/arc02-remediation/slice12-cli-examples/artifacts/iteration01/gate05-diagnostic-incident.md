# Gate 05 focused diagnostic incident

- Purpose: diagnose `05-library-midi-serde` after its original final-gate invocation returned 101 because the exact recorded argv passed the feature token as `"midi serde"` (literal quote included). The original argv, cwd, environment and complete raw failure remain in `../native-iteration01.log`.
- Actual diagnostic argv: `cargo test -p music-comp-mt --no-default-features --features 'midi serde' --locked`.
- Actual cwd: `/Users/oubiwann/lab/music-comp/mt-rs/.worktrees/release-0.7.x`.
- Invocation session: unified exec session 55006, 2026-12-10. I omitted the required per-invocation `CARGO_TARGET_DIR=/private/tmp/mt-rs-cc12-target`; Cargo output shows artifacts under `target/debug/deps` relative to the source checkout. This may have touched generated descendants in Source. I did not inspect, clean, or roll back them and stopped all further Source commands. Root was notified immediately.
- Output delivered by the tool was truncated (19,705 original tokens; 1,026 lines). The visible complete summaries reported 752 library tests passed and 53 doc-tests passed. The tool response did not expose a separate exit-code field, so the exact process exit status is unrecorded; do not treat this diagnostic as a gate result.
- No source file was intentionally edited by this diagnostic. The frozen Source tree hash applicability remains the pre-diagnostic pin only; generated cache state after this command is unverified.

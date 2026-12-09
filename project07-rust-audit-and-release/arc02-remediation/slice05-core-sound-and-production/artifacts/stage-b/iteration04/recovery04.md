# Iteration04 post-compaction recovery and ownership return

Observed 2026-12-09. This read-only recovery preserves the earlier iteration04 intake, receipts, completion-check, and all native attempt logs. It does not amend source or acceptance.

## Reloaded contract and current identity

After the planned compaction boundary, I reloaded the complete immutable initial `cc-prompt.md` (SHA256 `2142900bbed813b8df7207e44e104e1cd343d8b2171c2bb205d8e293d86a4b4c`), complete issued03 prompt (SHA256 `f5d5265b4a143041317b42a082ecfde6d6fb276965d1cf1ace9cb1968df98f7d`), complete issued04 prompt (SHA256 `fee4deceeffd60db1c855742740a42a85ba5354fe31b5889366a419c5b562b12`), actual current `slice-plan.md`, and all nine ledger rows. The four prompt/plan/ledger files were read as full text; actual current plan is 24,667 bytes, ledger is 4,182 bytes, and all first-five row fields remain unchanged. The actual current issued prompt keeps B's complete original/03 completion scope, exact04 repairs, ten final gates, consumers, current-query dispositions, and canonical close obligations.

Source remains the unaccepted candidate on HEAD `2e8cf1fac2c23f1ba7885dcd72727aa0a93a2df4`, branch `release/0.7.x`, 165 input paths, unchanged lock SHA256 `bd95283d10270f39e6711b8757e9b982cfcc0b4626337aa0d661ecac6693bedd`. The final current input-tuple population SHA256 is `f3e0368da74814f383f59f4bced51f16ee91f65a7ed01fb4f0eaf612fa459170`; the current completion record shows exactly four paths changed since the04 transfer pin and cumulative delta26 from original A, with no unexpected paths. The original transfer tree/patch remain `7ae5d41eaea82d139f58ba97c2170d0c1415154da0f0c01e47493a097bb61495` / `fe600f75d83e4087afa3de7c9af2a8154e6a620a579c6dfe4d7ac2e95cd2517b`. Root owns source, target, Git, and further builds now; I made no source/native action after return.

## Actual final-candidate evidence and open S07 gap

The preserved `completion-check.json`, final gate receipts/raw streams, final query-disposition record, source self-review, preservation proof, and README/privacy/CLI consumer artifacts identify the candidate and its actual results. The ten fresh final gates all exited0. Coverage reports 6,022 covered plus267 missed lines, 6,289 total, 95.75% line coverage. The complete README consumer ran13 doctests (11 runnable Rust fences and2 compile-fail fences) against the entire current README and current path dependency. Privacy positive getter/setter compile passed; negative field access emitted E0616 for private `Chord.root` and `Scale.intervals`. Generic/dyn/NR consumers passed in debug and release selected families. Real CLI normal Scale/Chord processes exited0; both exact128-flat physical-output cases exited1 with empty stdout and the production error on stderr.

Root/CDC's latest semantic review found no new executable defect, but identified two original S07 documentation duties still OPEN under EH-14/DC-05:

1. `Notes::notes` lacks its implementation-defined generation `# Errors` contract.
2. `Scale::new` lacks the `# Errors` contract for `IncompatibleMode` and the distinction between symbolic construction and later physical-note production.

No patch was made. Root is preparing canonical iteration05, the fifth actual refinement, for those two method-documentation changes. Accordingly S07 is not complete, the canonical04 closing report is not written, all nine ledger rows remain open, and independent CDC reproduction/retrospective and higher acceptance remain pending. Earlier completion-check wording that proposed all rows complete is superseded on this point by this dated, factual recovery; its receipts and byte history remain unchanged.

## Preserved chronology, limits, and next handoff

The first failed Cargo target-selection attempt (nonexistent `test_scale`, exit101), the earlier formatting failure/fix, every other actual attempt, and all ten final gate streams remain separately preserved. The absent `test_scale` selector is a test-target selection failure, not a CLI behavior result. Root's post-completion process check found no Cargo/Rust/LLVM process; it started no build and changed no target. No process was stopped by this recovery.

Required next actions are Root's separately issued05 repair, then a fresh complete source/query/self-review and any gates/consumers the canonical05 scope requires, followed by the canonical close only after that work. This record is not that close and does not claim source or slice acceptance. Source/target ownership is returned to Root before any further source/build action.

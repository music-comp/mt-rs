# Slice01 independent verification · mt-rs

Sol, 25 December 2026. **Slice implementation and local delivery review pass. All four rows are done with reproduced or reconciled evidence.** This review does not close Arc04 or replace its fresh integrated composition review.

Reviewed adopter `20208ff39f0d3c8e5981d9ac38ea552891f9ca47` against `d8fb58e4e5c3e5a9a00e00102bd29ae1107118a4`, paired with provider `1bfa7ed4e06366917add1433532d7e6c285614d9`. Initial candidate `aba887f64001d00b5014afe465141b4e25a1ddf0` differed from the final adopter only in one guide source anchor. Both projects' contracts, ledgers and all three issued prompts were read. Reviewed all changed source/tests/docs and traced the canonical spelling, BaseSpace construction, quartal identity and first-valid fibre classification paths.

## Row dispositions

| Row | Independent disposition | Evidence and limits |
|---|---|---|
| MS01 | Done. Independently reproduced | The committed private spelling test in `../spelling.log` passes all 84 letter/target pairs against direct old arithmetic, including the negative tritone and double-accidental fallback. Final standalone oracle additionally checks 70 public pure-stack symbol spellings over 35 root spellings. Earlier focused test bytes are unchanged by the final one-link docs amendment. |
| MS02 | Done. Independently reproduced | Independent arithmetic in `../oracle-final-1.91.log` gives 495 subsets, exactly 228 named/legal sets, all 5,472 legal T/I actions, all 14 expected sizes/degrees, quartal representative/size/degree bijections and reverse/repeated/unknown grouped queries. Each actual BaseSpace vertex degree matches independent single-semitone exchange counting. Provider invariant accepts genuine degree classes, rejects merged unequal-degree classes and does not conflate equal-degree orbits. I9 fixes C G D A's set while reversing its word. Its distinct set orbit has 12 members. |
| MS03 | Done. Independently reproduced | The same oracle checks 70 NR chains spanning all seven letters, five accidentals and both admitted qualities. Every typed intermediate chord and exact root spelling is compared with independent P/L/R root/quality rules. Diminished triads and major sevenths retain NRError text. Empty invalid input remains accepted. Provider tests establish genuine late partial failure, typed source and untouched suffix. The added guarded musical chain correctly fails after success, without pretending P/L/R themselves leave the admitted triad domain. |
| MS04 | Done. Reconciled | Sol focused reruns plus inspection of root's complete final 1.91, 1.95 and 1.101 matrix, package provenance, exact regression transcripts, docs and coverage. See Final delivery reconciliation. The separate unpatched registry failure is recorded as an external delivery limit. |

## Reproduction and review

`bash sol/replay.sh 1bfa7ed4e06366917add1433532d7e6c285614d9 20208ff39f0d3c8e5981d9ac38ea552891f9ca47 1.91.0` re-exports exact sibling-clone objects into Sol-only snapshots and compiles `sol/oracle.rs` as a real external client. Cache, scoped patch and target are private. The oracle SHA256 is `f485fb84709e4d7b14386698f32a546290f121393b31cee8b7f0a9786f43da27`. The final full output is `sol/oracle-final-1.91.log`. Prior candidate output `sol/oracle-1.91.log` is retained separately. Spelling used `cargo +1.91.0 test -p music-comp-mt --lib every_letter_and_target_retains_the_original_spelling_rule --locked --offline` with the private scoped patch and target.

No blocking algorithmic issue was found. OnceLock catalogue construction uses the existing complete T/I images, distinct member counts replace size tables, and actual graph degree constancy replaces degree tables. BaseSpace construction does not recursively classify. Normal classification does not construct BaseSpace. Both fibre verifiers group with preserved input order and retain their first successful musical quality check. transform itself is unchanged. transform_chain delegates only iteration and unwraps the original typed NRError. Spell callers provide canonical pitch classes, so the new validation expect does not create a public invalid-input panic path.

## Final delivery reconciliation

Root executed the complete final matrix, and Sol independently inspected the final logs and their scratch evidence roots. This complements Sol's own focused reruns and does not claim a second personal execution of the entire matrix. Only final exact-pair results were used for this reconciliation. `../../final/1.91.0.proof` and `../../final/stable.proof` both end with `Arc04 replay passed`. Their provider, adopter and package logs show Rust 1.91.0 and installed stable 1.95.0. `../../final/1.101.0.proof` records Rust 1.101.0 and ends with `Current stable passed` after the native checks and clients.

The provider passes 66 all-feature tests including doctests. Its optimised total is 43 on 1.91 and 1.95, and 44 on 1.101 because the latter also includes the unit test. Workspace and library feature matrices, format, denied-warning Clippy and rustdoc pass. Both staged package runs finish with exit 0. Sol independently compared all 88 packaged Rust source files across the provider, music library and CLI with their archived sources on both staged runs. Every file matches. Extracted client and CLI metadata resolve the extracted provider and adopter, rather than a source checkout.

Stable provider coverage reports 95.48% lines and 95.37% regions. The workspace run including the scoped provider reports 96.37% lines and 96.12% regions. The retained diagnostic pass identifies seven provider-profile mismatches, all in petgraph, hashbrown or foldhash dependency symbols. It reports no workspace mismatch. This limitation is disclosed rather than treating the dependency warning as missing product coverage.

The 21,457-line comparison transcript has SHA256 `8151ab4bb6b495775d8cbba2f172bfc05dc85e98af297fd1276db7502f8d96f7` on both baselines and candidates, including the native 1.101 run. Sol recomputed the ordered-dyad and CLI transcript hashes and confirmed exact baseline/candidate equality on both archived runs. README and guide clients, previous dyad, held-route and reading-frame checks, staged actions and MIDI checks all complete successfully. The final proof oracle bytes match Sol's frozen checksum.

The separate unpatched result in `../../final/registry` names the final adopter and returns Make exit 2 with Cargo 101 because crates.io has no matching `music-comp-discrete-maths`. Local delivery with the scoped provider is verified. Registry-only delivery remains open until an authorised publication, and no publication is required or claimed for this local slice.

## Findings and closure

Sol found one Low documentation issue on candidate aba887f. Guide07 linked labels/metadata to orbit.rs#L15, which became an import after new imports shifted the declaration. Luna corrected it to the enum at #L25 in final 20208ff. Sol inspected the exact one-line diff and re-ran the full paired oracle. Root added six exact affected-source anchor checks to replay. Sol independently ran them on the final archive, with all six passing in `../anchors.log`. The broader prior symbol checker alone had not covered this target. No open source finding remains.

## Verification bubble-up

The slice supplies the planned spelling, classification/statistics and chain delegation while preserving musical names, analogy and domain rules. The distinction between a set, its ordered stack and a partial chain is explicit. No silent scope drop or structural arc-plan amendment was identified. MS01–04 and paired DS01–04 now have complete slice-level verification. No unresolved finding remains, and this slice is ready for root's canonical local integration and closing records. Canonical integration, parent records and the later fresh-context arc gate remain with root and the assigned arc reviewer. No remote action or later-arc work follows from this verdict.

# Arc02 · Proposed closing report

**31 December 2026 · Implementation and verification complete, awaiting Duncan's acceptance.** Source is `af185874dadddce95e4d4b82b4dcd4afa5db6117` on `feature/written-intervals`. The package version remains 0.9.0. No release-branch integration, push or publication is approved by this report.

## Delivered result

The single [Measure and invert slice](slice01-measure-and-invert/slice-plan.md) adds registered written measurement, signed direction, written simplification/inversion and a direct StackStep conversion. B3–F4 and C♭4–F4 retain different written meanings despite sharing six semitones. Their written inverses are A4 and d5. Legacy chromatic inversion still produces d5 for both.

Canonical metadata, including optional Step, is validated before the new written operations. P1/P8 exchange, compounds reduce by written number, zero-sounding seconds retain staff direction and unsupported values fail explicitly. These are additive contracts. Old constructors, display, serialization and chromatic APIs retain their behavior. General arithmetic in the adopted paths comes from the unchanged registry provider.

## Arc ledger walk

| Row | Disposition | Evidence |
|---|---|---|
| A02-01 | verified | [Slice verification](slice01-measure-and-invert/cdc-verification.md) covers literal study endpoints, the augmented second and minor third, descending motion and both zero-sounding seconds. |
| A02-02 | verified | Supported simple values survive full-value double written inversion. The study, unison/octave and compound reductions pass, with the inverse domain stated explicitly. |
| A02-03 | verified | Endpoint consistency/order, canonical metadata and unsupported quality/span/motion/output cases are tested and reviewed. |
| A02-04 | verified | Public conversion feeds the existing Recipe evaluator. The [independent composition](slice01-measure-and-invert/artifacts/composition/review.md) reproduces exact endpoint spellings, registers and sounds. |
| A02-05 | verified | M2 uses existing provider operations. Native regressions and the [released-client comparison](slice01-measure-and-invert/artifacts/release-check/README.md) preserve old observations. One ownership finding was repaired by root and independently rechecked on the final revision. |
| A02-06 | verified | The final extracted lesson, fresh clients, feature/toolchain/native gates and local documentation checks pass with authorship and limits recorded in the slice review. |
| A02-07 | verified within scope | [Tonal findings](slice01-measure-and-invert/artifacts/findings.md) preserve N03, N04, N13 and N20–23 dispositions and successor boundaries. No complete parity claim. |
| A02-08 | awaiting Duncan | Independent child technical review and separate final-package composition pass. Duncan's arc acceptance remains the outstanding decision. |

## Composition and evidence

The composition application was written independently from the issued public contracts before it could consult the implementation. It joins accepted Arc01 parsing, new Arc02 measurement/inversion and accepted Arc00 recipes. Thirteen exact Recipe endpoint replays and separate literal failure/reduction checks pass in default and all-feature modes on the final package.

CDC's technical review separately inspects the integrated source, all eight child criteria and the provider boundary, then independently replays focused tests, note regressions, the exact packaged lesson and default release comparison. The [integration record](slice01-measure-and-invert/artifacts/integration.md) covers workspace, toolchain and package checks. CC's [candidate execution record](slice01-measure-and-invert/artifacts/results.txt) remains identified as candidate evidence. The [slice report](slice01-measure-and-invert/closing-report.md) connects the evidence to each criterion.

MT13-02's interval outcome is verified within the declared standard-quality and Fifteenth domain. This arc also contributes scoped evidence to MT13-09–12. MT13-13 and project closure remain open. The [provider register](../mathematics.md#written-intervals-in-arc02) records M2 adoption. [MT13-02](../ledger.md) awaits Duncan’s decision.

## Remaining boundaries and handoff

Written methods require canonical coupled fields and reject raw legacy values whose Step is missing or stale. Inversion produces an unsigned interpretation, not a placement instruction. Double inversion restores a compound's simple written form. A8 has no representable written inverse in this domain.

Arc03 can consume the actual signed staff and sound displacements directly through StackStep. It must select its own register-placement and spelling policies and retain Arc01 narrowing/error limits. The printed E𝄫 versus accepted Ebb/E♭♭ input distinction remains visible for its teaching work.

Fifths-coordinate round trips, interval tokenization, general interval arithmetic, contextual consonance and the remaining Tonal subcontracts retain their stated owners or deferred design status. No unresolved source defect, missing provider operation or hidden local mathematical implementation remains in this arc's adopted paths. Remote publication and live URL reachability are unverified.

After Duncan's explicit acceptance, root may record A02-08 and the arc closed. This proposed report does not make that decision on his behalf.

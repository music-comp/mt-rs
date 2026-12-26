# Slice01 · Stack selection, inversion and register placement

[Plan](slice-plan.md) · [Ledger](ledger.md) · [Listening exercise](artifacts/README.md) · [Implementation record](artifacts/implementation.md) · [Verification](cdc-verification.md) · [Retrospective](cdc-retrospective.md)

Accepted locally after independent review. mt-rs advanced from 20208ff39f0d3c8e5981d9ac38ea552891f9ca47 to 3f873eb2b849ec1ae3678ae3febfdf7c19613aef. Paired with discrete-maths Project02 at 0220731d96ba984ae447615925bac105fd734880.

## Criterion review

* MS01 passed. All 495 sets were compared, including 228 legal sets. Stable first choices in each family preserve all 13 differences between independent quartal selection and reversal of the quintal choice. Both immutable tables hold index results for a finite 12-pitch universe. The legality rule and names remain musical decisions.
* MS02 passed. Every ascending MIDI quartet was checked for both directions, first failure, reversals and complete cycles. Duplicate classes retain priority. A four-state cycle includes its initial voicing. Of 10,668,000 inputs, 471,849 require stopping after three upward moves to avoid a spurious error.
* MS03 passed. The new client compares both root constructors, alternate spellings of the stack, bass choices, register failures and spacing. Project08's voices.rs and the harmonisation tests retain top alignment, invalid target, pitch-class mismatch, absent placement, multiplicity and candidate order. The original walk gives the same 49 voicings.
* MS04 passed. Both README changes, guides, all four pin locations, feature variants, CLI and staged package clients were checked. The complete matrix lives in paired Project02 Arc05 Slice01, artifacts/results.md.

## Decisions and scope

[Iteration 01](cc-prompt-iteration01.md) corrected the allocation claim and added Debug before pinning. [Iteration 02](cc-prompt-iteration02.md) ensured that the shared multi-step operation is used directly, kept the graph work bounded in the adopter and gave the register failures one translation path. Tests and guide links were corrected against the baseline. No additional implementation slice was required. Keep the distinction between stack order and the actual voice trajectory at the arc gate.

Unpatched Cargo resolution still requires publication of music-comp-discrete-maths. The staged checks use the exact paired source. No dependency, version, CLI, historical score or upstream attribution changed. This local acceptance does not authorise a push or publication.

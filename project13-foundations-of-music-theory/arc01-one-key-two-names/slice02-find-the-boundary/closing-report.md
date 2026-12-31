# Slice02 closing report

CC checked the candidate against the [slice ledger](ledger.md). The coordinator then [integrated and replayed](artifacts/integration.md) the candidate at `a1f49957`, clarifying the printed table and RegisteredNote documentation. The [independent CDC report](cdc-verification.md) records the final review.

## Changed paths

* `crates/mt/examples/one_key_two_names.rs`
* `crates/mt/tests/one_key_two_names.rs`
* `docs/examples.md`
* This slice’s `artifacts/findings.md`, `artifacts/results.txt`, `ledger.md` and `closing-report.md`

## Row walk

| Row | CC evidence |
|---|---|
| S02-01 | B♯2 gives class 0 and sound 48. B♯3 and C4 give class 0 and sound 60. The lesson asks for a prediction. |
| S02-02 | C-1 and G9 give MIDI 0 and 127. Cb-1 and G#9 preserve sounds −1 and 128 with range errors. H4 is invalid. |
| S02-03 | Checked conversion rejects written octaves −1 and 256. G#9 fits Note. Signed parser overflow is InvalidPitch. |
| S02-04 | Four feature configurations, workspace suites, toolchains and provider resolution pass. Existing M1 code remains unchanged. |
| S02-05 | Packaged example and fresh literal client pass. Release comparison passes with and without midi. Local links and packaged files checked. |
| S02-06 | Findings reconcile the opening and boundary cases and retain Tonal limits. Arc02 receives both written pairs. Independent review remains open. |

## Composition

Slice01’s opening comparison and Slice02’s boundaries run in the same example. The reader can inspect lexical spelling, pitch class, signed sound, MIDI eligibility and written Note representation. The fresh client uses the extracted package and literal answers. No public API or dependency changed.

Arc02 receives B3/F4 and C♭4/F4 at sounds 59 and 65. The written intervals and inversions require its own review. The E𝄫 glyph and requested-destination respelling remain future work. Tuning, decimal conversion and list policy remain scoped Tonal gaps. Arc-level acceptance requires integrated replay, CDC review and Duncan’s decision.

## Artifact inventory

The [findings](artifacts/findings.md) and [command log](artifacts/results.txt) cover CC’s candidate. The coordinator retained the [integrated lesson](artifacts/lesson.txt), [package replay](artifacts/client/src/main.rs) and [result](artifacts/client-output.txt). The independent [composition application](artifacts/composition/src/main.rs) has its own manifest, lockfile, two captured outputs and [review](artifacts/composition/review.md).

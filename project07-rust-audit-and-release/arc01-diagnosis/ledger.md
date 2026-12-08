# Diagnosis arc ledger

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
| --- | --- | --- | --- | --- | --- | --- | --- |
| A01 | Core theory pass accepted | Inspect slice02 report, map and independent review | correctness-grade | Arc plan | done | slice02/cdc-verification.md root S01–S04 gate; corrected report/close/retrospective | Bounded diagnosis only |
| A02 | Geometry pass accepted | Inspect all named geometry files/tests and independent report evidence | correctness-grade | Arc plan | done | slice03-geometry/cdc-verification.md root S01–S04 gate | Bounded diagnosis accepted |
| A03 | Analysis and harmonization pass accepted | Inspect all named analysis/harmonization/example scope and evidence | correctness-grade | Arc plan | done | slice04-analysis-harmonization/cdc-verification.md root S01–S04 gate | Bounded diagnosis accepted |
| A04 | CLI/package/synthesis accepted | Inspect release/package/runtime/error evidence | correctness-grade | Arc plan | done | slice05-cli-package-synthesis/cdc-verification.md root S01–S04 gate | Bounded diagnosis accepted |
| A05 | Complete population and cross-cutting findings reconciled | Compare audit map with source/target inventory and check every finding disposition | correctness-grade | Arc plan | done | cdc-verification.md root whole-arc map/findings/synthesis reconciliation | Diagnosis only; repairs pending |
| A06 | Independent diagnosis composition and CDC retrospective complete | Independent reproduction/coverage gate plus closing report and retrospective | correctness-grade | Arc plan | done | cdc-verification.md root independent composition; closing report/retrospective | Diagnosis accepted; project/release gates distinct |
| A07 | OTH set/stack representation diagnosis accepted | Inspect slice01 complete map, RUST-001..004 witnesses, row walk and independent review | correctness-grade | Operator P08 / arc v1.1 | done | slice01/cdc-verification.md final S01–S09 root independent gate; closing report and retrospective | Diagnosis accepted only; API implementation design remains Arc02 CDC duty |

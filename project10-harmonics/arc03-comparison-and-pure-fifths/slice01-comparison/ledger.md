# Comparison and pure fifths

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
|---|---|---|---|---|---|---|---|
| S1 | Comparison | Through public Rust API compare the same physical sequence using the existing 12-EDO path and an explicit periodic table with caller labels. Keep order, frequencies, exact fractions and signed deviations. Reject mismatched labels. | correctness-grade | MA01–12, DA07–09 | open | | |
| S2 | Seams | Compare 76 and 180 against [1, 3/2], anchor 100 and period 2. Test signed periods, a singleton, exact ties and explicit equal spacing. Check invalid inputs and typed errors. | correctness-grade | MA01–12, DA07–09 | open | | |
| S3 | Pure fifths | Run the packaged example. Use C3 at A4 = 440 and partials 1, 3, 9, 27 lowered by 0, 1, 2, 3 octaves. Verify three 3/2 steps, 441.493141 Hz and accumulated cents independently. Distinguish reduction. | correctness-grade | MA01–12, DA07–09 | open | | |
| S4 | Compatibility | Verify the unchanged 12-EDO CLI, v1 JSON, all three formats and prior commands on installed packages. Preserve limits, spelling, MIDI states and checked failures, default and optional feature builds. | correctness-grade | MA01–12, DA07–09 | open | | |
| S5 | Distribution | Check both compiler profiles, lint, docs, README, isolated dependency resolution, coverage and exact D3 pin. Run all new examples from the extracted library. No release changes. | correctness-grade | MA01–12, DA07–09 | open | | |

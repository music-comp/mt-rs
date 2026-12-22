# Arc02 · slice01 · Written register

[Arc](../arc-plan.md) · [Ledger](ledger.md) · [Assignment](cc-prompt.md)

Adopt the accepted cyclic::translate_with_carry in crates/mt/src/note/{mod,pitch}.rs and focused tests. Update the provider pin in docs/discrete-maths-development.md. No manifest, version, API or wire change. Natural letter plus signed accidental gives a quotient and pitch class at period 12. Share a small private adapter for this invariant. Reverse a spelling-adjusted i64 coordinate from start zero, reject a residual before applying the minus-one octave bias and checked u8 range. Preserve target and pitch in UnrepresentableNote even at i32 extremes. Keep Note and parser absolute arithmetic linear and widened, sharing the sound calculation where useful. Never truncate the parser's signed i16 octave to u8. Keep musical errors and spelling local. No interval caller edits yet.

Provider 3c874e91f38fc4f2aff3432ed657dc3ce27821ce and mt-rs eac868ecdf78d2d1f202e5c854c2d11157c0e30f. Counterpart at `/Users/oubiwann/lab/music-comp/discrete-maths/.worktrees/planning/project01-extract-general-maths/arc02-coordinates-and-intervals/slice02-written-register`. Project08 owns the adopter patch.

Compare independent integer oracles for seven letters × every i8 accidental × all 256 written octaves. Include reverse round-trip and mismatches, B♯3, C♭4, octave 0/255, signed i16 parser endpoints, invalid syntax and MIDI -1/0/127/128. Run locked focused default and midi tests against the exact patched provider, check formatting, and record previous source, inherited versus revised authorship and retained standard arithmetic. Use the normal chart-independent API on a rhythm coordinate as a cross-domain witness.

Sophie owns application and the Git indexes. CC returns a proposed report. CDC verifies every row independently and writes a retrospective. Record scope findings and resolutions before dependent work. Keep necessary reusable proof under artifacts/ in the owning slice.

## Assignment history

2026-12-22 · Sophie prepared the initial handoff for dispatch with the planning revisions. Preserve this prompt. Issue numbered refinements only on findings.

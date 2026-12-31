# Arc02 Slice01 · CC handoff

CC implemented the issued Measure and invert assignment in the private checkout based on `a1f49957`. No commit or publication was made. Root owns integration and CDC reviews the actual integrated revision.

## Delivery

Changed paths

- `crates/mt/src/interval/written.rs` adds validated registered measurement, direction, written reduction and inversion, concrete errors and StackStep conversion.
- `crates/mt/src/interval/mod.rs` exports the types and migrates legacy arithmetic through the provider.
- `crates/mt/src/note/mod.rs` exposes the existing sound helper inside the crate.
- `crates/mt/src/note/directed_tests.rs` migrates the targeted raw-count oracle.
- `crates/mt/tests/written_intervals.rs` checks literal musical targets and public recipe replay.
- `crates/mt/examples/turn_an_interval_upside_down.rs` delivers the runnable lesson.
- `docs/examples.md` links the lesson and its command.

The written d5 and A4 invert to A4 and d5 respectively. The legacy chromatic inverse retains its original behavior. Staff motion preserves the direction of zero-sounding seconds. A8 has no supported written inverse. Existing public fields and serde contracts remain unchanged.

## Verification

All listed native gates and the extracted package and fresh client passed. Commands and results are in `results.txt`. `findings.md` records the provider boundary and Tonal dispositions. `ledger.md` proposes each row's disposition. The client in `client/` uses the extracted package and a fresh lockfile. Its registry provider checksum matches the workspace lockfile.

Package identity is the baseline SHA with a dirty candidate. The local package is not a published release. Remote documentation targets were not fetched. Root's independent compatibility comparison and CDC acceptance remain outstanding from this report's perspective.

## Arc03 handoff

Use the signed staff and sound displacements and the existing StackStep bridge when the next assignment needs movement. Preserve the existing spelling and register boundaries. This slice adds no general interval arithmetic, tokenization or contextual consonance API. Register placement and movement policies remain for the next commissioned slice.

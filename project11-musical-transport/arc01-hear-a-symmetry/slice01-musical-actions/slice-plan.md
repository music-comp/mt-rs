---
slice: slice01-musical-actions
version: '1.1'
status: closed
---

# Slice01 · Musical actions

28 December 2026 · Arc01 · CDC Sol

## Outcome

A public mt-rs client carries a connector from `DyadSpace` into a pitch-class action, preserves its ordered reading, and analyses a separate action on four labelled slots. The musician can derive C⟨5⟩ and distinguish its unchanged set from the reversal produced by I₉.

## Contract

Expose the 24 chromatic maps Tₙ(x) = x + n and Iₙ(x) = n − x modulo twelve through musical types. Apply the rightmost map first. Provide identity, inverse and composition, set and entered-order application, orbits, complete stabilisers and complete transporters. Retain distinct acting elements when their induced effects coincide. `PcChord` operations are total over all 495 valid four-class sets. `catalogue()` reports the separate 228 legal OTH sets. Raw ordered inputs validate range and distinctness and preserve entered order. Signed constructors reduce `i32::MIN` and `i32::MAX` safely modulo twelve. Check both quintal and quartal stack directions.

Provide a separate action of all 24 permutations of four labelled positions on their three unordered pairings. Mark `01|23` as the formal OTH pairing. Publish enough musical operations to observe the action, all transporter elements, stabiliser, kernel and image without importing discrete-maths. Document whether permutation arrays map old positions to new positions and keep multiplication consistent with that convention.

Reuse the provider's group, action and complete-transporter machinery. mt-rs owns musical conversion and validation. Preserve the distinction among unordered `PcChord`, ordered `PcStack`, selected dual and sounding register. A T/I action does not itself permute players or claim registered motion. Existing APIs, errors and output remain compatible.

## Delivery

Implement the public actions and typed errors with tests and rustdoc. Add a packaged Rust example or checked README client which starts with C–G and E–B, enumerates seven connectors, selects D–A from its two pure parents, derives C⟨5⟩, passes that result to the action and shows T₀ and I₉. Show I₉ changing C G D A to A D G C and exchanging and internally reversing the two constituent dyads. Parent sets may agree even when parent ranking changes.

The external example must use mt-rs alone, without private catalogue indices, direct maths imports or a substituted chord constant after the connector is selected. Keep actual musical data flowing through each step.

## Verification

CDC independently reviews the actual diff and runs an independent Rust oracle on a scratch copy. Enumerate the 228 catalogue sets and all 51,984 ordered pairs using direct modular arithmetic. Expect 14 orbits, 5,472 acting-element witnesses and pair multiplicities 47,592 zero, 3,456 one, 864 two and 72 four. Check all 24 × 24 products and inverses, invalid inputs, ordered application and the complete stabiliser `{T₀, I₉}` of `{0,2,7,9}`.

Independently enumerate S₄ as bijections of four integers and transform the three pairings by relabelling. Compare all elements and all pairing transporters. Expect acting order 24, formal-pairing stabiliser 8, kernel 4 and image 6. Include a noncommuting product which distinguishes composition order.

Run the agreed stable and Rust 1.91.0 compatibility matrix, legacy and harmonics clients, formatting, locked lint and warning-denied docs. Inspect the actual archive and provider resolution. Arc packaging receives its own fresh independent review. CDC records only personally reproduced checks and clearly attributes other evidence.

## Boundaries and authority

Baseline mt-rs `f514fb37fee8a8c6b5cd570698ea48548b69eb98` and extracted provider `7d2507691a6cfa6af33d0adceab5d98521df3576`. The coordinating chat owns canonical writes and commits. CC Luna implements in her disposable export. CDC Sol writes only `/private/tmp/mt11arc1.6ajVsb2D/sol` and does not accept her own implementation. Stop after five unsuccessful correction iterations and escalate material contract, dependency or scope changes.

Scalar motion, registered transport, search, CLI grammar, release and Arc02 are outside this slice. All project rows remain open until project review.

Durable supporting evidence belongs under the canonical slice `artifacts/` directory after coordinator integration. The assigned scratch override permits CDC artifacts here for review and integration without canonical mutations.

## Exit

Every S row has an explicit disposition and attributable evidence. The coordinator writes the slice close and bubble-up after independent CDC verification, then obtains separate fresh review of Arc01 composition.

## Version History

- **1.0 · 28 December 2026** — Define musical actions on four-class sets and labelled pairings.
- **1.1 · 28 December 2026** — [Close locally](closing-report.md) at `a0a1371` with S1–S8 independently checked.

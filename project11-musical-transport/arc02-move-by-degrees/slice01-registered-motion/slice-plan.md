---
slice: slice01-registered-motion
version: '1.1'
status: closed
---

# Slice01 · Registered motion

28 December 2026 · Arc02 · CDC Sol

## Outcome and scope

A public mt-only Rust client can distinguish a signed chromatic move from a signed degree move in a supplied periodic pitch-class collection, retain ordered players and full register, and map players reversibly between explicitly anchored equal-sized collections. This delivers Project11 MT11-04–05 and supporting MT11-14–16 for this increment. Arc02 is one slice; later voicing fibres, connection transport, route searches and release remain outside scope.

## Contract

Expose an owned `scale::RegisteredScale` whose private invariant is a nonempty distinct collection of twelve-tone pitch classes and an explicit signed registered origin which belongs to the collection. Canonical increasing residues define the scalar successor; the origin defines degree zero. Delegate periodic coordinates, signed shift, mapping and carry to the accepted provider's borrowed `PeriodicScale`, reconstructed from owned storage without self-reference or a copied arithmetic engine.

Accept signed i64 registered pitches and degree offsets. Preserve supplied voice order and multiplicity. The ordinary shift and map operations return bounded endpoints when bounds are supplied; playing an explicit sequence of degree moves validates every intermediate registered result. Document inclusive bounds and distinguish the two contracts with an out-and-back sequence that has an acceptable final endpoint and an unacceptable intermediate endpoint. Validate and return a typed error without partial results; retain the first offending voice index and provider error distinctions. Reject malformed collections, invalid origins, unequal cardinalities, nonmembers, invalid bounds and arithmetic overflow. Empty voice input remains a valid ordered tuple, subject to collection/alignment validation.

Provide `shift`, `shift_voices`, `map_to`, `map_voices`, explicit chromatic movement and an ergonomic checked bridge from `VoicedChord`. MIDI-range conversion is a checked representation boundary; scalar operations themselves retain signed register. Existing quintal `t1`, `t_minus1`, inversion behaviour, errors, imports and CLI output remain compatible.

For C3 G3 D4 A4 = [48,55,62,69] in {0,2,7,9}, T1 yields [49,56,63,70], t1 yields [50,57,67,72], t-1 reverses it, and t4 yields [60,67,74,81]. Mapping carries the exact source degree from its declared origin into the target origin, plus the requested signed degree offset. Reversing swaps collections and negates the offset; composition adds offsets through compatible intermediate collections. Raising the target origin by twelve raises every mapped voice by twelve.

## Delivery and evidence

CC provides public typed API, tests, rustdoc and a packaged registered-motion example or checked README client. The example retains actual ordered input and displays the chromatic/scalar contrast, inverse, common octave and an explicitly anchored collection mapping. Reuse `PcChord`, `PcStack` or `VoicedChord` inputs where useful without discarding supplied order.

CDC independently reads the actual diff and checks a standalone mt-only Rust client using adjacent-member stepping as an independent oracle. Cover every nonempty pitch-class subset, representative signed registered members and offsets, one-note/irregular/symmetric cases, both seams, repeated steps, inverse and composition, mapping with changed origins, voice order/multiplicity, first-error ordering, overflow and endpoint/played bounds. Compare the legacy four-voice helpers on valid inputs and keep representation-limit differences explicit. Compose Arc01's actual connector result with the new degree motion in an external client.

Run the complete stable and Rust 1.91.0 matrix: default workspace, mt no-default, midi, serde and combined features in debug/release; formatting; locked Clippy all targets across supported features; warning-denied docs. Preserve per-command logs and exact snapshot applicability. The coordinator owns package replay and fresh arc composition evidence; CDC reviews their attributable evidence rather than claiming to reproduce it.

## Ownership and exit

Baseline mt-rs a0a13716 on UAT branch; provider is the exact staged 0.2.0 candidate from the parent `.cargo/config.toml`. Coordinator owns canonical planning/source edits, Git and packaging. CC Luna owns implementation in `/private/tmp/mt11arc2.4i6i44j1/cc`; CDC Sol writes only `/private/tmp/mt11arc2.4i6i44j1/sol` and independently verifies a frozen review copy. Durable evidence will be integrated into the canonical slice `artifacts/` home by the coordinator. No Git writes or publishing by CDC.

Every S row receives an attributable final disposition, candidate/provider pins, findings and correction history. CDC provides `cdc-verification.md`, `cdc-retrospective.md` and an arc retrospective after independent checks. Coordinator closes/bubbles up after reviewing the evidence. All Project11 rows remain open for eventual project composition and Operator decision. Stop at Arc02 local closure; new scope, convention or dependency choices return to Duncan through the coordinator. The existing five-unsuccessful-iteration cap applies.

## Assignment history

- The coordinator issued [the initial assignment](cc-prompt.md) on 28 December 2026. It is [closed locally](closing-report.md).

## Version History

- **1.0 · 28 December 2026** — Define one slice for owned registered scalar motion and explicitly anchored mapping.
- **1.1 · 28 December 2026** — Close S1–S8 on `f97ecc4` after CDC review of both compiler runs and the final candidate.

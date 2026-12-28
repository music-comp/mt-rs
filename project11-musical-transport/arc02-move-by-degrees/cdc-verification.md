# Arc02 fresh assembled-package review

28 December 2026. Reviewer: fresh OpenAI Codex assembled-arc review context, assigned Sol High. This context authored and ran its own mt-only client and did not implement or repair the candidate. Writes are restricted to the assigned `gate/` scratch directory; no Git mutation or external action was performed.

**Verdict: A1–A5 pass for local Arc02 acceptance at `f97ecc4ea15c2dd42a04fb4216e6299572131034`. No blocking source, composition, package or evidence finding remains.**

## Exact reviewed pair

- mt-rs baseline `a0a13716a61a310be2a3034e6c497c905abc8948`; final candidate `f97ecc4ea15c2dd42a04fb4216e6299572131034`, tree `ec8e64327e1b22e2e875d69f9a6a6138a520350b`. The live source HEAD/tree were independently checked.
- discrete-maths `0.2.0` staged from `7d2507691a6cfa6af33d0adceab5d98521df3576`, tree `3672b6170f17bfc718697ec7142c0e0a8a2d97ee`. Provider archive SHA-256 independently recomputed: `160cdd3df75d1ac5d15abd7423286b574124d866375ae324bc078a145d6b3dcd`.
- Stable mt library archive SHA-256: `b6003a152bdd339d773898fafbf0aabd7e231031f2d035d3ec93cf792e9d4732`; Rust 1.91 library: `eb464aea0b53fd00e12a1742782d393f2bbbf5d6de3fb834a852fe9c24a095d8`.
- Stable CLI archive SHA-256: `dca4e2fb6a95b14a2b9a1173002f2ec59e1b580e7a5eee78dcdc1eba3f42364a`; Rust 1.91 CLI: `83e3e2ad8219802476899e6f043ca977e5d0b370341fa9d451325361ad89285c`.

The actual tested public libraries were `/private/tmp/mt11arc2.4i6i44j1/{stable,msrv}/dist/music-comp-mt-0.8.0`. Independent `diff -qr` found their complete extracted payloads identical despite different archive digests. `audit.rs` independently compared all 184 packaged source/test/example files, README and original manifest against the clean frozen candidate bytes, successfully for both extractions. Both package VCS records identify `f97ecc4`. The shipped normalized and original manifests request maths `0.2.0`, declare Rust `1.91.0`, include the new example, and contain no unpublished patch or provider path. A parent `.cargo/config.toml` supplies the intended local staging override outside the packages.

## Reproduced composition and arithmetic

`main.rs` imports only `music_comp_mt`. `replay.rs` creates two external manifests, runs their client with `--locked`, saves `cargo metadata --locked --format-version 1` and `cargo tree --locked -i music-comp-discrete-maths`, and executes each extracted package's shipped `registered_motion` example. Both complete successfully. Environment: `CARGO_NET_OFFLINE=true`, `CARGO_HOME=/private/tmp/mt11arc2.4i6i44j1/cargo`, separate gate target directories; stable uses `/private/tmp/dmgroups.E4KfaAGP/current`, toolchain `stable`; minimum uses `/private/tmp/dmgroups.E4KfaAGP/rustup`, toolchain `1.91.0`.

The same client on each package passes:

- Actual Arc01 data flow: C–G/E–B → seven connectors → unique connector with two pure parents → D–A → actual parent stack/PcChord → registered ordered voices → RegisteredScale. The T0/I9 stabilizer is checked on the actual chord. The opening `[48,55,62,69]` is derived from stack order, not substituted as downstream input. Chromatic T1 gives `[49,56,63,70]`, scalar t1 gives `[50,57,67,72]`, inverse recovers the opening and t4 gives `[60,67,74,81]`. Legacy `t1`, `t_minus1` and `inversion_cycle` agree.
- **940,032 shift/carry/inverse cases over all 4,095 nonempty pitch-class collections.** Independent arithmetic scans physical semitones until the next collection member for each adjacent step; offsets include both signs, seams and multiple octaves. Collections are supplied in reverse order. Carry is independently calculated as the signed difference of ambient C-boundary octave numbers.
- **59,030 explicitly anchored mapping/reversal cases.** The reference counts adjacent source members from its origin to the input, then walks that signed count plus the offset in the target collection. One-note, irregular, symmetric and chromatic collections and all origins of the chosen collections are covered. The actual Arc01 chord also passes direct versus composed moves, swap-and-negate reversal and target-origin +12 displacement.
- Ordered unsorted slots, repeated voices, signed register, empty tuples, constructor/nonmember/size/bounds errors, first offending slot and checked MIDI conversion. i64 MIN/MAX include valid extreme cancellation and rejected overflow. A net zero endpoint fits inclusive bounds while `[4,-4]` played stops fail at the first offending intermediate voice; empty played input still validates the full starting tuple.

Raw independently produced evidence: `stable-client.log`, `msrv-client.log`, `stable-metadata.log`, `msrv-metadata.log`, `stable-tree.log`, `msrv-tree.log`, `stable-example.log`, `msrv-example.log`. Both inverse trees identify one provider at the intended staged extraction and the corresponding extracted library. Both shipped examples print exactly the independently checked opening, chromatic/scalar answers, common octave and aligned target `[60,65,75,80]`.

## Source, ownership and compatibility

I read the entire frozen five-file diff: README, scale re-export, new registered module, shipped example and integration tests. `RegisteredScale` privately owns `CyclicSet` and origin; each borrowed `PeriodicScale` view is reconstructed without self-reference. Shift/map/carry computations delegate to the accepted provider. The mt adapter owns twelve-tone validation, chromatic semitone convention, ordered played stops and MIDI boundary. There is no copied generic scalar engine, graph implementation or tuning engine. The new surface is additive; existing legacy helpers and unrelated acoustics/CLI source were not changed. `played_steps` documents and implements full starting-tuple validation before time-ordered stop validation. The checked chord bridge preserves strict ascending order because degree motion is strictly increasing on members.

I independently inspected coordinator `stable.log` and `msrv.log` rather than treating their verdict as my execution. They pin checkout to the final candidate and record Rust 1.101.0 / 1.91.0, fmt, locked all-target/all-feature Clippy, all-feature workspace debug/release suites, warning-denied docs, library-only feature checks, README doc client, installed CLI and harmonics comparison checks. The completed replay also records nine installed CLI parity cases and independently parsed packaged harmonic examples. These are **inspected coordinator evidence**, distinct from my freshly executed composition/provenance checks.

The completed CDC matrix and final rechecks cover both compilers, debug and release: 1,168 executions each for default workspace and combined features, 1,065 without defaults, 1,071 MIDI and 1,088 serde. The per-feature all-target Clippy logs and warning-denied docs complete the agreed matrix. The minimum default/no-default debug and fmt runs use uniquely named final rechecks rather than three ambiguous overlapping original labels. I inspected the matrix driver commands, used `matrix_audit.rs` to independently read and reconcile every accepted raw record (20 test configurations, 12 feature Clippy logs and eight exact-final Clippy/docs/example logs), and compared the matrix snapshot's complete source/test/example trees against the frozen package: tests/examples are identical, and the sole source difference is explanatory rustdoc for `map_to` and `played_steps`. Runtime tests retain applicability because all implementation and test bytes are unchanged; the final package's new documentation was covered by exact-final warning-denied docs and my package clients. This is inspected CDC matrix evidence, not claimed as another execution of the product matrix by this reviewer.

## Final child reconciliation

Read Sol's actual `done-ledger.md`, `cdc-verification.md`, `cdc-retrospective.md` and `arc-cdc-retrospective.md`, the canonical slice closing report and coordinator package replay record. S1–S8 are all independently accepted at the same final source/provider pair. The records account for the formatting correction, explanatory documentation changes and the review driver's overlapping-log error; the ambiguous labels are explicitly excluded and uniquely named complete replacements supply the required checks. No unresolved product finding, scope drop, provider change or new musical convention remains. The retrospectives carry the concrete recommendation to give parallel compiler runs distinct log namespaces. The coordinator integrated the slice close at planning commit `8e3932c`; canonical ledger and verification match the reviewed final scratch records. This completes A1 without treating child acceptance as the composition evidence: the separately reproduced client above supplies that higher-scale check.

## Arc row dispositions

| Row | Disposition | Evidence |
|---|---|---|
| A1 | Pass, reconciled | S1–S8 final accepted ledger, actual CDC verification and both retrospectives, canonical close at `8e3932c`, complete raw-matrix audit, exact final source and findings disposition. |
| A2 | Pass, reproduced | Actual Arc01-derived chord; T1/t1/t-1/t4; legacy inversion agreement on both extracted packages. |
| A3 | Pass, reproduced | Independent adjacent-step/carry oracle over every collection; signed extremes, ordered repeated slots, typed errors, bounds and played stops. |
| A4 | Pass, reproduced | Independently counted origin alignment, composition/reversal, raised target origin and atomic invalid inputs. |
| A5 | Pass, reproduced package checks and inspected matrix | Both package clients/examples and provider trees reproduced; all 184 source/test/example bytes, full extracted payload identity and digests checked; complete dual-compiler/feature matrix plus baseline/CLI/acoustics evidence inspected with snapshot applicability recorded. |

No confirmed defect, optional source nit or unresolved correctness question was found. The supporting musical study and coordinator all-alignments sweep are additional evidence and were not used to replace this independent oracle. No listening conclusion is claimed.

This review is local Arc02 acceptance only. It does not close Project11 rows, attest registry/hosted CI, authorize release, or open Arc03. Generic finite/aligned mathematics remains with discrete-maths; DM-07/08/09 and later-arc obligations retain their existing dispositions.

## Coordinator’s archive note

The scratch logs above identify original runs. See the retained [independent client](artifacts/composition.rs), [output](artifacts/composition.txt), [package record](artifacts/replay.md), [CDC matrix](slice01-registered-motion/artifacts/matrix.txt), [slice review](slice01-registered-motion/cdc-verification.md) and [local closure](closing-report.md). The coordinator checked the two formatted reviewer clients again against the stable package and reproduced the recorded output.

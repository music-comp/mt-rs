# M3 arc independent composition verification

Reviewer: assigned fresh paired reviewer `pair03`, OpenAI Sol High, separate from Luna implementation and Sol slice review. I changed only scratch review files. Scope: Arc03 A1–A4 and composition of M1–M3 on the pinned D3/M3 package pair; Project10 acceptance is excluded.

**Verdict: A1–A4 pass, independently reproduced and reconciled. No unresolved product finding.** Reconciled the slice's S1–S5 acceptance at mt-rs planning `03cebfb1fc8d02c3b8274edbbdf6ada3c16cfb89`, including its closing report, independent review and the original M3 assignment at `276e43c`. One slice was planned and delivered; no capability was dropped or deferred. This verdict permits the coordinator to close the M3 arc. D3 DA10 remains for the separate subsequent checkpoint verdict, after the M3 arc closes.

| Component | Revision | Tree |
|---|---|---|
| D3, music-comp-discrete-maths 0.1.0 | `7b48ba9fde71018741b0deab995296160a6f10f1` | `b3ac1cdd15d6807ac83e3f13660fab5f6977fa82` |
| M3, library and CLI 0.8.0 | `6f99e5e01ee041ab087848878579f2e09ae17cd0` | `db471c38cff9c280f919f2366dcbd54899899601` |

Both consumer builds resolved the same independently reproduced stable provider extraction, `gate/d-stable-final/dist/music-comp-discrete-maths-0.1.0`. Its archive SHA-256 is `d0114a9d82d4d1e234cfd86bbcefaea8fe248dc3524a2f121b7b6e4885cc8bff`. The distinct 1.91.0 provider archive is byte-identical after extraction and was not substituted into that consumer build.

| Row | Verdict | Fresh evidence and reconciliation |
|---|---|---|
| A1 · Adoption | Pass | External packaged client independently enumerates 736 new periodic comparison rows across unequal, singleton, non-octave and explicit equal grids. Checks exact original `Partial` retention/order/fractions, degree/period/index, caller labels and label ownership after the caller's String is dropped. Includes 76 → 75 and 180 → 200, exact lower ties and adjacent floats, malformed ratios/label counts, and collapsed-level comparison errors preserving the physical source. Existing alternate-reference and MIDI checks also pass. |
| A2 · Musical result | Pass | Independent formula `C3 = 440 × 2^(-21/12)` and physical partials 1/3/9/27 with separate 0/1/2/3 octave shifts give three successive 3/2 ratios, C3/G3/D4/A4 and final unrounded 441.4931414447601 Hz. Exact fractions retain 27/8 versus octave-reduced 27/16. Both actual unpacked examples run with defaults in debug and release on both compilers; a separate Rust parser verifies their printed frequency, ratio, register, label, carry and residual fields at displayed precision. Pure-fifths output is 130.812783, 196.219174, 294.328761 and 441.493141 Hz, with +0.000000/+1.955001/+3.910002/+5.865003 cents. |
| A3 · Compatibility | Pass | Each fresh package replay runs 2,676 native test/doctest executions in 35 summaries, workspace debug/release, warning-denied Clippy/docs, fmt, external README client and installed command. The retained independent JSON/model checker freshly passes named/raw 110/256/415 Hz, 415/432/440 references, exact schema/model equality, table/Markdown precision, all 128 MIDI names, both range boundaries, absent/null/object MIDI, malformed input, 65,536 rows and broken pipe on both installations. Nine established commands, including help, scale/chord, OTH identify/export and graph output, match the exact retained M2 binaries byte for byte on both compilers. M1/M2 and CLI/JSON implementation are unchanged in the eight-file M3 diff; no additional named temperament exists. |
| A4 · Distribution | Pass | Actual provider/library/CLI archives, VCS pins, all 178 library and 6 CLI source/test/example files plus root README, metadata and dependency trees match. Both source and installed graphs contain one provider at the selected stable extraction; installation selects the corresponding extracted mt-rs library. Cross-compiler extractions match in all 32 provider, 184 library and 12 CLI files. Feature-only CI selects exactly D3, development guide gives its SHA/tree/digest and an outside-both-checkouts patch recipe, and shipped manifests/versions/lockfile are unchanged. README doctests and extracted examples execute. No reverse dependency or shipped scratch patch exists. |

The coordinator owns the extra full feature matrices and coverage. I inspected their logged commands/results and reconciled them with the slice record: five complete library configurations per compiler, 5,323 successful executions in 60 summaries each. Coverage is 96.71% workspace lines (8,505 lines, 280 missed), above the binding 90% gate; new-wrapper line coverage is explicitly 75.51%, with no per-module threshold. These are coordinator-run results, not independent executions I claim to have authored. My own replays separately run all-feature workspace integration/doctests plus the no-default/midi/serde library-unit subsets. Hosted CI remains coordinator-owned and is not established by these local runs.

## Archive identities

| Archive SHA-256 | Stable 1.101.0 | Rust 1.91.0 |
|---|---|---|
| music-comp-mt | `85fc38d07798124eef1001b73510a3ddb939fadea293fbb3f22c4d173273aaa1` | `769e6806fc986535f6b2214076b3f81acb79278fddae46e2e11e0027eac7e898` |
| music-comp-mt-cli | `b1bed21ad3b912058b1d105a1cd990d899b6309b987b50f1047e3f12e95ac033` | `f5cc28f42b0e898f5af4a16e577d4bb6f7c016a18a9fcf0853d887998a98fe1d` |

## Reproduction and evidence boundary

All review files and logs are in `/private/tmp/partials03.82wNZutz/gate`. See `README.md` for the retained Rust replay interface, explicit toolchains and isolated offline Cargo home. Main logs: `m-{stable,msrv}.log`, `m-*-json.log`, `m-*-legacy.log`, `m-*-examples.log`, `audit.log`. Portable sources: `m-probe.rs`, `m-run.rs`, `m-check.rs`, `d-oracle.rs`, `legacy-cli.rs`, `examples.rs`, `audit.rs`. The inherited Arc02 clients remain attributed in the replay guide; the fresh M3 witnesses are in `m-probe.rs` and `examples.rs`.

One verifier-only trial failed: my first periodic-example parser expected a second comma before parenthesised cents. The source format has one comma. I corrected only `examples.rs`, preserving frequency/label/period/cents assertions, and reran both profiles/toolchains successfully on unchanged archives. Initial logs remain `m-*-examples-initial-checker-error.log`. The retained JSON client emits two dead-code warnings from unused oracle helpers; product warning-denied gates pass.

Staged consumer packaging uses the established disposable override/lockfile and `--allow-dirty --no-verify`, followed by actual extracted builds and installation. Local archive/extracted-package verification establishes neither registry publication nor new hosted CI. Nonbinary floating powers retain documented f64 limits; ordinary frequency comparisons use relative 1e-12, unrounded residuals absolute 1e-8 cents, exact discrete/schema fields compare exactly. Project04 stays open. MA13 and Duncan's Project10 acceptance remain separate.

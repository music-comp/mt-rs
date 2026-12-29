# Arc05 independent assembled review

**PASS — local Arc05 closure.** All A1–A5 criteria are supported at the exact
source/provider pair below. S1–S9 are independently closed and reconciled.
No unresolved production finding.

28 December 2026. Canonical child closure checked at planning commit
`5c9b788c1d53d40bbad1d124760af16cd9deb53a`.

Reviewed mt-rs `5bdc38433090e2375f3b4682b96a2e8eb004b6fe`, tree
`4a6c9b161eab8f877456e00318733cc32049b88f`, above Arc04
`04b4613b516acd3b5eeecf8f129f8e4a1f3a7ff8`. Provider:
discrete-maths `7d2507691a6cfa6af33d0adceab5d98521df3576`, staged
0.2.0 archive SHA-256
`160cdd3df75d1ac5d15abd7423286b574124d866375ae324bc078a145d6b3dcd`.

This is the fresh assembled-arc review. Luna implemented the increment, Sol
independently checked the slice and ran the full matrices, and the coordinator
integrated and packaged it. I independently inspected the final change, wrote
and executed the assembled mt-only client against both actual extractions,
audited source/archive/provider provenance and inspected all 48 matrix logs.
No source, planning, provider or Git mutation was made by this reviewer. All
custom review code is Rust and remains in this gate directory.

## Acceptance

| Row | Verdict | Evidence |
|---|---|---|
| A1 Reviewed delivery | PASS | Six-file final diff, CC frozen handoff, exact final source/package identity, all nine independently closed child rows and both retrospective records reconciled at canonical child closure `5c9b788c`. |
| A2 Physical returns | PASS | Same real five-arc values flow into the return API; both families, arbitrary origins, signed pitches, inverse, identity, bounds, invalid routes and four-lap octave carry checked. |
| A3 Finite group | PASS | Independent graph and cycle reconstruction; 373 walks on each of two genuinely different trees, both rules and all eight states; exact diagonal C4 versus identity. |
| A4 Coordinate changes | PASS | All tree edges in both directions and families flatten; 2,400 independent arbitrary-label edge equations; noncommuting three-cycle separates the conjugation conventions; physical pitches retained. |
| A5 Compatible packages | PASS | Both actual packaged clients and exact provider provenance pass; all 48 complete matrix logs inspected; coordinator README/CLI/acoustics package evidence reconciled. |

## What the client actually composes

`main.rs` carries Arc01's chosen connector into the later increments. Starting
with C–G and E–B, the dyad API finds seven connectors and selects the unique
two-pure-parent D–A result. Its actual C–G–D–A parent stack supplies the
registered opening and the action/stabilizer checks. Arc02 derives the scalar
successor `[50,57,67,72]` from the opening `[48,55,62,69]`.

Arc03 changes the chosen zero to that successor, applies the recovered
relative step and recovers the original sounding tuple. Arc04's actual
common-tone connection checks the two halfway routes and the signed reference
trace. Those same recovered pitches, selected chord, scalar target and actual
connection enter `returns::assembled_return`. Arc05's checked loop maps the
opening state to the derived scalar target and plays exactly that target.
The inverse restores the opening. Concatenated loops compose in playback
order. Four laps restore the finite state while raising every player twelve
semitones. This is a data flow through all five public capabilities, using only
`music-comp-mt` as a direct dependency.

The complete Four Returns reference has 49 sounding stops. Both packaged runs
match it and basses `[48,50,55,57,60]`, with final `[60,67,74,81]`. The two
families and all four native states also receive four-lap checks under both
rules. Successor coordinates explicitly reverse native quartal predecessor
numbering. Finite identity is never used as a substitute for signed register.

The local reference walk and historical catalogue are byte copies of the
provided Four Returns material, included at compile time with the client.
The client has no runtime dependency on a planning checkout or provider data
file. The shipped production example embeds its attributed twelve-edge lap.

## Independent loop and coordinate oracles

The gate enumerates the 228 accepted chords and derives the 600 undirected
edges from set differences: exactly one pitch disappears, one vacant pitch
appears and their signed change is one semitone. It independently enumerates
root traversals and sounding representatives, and moves the actual affected
player slot for every common-tone edge. Fixed-index playback is predicted
from independent native-rank representatives and the declared normalized-bass
octave policy. No provider graph, transport map or production trace supplies
these expected physical answers.

Roots `[0,2,7,9]` and `[0,1,4,6]` yield different undirected 227-edge trees.
From each public forest the gate independently reconstructs all root paths.
Each production fundamental route must contain exactly one non-tree edge and
equal its independently reconstructed fundamental route or reverse. The
373 observed non-tree edges equal the complete complement of that tree in
the independently derived graph. Two root labels alone are not the evidence
for different trees.

For each root, rule and walk, all eight states receive independent physical
playback, finite-map, inverse and reverse checks: 11,936 cases and 129,056
independent forward physical stops per packaged run. Signed loop sums observed
are `-12`, `0` and `12`. Dividing by twelve and reducing only the finite answer
modulo four predicts both families' common-tone successor rotations. The exact
computed group member set is the simultaneous diagonal C4; fixed-index gives
only the identity. Both trees produce those same respective groups.

For every tree edge, the exposed framed connection gives identity in both
directions and both families. Independently of those tree frames, arbitrary
root and interior permutations are checked against physical edge transitions
on all 1,200 directed edges and both families: 2,400 edge equations. With
old-to-new root labels `g=[1,2,0,3]`, the reference loop gives `g P g^-1`.
The deliberately computed `g^-1 P g` differs in both families. Additional
interior label changes cancel around the closed walk. Registered playback
remains unchanged.

Boundary checks cover empty identity, wrong roots/families/tuples/rules,
nonedges, self edges, unknown chords, nonclosed routes, invalid cycle/group
limits, duplicate and invalid local labels, absent/inappropriate playback
policies, opening/intermediate/inverted bounds and signed i64 overflow.
The direct closed-route intermediate-bound check returns to the original
endpoint yet rejects the intervening out-of-range stop. Inherited Arc04 checks
also cover 9,600 directed representative cases per rule, 28,800 octave-shifted
cases and 28,800 joins per rule, plus 9,600 historical raw-state carry checks.

## Ownership, source and packages

The final six changed files were read in full: README, the new return module,
the existing connection bridge, explicit OTH exports, integration tests and
the runnable example. The connection changes are additive typed errors and
`pub(super)` access. Checked construction and private state preserve map
invariants. Root and rule identity survive inversion and local-map equality;
the documentation distinguishes local labels from musical states.

`HarmonicReturn` delegates cycles to `CycleBasis`, closed maps to `loop_map`,
group closure to `holonomy`, tree coordinates to `tree_frames` and local
changes to `reframe`. Playback reuses the checked Arc04 registered view.
There is no copied graph/group engine, provider edit, manifest change, new
dependency or CLI grammar. DM-07–09 remain met by the accepted provider and
existing musical composition; no new provider gap was found.

`audit.rs` verified all 229 tracked files in the CC export, Sol snapshot and
both packaging inputs against the exact final Git objects. Both actual
libraries have all 193 source/test/example files, README and original manifest
equal to final source. The registry requirement `0.2.0`, Rust floor `1.91.0`
and archive VCS pin are retained, with no shipped local override. Both client
metadata and inverse trees show the actual extracted library and exactly one
provider at the intended staged path. The active provider equals an
independently extracted provider archive byte for byte.

The auditor independently unpacked all four mt/CLI archives. Every library
payload byte equals its actual extraction. For the CLI, a strict initial
comparison detected the deliberate installation lock adjustment. Both raw
CLI lockfiles record a registry source and checksum for mt; that checksum
equals the corresponding compiler's actual library archive SHA-256. The tested
CLI lock differs only by removal of those exact two lines for the external
local-library override. All other CLI bytes match. This was an evidence
accounting correction, not a production defect or blanket exclusion. Exact
diffs are retained in `stable-cli-lock-override.diff` and
`msrv-cli-lock-override.diff`; the coordinator's replay record now explains it.
The post-override stable/MSRV trees match across all 199 library and 12 CLI
files. Full archive digests are retained in `provenance.txt`.

## Compiler and compatibility evidence

`run_client.rs` ran from the actual `gate/stable-client` and
`gate/msrv-client` directories, with separate targets, offline locked
resolution, the parent provider override and the designated cache. Exact
rustc identities are 1.101.0 (`4fe83d837`) and 1.91.0 (`f8297e351`) on
aarch64-apple-darwin. Each real extracted library passed the entire gate;
command, cwd, status, metadata and inverse-tree output are retained in the
compiler-labelled logs.

Sol executed the full matrices concurrently with isolated targets and
execution locks. I read the Rust recipe and independently audited all 48
completed logs with `matrix_audit.rs`. For each compiler and debug/release
profile, the passing test/doc-test counts are respectively 1,178 default,
1,075 no defaults, 1,081 MIDI, 1,098 serde and 1,178 combined: 11,220
executions per compiler. Both also passed fmt, all six locked all-target
warning-denied Clippy variants, warning-denied documentation and all five
incremental examples. `matrix-audit.txt` records the per-log results. These
full matrices are attributed to the independent slice reviewer; this gate
does not claim to have rerun them.

The coordinator's actual package logs were inspected separately. Both finish
`ALL PACKAGE CHECKS PASS`. They cover 33 external README doctests including
the new return example, all nine installed CLI comparisons against Arc04,
the acoustic public/CLI model checks including 128 MIDI round trips and
independent debug/release parsing of both harmonics examples. All five
transport examples run from each actual library extraction. The replay record
correctly distinguishes raw archives, temporary local overrides, source
matrices and package clients. Two unused-function warnings belong to the
archived external acoustic checker; product Clippy and docs deny warnings.

## Final reconciliation and limits

Read the final `done-ledger.md`, `cdc-verification.md`, slice
`cdc-retrospective.md` and `arc-cdc-retrospective.md`, then the canonical child
ledger and closing report at planning `5c9b788c`. All nine opening rows are
done, with no deferral, no-op or unexplained omission. Their source/provider
pins, 229-file freeze comparison, 193-file library population and compiler
counts agree with this gate's direct evidence. Sol's independent root pair
and physical-stem frame oracle supplement this gate's different root pair
and independent cycle reconstruction. Different totals of intermediate
physical stops follow from those different trees and are explicitly
distinguished; both reviewers check the full 11,936-case population.

CC's pre-freeze corrections to native-rank ordering, successor coordinates
and reverse-route construction are reflected in final source and tests.
The coordinator's README placement/pitch correction and request for reusable
registered/framed views, explicit errors and interior edge visibility also
landed before freeze. The reviewer adapter compile failures occurred against
the evolving draft API and were corrected in reviewer code; they are not
post-freeze production repair. The raw-versus-resolved CLI lock distinction is
now explicitly reconciled in both independent records and the canonical replay
recipe. No provider gap or substantive source finding remains unresolved.

The sole slice recomposes into the roadmap's closed-route, finite-group and
coordinate-change capability using the actual five-arc public journey. The
coordinator's proposed arc close and canonical replay recipe agree with the
delivered increment and preserve the distinction between independently
executed checks, inspected child execution records and coordinator-executed
package/study checks. No new structural plan change is required by this review.

This verdict accepts local Arc05 only. It supports MT11-10 and contributes
evidence for MT11-09 and MT11-14–16. Arc06, the final Borrowed Step, project
acceptance, hosted CI, registry adoption and publication remain open. No
listening or perceptual claim is inferred from symbolic or playback checks.

## Coordinator’s archive

- [Slice verification](slice01-harmonic-returns/cdc-verification.md) and [decisions](slice01-harmonic-returns/ledger.md)
- [Assembled client](artifacts/composition/main.rs), [return checks](artifacts/composition/returns.rs), [observed results](artifacts/composition.txt) and [replay instructions](artifacts/replay.md)
- [Provenance](artifacts/provenance.txt), [toolchains](artifacts/compiler-versions.txt), [matrix audit](artifacts/matrix-audit.txt) and the temporary CLI lockfile differences for [stable](artifacts/stable-cli-lock-override.diff) and [1.91.0](artifacts/msrv-cli-lock-override.diff)
- [Coordinator’s census and argument](artifacts/returns.md) and [Home on D](artifacts/README.md)

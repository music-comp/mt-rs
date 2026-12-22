# Pitch-class sets and OTH group actions · Local acceptance

[Assignment](cc-prompt.md) · [Ledger](ledger.md) · [Independent review](cdc-verification.md) · [Retrospective](cdc-retrospective.md)

Sophie accepted S01–S05 after CDC's independent decision. Provider `b6241fabca5f9e50694f16feadda222c49e129ab`, mt-rs `ed3680f98481c2a90a59cbca8fb7ab6e282b1e25`. Each assignment shared across two plans has a single delivery and one joint decision. The records below preserve CC's proposed status at handoff. Temporary file and log names in the contributor records refer to private scratch. The committed source and tests are the delivered change.

## Manager verification

Sophie ran from the two Git archives. Locked metadata located the direct provider at the intended export. The actual composite action shell block ran against a detached local clone of its declared revision. Both Cargo versions selected that clone and the action refused to overwrite its previous configuration. Hosted CI remains a separate gate.

Formatting, make lint, make docs and make coverage-check passed with 8,265 of 8,586 lines covered (96.26%). Stable 1.95.0 and exact 1.91.0 passed locked workspace tests with all features plus separate default, midi, serde and midi,serde library runs per toolchain with warnings denied.

Source and extracted libraries matched the 0.7.3 reference byte for byte across 123,565 transcript rows. These overlap in musical coverage. They comprise 25,714 public observations, 20,736 ordered dyad inputs, 9,569 coordinates, 35,280 spelling results, 6,161 voicings, 25,610 finite and harmony records and 495 adjacency rows. Eight CLI calls, all 14 orbits, 9,600 directed transports and Four Returns agreed, including the 49-row walk and 52 attacks in the identical MIDI. The exchange probe uses bit masks and XOR independently of production. All 245,025 ordered pairs gave 1,200 directed links on 228 admitted vertices.

The unpatched registry check still fails on the unpublished music-comp-discrete-maths 0.1.0. The isolated three-package stage passed. The three packaged lock edges match the actual archive hashes. CLI and external client metadata select the extractions. Each Rust file was compared with the source and extraction.

| Staged archive | SHA-256 |
|---|---|
| music-comp-discrete-maths-0.1.0 | f114d04612e7aa2c770e94f343b29b1cdfc4ccc41380e0dcb1aae40c534d155d |
| music-comp-mt-0.7.3 | 03390599b4962d2d90c1c0cfbe9d1bfce0b5e9cb9e4980254363800ea7e81579 |
| music-comp-mt-cli-0.7.3 | 4dce3c38c3bc1a5e43fbc9be47ca4a629814f0346e54f82926622424017a3135 |

## Scope and controls

The provider's period-12 conversions sit behind the existing public Rust and Serde boundary. Retain the sorted BTreeSet of bytes for PitchClassSet, native membership and checked array conversion for PcChord. Only unnamed and named four-sets with four distinct canonical points qualify as PcChord. Validation precedes reduction of wire values. The existing tree and array keep their established Debug, comparison and serialisation semantics.

Both representative constructors now use the same prefix projection. For 7,7,7 the unreduced coordinates 0,7,14,21 project to 0,7,2,9. Requiring the input intervals to sum to one period would reject this witness. Spelling and generator order belong to the caller. The provider's unordered image orbit may collapse equal images, whereas mode numbers remain the first original rotation indices. All 495 quartets are enumerated before applying the musical legality rule. The graph retains its existing storage and traversal.

The first draft of Sophie's probe expected 2,400 directed moves. Both prior sources disproved that count before integration. A neighbour walk counts each undirected edge twice already. A separate generator enumeration and XOR comparison establish 600 undirected edges or 1,200 directed moves. The 9,600 ordered transports count a different population. No product behaviour was changed to satisfy the mistaken expectation.


Durable clients — [harmony](artifacts/finite-music.rs) and [exchange](artifacts/exchange.rs) with a [Bash replay](artifacts/replay.sh). The replay accepts the two clone paths, the mt-rs revision and optionally the matching successful staging directory.

## Contributor evidence

### CC intake · Project01 Arc03 Slice02 / Project08 Arc03 Slice01

CC GPT-6 Luna High. Read both issued prompts, slice plans and ledgers,
both project delivery sections, Arc03 plans and prior Arc02 closes.
Checked mt planning AGENTS, source instructions, Make, CLAUDE, workflow,
Cargo files, development guide and action. Read the provider finite and
cyclic source and tests and the mt set_class, quintal group, orbit, modes,
base_space, types, quartal wrappers and affected tests. Compared the
unmodified 0.7.3 source. Collaboration, Rust, testing and work-verification
guidance applied. Readback was sent to Sophie before edits.

Exact clean inputs were provider b6241fabca5f9e50694f16feadda222c49e129ab
and adopter abd53eab409beec4a2286da0177a7af9ea616a05. Reference
2439924a2d72de38eea56ecb2ddf2ac9eab7b3ef. Git archives and
all modifications are in this private directory. No project checkout or
index was changed. The provider is a prerequisite and is read only.

Contract is to adapt sorted unique pitch sets at period 12, preserve the
BTreeSet<u8> public and Serde boundary, and validate wire bytes before
reduction. Share orbit representative projection and use finite actions,
distinct rotations, combinations and unique exchange. Keep musical legality,
labels, spelling, raw modes and graph policy in mt-rs. Update the action and
guide pins together. No manifests, locks, features, versions or remote work.

### CC proposed close · paired finite-set adoption

Combined mt-rs patch (`mt.patch` in scratch) applies cleanly to abd53ea. Provider
b6241fa is unchanged. Independent review and manager delivery gates remain
outstanding.

| Row | Proposed disposition | Evidence |
|---|---|---|
| S01 | Done | Action and guide both pin b6241fa. Existing BTreeSet, derives, public signatures and wire rejection remain. Source and lock/manifests byte-identical outside the listed patch. Existing Serde and raw-boundary tests pass. |
| S02 | Done | Independent arithmetic oracle checks 4,096 sets, 98,304 T/I actions, normal order, prime and interval counts; 224 prime representatives including empty. All 256 raw u8 shifts checked. Existing set_class suite passes, including Forte labels. |
| S03 | Done | Independent nested quartet enumeration checks 495 quartets, 228 legal, all 11,880 actions, sorted orbit images and named classification including unnamed cases. 245,025 graph pairs checked against original legality and semitone difference. All 14 representative recipes and first distinct rotation indices checked. Existing quintal and quartal suites pass. |
| S04 | Pending independent delivery | Focused native tests, fmt and denied Clippy pass in the isolated export. Sophie owns full dual-toolchain, coverage, package, CLI, old/new and musical replay gates. No hosted or registry success claimed. |
| S05 | Pending independent review | CDC and Sophie reconcile provenance, residuals and actual callers before acceptance. |

Exact commands in the isolated gate-mt export with CARGO_HOME and
CARGO_TARGET_DIR under this directory and CARGO_NET_OFFLINE=true. The
scratch manifest patches the provider path, leaving the returned patch's
manifests and lock unchanged.

```sh
cargo fmt --all -- --check
cargo clippy -p music-comp-mt --all-targets --all-features -- -D warnings
cargo test -p music-comp-mt --all-features --test tests -- set_class
cargo test -p music-comp-mt --all-features --test tests -- quintal
cargo test -p music-comp-mt --all-features --test tests -- quartal
cargo test -p music-comp-mt --all-features --test finite_actions
git apply --check "$S/mt.patch"
```

Affected suite counts were 31, 322 and 118 respectively. The new suite has
3 tests. See affected.log and final-focused.log. Patch application was
checked in a second pristine Git archive. Full independent gate results
belong to the manager and reviewer.

An initial scratch build picked up a copied Cargo-home config pointing to
an older extracted provider. The config was moved aside, retained as
inherited-config.toml, and the isolated build was rerun against the intended
provider. The initial failure remains in test-set.log and the successful
rerun in test-set-final.log.

The source of the earlier directed chord arithmetic is the historical
20c9f2a chord source, with Reece McMillin and Ozan Kaşıkçı in its history.
The set-class tie ordering, group, orbit, modes and base-space witnesses are
later Duncan McGreggor work, including 38f2d98, 87f3d08, 55e8a3e,
89a727e and 11459b2. The old 0.7.3 set-class source retains these laws.
The provider implements the mathematical operations, while the adopter
retains Forte lookup, pitch conversion, checked wire boundaries, orbit
labels and first-match policy, legal-chord filtering and semitone adjacency.
Representative recipes can span multiple turns. Prefixes are projected
modulo 12 individually. No physical voicings, stack order, duality, graph
storage or parent matching changed.

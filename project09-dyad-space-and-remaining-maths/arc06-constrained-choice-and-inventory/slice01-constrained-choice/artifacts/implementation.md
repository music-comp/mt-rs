# Arc06 Slice01 · CC implementation record

## Intake and scope

Read both Arc06 plans, ledgers, slice plans and assignments, both planning
AGENTS files, the collaboration-framework and Rust guidance, the inherited
remaining-maths inventory and prior Arc05 close reports. Reviewed the
research introduction and constrained enumeration, register and graph
boundaries. The coordinator owns the complete historical file and operation
register and the full delivery matrix. Sol owns independent verification.
Work is confined to the two private release candidates and these scratch files.
The source manifests, versions, dependency direction and lockfiles are unchanged.

## Candidate revisions

* Provider `1f81cad2d9dc2170b55bd3da7fefd630ff0bfbae` adds ordered finite
  incidence and tied maxima, independent tests, README example, attribution,
  Rust instructions and the complete integration-test release CI command.
* Adopter `09f777b32b39348d1e1c0659b973f0aad0865f9f` pins the provider in
  four locations. It indexes pitch classes once per melody and retains source
  positions, family order, first inversion and existing checked placement.
  Grouped distance maxima preserve every tied chord in pitch-class order;
  quartal centrality uses the same index and comparator. Pivot chords use
  a stable equality join. Functional windows and monotonic trajectories use
  standard slice/iterator operations. The orbit example uses checked alignment.
* Superseded provider `b960558` and `04628dc` corrected a Clippy test warning,
  added attribution and improved the README placement and musical example.
  Superseded adopter `0a6d9d5` corrected a test reference to a private helper.
  Superseded `eb1de8d` corrected the README’s assumed default top offset by
  explicitly setting it to zero. The resulting standalone example passed.

## Self-checks

* `cargo +stable test --locked --all-features --offline` in the provider
  passed, including direct membership, sparse and empty rows, repeated labels,
  extrema and grouped ties. Strict all-target, all-feature Clippy passed.
* `cargo +stable test --locked --offline --all-features --workspace
  --all-targets` and corresponding Clippy with `-D warnings` passed in a
  private adopter copy using the pinned provider path patch. The copy alone
  has the patched lockfile. All 384 valid target/scope combinations match
  the direct base scan, and invalid MIDI targets preserve error position.
* The added pivot regression compares ordered nested scans over 1,296
  tonic/mode combinations. It passed after replacing the private helper
  in the test with public `CyclicSet` construction.
* Rust-only `luna-extract.rs` extracted both marked README code blocks.
  `rustc` linked each against its built library and both executables passed.
* `cargo +stable fmt --all`, `git diff --check`, and the coordinator’s Rust
  guide checker passed. The checker retained 67 guide links with zero target
  changes. The coordinator runs the full toolchain, package, coverage, inventory
  and release matrices against the final SHAs.

## Proposed outcomes

DS01 and DS02 have direct finite-relation and extrema witnesses. DS03 and
MS03 retain existing graph, interval, set, rhythm and musical boundaries,
subject to the coordinator’s full operation register and Sol’s independent
review. DS04, MS01, MS02 and MS04 have candidate, pivot, grouped ranking,
README and stable test evidence as described above. These are proposed-done
claims pending independent acceptance. No registry delivery, publication or
project-scale acceptance is claimed. The retired MIDI timing decision remains
with DM-05 and MT-05.

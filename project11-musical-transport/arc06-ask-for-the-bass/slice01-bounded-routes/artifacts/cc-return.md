# CC return · Arc06 Slice01

## Delivered

The frozen isolated export contains the finite and registered shortest-route
wrappers, public policy and result views, typed errors, public integration
tests, README guidance, executable rustdoc, and the packaged borrowed_step
example with its historical walk input. No CLI, manifest, dependency or
provider changes were made.

## Decisions and corrections

- Reused the provider's finite and integer lifted searches. Finite goals retain
  family and rank. Registered keys retain the finite state and signed bass
  octave, which uniquely determine the ordered tuple. Bounds apply at each
  stop, and neighbours outside the representable i64 domain are excluded.
- Direction describes the base chromatic replacement for either rule.
  Fixed-index sounding routes require the existing explicit register policy.
  Finite queries reject bounds. Discovery exhaustion has a direct
  DiscoveryLimit variant for mt-only clients. A valid empty journey and
  complete unreachability remain distinct.
- The projected chord distance is zero for the successor and octave goals.
  The successor finite rank requires 12 edges, while the octave finite rank
  is already satisfied. The corresponding registered ascending routes require
  12 and 48 edges. This distinction corrected the initial example assertion.
- The example derives the pure connector, action, origin, scalar target and
  return prediction through public APIs. The historical four-lap comparison
  remains separate from the search witness and the three-phrase performance.
  The example checks all 49 historical stops.
- The score uses sounding pitches, bassoon/clarinet/oboe/flute on channels
  1–4, 76 BPM and 480 ticks per beat. Phrase starts are beats 0, 17 and 36.
  Opening, midpoint and arrival last two beats, including both sides of
  Borrow's additional scalar step. Final cutoff is beat 52. Unchanged voices
  sustain. The suspension interpretation remains a listening question.
- The historical MIDI remains preserved at the provider; only the walk text
  needed by the packaged example is copied into the consumer.

## Verification on the frozen source

With RUSTUP_HOME=/private/tmp/dmgroups.E4KfaAGP/current,
CARGO_HOME=/private/tmp/mt11arc6.b5W0Lodb/cargo and CARGO_NET_OFFLINE=true:

- cargo test --locked --workspace --all-features --quiet passed.
- cargo fmt --all -- --check passed.
- cargo clippy --locked --workspace --all-targets --all-features -- -D warnings passed.
- RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --all-features --no-deps passed.
- cargo run --locked -p music-comp-mt --example borrowed_step -- --midi PATH
  passed and produced the three-phrase MIDI. The temporary output was removed.
- Focused route tests cover both families, both rules, replay, direction,
  bounds, validation, budget and signed register limits.

## Criterion handoff

- S1–S3: checked public routes, policy and tests are ready for independent
  physical enumeration.
- S4–S5: example and score are ready for independent dataflow and MIDI checks.
- S6: shared provider search and register operations remain authoritative.
- S7–S8: coordinator and CDC own the full compiler matrix, package and
  provenance checks.
- S9: source freeze was explicitly signalled to coordinator and CDC before
  frozen-source verification. No production changes followed the signal.

The independent review and final integration decisions remain with CDC and
the coordinator. No Git changes or publication were performed by CC.

# Slice01 integration replay

**31 December 2026.** Source `fccdcf6dacb94017c33e1d7a1eec2c31d039a610` on `feature/one-key-two-names`, parent `80f6dccb`. The commissioned [assignment](../cc-prompt.md) was recorded at planning revision `6f3cad5d`. The coordinator applied the CC candidate and simplified the starting coordinate for the spelled pitch offset. The provider still supplies integration. The lesson now opens with the keyboard question, asserts the observed equalities and explains how the letter affects octave labelling. The example index identifies the unreleased study.

## Reproduction

The following checks passed on the integrated revision with the locked registry provider `music-comp-discrete-maths 0.2.0`. The two workspace runs each included 78 library doctests. The focused suite on 1.91.0 passed all four tests.

```text
cargo fmt --all --check
cargo clippy --offline --locked --workspace --all-targets --all-features -- -D warnings
cargo doc --offline --locked --workspace --all-features --no-deps
cargo test --offline --locked --workspace --all-features
cargo test --offline --locked --workspace
cargo +1.91.0 test --offline --locked -p music-comp-mt --all-features --test one_key_two_names
cargo package --offline --locked -p music-comp-mt
cargo run --offline --locked -p music-comp-mt --example one_key_two_names
cargo +1.91.0 run --offline --locked -p music-comp-mt --example one_key_two_names
cargo run --offline --locked --manifest-path target/package/music-comp-mt-0.9.0/Cargo.toml --example one_key_two_names
```

Separate temporary target directories were used for the minimum toolchain and extracted client. Cargo reported the integrated source revision in the extracted package. Its README and example matched the checkout byte for byte. Its example output and the 1.91.0 output both matched [the checkout result](lesson.txt). The [release comparison](release-check/README.md) passed with default features and MIDI, including the registered double-flat cases. This comparison checks agreement with the released library. Literal spelling and sound expectations provide separate evidence of musical correctness.

The [independent CDC review](../cdc-verification.md) owns the slice verdict. The next increment retains the same example and extends the comparison to narrowing and range failures.

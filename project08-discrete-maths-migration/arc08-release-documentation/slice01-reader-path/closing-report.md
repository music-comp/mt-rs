# Proposed close · Reader path

Source commit `c0f59f86` on `release/0.9.x` contains the README, introductory
guide, example index, focused advanced studies and verification-comment correction.
The [example decisions](artifacts/example-decisions.md) account for every
fenced block in the original README.

## Checks performed

- Created a fresh Rust application in `/private/tmp/mt-reader-study` with the
  documented Git revision and root provider patch. `cargo run` produced
  `Partial 7: 770 Hz`, `Ratio 7/4` and `G5 -31.17 cents`.
- Cloned the release branch to `/private/tmp/mt-reader-check` and ran all
  15 indexed examples with the provider configuration. Each exited 0.
  Graph examples ran in debug mode during this check.
- Ran `rustdoc --edition 2021 --test docs/advanced-studies.md` against the
  isolated library build with its dependency search path. All 18 snippets passed.
- Confirmed that `--locked` with the provider patch rejects the original
  lockfile. The example commands permit the disposable checkout lockfile to
  update. The source lockfile remains unchanged.
- `git diff --check` passed before the scoped commit.

## Review

The independent package, minimum/stable and installed-CLI checks are assigned
to Sophie. The source commit is ready for review. Acceptance remains pending.

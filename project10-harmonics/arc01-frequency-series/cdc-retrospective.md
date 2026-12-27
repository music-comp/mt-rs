# Harmonics Arc01 retrospective

Coordinator synthesis, 27 December 2026. Read with the [slice retrospective](slice01-frequency-series/cdc-retrospective.md) and [independent composition review](cdc-verification.md).

## What the musical example caught

The numbers 3, 6 and 12 are distinct harmonic numbers and give the same reduced ratio. A check of ratios alone would happily accept three identical rows. Verifying index and product independently, alongside the fraction, makes that mistake observable. Keep this example when note spelling and MIDI arrive, and add a case where two different physical frequencies map to one comparison note.

## Review and reproduction

Sol caught the original compiler override during D1. The corrected M1 checks selected each toolchain explicitly. Review also caught an early shell-based setup procedure. Direct Git and Cargo commands plus declarative TOML now reproduce the local build. The observer outside the source checkout was important because an unpatched clone would use the published dependency.

Coverage tooling needed the same attention as the compilers. The installed cargo-llvm-cov 0.6.21 reported 84.90% on the unchanged staged baseline. Re-reading those profiles with an isolated 0.9.4 build accounted for additional code and returned 95.55% including the path dependency. Fresh 0.9.4 workspace runs are the comparable pair. For example, the CLI module went from 480 reported lines with the older tool to 923 on the fresh baseline. The project threshold stays at 90%.

## Follow-through

At M2 intake the Project10 coordinator should preserve the raw series as an independent fixture, check the actual tool versions and run the existing installed-command comparisons alongside the new command. Refresh the help expectation only for the intentional command addition. No evidence from this slice demonstrates temperament, JSON, MIDI or registry readiness. A general framework change is unwarranted.

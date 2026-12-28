# M2 · Review retrospective

The coordinator retained the cross-project decisions, Sol directed the slices and reviewed Luna’s implementation, and a fresh Sol review checked the installed pair. [Library reflection](slice01-comparison-and-midi/cdc-retrospective.md) · [Command reflection](slice02-harmonics-command/cdc-retrospective.md) · [Composition evidence](cdc-verification.md)

The alternate A4 example caught a planning error before implementation. A2 is two octaves below A4 and so 415/4 = 103.75 Hz. A3 gives the original 207.5 Hz witness. Recording both alongside raw 110 Hz made the distinction between retuning and comparison testable.

The JSON and stream checks both required us to examine what the verifier measured. A default JSON parse could move a correctly emitted token by one binary64 step. The independent tests now check the original number or request correctly rounded input. A read-only stdout could also be silently ignored. A saturated nonblocking socket with its reader still present forced a real error in all three formats. The installed command propagated that error while retaining the established quiet handling of a closed pipe. Unit tests separately checked write and flush errors using rendered harmonics output.

Early review corrected the draft table spacing and the expected raw 256 Hz residual. Literal snapshots now cover both A2 and C2, including double-digit signed deviations. Sol’s recommendation for the next pair is to keep a verified provider archive and numerical reference fixed before adoption, test the model and installed command independently, and agree on exact display examples early.

The local package evidence and the earlier hosted checks concern different revisions. Keep release manifests clean, push the provider first whenever authorised, and repeat the registry checks when a compatible package is available. The project-wide replay and Duncan’s acceptance remain outstanding.

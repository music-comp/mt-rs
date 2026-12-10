# Candidate2 README static fence inventory

Source: `/tmp/mt-rs-root10-candidate2/README.md`. I read the complete 796-line file in bounded ranges 1–200, 201–400, 401–600, and 601–796. SHA-256 is `8024daf0173760813c8b930ec4151218ea9ed774f62f79ab46b1aaf85058909f`.

The file contains 17 complete Rust-class fences: 15 tagged `rust` and 2 tagged `compile_fail`. The following body and tag extents were all loaded. The shown examples do not request `midi` or `serde`; this is a static feature classification, not compiler evidence. The two compile-fail examples intentionally test private field access. No fence was executed in this intake.

| Body lines | Tag | Static feature need |
| ---: | --- | --- |
| 29–58 | `rust` | default |
| 150–166 | `rust` | default |
| 200–227 | `rust` | default |
| 233–249 | `rust` | default |
| 277–296 | `rust` | default |
| 322–338 | `rust` | default |
| 344–348 | `compile_fail` | default; private-field negative |
| 352–362 | `compile_fail` | default; private-field negative |
| 379–396 | `rust` | default; figured-bass example |
| 409–434 | `rust` | default |
| 440–453 | `rust` | default |
| 471–489 | `rust` | default |
| 503–565 | `rust` | default |
| 571–600 | `rust` | default |
| 606–627 | `rust` | default |
| 637–677 | `rust` | default |
| 691–703 | `rust` | default |

The C2 README adds a “Numeric figured-bass realization” section between the Core Note API and symbolic-notation sections. It documents `Result<Vec<Realization>, FiguredBassError>`, whole-number intervals, signed accidental deltas, register/order and strict-above-bass behavior, complete-list shorthand, supported/unsupported modes, and a G3 C-major 6/4 example returning C4 and E4 with sound `[60, 64]`. These teaching and example changes are a protected predecessor surface for Slice11. Existing counterpoint wording remains bounded and unchanged in substance; the project-structure mention moved from line 730 in the 994 snapshot to line 777 here.

# Final README Rust-class fences

Source: `README.md`, SHA-256 `029c8fa557fe8a9fb896d697ad8f7781f460fe47b5feb982149bf0b5733dc4d9`, 834 lines.
Complete Rust-class fences: 18 (16 `rust`, 2 `compile_fail`). Every listed complete body/tag was extracted from the final README; the external consumer includes each unchanged body and directive.

| Fence opener–closer lines | Tag | Result |
|---:|---|---|
| 28–59 | `rust` | executed in external consumer |
| 142–167 | `rust` | executed in external consumer |
| 187–205 | `rust` | executed in external consumer |
| 237–266 | `rust` | executed in external consumer |
| 270–288 | `rust` | executed in external consumer |
| 314–335 | `rust` | executed in external consumer |
| 359–377 | `rust` | executed in external consumer |
| 381–387 | `compile_fail` | executed in external consumer |
| 389–401 | `compile_fail` | executed in external consumer |
| 416–435 | `rust` | executed in external consumer |
| 446–473 | `rust` | executed in external consumer |
| 477–492 | `rust` | executed in external consumer |
| 508–528 | `rust` | executed in external consumer |
| 540–604 | `rust` | executed in external consumer |
| 608–639 | `rust` | executed in external consumer |
| 643–666 | `rust` | executed in external consumer |
| 674–716 | `rust` | executed in external consumer |
| 728–742 | `rust` | executed in external consumer |

Consumer: `artifacts/readme-consumer/` with its own `[workspace]`, path dependency to the actual library, its own offline lock and isolated target. The feature union `midi` + `serde` covers the full README dependency surface; `rust` examples executed, `compile_fail` examples were required to fail for their documented privacy violations.

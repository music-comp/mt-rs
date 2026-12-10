# Immutable snapshot README fence inventory

Source: `/tmp/mt-rs-root09-candidate2/README.md` (749 lines). The complete README was read in bounded overlapping ranges 1–190, 189–407, and 408–749. This is the historical immutable snapshot population only.

There are 48 fence delimiter lines (24 complete fences). The Rust-class population is 16 complete fences: 14 `rust` and 2 `compile_fail`. The remaining fences are TOML, shell, text, or CLI transcripts and are outside the Rust-class execution population. Every listed Rust-class body and its opening tag was read in full; this does not claim compilation or execution.

| Body lines | Opening tag | Static feature note |
| ---: | --- | --- |
| 29–58 | `rust` | default-feature API |
| 150–166 | `rust` | default-feature API |
| 200–227 | `rust` | default-feature API |
| 233–249 | `rust` | default-feature API |
| 275–291 | `rust` | default-feature API |
| 297–301 | `compile_fail` | intended private-field rejection |
| 305–315 | `compile_fail` | intended private-field rejection |
| 332–349 | `rust` | default-feature API |
| 362–387 | `rust` | default-feature API |
| 393–406 | `rust` | default-feature API |
| 424–442 | `rust` | default-feature API |
| 456–518 | `rust` | default-feature API |
| 524–553 | `rust` | default-feature API |
| 559–580 | `rust` | default-feature API |
| 590–630 | `rust` | default-feature API |
| 644–656 | `rust` | default-feature API |

The bodies use the library’s ordinary public APIs and do not request `midi` or `serde`; this is a static import/feature classification, not proof from a compiler. All original assertions and both compile-fail directives are retained as baseline content. Root must enumerate, load, classify, and later externally exercise the complete accepted10/current README population; this 16-fence count does not predict it.

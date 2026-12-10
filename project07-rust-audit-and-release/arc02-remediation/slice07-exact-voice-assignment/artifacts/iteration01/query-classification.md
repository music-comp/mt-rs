# Refinement01 current-source query classification

Source is the frozen C1 candidate `db64eeb6…` (HEAD `7b265370…`, overlay `2c663315…`, unchanged lock `bd95283d…`). The two commands used identical explicit sorted150 Rust/Markdown paths and their distinct literal patterns; full argv/path population/UTC, exit/stderr and stdout hashes are in `query-evidence.json`, and every full matching line is in the sibling stdout files. Query results are lexical/source coverage, not a compiler call graph. Both commands exited0 with empty stderr.

## Query1 — `minimal_movement|VoiceLeading|VoiceMovement|min_voiced_chord_l1`

93 matching lines /11 paths. Each returned row is assigned below:

| Path and every matching line | Classification / enclosing body read |
| --- | --- |
| `README.md:320,322,328,334,339,346,347,352` | New generic Result contract and runnable consumer, including two actual calls (`339,346`), errors and fixed-metric distinction. Entire lines300–365 read. |
| `crates/mt/examples/geodesic.rs:29,164,203,232,250` | Protected import/calls to fixed `min_voiced_chord_l1`, not generic Result. Complete relevant geodesic renderer/printer had been read in my initial implementation context; C1 verification independently confirms review. |
| `crates/mt/examples/orbit_progression.rs:27,184,390,447,453` | Protected import, cost calls and assertions for the fixed matcher, not generic Result. Complete selector/progression metric context was read in my earlier context and independently by C1. |
| `crates/mt/src/harmonize/mod.rs:21,71` | Protected fixed-matcher edge metric documentation. |
| `crates/mt/src/harmonize/viterbi.rs:2,40,91,126,127,128,129` | Protected fixed-matcher import/calls and explanatory edge comments; complete Viterbi was read. |
| `crates/mt/src/quartal/mod.rs:67`; `crates/mt/src/quintal/mod.rs:20` | Protected re-exports of the bounded fixed matcher. |
| `crates/mt/src/voice_leading/min_l1.rs:47` | Protected fixed matcher function body; full58-line file read. |
| `crates/mt/src/voice_leading/mod.rs:3,15,28,29,36,43,54,75,76,78,80,87,119,126,132,135,140,148` | Line3 re-exports the fixed metric. Remaining matches are the generic result/error/API docs, implementation, helper and inline overflow unit; complete151-line owner read. |
| `crates/mt/tests/voice_leading/test_min_l1.rs:5,30,37,45,59,70,73,92,95,100` | Existing test owner: fixed-matcher tests/positional comparison plus generic calls at70/95 and result total diagnostics. Complete108-line owner read. |
| `crates/mt/tests/voice_leading/test_voice_leading.rs:4,21,38,65,83,91,99,105,122,359,403,408,413,416,419,420,430,431,437,445,446,451,541,558,582,593,603,608,623,628,651,662,669,672,675` | Existing generic test owner: old calls, all literals/lengths, public `?`/Error consumer, bounded cost oracle and passive-serde cases. Complete682-line owner read. |

The complete generic implementation has no additional production caller in this projection. The README adds one generic consumer to the two existing test owners. Fixed-matcher imports/calls/exports above remain distinct APIs.

## Query2 — `total_distance|\.semitones|voice_leading|positional|PERMS`

80 matching lines /14 paths. This classification contains only actual Query2 rows; it deliberately excludes the query1-only generic call rows.

| Path and every matching line | Classification / enclosing body read |
| --- | --- |
| `README.md:120,320,334,340,341,354,704` | Module summary and new API consumer/width/fixed-metric teaching; line704 is only repository-layout lexical context. Entire new section lines300–365 read. |
| `crates/mt/examples/geodesic.rs:29`; `crates/mt/examples/orbit_progression.rs:27`; `crates/mt/src/harmonize/viterbi.rs:2` | Protected fixed-matcher imports, not generic Result consumers. Complete relevant bodies were read in my earlier implementation context and independently by C1. |
| `crates/mt/src/harmonize/mod.rs:21,71` | Protected fixed-metric documentation. |
| `crates/mt/src/lib.rs:50` | Public module declaration; unchanged export boundary. |
| `crates/mt/src/quartal/mod.rs:67`; `crates/mt/src/quintal/mod.rs:20` | Protected bounded-matcher re-exports. |
| `crates/mt/src/voice_leading/min_l1.rs:5,36,44,49` | Fixed matcher `PERMS`, corrected positional-equivalence docs and unchanged body; complete58-line file read. |
| `crates/mt/src/voice_leading/mod.rs:31,89,112,118,128` | Generic `u64` field, empty result, initialized/checked accumulator and final result; complete151-line owner read. |
| `crates/mt/tests/tests.rs:21`; `crates/mt/tests/voice_leading/mod.rs:2` | Existing integration module wiring; unchanged. |
| `crates/mt/tests/voice_leading/test_min_l1.rs:5,49,74,76,99,104,106` | Existing owner imports and fixed positional literal; generic total comparisons and diagnostics. Complete108-line owner read. |
| `crates/mt/tests/voice_leading/test_voice_leading.rs:4,7,21,22,38,43,45,65,66,83,84,91,92,99,100,105,106,122,123,359,367,381,416,419,422,431,441,541,543,558,560,582,584,593,595,603,608,623,628,637,639,640,648,665,666,667,676` | Existing generic test owner: result/error fields, literal movement/total assertions, `?` consumer, independent cost comparisons and serde numeric checks. Complete682-line owner read. |

There is no newly discovered generic Result caller outside README and the two allowed existing test owners. Query1 has93 rows/11 paths; Query2 has80 rows/14 paths; both covered all150 explicit inputs. C1 identified the earlier50/10 and45/14 files as exact accepted15 pre-edit outputs; they remain intact and are not represented as final evidence.

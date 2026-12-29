# Original README example decisions

Source baseline [0ff677bd README](https://github.com/music-comp/mt-rs/blob/0ff677bd97f293fceab41462f23958ca4fe652f2/README.md). Each fenced block is accounted for below. Destinations refer to the release checkout unless noted.

| Original line and lesson | Learning goal | Disposition and destination |
|---|---|---|
| 23 · As a Library (toml) | Dependency setup | README and getting-started Git pin and provider patch |
| 28 · As a Library (rust) | Construct chords, identify notes, intervals and scales | README triad; advanced-studies Notes and scales; public Interval, Chord and Scale Rustdoc |
| 79 · Physical harmonic series (rust) | Compute exact harmonic ratios | getting-started Read the seventh partial; HarmonicSeries Rustdoc |
| 101 · Comparing harmonics (sh) | Compare CLI harmonic output and references | README CLI; CLI guide in field manual |
| 123 · Comparing explicit periodic tunings (rust) | Compare a periodic grid | periodic_harmonics in examples.md |
| 146 · As a CLI (sh) | Install CLI | README Use the CLI |
| 157 · As a CLI (sh) | Run scale and chord commands | README CLI and field manual CLI guide |
| 230 · Advanced Theory (rust) | Explore advanced theory modules | field manual and advanced-studies Functional harmony, Neo-Riemannian transformations, Pitch-class sets |
| 292 · Quintal/Quartal Voice-Leading Geometry (rust) | Explore base graph, centrality and inversion cycles | farthest, geodesic, distance_matrix and voicing_space in examples.md; advanced-studies Finite classification |
| 336 · Feature Flags (toml) | Enable optional MIDI and serde | README feature description |
| 346 · Core Note API (rust) | Read registered chord and scale notes | advanced-studies Notes and scales |
| 379 · Core Note API (rust) | Inspect chord and scale accessors | advanced-studies Notes and scales; getter Rustdoc |
| 426 · Numeric figured-bass realization (rust) | Realize numeric figured bass | advanced-studies Figured bass |
| 471 · Reading symbolic notation (rust) | Parse symbolic chord spelling | advanced-studies Symbolic notation |
| 493 · Reading symbolic notation (compile_fail) | Show private chord fields | Chord API and getter Rustdoc; advanced-studies Notes and scales |
| 501 · Reading symbolic notation (compile_fail) | Show private scale fields | Scale API and getter Rustdoc; advanced-studies Notes and scales |
| 531 · Exact voice assignment (rust) | Match voices by sounding distance | advanced-studies Voice assignment |
| 563 · Indexed harmonization candidates (rust) | Inspect ranked harmonizations | advanced-studies Ranked harmonizations |
| 582 · Harmony Analysis (rust) | Find functional and secondary dominants and pivots | advanced-studies Functional harmony |
| 619 · Neo-Riemannian Transformations (rust) | Follow parallel and relative transformations | advanced-studies Neo-Riemannian transformations |
| 657 · Pitch-Class Set Theory (rust) | Compare normal form, prime form and interval vector | advanced-studies Pitch-class sets |
| 693 · Quintal Voice-Leading Geometry (rust) | Explore graph distances and inversion cycles | farthest, distance_matrix, voicing_space in examples.md; quintal Rustdoc |
| 769 · Sets, stacks and finite classification (rust) | Classify sets and inspect inversion symmetry | advanced-studies Finite classification; musical_actions in examples.md |
| 784 · Quartal Perspective (Dual View) (rust) | Compare quartal and quintal perspectives | advanced-studies Stack and sounding order; quartal Rustdoc |
| 821 · Quartal Perspective (Dual View) (rust) | Separate ordered stacks, sorted sets and MIDI voicings | advanced-studies Stack and sounding order |
| 860 · Open Tone Harmony Mode Analysis (rust) | Rotate modes and locate parent scales | advanced-studies OTH modes; quintal Rustdoc |
| 915 · Melody Harmonization (rust) | Rank melody harmonizations | harmonize_melody in examples.md; advanced-studies Ranked harmonizations |
| 981 · Eight voicings, four jazz symbols (sh) | Identify OTH voicings using CLI | README CLI; field manual CLI guide |
| 988 · Eight voicings, four jazz symbols (text) | Read example identification output | field manual CLI guide |
| 1002 · Ordered inversion and pitch classes (rust) | Track voice identities through inversion | advanced-studies Ordered inversion; registered_motion in examples.md |
| 1022 · Altering stack members (rust) | Parse altered stack and change bass | advanced-studies Altered stack symbols |
| 1038 · From a stack to a lead sheet and back to MIDI (rust) | Round-trip stack, jazz name and MIDI voicing | advanced-studies Lead sheets and MIDI voicing |
| 1076 · Connecting two independent dyads (rust) | Find common neighbours of dyads | musical_actions in examples.md; OTH DyadSpace Rustdoc |
| 1102 · Moving two voices over a held dyad (rust) | Find paths over a held dyad | advanced-studies Moving over a held dyad |
| 1152 · Registered scalar motion (rust) | Compare scalar and chromatic motion | registered_motion in examples.md |
| 1179 · Choosing a voicing (rust) | Place and recover finite voicing states | voicing_space in examples.md |
| 1214 · Taking two routes (rust) | Compare two harmonic routes | harmonic_connection in examples.md |
| 1248 · Come home differently (rust) | Track returns and octave carry | harmonic_return and borrowed_step in examples.md |
| 1306 · Asking for the bass (rust) | Search a bounded registered route | advanced-studies A bounded route |
| 1344 · Asking for the bass (sh) | Run a quartet study and export MIDI | borrowed_step in examples.md |
| 1360 · Identifying an OTH voicing (sh) | Identify two ordered OTH voicings | field manual CLI guide |
| 1377 · Identifying an OTH voicing (sh) | Check MIDI and altered-stack identification | field manual CLI guide |
| 1400 · Reading dyads across time (rust) | Compare dyads across attacks | advanced-studies Dyads across time |
| 1425 · Borrowing two dyads (sh) | Name and identify a pair of dyads | field manual CLI guide; advanced-studies Borrowed dyads |
| 1448 · Borrowing two dyads (sh) | Compare formal and dyad readings | field manual CLI guide |
| 1463 · Borrowing two dyads (rust) | Parse dyad pair and rank shared parents | advanced-studies Borrowed dyads |
| 1479 · Open Tone Harmony CLI Commands (sh) | Run OTH CLI queries | field manual CLI guide |
| 1521 · Runnable Examples (sh) | Run graph studies | farthest and oth_ridge_verify in examples.md |
| 1547 · Building From Source (sh) | Build and check source | discrete-maths-development and field manual maintenance guide |
| 1569 · Project Structure (text) | Locate workspace components | field manual orientation |

The focused studies retain distinct executable API lessons. Existing programs carry the corresponding voice-leading, tuning and graph demonstrations. CLI output and operational commands live with the field manual and development guide.

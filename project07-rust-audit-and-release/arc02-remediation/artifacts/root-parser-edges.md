# Root follow-up: supported accidental syntax and signed formatter edge

Observed2026-12-08 America/Chicago by root against immutable release/0.6.x12dc43f2648333edff2a89a9b57052ee8cd56202. This supplements existing parser RUST-006 and numeric RUST-007 cases; no new source edits, acceptance or separate audit is claimed.

The full Pitch::try_parse body and from_regex implementation were inspected. try_parse explicitly supports uppercase S and Unicode sharp♯, while REGEX_PITCH's accidental character class omits both. These supported spellings are silently cut to C by the regex path. Actual public outputs agree in debug/release:

| Input/path | Actual | Required declared spelling |
| --- | --- | --- |
| Pitch try_parse C♯ or CS | PC1 |PC1 |
| Pitch from_regex C♯ or CS | PC0, matched only C |PC1, match full accidental |
| Chord from_regex C♯ minor or CS minor | successful rootPC0 |rootPC1 |
| Scale from_regex C♯ major or CS major | ModeFromRegex error |same successful rootPC1 as ASCII C#major |
| ASCII C# controls | direct/regex/chord/scale rootPC1 |PC1 |

Separately, Pitch::new(C,i8::MIN) is representable, and parsing C plus128ASCIIflats returns accidental-128. Display calls i8::abs: debug panics attempting to negate the minimum; release formats only C (length1). Correct formatted length is129 (C plus128flats). Preserve this actual storage-domain boundary in the future007repair; do not invent an unsupported-input policy merely to conceal the formatter overflow.

Exact external consumer:

```rust
use music_comp_mt::{note::{Pitch,NoteLetter},chord::Chord,scale::Scale};
fn main(){
 for s in ["C♯","CS","C#"] { println!("pitch {s}: direct={:?} regex={:?}",Pitch::try_parse(s).map(|p|p.as_u8()),Pitch::from_regex(s).map(|(p,m)|(p.as_u8(),m.as_str().to_string()))); }
 for s in ["C♯ minor","CS minor","C# minor"] { println!("chord {s}: {:?}",std::panic::catch_unwind(||Chord::from_regex(s).map(|c|c.root.as_u8()))); }
 for s in ["C♯ major","CS major","C# major"] { println!("scale {s}: {:?}",std::panic::catch_unwind(||Scale::from_regex(s).map(|s|s.tonic.as_u8()))); }
 let p=Pitch::new(NoteLetter::C,i8::MIN);println!("minimum accidental display: {:?}",std::panic::catch_unwind(||p.to_string().len()));
 println!("128flats parse: {:?}",Pitch::try_parse(&format!("C{}","b".repeat(128))).map(|p|p.accidental));
}
```

Both cargo run --quiet --offline --locked --manifest-path /tmp/mt-rs-oth-probe/Cargo.toml --bin parser_edges and the same command with --release exited0, using root-owned CARGO_TARGET_DIR=/tmp/mt-rs-root-review-target. The package points at immutable .6, default library features. The diagnostic harness deliberately catches formatter panics; exit0 is not passing library behavior. Expected_PC1 follows the documented sharp alias and the independent one-semitone accidental definition, not a different production selector. Parser and formatter followups do not alter accepted first OTHstack sourcec5b8af8 or expand PC-only renderer spelling scope.

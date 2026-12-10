# Contextual harmony and triad transformations

Static specimen at source4871c6b. Source bodies were inspected, but these complete programs have not compiled or run here. Revalidate final accepted source before delivery.

These helpers answer specific questions about twelve-tone pitch classes and supplied kinds. They do not infer a complete historical or stylistic analysis from one chord. Keep the musical context and the helper's actual predicate explicit.

`diatonic_triads` and `diatonic_sevenths` build thirds on each of the seven diatonic Mode degrees. Other named modes return an empty collection, even harmonic/melodic minor with seven tones. `compatible_scales` delegates to mode-backed pitch-class containment search. `pivot_chords` compares diatonic triad PC sets between two contexts. These helpers do not inspect a progression's function or voice leading.

`roman_numeral` finds the root's diatonic degree, then labels the supplied quality/number. A Some result does not require every supplied chord tone to belong to the scale. `secondary_dominant` recognizes Major/Dominant quality and a root a perfect fifth above a non-I diatonic target; it does not inspect a subsequent resolution.

```rust
use music_comp_mt::{analysis, harmony};
use music_comp_mt::chord::{Chord, Number, Quality};
use music_comp_mt::note::{NoteLetter, Pitch};
use music_comp_mt::scale::Mode;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let c = Pitch::new(NoteLetter::C, 0);
    let diatonic = harmony::diatonic_triads(c, Mode::Ionian);
    assert_eq!(diatonic.len(), 7);
    assert_eq!(diatonic[4].root, Pitch::new(NoteLetter::G, 0));
    assert_eq!(diatonic[4].quality, Quality::Major);
    assert!(harmony::diatonic_triads(c, Mode::HarmonicMinor).is_empty());
    let c_minor = Chord::new(c, Quality::Minor, Number::Triad);
    assert_eq!(analysis::roman_numeral(c, Mode::Ionian, &c_minor)
        .ok_or("root degree missing")?.label, "i");
    assert!(c_minor.pitch_classes_in_chord_order().contains(&3)); // Eb is outside C Ionian.
    let d_major = Chord::new(Pitch::new(NoteLetter::D, 0), Quality::Major, Number::Triad);
    let secondary = analysis::secondary_dominant(c, Mode::Ionian, &d_major)
        .ok_or("secondary relation missing")?;
    assert_eq!((secondary.label.as_str(), secondary.target_degree), ("V/V", 5));
    Ok(())
}
```

`common_tones` checks membership by PC but returns exact Pitch values from the first argument, in that argument's order. Repetitions are retained. It is not a deduplicated sorted set intersection.

```rust
use music_comp_mt::harmony::common_tones;
use music_comp_mt::note::{NoteLetter, Pitch};

fn main() {
    let cb = Pitch::new(NoteLetter::C, -1);
    let b = Pitch::new(NoteLetter::B, 0);
    let a = Pitch::new(NoteLetter::A, 0);
    let retained = common_tones(&[cb, a, b, cb], &[b]);
    assert_eq!(retained, [cb, b, cb]);
    assert_eq!(retained.iter().map(|p| p.to_string()).collect::<Vec<_>>(), ["Cb", "B", "Cb"]);
}
```

Neo-Riemannian P/R/L operations accept only Major or Minor Triad. They construct a new canonical-PC-spelled root at default register/root position; this is a transformation of triad kind/root, not preservation of every Chord field. P/R/L involution at the musical root/quality level does not imply whole-object equality after two calls on a custom-spelled/inverted/register-adjusted Chord. `transform_chain` includes the original as its first element; an empty chain clones it without validating triad eligibility.

```rust
use music_comp_mt::chord::{Chord, Number, Quality};
use music_comp_mt::neo_riemannian::{transform, transform_chain, NROperation};
use music_comp_mt::note::{NoteLetter, Pitch};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let c_major = Chord::new(Pitch::new(NoteLetter::C, 0), Quality::Major, Number::Triad);
    let parallel = transform(&c_major, NROperation::P)?;
    let relative = transform(&c_major, NROperation::R)?;
    let leading = transform(&c_major, NROperation::L)?;
    assert_eq!((parallel.root(), parallel.quality()), (Pitch::new(NoteLetter::C, 0), Quality::Minor));
    assert_eq!((relative.root(), relative.quality()), (Pitch::new(NoteLetter::A, 0), Quality::Minor));
    assert_eq!((leading.root(), leading.quality()), (Pitch::new(NoteLetter::E, 0), Quality::Minor));
    let path = transform_chain(&c_major, &[NROperation::P, NROperation::R, NROperation::L])?;
    assert_eq!(path.len(), 4);
    assert_eq!(path[0], c_major);
    let seventh = Chord::new(Pitch::new(NoteLetter::C, 0), Quality::Major, Number::Seventh);
    assert!(transform(&seventh, NROperation::P).is_err());
    assert_eq!(transform_chain(&seventh, &[])?, vec![seventh]);
    Ok(())
}
```

When maintaining this family, trace which views it uses. PC containment can remain usable at symbolic registers where Notes production fails. Keep source-spelling preservation where the API promises it, and do not silently replace a contextual label with a full membership certificate. Public analysis/report records are passive data; deserializing them does not recalculate the claim.

Owners: [diatonic generation](../../../../crates/mt/src/harmony/diatonic.rs), [common tones](../../../../crates/mt/src/harmony/common_tones.rs), [compatibility](../../../../crates/mt/src/harmony/compatibility.rs), [pivots](../../../../crates/mt/src/harmony/pivot.rs), [Roman labels](../../../../crates/mt/src/analysis/roman.rs), [secondary relations](../../../../crates/mt/src/analysis/secondary.rs), [P/R/L](../../../../crates/mt/src/neo_riemannian/mod.rs). Tests: [harmony](../../../../crates/mt/tests/harmony/mod.rs), [analysis](../../../../crates/mt/tests/analysis/mod.rs), [NR](../../../../crates/mt/tests/neo_riemannian/test_nr.rs). These anchors locate actual suites; no execution is claimed here.

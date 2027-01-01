# Contextual harmony and triad transformations

## How do I retain a walk through a space?

[Walk through a harmonic space](../../../harmonic-walk.md) shows how to
record checked moves and explicit holds while retaining the original
catalogue and relation. The [runnable study](../../../../crates/mt/examples/harmonic_walk.rs)
prints the ordered visits and steps.

## Can C minor be labelled i in C Ionian?

Yes. The root C belongs to the scale, so the library can label its
degree. E♭ lies outside the scale. A Roman numeral alone tells you
too little to decide whether every pitch belongs.

`diatonic_triads` and `diatonic_sevenths` stack thirds on each degree of a diatonic mode. The former builds triads and the latter builds tetrads. Both constructions are tertian. Other named modes return an empty collection, even harmonic/melodic minor with seven tones. `compatible_scales` delegates to mode-backed pitch-class containment search. `pivot_chords` compares diatonic triad PC sets between two contexts. These helpers do not inspect a progression's function or voice leading.

`roman_numeral` finds the root’s degree, then labels the chord’s quality
and size. `secondary_dominant` looks for major or dominant quality and a
root a perfect fifth above a diatonic target other than I. The D major
triad below qualifies as V/V in C even before you play a G chord.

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

## Which spellings survive?

`common_tones` compares pitch classes and returns the matching pitches
from its first argument in their original order. Predict how many times
B or C♭ will appear in this example. Repetitions count.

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

## What returns after two transformations?

The neo-Riemannian operations P, R and L act on major and minor triads.
Applying the same operation twice restores the root pitch class and
quality. Each step uses canonical spelling, root position and default
register, so a particular voicing may change. `transform_chain` begins
with the original chord. An empty chain simply clones it.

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

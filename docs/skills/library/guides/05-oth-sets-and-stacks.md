# OTH sets, named stacks and physical voicings

Play C–G–D–A in ascending fifths. Sorting the pitch classes gives
C–D–G–A. Both lists describe the same keys within an octave, but only
the first tells you how to build this quintal stack.

Open Tone Harmony (OTH) is tetradic. Its basic chord is a tetrad of four distinct pitch classes with a legal ordered traversal. A quintal stack uses fifths (upward steps of `6..=8` semitones modulo 12). A quartal stack uses fourths (`4..=6`). Stacks of perfect fifths give 7/7/7 and stacks of perfect fourths give 5/5/5. The step sizes alone do not specify written spellings.

`PcChord` stores the sorted set and loses input root/order. `PcStack` validates and preserves a named traversal. `VoicedChord` stores ascending physical MIDI and can contain repeated PCs; its gaps need not be a legal root-stack recipe. All three can describe related music while promising different information.

```rust
use music_comp_mt::quintal::{PcChord, PcStack, StackKind, VoicedChord};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let set = PcChord::new([9, 0, 7, 2])?;
    let stack = PcStack::new(StackKind::Quintal, [0, 7, 2, 9])?;
    assert_eq!(set.pcs(), [0, 2, 7, 9]);
    assert_eq!(stack.pitch_classes_in_stack_order(), [0, 7, 2, 9]);
    assert_eq!(stack.intervals_upward_mod12(), [7, 7, 7]);
    assert_eq!(stack.to_pc_chord(), set);
    let dual = stack.dual();
    assert_eq!(dual.kind(), StackKind::Quartal);
    assert_eq!(dual.pitch_classes_in_stack_order(), [9, 2, 7, 0]);
    assert_eq!(dual.intervals_upward_mod12(), [5, 5, 5]);
    assert_eq!(dual.to_pc_chord(), set);
    let physical = VoicedChord::new([48, 55, 62, 69])?;
    assert_eq!(physical.to_pc_chord()?, set);
    assert_eq!(physical.pitch_classes_in_voice_order(), [0, 7, 2, 9]);
    assert_eq!(physical.pitches_descending(), [69, 62, 55, 48]);
    assert_eq!(physical.signed_intervals_descending(), [-7, -7, -7]);
    let altered = PcStack::from_intervals(StackKind::Quintal, 0, [6, 7, 8])?;
    assert_eq!(altered.pitch_classes_in_stack_order(), [0, 6, 1, 9]);
    assert_eq!(altered.dual().intervals_upward_mod12(), [4, 5, 6]);
    let asymmetric = PcStack::from_intervals(StackKind::Quintal, 0, [7, 7, 8])?;
    assert_eq!(asymmetric.dual().intervals_upward_mod12(), [4, 5, 5]);
    let c_fourths = PcStack::from_intervals(StackKind::Quartal, 0, [5, 5, 5])?;
    assert_eq!(c_fourths.pitch_classes_in_stack_order(), [0, 5, 10, 3]);
    assert_eq!(c_fourths.to_pc_chord().pcs(), [0, 3, 5, 10]);
    assert_ne!(c_fourths.to_pc_chord(), set);
    Ok(())
}
```

Modular duality reverses one selected PC traversal and complements the reversed steps: `(a,b,c)` becomes `(12-c,12-b,12-a)`. Physically reversing stored MIDI gives descending negative gaps. It does not magically become a new ascending fourth voicing. Choose an octave lift explicitly when constructing physical sound from a modular traversal.

## Naming stacks and inversions

Use [`oth::OthSymbol`](../../../../crates/mt/src/oth/mod.rs) for the stack name.
Convert an explicit traversal with `OthSymbol::from(stack)` and select a bass
pitch class with `.with_bass(pc)?`. Parsing `C⟨5 ♭3 ♭4⟩/A♭` or `C<5 b3 b4>/Ab`
retains the written root and slash spelling. Positions are counted from 1
in the original stack. Lowering members 3 and 4 together changes only the
middle generating step. The interval name is `<7,6,7>`.

Use `.voicing(bass_octave)?` to realize the selected inversion. For a physical
input, `OthSymbol::try_from(voiced)?` validates the exact spacing and prefers
a literal open stack, then the selected quintal generator and its paired dual.
This choice cannot recover an ambiguous composer's intent. The [jazz
readings](../../../../crates/mt/src/oth/jazz.rs) preserve the sounding bass
and pitch classes. Keep the native name to preserve the upper voices.

For ordered notes without registers, [`OthSymbol::from_pitch_order`](../../../../crates/mt/src/oth/identify.rs)
checks the four pitch classes in low-to-high order. Use `.check_spacing(voiced)?`
to verify the bass and physical intervals once the registers are known.
`.inversion()` counts successor steps for quintal stacks and predecessor steps
for quartal stacks. `.open_dual()` reverses the generating traversal.

Pure fifths and fourths extend to seven tones with `.natural_scale()`, giving
Lydian and Locrian respectively. An altered stack returns `None`. Use
`parent_scales(&symbol.stack().to_pc_chord().pcs())?` to find compatible
parents of the actual transposition.

## Ordered dyads and possible parents

[`OthReading::from_pitch_order`](../../../../crates/mt/src/oth/identify.rs)
prefers a formal stack or inversion. When the order falls outside those
cycles it tries voices 1–2 and 3–4 as separate dyads. With MIDI input,
`OthReading::try_from(voiced)` checks the chosen reading's spacing.
A spacing error in a formal order still fails.

Use [`DyadPair`](../../../../crates/mt/src/oth/dyad.rs) directly to keep
the pairing even when a formal stack fits. In `G[4]|B[4]` the fourths
are G–C and B–E. Each dyad's `.parents()` returns one quintal representative
per possible parent set. The pair's `.lineages()` lists parents that share
the same complementary dyad, with the most pure stacks first. Here only
D–A gives two pure parents, C⟨5⟩ and D⟨5⟩. See the
[exhaustive tests](../../../../crates/mt/tests/oth/dyads.rs) for the
ordering, spacing and jazz checks.

The formal graph is also available without constructing a spelled dyad.
[`DyadSpace`](../../../../crates/mt/src/oth/dyad_space.rs) shares one immutable
catalogue. `PcDyad::new` checks the unordered interval and sorts the classes.
Neighbours and common neighbours are returned in lexical order. A chord is
available only when the two dyads form a formal edge.

```rust
use music_comp_mt::oth::{DyadSpace, PcDyad};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let space = DyadSpace::new();
    let cg = PcDyad::new([7, 0])?;
    let eb = PcDyad::new([4, 11])?;
    assert_eq!(space.common_neighbours(cg, eb).len(), 7);
    assert_eq!(space.common_neighbours(cg, cg), space.neighbours(cg));
    assert!(space.chord(cg, eb).is_none());
    Ok(())
}
```

## Routes over a held dyad

The held dyad selects compatible partners. A move changes one pitch class of
the partner by a semitone, including B–C across the octave boundary. The
graph search finds shortest routes and vertices whose individual removal destroys
all routes. Longer bypasses count. The following example sustains C3 and G3
while the upper voices move. The result describes formal connectivity.

```rust
use music_comp_mt::oth::{DyadSpace, PcDyad};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let space = DyadSpace::default();
    let cg = PcDyad::new([0, 7])?;
    let start = PcDyad::new([2, 9])?;
    let finish = PcDyad::new([6, 11])?;
    let held = space.holding(cg);
    let paths = held.shortest_paths(start, finish)?;
    assert_eq!(paths.len(), 8);
    assert!(paths.iter().all(|path| path.len() == 7));
    assert_eq!(held.separators_between(start, finish)?, [PcDyad::new([5, 10])?]);

    // Sustain C3 and G3 (MIDI 48 and 55). Move the upper voices.
    let upper = [[2, 9], [3, 9], [4, 9], [5, 9], [5, 10], [5, 11], [6, 11]];
    let route: Vec<_> = upper.into_iter().map(PcDyad::new).collect::<Result<_, _>>()?;
    assert!(paths.contains(&route));
    for partner in route {
        let chord = space.chord(cg, partner).unwrap();
        let [a, b] = partner.pcs();
        let voiced_midi = [48, 55, 60 + a, 60 + b];
        assert!(voiced_midi.iter().all(|p| chord.pcs().contains(&(p % 12))));
        println!("{voiced_midi:?}");
    }
    Ok(())
}
```

## Independent selection and selected-stack duality

`quintal_stack` selects the lexical smallest legal quintal traversal. `quartal_stack` independently selects the lexical smallest quartal traversal. `quartal_stack_from_quintal` dualizes the selected quintal traversal. Those policies differ for 13 of the 228 legal sets. A caller preserving an explicit input traversal should keep its PcStack rather than project to a set and hope canonical selection recovers it.

The quartal module re-exports the same PcChord type. Importing it through quartal does not change the compatibility `interval_structure` method, which still describes the selected quintal stack. Use explicitly named methods. Quartal rendering uses independent quartal selection; quartal_root and pc_chord_quartal_intervals use the selected-quintal dual. Names referring to a perspective do not override these documented policies.

```rust
use music_comp_mt::quartal::{pc_chord_quartal_intervals, render_quartal_chord_dashed};
use music_comp_mt::quintal::{render_chord_dashed, render_pcset_dashed, PcChord};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let witness = PcChord::new([0, 1, 6, 7])?;
    let fifths = witness.quintal_stack().ok_or("quintal stack missing")?;
    let independent = witness.quartal_stack().ok_or("quartal stack missing")?;
    let paired = witness.quartal_stack_from_quintal().ok_or("dual missing")?;
    assert_eq!(fifths.pitch_classes_in_stack_order(), [0, 6, 1, 7]);
    assert_eq!(independent.pitch_classes_in_stack_order(), [1, 7, 0, 6]);
    assert_eq!(paired.pitch_classes_in_stack_order(), [7, 1, 6, 0]);
    assert_ne!(independent, paired);
    assert_eq!(witness.interval_structure().ok_or("structure missing")?.intervals(), [6, 7, 6]);
    assert_eq!(pc_chord_quartal_intervals(&witness).ok_or("quartal structure missing")?.intervals(), [6, 5, 6]);
    assert_eq!(render_chord_dashed(&witness), "C–F#–C#–G");
    assert_eq!(render_quartal_chord_dashed(&witness), "C#–G–C–F#");
    assert_eq!(render_pcset_dashed(&witness), "C–C#–F#–G");
    Ok(())
}
```

Renderers use sharps-only PC names and fall back to sorted set rendering when a legal stack is absent. They do not preserve an original written-flat spelling or prove the displayed order is the constructor's paired selection.

## Scientific factory octaves and raw MIDI

OTH root factories take signed i8 scientific octave labels for the selected bottom PC. They use `12i16*(i16::from(octave)+1)+bottom_pc`. C at octave 4 is MIDI 60; −1 retains MIDI 0..11. The quartal root's bottom is selected by reversing the chosen quintal stack, so CGDA's quartal root starts on A, not C.

```rust
use music_comp_mt::quartal::{from_stacked_fourths, from_stacked_fourths_voiced, quartal_root};
use music_comp_mt::quintal::{quintal_root, PcChord, QuintalError, VoicedChord};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cgda = PcChord::new([0, 2, 7, 9])?;
    assert_eq!(quintal_root(&cgda, 4)?.pitches(), [60, 67, 74, 81]);
    assert_eq!(quartal_root(&cgda, 4)?.pitches(), [69, 74, 79, 84]);
    assert_eq!(quintal_root(&cgda, -1)?.pitches(), [0, 7, 14, 21]);
    assert_eq!(quintal_root(&cgda, 3)?.pitches(), [48, 55, 62, 69]);
    assert_eq!(from_stacked_fourths(0, &[5, 5, 5])?.pcs(), [0, 3, 5, 10]);
    assert_eq!(from_stacked_fourths_voiced(57, &[5, 5, 5])?.pitches(), [57, 62, 67, 72]);
    assert!(matches!(quintal_root(&cgda, 21),
        Err(QuintalError::MidiPitchOutOfRange { voice: 0, pitch: 264 })));
    let physical_only = VoicedChord::new([0, 12, 24, 36])?;
    assert_eq!(physical_only.to_pc_chord(), Err(QuintalError::DuplicatePitchClasses));
    let non_oth = PcChord::new([0, 1, 2, 3])?;
    assert!(!non_oth.is_legal());
    assert_eq!(quintal_root(&non_oth, 4), Err(QuintalError::NoLegalStacking));
    Ok(())
}
```

`pure_quartal_tetrad` returns a sorted `PcChord`. Its legacy alias `pure_quartal_stack` returns the same set. Both panic for a root outside `0..=11`. Use the fallible `from_stacked_fourths` for external values or `PcStack::from_intervals(StackKind::Quartal, 9, [5; 3])` to keep the order A–D–G–C.

The voiced constructor accepts an absolute MIDI root, so 57 stays 57. A legacy numeric-block argument b migrates to scientific b−1 after widening to signed arithmetic. Do not subtract in u8 or blindly shift raw MIDI tuples.

Stack input validation checks PC range before duplicates before steps. Raw recipes are checked before modular accumulation, so 19 is an illegal raw step, not silently normalized to 7. Physical validation checks finite MIDI before strict order. Projection and OTH membership are later checks. Under serde, named PcStack wire preserves kind and ordered PCs while validating its invariant; sorted PcChord wire canonicalizes valid PC order. These are separate data shapes.

Owners: [sets/physical carriers](../../../../crates/mt/src/quintal/types.rs), [stacks](../../../../crates/mt/src/quintal/stack.rs), [scientific quintal roots](../../../../crates/mt/src/quintal/constructors.rs), [quartal constructors](../../../../crates/mt/src/quartal/constructors.rs), [quartal conversion policy](../../../../crates/mt/src/quartal/conversion.rs), [rendering](../../../../crates/mt/src/quartal/display.rs). Main discriminating tests: [stack contract](../../../../crates/mt/tests/quintal/test_stack_contract.rs), especially stack_order_and_set_order_are_separate, physical_direction_is_not_stack_duality, exhaustive_stack_selection_matches_independent_495_set_oracle and scientific_octave_contract tests; [quartal roots](../../../../crates/mt/tests/quartal/test_root_constructors.rs).

## Comparing a six-event study

Play C–G, G–D, A–E, E–B, B–F♯, D–A in that order.
The four pure comparisons below use the original event indices. A gap in
indices carries no claim about elapsed time or what the listener hears.
The finite generating stack C G D A E B F♯ also has two reading frames,
with F♯ and C respectively left over at their boundaries.

```rust
use music_comp_mt::oth::{DyadSequence, DyadSpace, PcDyad};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let sequence = DyadSequence::new([
        PcDyad::new([0, 7])?, PcDyad::new([7, 2])?,
        PcDyad::new([9, 4])?, PcDyad::new([4, 11])?,
        PcDyad::new([11, 6])?, PcDyad::new([2, 9])?,
    ]);
    let space = DyadSpace::default();
    let pure: Vec<_> = space.within_gap(&sequence, usize::MAX)
        .into_iter().filter(|r| r.is_pure()).map(|r| r.indices).collect();
    assert_eq!(pure, [[0, 5], [1, 2], [2, 4], [3, 5]]);
    let frames = space.reading_frames(&[0, 7, 2, 9, 4, 11, 6])?;
    assert_eq!(frames[0].leftovers, [6]);
    assert_eq!(frames[1].leftovers, [0]);
    Ok(())
}
```

# Compare pitch-class content without inventing a voicing

Use `set_class::PitchClassSet` when the question concerns pitch-class membership, transposition/inversion equivalence, compact set ordering, interval-class counts, or the implemented Forte lookup. Use the [OTH set/stack guide](05-oth-sets-and-stacks.md) for named quintal/quartal traversals and physical voices. A set-class result cannot recover spelling, register, root, or the order that the input lost.

## Choose the representation first

| Value | What it retains | What it does not establish |
| --- | --- | --- |
| `PitchClassSet` | Distinct pitch classes of any cardinality from 0 through 12 | Input order, spelling, octave, OTH legality |
| `normal_form()` | One canonical cyclic ascending ordering of the original PCs | Zero-based origin, a chord stack, physical register |
| `prime_form()` | The zero-based canonical representative under the implemented transposition/inversion policy | The original transposition, inversion, root or stack |
| `interval_vector()` | Counts of unordered pitch pairs in interval classes 1 through 6 | A unique set class or directed chord intervals |
| `forte_number()` | The implemented trichord/tetrachord table label, when found | A label for every cardinality or harmonic function |

The OTH `quintal::PcChord` is a different type: exactly four sorted, distinct, range-checked PCs. OTH validity is a further musical condition; constructing a general `PitchClassSet` does not certify it. To compare an OTH chord's set class, explicitly pass its `pcs()` array to `PitchClassSet::new`. Retain the original `PcStack` or `VoicedChord` separately if traversal or register matters.

`PitchClassSet::new` reduces each `u8` modulo 12 and deduplicates it. `contains`, `transpose` and `invert` also reduce their raw argument modulo 12. That is intentional constructor arithmetic, and differs from this type's checked serde input below. There is no public mutable field or ordered-input-preserving accessor.

Default-feature standalone program:

```rust
use music_comp_mt::set_class::PitchClassSet;

fn main() {
    let input = PitchClassSet::new(&[0, 4, 7, 12, 16, 19]);
    assert_eq!(input.len(), 3);
    assert_eq!(input, PitchClassSet::new(&[0, 4, 7]));
    assert!(input.contains(19));
    assert_eq!(PitchClassSet::new(&[255]), PitchClassSet::new(&[3]));

    // These are set operations: T_n(x) = x+n, I_n(x) = n-x (mod 12).
    assert_eq!(input.transpose(2), PitchClassSet::new(&[2, 6, 9]));
    assert_eq!(input.invert(0), PitchClassSet::new(&[0, 5, 8]));
    let edge = PitchClassSet::new(&[0, 11]);
    assert_eq!(edge.transpose(255), PitchClassSet::new(&[2, 3]));
    assert_eq!(edge.invert(255), PitchClassSet::new(&[3, 4]));

    let empty = PitchClassSet::new(&[]);
    assert!(empty.is_empty());
    assert_eq!(empty.normal_form(), Vec::<u8>::new());
    assert_eq!(empty.prime_form(), Vec::<u8>::new());
    assert_eq!(empty.interval_vector(), [0; 6]);
    assert_eq!(empty.forte_number(), None);
}
```

## Explain normal order with its actual tie rule

Imagine the sorted PCs written around a circle. Each cyclic rotation proposes a starting PC and an ascending lift through at most one wrap. The implementation chooses, in order:

1. The smallest outer span.
2. The lexicographically smallest **complete ascending offset sequence** from the starting PC, read left to right.
3. The smallest numeric starting PC, only when those entire offset sequences tie.

The returned PCs still belong to the original set. For C–G–D–A's set `[0,2,7,9]`, the normal order is `[7,9,0,2]`; its offsets are `[0,2,5,7]`. This says nothing about playing G–A–C–D in a particular octave or about selecting a fifth stack. The input fifth traversal `[0,7,2,9]` has already been discarded by set construction.

`prime_form` separately searches transpositions and inversions, zeroes each resulting normal order, and chooses the lexicographically smallest offsets. C-major and C-minor triads therefore share prime `[0,3,7]` and the implemented label `3-11`. A prime representative is not a root-position chord.

This is the repository's explicit deeper-tie convention. Do not silently substitute another source's convention merely because it also says “normal order.” A semantic change must reconcile the oracle fixture, prime forms, Forte labels, OTH metadata, CLI export, and the worked documentation together.

Default-feature standalone program:

```rust
use music_comp_mt::set_class::PitchClassSet;

fn main() {
    let fifth_set = PitchClassSet::new(&[0, 7, 2, 9]);
    assert_eq!(fifth_set.normal_form(), vec![7, 9, 0, 2]);
    assert_eq!(fifth_set.prime_form(), vec![0, 2, 5, 7]);
    assert_eq!(fifth_set.interval_vector(), [0, 2, 1, 0, 3, 0]);
    assert_eq!(fifth_set.forte_number().as_deref(), Some("4-23"));

    let wrapped = PitchClassSet::new(&[1, 4, 8, 9]);
    assert_eq!(wrapped.normal_form(), vec![8, 9, 1, 4]);
    assert_eq!(wrapped.prime_form(), vec![0, 1, 5, 8]);
    assert_eq!(wrapped.forte_number().as_deref(), Some("4-20"));
    let deeper = PitchClassSet::new(&[0, 1, 5, 6, 8]);
    assert_eq!(deeper.normal_form(), vec![5, 6, 8, 0, 1]);
    assert_eq!(deeper.forte_number(), None); // This table has no pentachord entries.

    let major = PitchClassSet::new(&[0, 4, 7]);
    let minor = PitchClassSet::new(&[0, 3, 7]);
    assert_eq!(major.normal_form(), vec![0, 4, 7]);
    assert_eq!(major.prime_form(), minor.prime_form());
    assert_eq!(major.prime_form(), vec![0, 3, 7]);
    assert_eq!(major.forte_number().as_deref(), Some("3-11"));
}
```

## Keep interval vectors and labels in proportion

For each unordered pair, take the mod-12 distance and fold it to its smaller complement: a fifth of 7 contributes to interval class 5. The six entries count classes 1 through 6; their sum is `n*(n-1)/2` for a set of size `n`. They do not count successive stack steps, name written interval quality, or measure physical MIDI movement.

Different T/I set classes can share a vector. This complete example checks a concrete pair with the same six counts, then checks all twelve transpositions and twelve inversions to demonstrate that the two sets remain different. Here “24 operations” need not mean 24 distinct results for every input.

Default-feature standalone program:

```rust
use music_comp_mt::set_class::PitchClassSet;

fn main() {
    let a = PitchClassSet::new(&[0, 1, 4, 6]);
    let b = PitchClassSet::new(&[0, 1, 3, 7]);
    assert_eq!(a.interval_vector(), [1, 1, 1, 1, 1, 1]);
    assert_eq!(a.interval_vector(), b.interval_vector());
    assert_ne!(a.prime_form(), b.prime_form());
    for n in 0..12 {
        assert_ne!(a.transpose(n), b);
        assert_ne!(a.invert(n), b);
    }
    assert_eq!(a.forte_number().as_deref(), Some("4-z15"));
    assert_eq!(b.forte_number().as_deref(), Some("4-z29"));

    let triad = PitchClassSet::new(&[0, 4, 7]);
    assert_eq!(triad.interval_vector(), [0, 0, 1, 1, 1, 0]);
    assert_eq!(triad.interval_vector().iter().map(|&x| usize::from(x)).sum::<usize>(),
               triad.len() * (triad.len() - 1) / 2);
}
```

The current table contains 12 trichord and 29 tetrachord representatives. `None` for another cardinality means the lookup does not supply a label; it does not mean the set is invalid. Label spelling comes from the actual table, including lowercase `z`. Extending it is a source-and-theory change requiring justified entries and tests, rather than a documentation promise that arbitrary labels exist.

## Decode sets through the type's own wire policy

With `serde`, serialization uses `{"pcs":[...]}` in numeric set order. Deserialization requires `pcs`, checks every number is in `0..12`, and deduplicates/sorts accepted values. Unknown fields are currently tolerated; duplicate `pcs` keys reject. The direct constructor's modulo reduction is deliberately **not** the wire policy. Do not generalize another checked type's unknown-field rule to this type.

This standalone program requires the library's `serde` feature and a consumer dependency on `serde_json = "1"`:

```rust
use music_comp_mt::set_class::PitchClassSet;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let decoded: PitchClassSet =
        serde_json::from_str(r#"{"pcs":[7,0,7,2],"ignored":true}"#)?;
    assert_eq!(decoded, PitchClassSet::new(&[0, 2, 7]));
    assert_eq!(serde_json::to_string(&decoded)?, r#"{"pcs":[0,2,7]}"#);
    assert!(serde_json::from_str::<PitchClassSet>(r#"{"pcs":[255]}"#).is_err());
    assert!(serde_json::from_str::<PitchClassSet>(r#"{}"#).is_err());
    assert!(serde_json::from_str::<PitchClassSet>(r#"{"pcs":[],"pcs":[0]}"#).is_err());
    Ok(())
}
```

## Maintain the definition and its consumers together

Start at [the complete set-class owner](../../../../crates/mt/src/set_class/mod.rs), [the lookup table](../../../../crates/mt/src/set_class/forte.rs), and [the public integration tests](../../../../crates/mt/tests/set_class/test_set_class.rs). The latter includes an independent expected dataset for every one of the 4,096 subsets of the twelve-PC universe, named literal tie controls, all 41 table entries, and all 14 OTH orbit metadata labels. Inspect the actual [fixture definition and cases](../../../../crates/mt/tests/set_class/normal_order_expected.json) before changing a tie rule; changing expected data merely to agree with production does not establish a correct rule.

`quintal::OrbitModes::forte_number` uses the general set-class lookup on its representative PCs. Its mode traversal and cyclic gap vocabulary remain distinct. See [modes and functional views](07-oth-modes-and-functional-views.md). The CLI's exported representative PCs and true prime form must remain separately named; follow the actual [CLI owner](../../../../crates/mt-cli/src/cli.rs) and [CLI guide](11-cli-and-midi-examples.md) when changing export.

For a change, run the actual focused set-class tests and the relevant OTH/CLI consumers, then the applicable feature, lint, documentation and integration gates in [maintenance](12-maintenance-and-release.md). A passing exhaustive fixture proves agreement with this declared finite definition; it is not a universal assertion about every normal-order convention. Keep the useful empty/singleton/full-universe/symmetric cases, raw-width controls, optional-wire controls and worked examples.

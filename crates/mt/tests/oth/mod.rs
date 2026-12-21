use music_comp_mt::note::Pitch;
use music_comp_mt::oth::{JazzStyle, OthSymbol, SymbolError};
use music_comp_mt::quartal::{from_stacked_fourths_voiced, quartal_inversion_cycle};
use music_comp_mt::quintal::{inversion_cycle, PcStack, StackKind, VoicedChord};
use std::collections::BTreeSet;

#[test]
fn the_eight_voicings_have_four_suspended_readings() {
    for (name, pitches, jazz, by_bass, by_root) in [
        (
            "C⟨5⟩",
            [48, 55, 62, 69],
            "D7sus4/C",
            "C6/9(no3)",
            "C6/9(no3)",
        ),
        (
            "C⟨5⟩/D",
            [50, 57, 67, 72],
            "D7sus4",
            "D7sus4",
            "C6/9(no3)/D",
        ),
        (
            "C⟨5⟩/G",
            [55, 60, 69, 74],
            "D7sus4/G",
            "Gsus4(add9)",
            "C6/9(no3)/G",
        ),
        (
            "C⟨5⟩/A",
            [57, 62, 72, 79],
            "D7sus4/A",
            "Am7(add11,no5)",
            "C6/9(no3)/A",
        ),
        (
            "A⟨4⟩",
            [57, 62, 67, 72],
            "D7sus4/A",
            "Am7(add11,no5)",
            "Am7(add11,no5)",
        ),
        (
            "A⟨4⟩/G",
            [55, 60, 62, 69],
            "D7sus4/G",
            "Gsus4(add9)",
            "Am7(add11,no5)/G",
        ),
        (
            "A⟨4⟩/D",
            [50, 57, 60, 67],
            "D7sus4",
            "D7sus4",
            "Am7(add11,no5)/D",
        ),
        (
            "A⟨4⟩/C",
            [48, 55, 57, 62],
            "D7sus4/C",
            "C6/9(no3)",
            "Am7(add11,no5)/C",
        ),
    ] {
        let v = VoicedChord::new(pitches).unwrap();
        let s = OthSymbol::try_from(v).unwrap();
        assert_eq!(s.to_string(), name);
        assert_eq!(s.voicing(3).unwrap(), v);
        assert_eq!(s.jazz(), jazz);
        assert_eq!(s.jazz_with(JazzStyle::BassAsRoot), by_bass);
        assert_eq!(s.jazz_with(JazzStyle::PreserveRoot), by_root);
    }
}

#[test]
fn alterations_are_member_displacements_and_slashes_are_basses() {
    let s: OthSymbol = "C<5 b4 b3>/Ab".parse().unwrap();
    assert_eq!(s.to_string(), "C⟨5 ♭3 ♭4⟩/A♭");
    assert_eq!(s.interval_name(), "<7,6,7>");
    assert_eq!(s.stack().pitch_classes_in_stack_order(), [0, 7, 1, 8]);
    assert_eq!(s.with_bass(1).unwrap().ascii(), "C<5 b3 b4>/Db");
    assert_eq!(s.with_bass(0).unwrap().ascii(), "C<5 b3 b4>");
    assert_eq!("C<4>/C".parse::<OthSymbol>().unwrap().jazz(), "F7sus4/C");
    let f: OthSymbol = "B♭⟨4⟩/E♭".parse().unwrap();
    assert_eq!(f.ascii(), "Bb<4>/Eb");
    assert_eq!(f.jazz(), "Eb7sus4");
    assert_eq!(f.interval_name(), "<5,5,5>");
    let altered: OthSymbol = "C<5 #2 ##3 ##4>".parse().unwrap();
    assert_eq!(altered.interval_name(), "<8,8,7>");
    assert_eq!(altered.to_string(), "C⟨5 ♯2 ♯♯3 ♯♯4⟩");
}

#[test]
fn invalid_or_artistically_respaced_inputs_do_not_acquire_formal_names() {
    for bad in [
        "",
        "C",
        "C<7,7,7>",
        "C<4⟩",
        "C<5 b1>",
        "C<5 b5>",
        "C<5 3>",
        "C<5 #3 b3>",
        "C<5 b2 bb3>",
        "C<4 ##2>",
        "C<5 #2 #3>/E",
        "C<5>/",
        "C<5>/G/D",
        "C<5>xyz",
        "H<5>",
        "C<5 ♭>",
    ] {
        assert!(bad.parse::<OthSymbol>().is_err(), "{bad}");
    }
    let s: OthSymbol = "C<5>".parse().unwrap();
    assert!(matches!(s.with_bass(12), Err(SymbolError::Bass(12))));
    for v in [
        [48, 50, 55, 57],
        [48, 55, 62, 81],
        [48, 60, 72, 84],
        [48, 49, 50, 51],
    ] {
        assert!(OthSymbol::try_from(VoicedChord::new(v).unwrap()).is_err());
    }
    assert_eq!(s.voicing(-1).unwrap().pitches(), [0, 7, 14, 21]);
    for octave in [i8::MIN, -2, 8, i8::MAX] {
        assert!(s.voicing(octave).is_err());
    }
}

#[test]
fn explicit_stack_names_retain_ambiguous_generators() {
    let a = PcStack::new(StackKind::Quintal, [0, 6, 2, 10]).unwrap();
    let b = PcStack::new(StackKind::Quintal, [2, 10, 6, 0]).unwrap();
    assert_eq!(a.to_pc_chord(), b.to_pc_chord());
    let first = OthSymbol::from(a).with_bass(2).unwrap();
    let second = OthSymbol::from(b);
    assert_ne!(first.to_string(), second.to_string());
    assert_eq!(first.voicing(3), second.voicing(3));
    assert_eq!(
        OthSymbol::try_from(first.voicing(3).unwrap()).unwrap(),
        second
    );
}

// Independent lead-sheet reader for just the emitted vocabulary. Expand the
// triad, extensions and modifiers rather than consulting the emitter's table.
fn read_jazz(text: &str) -> (u8, u8, Vec<u8>) {
    let (harmony, bass) = match text.rsplit_once('/') {
        Some((head, tail)) if Pitch::try_parse(tail).is_some() => (head, Pitch::try_parse(tail)),
        _ => (text, None),
    };
    // Jazz uses only b and # here. The library's natural-language pitch
    // parser also accepts "s" for sharp, which would consume the s in sus.
    let suffix = harmony[1..].trim_start_matches(['b', '#']);
    let root = Pitch::try_parse(&harmony[..harmony.len() - suffix.len()]).unwrap();
    let (base, changes) = match suffix.split_once('(') {
        Some((head, tail)) => (head, tail.strip_suffix(')').unwrap()),
        None => (suffix, ""),
    };
    let mut notes = match base {
        "" => vec![0, 4, 7],
        "5" => vec![0, 7],
        "6" => vec![0, 4, 7, 9],
        "6/9" => vec![0, 4, 7, 9, 14],
        "7" => vec![0, 4, 7, 10],
        "9" => vec![0, 4, 7, 10, 14],
        "add9" => vec![0, 4, 7, 14],
        "maj7" => vec![0, 4, 7, 11],
        "m" => vec![0, 3, 7],
        "m6" => vec![0, 3, 7, 9],
        "m7" => vec![0, 3, 7, 10],
        "m7b5" => vec![0, 3, 6, 10],
        "dim" => vec![0, 3, 6],
        "aug" => vec![0, 4, 8],
        "sus2" => vec![0, 2, 7],
        "7sus2" => vec![0, 2, 7, 10],
        "sus4" => vec![0, 5, 7],
        "6sus4" => vec![0, 5, 7, 9],
        "7sus4" => vec![0, 5, 7, 10],
        "9sus4" => vec![0, 5, 7, 10, 14],
        "maj7sus4" => vec![0, 5, 7, 11],
        _ => panic!("unexpected quality in {text}"),
    };
    for change in changes.split(',') {
        match change {
            "" => (),
            "no3" => notes.retain(|&i| i != 3 && i != 4),
            "no5" => notes.retain(|&i| i != 7),
            "b5" | "#5" => {
                *notes.iter_mut().find(|n| **n == 7).unwrap() = if change == "b5" { 6 } else { 8 }
            }
            "maj7" => notes.push(11),
            "addb9" => notes.push(13),
            "add9" => notes.push(14),
            "add#9" | "#9" => notes.push(15),
            "add11" => notes.push(17),
            "add#11" | "#11" => notes.push(18),
            "addb13" => notes.push(20),
            _ => panic!("unexpected modifier in {text}"),
        }
    }
    for n in &mut notes {
        *n = (*n + root.as_u8()) % 12;
    }
    notes.sort_unstable();
    (root.as_u8(), bass.unwrap_or(root).as_u8(), notes)
}

#[test]
fn all_stacks_round_trip_with_actual_inversions_and_exact_jazz_tones() {
    let mut names = BTreeSet::new();
    let mut rooted = BTreeSet::new();
    let mut sets = BTreeSet::new();
    for root in 0..12 {
        for a in 6..=8 {
            for b in 6..=8 {
                for c in 6..=8 {
                    let Ok(q) = PcStack::from_intervals(StackKind::Quintal, root, [a, b, c]) else {
                        continue;
                    };
                    let r = 48 + root;
                    let seed = VoicedChord::new([r, r + a, r + a + b, r + a + b + c]).unwrap();
                    let f = q.dual();
                    let dual = from_stacked_fourths_voiced(
                        48 + f.pitch_classes_in_stack_order()[0],
                        &f.intervals_upward_mod12(),
                    )
                    .unwrap();
                    for (stack, cycle) in [
                        (q, inversion_cycle(&seed).unwrap()),
                        (
                            f,
                            quartal_inversion_cycle(&dual)
                                .unwrap()
                                .map(|v| v.into_voiced()),
                        ),
                    ] {
                        let pcs = stack.to_pc_chord().pcs();
                        sets.insert(pcs);
                        for v in cycle {
                            let low = v.pitches()[0];
                            let bass = low % 12;
                            let octave = (low / 12) as i8 - 1;
                            let s = OthSymbol::from(stack).with_bass(bass).unwrap();
                            assert!(names.insert(s.to_string()));
                            assert_eq!(s.to_string().parse::<OthSymbol>().unwrap(), s);
                            assert_eq!(s.ascii().parse::<OthSymbol>().unwrap(), s);
                            assert_eq!(s.voicing(octave).unwrap(), v);
                            assert_eq!(OthSymbol::try_from(v).unwrap().voicing(octave).unwrap(), v);
                            let mut offsets = pcs.map(|x| (x + 12 - bass) % 12);
                            offsets.sort_unstable();
                            rooted.insert(offsets);
                            for style in [
                                JazzStyle::Suspended,
                                JazzStyle::BassAsRoot,
                                JazzStyle::PreserveRoot,
                            ] {
                                let text = s.jazz_with(style);
                                let (jroot, jbass, tones) = read_jazz(&text);
                                assert_eq!(tones, pcs, "{s} -> {text}");
                                assert_eq!(jbass, bass, "{s} -> {text}");
                                match style {
                                    JazzStyle::BassAsRoot => assert_eq!(jroot, bass),
                                    JazzStyle::PreserveRoot => assert_eq!(jroot, s.root().as_u8()),
                                    JazzStyle::Suspended if [a, b, c] == [7; 3] => {
                                        assert!(text.contains("7sus4"));
                                        assert_eq!(jroot, (root + 2) % 12);
                                    }
                                    _ => (),
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    assert_eq!((sets.len(), names.len(), rooted.len()), (228, 2016, 76));
}

use music_comp_mt::chord::{Chord, ChordError, Number, Quality};
use music_comp_mt::note::{parse_midi_pitch, NoteError, NoteLetter::C, Notes, Pitch};
use music_comp_mt::scale::{Direction, Mode, Scale, ScaleError, ScaleType};
#[test]
fn independent_original_input_match_oracles() {
    { let input = "C♯minor"; let (value, matched) = Pitch::from_regex(input).unwrap(); assert_eq!(value,Pitch::new(C,1)); assert_eq!(matched.as_str(),"C♯"); assert_eq!(matched.range(),0..4); assert_eq!(&input[matched.range()],"C♯"); }
    { let input = "CSminor"; let (value, matched) = Pitch::from_regex(input).unwrap(); assert_eq!(value,Pitch::new(C,1)); assert_eq!(matched.as_str(),"CS"); assert_eq!(matched.range(),0..2); assert_eq!(&input[matched.range()],"CS"); }
    { let input = "C𝄪minor"; let (value, matched) = Pitch::from_regex(input).unwrap(); assert_eq!(value,Pitch::new(C,2)); assert_eq!(matched.as_str(),"C𝄪"); assert_eq!(matched.range(),0..5); assert_eq!(&input[matched.range()],"C𝄪"); }
    { let input = "C♭major"; let (value, matched) = Pitch::from_regex(input).unwrap(); assert_eq!(value,Pitch::new(C,-1)); assert_eq!(matched.as_str(),"C♭"); assert_eq!(matched.range(),0..4); assert_eq!(&input[matched.range()],"C♭"); }
    { let input = "C#minor"; let (value, matched) = Pitch::from_regex(input).unwrap(); assert_eq!(value,Pitch::new(C,1)); assert_eq!(matched.as_str(),"C#"); assert_eq!(matched.range(),0..2); assert_eq!(&input[matched.range()],"C#"); }
    { let input = "Csus2"; let (value, matched) = Pitch::from_regex(input).unwrap(); assert_eq!(value,Pitch::new(C,1)); assert_eq!(matched.as_str(),"Cs"); assert_eq!(matched.range(),0..2); assert_eq!(&input[matched.range()],"Cs"); }
    { let input = " minor tail"; let (value, matched) = Quality::from_regex(input).unwrap(); let matched = matched.unwrap(); assert_eq!(value,Quality::Minor); assert_eq!(matched.as_str(),"min"); assert_eq!(matched.range(),3..6); assert_eq!(&input[matched.range()],"min"); }
    { let input = "  MAJOR tail "; let (value, matched) = Quality::from_regex(input).unwrap(); let matched = matched.unwrap(); assert_eq!(value,Quality::Major); assert_eq!(matched.as_str(),"MAJ"); assert_eq!(matched.range(),4..7); assert_eq!(&input[matched.range()],"MAJ"); }
    { let input = " M \tseventh  "; let (value, matched) = Quality::from_regex(input).unwrap(); let matched = matched.unwrap(); assert_eq!(value,Quality::Major); assert_eq!(matched.as_str(),"M \t"); assert_eq!(matched.range(),3..6); assert_eq!(&input[matched.range()],"M \t"); }
    { let input = "  m \tseventh "; let (value, matched) = Quality::from_regex(input).unwrap(); let matched = matched.unwrap(); assert_eq!(value,Quality::Minor); assert_eq!(matched.as_str(),"m \t"); assert_eq!(matched.range(),4..7); assert_eq!(&input[matched.range()],"m \t"); }
    { let input = " M \t "; let (value, matched) = Quality::from_regex(input).unwrap(); let matched = matched.unwrap(); assert_eq!(value,Quality::Major); assert_eq!(matched.as_str(),"M"); assert_eq!(matched.range(),3..4); assert_eq!(&input[matched.range()],"M"); }
    { let input = " sus2 \tseventh "; let (value, matched) = Quality::from_regex(input).unwrap(); let matched = matched.unwrap(); assert_eq!(value,Quality::Suspended2); assert_eq!(matched.as_str(),"sus2 \t"); assert_eq!(matched.range(),3..9); assert_eq!(&input[matched.range()],"sus2 \t"); }
    { let input = " sus2 \t "; let (value, matched) = Quality::from_regex(input).unwrap(); let matched = matched.unwrap(); assert_eq!(value,Quality::Suspended2); assert_eq!(matched.as_str(),"sus2"); assert_eq!(matched.range(),3..7); assert_eq!(&input[matched.range()],"sus2"); }
    { let input = "  IONIAN  "; let (value, matched) = Mode::from_regex(input).unwrap(); assert_eq!(value,Mode::Ionian); assert_eq!(matched.as_str(),"IONIAN"); assert_eq!(matched.range(),4..10); assert_eq!(&input[matched.range()],"IONIAN"); }
    { let input = " minor tail"; let (value, matched) = Mode::from_regex(input).unwrap(); assert_eq!(value,Mode::Aeolian); assert_eq!(matched.as_str(),"min"); assert_eq!(matched.range(),3..6); assert_eq!(&input[matched.range()],"min"); }
    { let input = " dorian tail"; let (value, matched) = Mode::from_regex(input).unwrap(); assert_eq!(value,Mode::Dorian); assert_eq!(matched.as_str(),"dorian"); assert_eq!(matched.range(),3..9); assert_eq!(&input[matched.range()],"dorian"); }
    { let input = "junk blues"; let (value, matched) = Mode::from_regex(input).unwrap(); assert_eq!(value,Mode::Blues); assert_eq!(matched.as_str(),"blues"); assert_eq!(matched.range(),5..10); assert_eq!(&input[matched.range()],"blues"); }
    { let input = " junk blues harmonic minor "; let (value, matched) = Mode::from_regex(input).unwrap(); assert_eq!(value,Mode::HarmonicMinor); assert_eq!(matched.as_str(),"harmonic minor"); assert_eq!(matched.range(),14..28); assert_eq!(&input[matched.range()],"harmonic minor"); }
    { let input = "major seventh"; let (value, matched) = Number::from_regex(input).unwrap(); let matched = matched.unwrap(); assert_eq!(value,Number::MajorSeventh); assert_eq!(matched.as_str(),"major seventh"); assert_eq!(matched.range(),0..13); assert_eq!(&input[matched.range()],"major seventh"); }
    { let input = "x MAJORSEVENTH tail"; let (value, matched) = Number::from_regex(input).unwrap(); let matched = matched.unwrap(); assert_eq!(value,Number::MajorSeventh); assert_eq!(matched.as_str(),"MAJORSEVENTH"); assert_eq!(matched.range(),2..14); assert_eq!(&input[matched.range()],"MAJORSEVENTH"); }
    { let input = "ninth seventh"; let (value, matched) = Number::from_regex(input).unwrap(); let matched = matched.unwrap(); assert_eq!(value,Number::Seventh); assert_eq!(matched.as_str(),"seventh"); assert_eq!(matched.range(),6..13); assert_eq!(&input[matched.range()],"seventh"); }
    { let input = "ninth triad"; let (value, matched) = Number::from_regex(input).unwrap(); let matched = matched.unwrap(); assert_eq!(value,Number::Triad); assert_eq!(matched.as_str(),"triad"); assert_eq!(matched.range(),6..11); assert_eq!(&input[matched.range()],"triad"); }
    { let input = "triad major seventh"; let (value, matched) = Number::from_regex(input).unwrap(); let matched = matched.unwrap(); assert_eq!(value,Number::Triad); assert_eq!(matched.as_str(),"triad"); assert_eq!(matched.range(),0..5); assert_eq!(&input[matched.range()],"triad"); }
}
#[test]
fn independent_composed_literal_oracles() {
    { let c = Chord::from_regex("C minor major seventh").unwrap(); assert_eq!(c.root(),Pitch::new(C,0)); assert_eq!(c.quality(),Quality::Minor); assert_eq!(c.number(),Number::MajorSeventh); assert_eq!(c.inversion(),0); }
    { let c = Chord::from_regex(" C♯ minor major seventh ").unwrap(); assert_eq!(c.root(),Pitch::new(C,1)); assert_eq!(c.quality(),Quality::Minor); assert_eq!(c.number(),Number::MajorSeventh); assert_eq!(c.inversion(),0); }
    { let c = Chord::from_regex("CSminor").unwrap(); assert_eq!(c.root(),Pitch::new(C,1)); assert_eq!(c.quality(),Quality::Minor); assert_eq!(c.number(),Number::Triad); assert_eq!(c.inversion(),0); }
    { let c = Chord::from_regex("C Major Seventh").unwrap(); assert_eq!(c.root(),Pitch::new(C,0)); assert_eq!(c.quality(),Quality::Major); assert_eq!(c.number(),Number::Seventh); assert_eq!(c.inversion(),0); }
    { let c = Chord::from_regex("C sus2").unwrap(); assert_eq!(c.root(),Pitch::new(C,0)); assert_eq!(c.quality(),Quality::Suspended2); assert_eq!(c.number(),Number::Triad); assert_eq!(c.inversion(),0); }
    { let c = Chord::from_regex("Csus2").unwrap(); assert_eq!(c.root(),Pitch::new(C,1)); assert_eq!(c.quality(),Quality::Major); assert_eq!(c.number(),Number::Triad); assert_eq!(c.inversion(),0); }
    { let c = Chord::from_regex("C nonsense ninth").unwrap(); assert_eq!(c.root(),Pitch::new(C,0)); assert_eq!(c.quality(),Quality::Major); assert_eq!(c.number(),Number::Triad); assert_eq!(c.inversion(),0); }
    { let c = Chord::from_regex("C major nonsense ninth").unwrap(); assert_eq!(c.root(),Pitch::new(C,0)); assert_eq!(c.quality(),Quality::Major); assert_eq!(c.number(),Number::Ninth); assert_eq!(c.inversion(),0); }
    { let c = Chord::from_regex("C/G trailing").unwrap(); assert_eq!(c.root(),Pitch::new(C,0)); assert_eq!(c.quality(),Quality::Major); assert_eq!(c.number(),Number::Triad); assert_eq!(c.inversion(),2); }
    { let c = Chord::from_regex("C/Fb").unwrap(); assert_eq!(c.root(),Pitch::new(C,0)); assert_eq!(c.quality(),Quality::Major); assert_eq!(c.number(),Number::Triad); assert_eq!(c.inversion(),0); }
    { let c = Chord::from_regex("C/7").unwrap(); assert_eq!(c.root(),Pitch::new(C,0)); assert_eq!(c.quality(),Quality::Major); assert_eq!(c.number(),Number::Triad); assert_eq!(c.inversion(),1); }
    { let c = Chord::from_regex("C/255").unwrap(); assert_eq!(c.root(),Pitch::new(C,0)); assert_eq!(c.quality(),Quality::Major); assert_eq!(c.number(),Number::Triad); assert_eq!(c.inversion(),0); }
    { let c = Chord::from_regex("C/256").unwrap(); assert_eq!(c.root(),Pitch::new(C,0)); assert_eq!(c.quality(),Quality::Major); assert_eq!(c.number(),Number::Triad); assert_eq!(c.inversion(),0); }
    { let c = Chord::from_regex("C/").unwrap(); assert_eq!(c.root(),Pitch::new(C,0)); assert_eq!(c.quality(),Quality::Major); assert_eq!(c.number(),Number::Triad); assert_eq!(c.inversion(),0); }
    { let c = Chord::from_regex("C//G").unwrap(); assert_eq!(c.root(),Pitch::new(C,0)); assert_eq!(c.quality(),Quality::Major); assert_eq!(c.number(),Number::Triad); assert_eq!(c.inversion(),0); }
    for (s, inv) in [("C major/G seventh",2),("C major/Gseventh",0),("C ninth",0)] {let c=Chord::from_regex(s).unwrap(); assert_eq!(c.quality(),Quality::Major);assert_eq!(c.number(),Number::Triad);assert_eq!(c.inversion(),inv);}
    let c=Chord::from_regex("\u{2003}C♯ minor major seventh\u{2002}").unwrap(); let n=c.notes().unwrap(); assert_eq!(n.iter().map(|x|x.pitch.to_string()).collect::<Vec<_>>(),["C#","E","G#","B#"]);assert_eq!(n.iter().map(|x|x.absolute_semitones()).collect::<Vec<_>>(),[61,64,68,72]);assert!(n.iter().all(|x|x.octave==4));
    for (dir, pcs) in [(Direction::Ascending,vec![1,3,4,6,8,10,11,1]),(Direction::Descending,vec![1,11,10,8,6,4,3,1])] {let s=Scale::from_regex_in_direction("\u{2003}C♯ dorian\u{2002}",dir).unwrap();assert_eq!(s.tonic(),Pitch::new(C,1));assert_eq!(s.mode(),Some(Mode::Dorian));assert_eq!(s.scale_type(),ScaleType::Diatonic);assert_eq!(s.direction(),dir);assert_eq!(s.pitch_classes_in_traversal_order(),pcs);assert_eq!(s.notes().unwrap().iter().map(|x|x.pitch.as_u8()).collect::<Vec<_>>(),pcs);}
    for (text, mode, kind) in [("CS minor",Mode::Aeolian,ScaleType::Diatonic),("C nonsense blues",Mode::Blues,ScaleType::Blues)] {let s=Scale::from_regex(text).unwrap();assert_eq!(s.mode(),Some(mode));assert_eq!(s.scale_type(),kind);}
}
#[test]
fn independent_negative_numeric_and_terminal_boundaries() {
    for text in ["C#minor","C#b","C♯b"] {assert!(Pitch::try_parse(text).is_none());assert_eq!(text.parse::<Pitch>(),Err(NoteError::InvalidPitch));}
    for text in ["C#b","C♯b","\u{2003}C#"] {assert_eq!(Pitch::from_regex(text).unwrap_err(),NoteError::InvalidPitch);}
    let (q,m)=Quality::from_regex("junk minor").unwrap();assert_eq!(q,Quality::Major);assert!(m.is_none());
    assert_eq!(Mode::from_regex("junk dorian").unwrap_err(),ScaleError::ModeFromRegex);assert_eq!(Number::from_regex("7").unwrap_err(),ChordError::InvalidRegex);
    for text in ["", "Q minor", "C#b minor"] {assert_eq!(Chord::from_regex(text).unwrap_err(),ChordError::InvalidRegex);}
    for text in ["", "\u{2003}Q♯ major\u{2002}", "C#b minor"] {assert_eq!(Scale::from_regex(text).unwrap_err(),ScaleError::InvalidRegex);}
    assert_eq!(Scale::from_regex("C invalid mode").unwrap_err(),ScaleError::ModeFromRegex);
    let f=format!("C{}","b".repeat(128));let input=format!("{f}tail");let (p,m)=Pitch::from_regex(&input).unwrap();assert_eq!(p.accidental,-128);assert_eq!(m.range(),0..129);
    for text in [format!("{f}#tail"),format!("C{}","b".repeat(129)),format!("C{}","#".repeat(128))] {assert_eq!(Pitch::from_regex(&text).unwrap_err(),NoteError::InvalidPitch);}
    for (text,value) in [("C♯4",61),("B#3",60),("B#4",72),("Cb4",59)] {assert_eq!(parse_midi_pitch(text),Ok(value));}
    assert_eq!(parse_midi_pitch("C32767"),Err(NoteError::MidiPitchOutOfRange{absolute_semitones:393216}));
    for (text,mode,tok,start,end) in [("\u{2003}M \tseventh\u{2002}",Mode::Ionian,"M \t",3,6),("\u{2003}M \t\u{2002}",Mode::Ionian,"M",3,4),("\u{2003}m \tseventh\u{2002}",Mode::Aeolian,"m \t",3,6),("\u{2003}m \t\u{2002}",Mode::Aeolian,"m",3,4)] {let(v,m)=Mode::from_regex(text).unwrap();assert_eq!(v,mode);assert_eq!(m.as_str(),tok);assert_eq!(m.range(),start..end);assert_eq!(&text[m.range()],tok);}
}

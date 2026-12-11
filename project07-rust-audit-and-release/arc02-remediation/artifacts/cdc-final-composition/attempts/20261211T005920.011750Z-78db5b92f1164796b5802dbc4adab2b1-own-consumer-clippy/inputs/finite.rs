//! Independent A10 public-composition probe; authored for this review.
use music_comp_mt::harmonize::{
    classify_trajectory, harmonize_melody, match_functional_pathways, DualityScope,
    HarmonizeOptions, MelodyInput,
};
use music_comp_mt::quartal::{quartal_inversion_cycle, quartal_root};
use music_comp_mt::quintal::{self, BaseSpace, PcChord, VoicedChord};
use music_comp_mt::{
    interval::Interval,
    note::{Note, NoteLetter, Pitch},
    set_class::PitchClassSet,
};
use serde_json::json;
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let letters = [
        NoteLetter::C,
        NoteLetter::D,
        NoteLetter::E,
        NoteLetter::F,
        NoteLetter::G,
        NoteLetter::A,
        NoteLetter::B,
    ];
    let naturals = [0i16, 2, 4, 5, 7, 9, 11];
    let mut pitches = 0;
    let mut compound = 0;
    for (letter, natural) in letters.into_iter().zip(naturals) {
        for accidental in i8::MIN..=i8::MAX {
            let p = Pitch::new(letter, accidental);
            assert_eq!(
                i16::from(p.as_u8()),
                (natural + i16::from(accidental)).rem_euclid(12)
            );
            let rendered = p.to_string();
            assert_eq!(rendered.parse::<Pitch>()?, p);
            pitches += 1;
        }
    }
    for octave in [0, 4, 255] {
        for semitones in 0..=24 {
            let n = Note::new(Pitch::new(NoteLetter::C, 0), octave);
            let interval = Interval::from_semitone(semitones)?;
            let got = interval.second_note_down_from(n.clone());
            let target = n.absolute_semitones() - i16::from(semitones);
            if let Ok(note) = got {
                assert_eq!(note.absolute_semitones(), target);
            } else {
                assert!(target < 12);
            }
            compound += 1;
        }
    }
    let mut sets = Vec::new();
    for mask in 0u16..4096 {
        let pcs: Vec<u8> = (0..12).filter(|i| mask & (1 << i) != 0).collect();
        let set = PitchClassSet::new(&pcs);
        sets.push(json!({"pcs":pcs,"normal":set.normal_form(),"prime":set.prime_form(),"iv":set.interval_vector(),"forte":set.forte_number()}));
    }
    let space = BaseSpace::new();
    let central = quintal::betweenness_centrality(&space);
    let mut chords = Vec::new();
    for a in 0..9 {
        for b in a + 1..10 {
            for c in b + 1..11 {
                for d in c + 1..12 {
                    let pc = PcChord::new([a, b, c, d])?;
                    let stack = pc.quintal_stack();
                    if let Some(s) = stack {
                        let dual = s.dual();
                        assert_eq!(dual.dual(), s);
                        assert_eq!(dual.to_pc_chord(), pc);
                        assert_eq!(pc.quartal_stack_from_quintal(), Some(dual));
                    }
                    let mut roots = Vec::new();
                    if pc.is_legal() {
                        for octave in [-1, 3, 4, 9] {
                            let q = quintal::quintal_root(&pc, octave);
                            let r = quartal_root(&pc, octave);
                            roots.push(json!({"octave":octave,"q":q.as_ref().ok().map(VoicedChord::pitches),"r":r.as_ref().ok().map(|x|x.pitches())}));
                        }
                        let q = quintal::quintal_root(&pc, 3)?;
                        let r = quartal_root(&pc, 3)?;
                        for cycle in [
                            quintal::inversion_cycle(&q)?.map(|x| x.pitches()),
                            quartal_inversion_cycle(&r)?.map(|x| x.pitches()),
                        ] {
                            for w in cycle.windows(2) {
                                assert_eq!(
                                    w[0].iter()
                                        .zip(w[1])
                                        .map(|(a, b)| a.abs_diff(b) as u32)
                                        .sum::<u32>(),
                                    12
                                );
                            }
                        }
                    }
                    let adjacent: Vec<_> = space
                        .neighbors(&pc)
                        .into_iter()
                        .flatten()
                        .map(|x| space.chords()[*x].pcs())
                        .collect();
                    chords.push(json!({"pcs":pc.pcs(),"legal":pc.is_legal(),"qstack":stack.map(|x|x.pitch_classes_in_stack_order()),"qdual":pc.quartal_stack_from_quintal().map(|x|x.pitch_classes_in_stack_order()),"roots":roots,"neighbors":adjacent,"centrality":central.get(&pc)}));
                }
            }
        }
    }
    let fixed = vec![60, 62, 64, 62, 67, 69, 72];
    let mut scopes = Vec::new();
    for (scope, k) in [
        (DualityScope::Both, 5),
        (DualityScope::QuintalOnly, 3),
        (DualityScope::QuartalOnly, 3),
    ] {
        let results = harmonize_melody(
            MelodyInput::Pitches(fixed.clone()),
            HarmonizeOptions {
                k,
                duality: scope,
                ..Default::default()
            },
        )?;
        scopes.push(json!({"scope":format!("{scope:?}"),"results":results.iter().map(|h|json!({"harmonization":h,"pathways":match_functional_pathways(h),"trajectory":format!("{}",classify_trajectory(h))})).collect::<Vec<_>>()}));
    }
    println!(
        "{}",
        json!({"pitches_checked":pitches,"compound_checked":compound,"sets":sets,"chords":chords,"fixed_scopes":scopes})
    );
    Ok(())
}

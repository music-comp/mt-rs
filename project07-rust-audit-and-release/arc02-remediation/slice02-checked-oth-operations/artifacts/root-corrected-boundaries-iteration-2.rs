use music_comp_mt::quintal::{VoicedChord,QuintalError,inversion_cycle,t_minus1,t1_reversal_equivalence};
use music_comp_mt::quartal::{QuartalVoicedChord,QuartalError,t_quartal_reversal_equivalence};
fn main(){
    let cases=[
        ([11,15,17,19],[[11,15,17,19],[15,17,19,23],[17,19,23,27],[19,23,27,29]],[[11,15,17,19],[7,11,15,17],[5,7,11,15],[3,5,7,11]]),
        ([108,110,113,116],[[108,110,113,116],[110,113,116,120],[113,116,120,122],[116,120,122,125]],[[108,110,113,116],[104,108,110,113],[101,104,108,110],[98,101,104,108]])
    ];
    for(pitches,expected_up,expected_down)in cases{
        let chord=VoicedChord::new(pitches).unwrap();
        let up=inversion_cycle(&chord).unwrap().map(|x|x.pitches());
        let mut down=[chord;4];for k in 1..4{down[k]=t_minus1(&down[k-1]).unwrap();}
        assert_eq!(up,expected_up);assert_eq!(down.map(|x|x.pitches()),expected_down);
        assert_eq!(t1_reversal_equivalence(&chord),Ok(true));
        assert_eq!(t_quartal_reversal_equivalence(&QuartalVoicedChord::from_voiced(chord)),Ok(true));
        assert_eq!(chord.pitches(),pitches);
        println!("{pitches:?}: literal U/D cycles match; both public verifiers Ok(true)");
    }
    let low=VoicedChord::new([0,7,14,21]).unwrap();
    assert_eq!(t1_reversal_equivalence(&low),Err(QuintalError::MidiPitchOutOfRange{voice:0,pitch:-3}));
    assert_eq!(t_quartal_reversal_equivalence(&QuartalVoicedChord::from_voiced(low)),Err(QuartalError::MidiPitchOutOfRange{voice:0,pitch:-3}));
    assert_eq!(low.pitches(),[0,7,14,21]);
    println!("Required D1 failure still returns voice0/pitch-3 in both views; input unchanged");
}

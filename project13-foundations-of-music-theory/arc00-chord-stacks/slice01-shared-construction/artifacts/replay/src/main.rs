// Compare observable legacy output. No independent pitch calculations.
macro_rules! named {
    ($mt:ident,$name:expr,$quality:ident,$number:ident,$inv:expr,$oct:expr) => {{
        use $mt::{
            chord::{Chord, Number, Quality},
            note::Notes,
        };
        let mut c = Chord::with_inversion(
            $name.parse().unwrap(),
            Quality::$quality,
            Number::$number,
            $inv,
        );
        c.set_octave($oct);
        (c.pitch_classes_in_chord_order(), format!("{:?}", c.notes()))
    }};
}
macro_rules! quality {
    ($quality:ident, $($number:ident),*) => {$(
        for name in ["Cb","C","C#","D","Eb","E","F","F#","G","G#","A","Bb","B","B#"] {
            for inv in [0,1,2,3,4,5,6,7,255] {
                for oct in [0,4,254,255] {
                    assert_eq!(named!(baseline,name,$quality,$number,inv,oct), named!(candidate,name,$quality,$number,inv,oct),
                    "{} {} {name} {inv} {oct}", stringify!($quality),stringify!($number));
                }
            }
        }
    )*};
}
macro_rules! all {
    ($($quality:ident),*) => {$(quality!($quality,Triad,Seventh,MajorSeventh,Ninth,Eleventh,Thirteenth);)*};
}
fn main() {
    all!(
        Major,
        Minor,
        Augmented,
        Diminished,
        HalfDiminished,
        Dominant,
        Suspended2,
        Suspended4
    );
    println!("All named chord comparisons passed.");
}

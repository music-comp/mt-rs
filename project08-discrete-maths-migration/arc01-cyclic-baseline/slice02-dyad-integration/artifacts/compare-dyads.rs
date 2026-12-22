//! Run once on unmodified mt 0.7.3 and once on the paired build, then compare stdout.
use music_comp_mt::note::Pitch;
use music_comp_mt::oth::{DyadPair, OthReading};
use std::io::{self, BufWriter, Write};

fn main() -> io::Result<()> {
    let mut out = BufWriter::new(io::stdout().lock());
    let mut counts = [0; 3];
    for i in 0..12u32.pow(4) {
        let pcs = [1728, 144, 12, 1].map(|place| ((i / place) % 12) as u8);
        let pitches = pcs.map(Pitch::from_u8);
        let pair = DyadPair::from_pitch_order(pitches);
        let auto = OthReading::from_pitch_order(pitches);
        write!(out, "{pcs:?} {auto:?} ")?;
        match pair {
            Ok(p) => {
                let reading = auto.expect("an explicit pair must have a reading");
                match reading {
                    OthReading::Stack(_) => counts[0] += 1,
                    OthReading::Dyads(d) => {
                        assert_eq!(p, d);
                        counts[1] += 1;
                    }
                }
                assert_eq!(p.pitches().map(|pitch| pitch.as_u8()), pcs);
                let parents = p.dyads().map(|d| {
                    d.parents()
                        .into_iter()
                        .map(|s| s.ascii())
                        .collect::<Vec<_>>()
                });
                let lineage: Vec<_> = p
                    .lineages()
                    .into_iter()
                    .map(|l| (l.shared, l.parents.map(|s| s.ascii()), l.pure_count()))
                    .collect();
                writeln!(
                    out,
                    "{reading} {p} {} {} {parents:?} {lineage:?}",
                    p.ascii(),
                    p.jazz()
                )?;
            }
            Err(err) => {
                assert!(auto.is_err());
                counts[2] += 1;
                writeln!(out, "{err:?}")?;
            }
        }
    }
    assert_eq!(counts, [1824, 696, 18216]);
    eprintln!("stack, dyads, rejected = {counts:?}");
    out.flush()
}

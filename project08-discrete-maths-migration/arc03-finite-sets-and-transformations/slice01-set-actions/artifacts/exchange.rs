//! All unordered four-subsets as vertices. Test both directions of every possible edge.
use music_comp_mt::quintal::{enumerate_all, is_adjacent, PcChord};
use std::io::{self, BufWriter, Write};
fn main() -> io::Result<()> {
    let mut out = BufWriter::new(io::stdout().lock());
    let mut legal = std::collections::BTreeSet::new();
    for root in 0..12u32 {
        for a in 6..=8 {
            for b in 6..=8 {
                for c in 6..=8 {
                    let bits = [root, root + a, root + a + b, root + a + b + c]
                        .into_iter()
                        .fold(0u16, |x, y| x | (1 << (y % 12)));
                    if bits.count_ones() == 4 {
                        legal.insert(bits);
                    }
                }
            }
        }
    }
    let mut vertices = Vec::new();
    for bits in 0..4096u16 {
        if bits.count_ones() == 4 {
            let pcs: Vec<u8> = (0..12).filter(|a| bits & (1 << a) != 0).collect();
            let chord = PcChord::new(pcs.try_into().unwrap()).unwrap();
            assert_eq!(chord.is_legal(), legal.contains(&bits));
            vertices.push((chord, bits, legal.contains(&bits)));
        }
    }
    vertices.sort();
    let admitted: Vec<_> = vertices.iter().filter(|v| v.2).map(|v| v.0).collect();
    assert_eq!(enumerate_all(), admitted);
    assert_eq!(admitted.len(), 228);
    let mut edges = 0;
    for &(a, x, legal_a) in &vertices {
        write!(out, "{x:03x} {legal_a} ")?;
        for &(b, y, legal_b) in &vertices {
            let diff = x ^ y;
            let neighbor = ((diff << 1) | (diff >> 11)) & 0xfff;
            let expect = legal_a && legal_b && diff.count_ones() == 2 && diff & neighbor != 0;
            assert_eq!(is_adjacent(&a, &b), expect);
            edges += usize::from(expect);
            out.write_all(if expect { b"1" } else { b"0" })?;
        }
        writeln!(out)?;
    }
    assert_eq!((vertices.len(), edges), (495, 1200));
    out.flush()
}

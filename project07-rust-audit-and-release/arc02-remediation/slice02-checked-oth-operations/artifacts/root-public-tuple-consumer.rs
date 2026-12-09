use music_comp_mt::quintal::{quintal_root, t1, t_minus1, PcChord};
fn main() {
    for a in 0..9 { for b in a+1..10 { for c in b+1..11 { for d in c+1..12 {
        let pcs=[a,b,c,d];
        let pc=PcChord::new(pcs).unwrap();
        let Ok(root)=quintal_root(&pc,4) else {continue};
        let mut up=vec![root.pitches()]; let mut down=vec![root.pitches()];
        let mut u=root; let mut v=root;
        for _ in 0..4 {
            u=t1(&u).unwrap(); v=t_minus1(&v).unwrap();
            up.push(u.pitches()); down.push(v.pitches());
        }
        println!("{:?}|{:?}|{:?}|{:?}",pcs,root.pitches(),up,down);
    }}}}
}

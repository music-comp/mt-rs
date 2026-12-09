use music_comp_mt::quintal::{all_modes, parent_scales};
fn main() {
    for (index, pcs) in [[0,2,7,9],[0,2,6,8],[0,3,6,9],[1,4,7,10]].iter().enumerate() {
        println!("target|{index}|{pcs:?}");
        for p in parent_scales(pcs) {
            let (num,den)=p.coverage_ratio();
            println!("parent|{index}|{:?}|{}|{}|{:?}|{num}|{den}",p.scale_type(),p.root(),p.cardinality(),p.pcs());
        }
    }
    for o in all_modes() {
        let target=o.modes()[0].pcs_from_c();
        println!("orbit|{}|{}|{}",o.orbit(),o.modes().len(),parent_scales(&target).len());
        for m in o.modes() {
            println!("mode|{}|{}|{:?}|{:?}",m.orbit(),m.rotation(),m.steps(),m.pcs_from_c());
        }
    }
}

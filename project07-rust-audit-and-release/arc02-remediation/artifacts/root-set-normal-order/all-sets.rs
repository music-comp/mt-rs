#[path="set_class/mod.rs"] mod set_class;
fn main() { for mask in 0..4096u16 { let pcs:Vec<u8>=(0..12u8).filter(|p|mask&(1u16<<p)!=0).collect(); let s=set_class::PitchClassSet::new(&pcs); println!("{}|{:?}|{:?}|{:?}|{:?}",mask,s.normal_form(),s.prime_form(),s.interval_vector(),s.forte_number()); } }

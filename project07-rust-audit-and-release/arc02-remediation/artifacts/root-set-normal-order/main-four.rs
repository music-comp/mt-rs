#[path="set_class/mod.rs"] mod set_class;
fn main() { for pcs in [&[0u8,2,5,7,9][..], &[0u8,2,4,7,9][..], &[0u8,2,3,6][..], &[1u8,4,8,9][..]] { let s=set_class::PitchClassSet::new(pcs); println!("input={pcs:?} normal={:?} prime={:?} forte={:?}",s.normal_form(),s.prime_form(),s.forte_number()); } }

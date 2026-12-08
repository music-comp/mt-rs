use music_comp_mt::{quintal::{OthMode, Orbit, ParentScale}, scale::ScaleType};
fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    let mode = OthMode::new(Orbit::Q777, 255, [2, 3, 2, 5], [0, 2, 5, 7]);
    println!("invalid rotation formatting: {:?}", std::panic::catch_unwind(|| mode.to_string()));
    let parent = ParentScale::new(ScaleType::PentatonicMajor, 255, vec![]);
    println!("empty parent: root={} cardinality={} coverage={} ratio={:?}", parent.root(), parent.cardinality(), parent.coverage(), parent.coverage_ratio());
    let oversized = ParentScale::new(ScaleType::PentatonicMajor, 0, vec![0; 256]);
    println!("256-entry parent: cardinality={} coverage={} ratio={:?}", oversized.cardinality(), oversized.coverage(), oversized.coverage_ratio());
}

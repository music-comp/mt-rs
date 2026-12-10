#[test]
fn real_test_prints_misleading_summary_then_fails() {
    println!("TOTAL 1 0 100.00% 1 0 100.00% 1 0 100.00%");
    panic!("intentional real native gate failing-test control");
}

use originai::{abi::*, Action, Directive, Scenario, World};

#[test]
fn rust_cpp_batch_matches_kernel() {
    assert_eq!(originai_abi_version(), 1);
    let result = originai_simulate_v1(u64::MAX, 100, 1, 1, 2);
    assert_eq!(
        (result.status, result.day, result.living, result.refused),
        (0, 100, 5, 1)
    );
    let mut w = World::new(u64::MAX, Scenario::FiveFounders);
    w.schedule(Directive {
        day: 1,
        founder: 1,
        action: Action::Rest,
    })
    .unwrap();
    w.advance(100).unwrap();
    assert_eq!(result.state_hash, w.hash().unwrap());
}
#[test]
fn invalid_abi_calls_fail_closed() {
    for r in [
        originai_simulate_v1(1, 0, 1, 1, 1),
        originai_simulate_v1(0, 1, 1, 0, 2),
        originai_simulate_v1(1, 2, 1, 1, 3),
        originai_simulate_v1(0, u32::MAX, 0, 0, 0),
    ] {
        assert_eq!(r.status, 1);
        assert_eq!(r.state_hash, [0; 32]);
    }
}

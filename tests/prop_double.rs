use proptest::prelude::*;

proptest! {
    #[test]
    fn doubles_any(n in any::<u32>()) {
        prop_assert_eq!(dod_gate_trial::double(n), u64::from(n) + u64::from(n));
    }
}

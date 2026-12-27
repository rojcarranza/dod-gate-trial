#[test]
fn doubles_what_comes_in() {
    bolero::check!().for_each(|bytes: &[u8]| {
        for byte in bytes {
            assert_eq!(dod_gate_trial::double((*byte).into()) % 2, 0);
        }
    });
}

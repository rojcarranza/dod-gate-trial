#[test]
fn runs_on_linux() {
    assert_eq!(std::env::consts::OS, "linux");
}

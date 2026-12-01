#[test]
fn reads_local_fixture() {
    let _ = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/x"));
    let _ = std::env::var("HOME");
}

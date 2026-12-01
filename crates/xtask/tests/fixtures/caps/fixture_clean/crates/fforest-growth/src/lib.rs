pub const SELF_TEXT: &str = include_str!("lib.rs");
#[cfg(test)]
mod tests {
    use std::fs;
    #[test]
    fn local_fixtures() {
        let _ = fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/x"));
        let _ = std::fs::read("tests/fixtures/x");
        let _ = std::fs::read(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/x"));
        let _ = std::env::var("HOME");
        let _ = include_bytes!("lib.rs");
    }
}

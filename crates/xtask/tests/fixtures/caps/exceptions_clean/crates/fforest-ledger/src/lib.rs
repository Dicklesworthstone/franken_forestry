pub fn load(p: &std::path::Path) -> Vec<u8> {
    let _ = std::env::var("LEDGER");
    std::fs::read(p).unwrap_or_default()
}

pub fn region() -> Option<String> {
    std::env::var("REGION").ok()
}
pub fn load() -> Vec<u8> {
    std::fs::read("tests/fixtures/x").unwrap_or_default()
}
#[cfg(test)]
mod tests {
    #[test]
    fn listens() {
        let _ = std::net::TcpListener::bind("127.0.0.1:0");
    }
}

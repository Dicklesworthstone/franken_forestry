pub fn key(b: &[u8; 32]) -> bool {
    ed25519_dalek::VerifyingKey::from_bytes(b).is_ok()
}

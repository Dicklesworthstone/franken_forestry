use std::fs as f;
pub fn read(p: &std::path::Path) -> Vec<u8> {
    f::read(p).unwrap_or_default()
}

#[cfg(test)]
pub fn shared_fixture() -> Vec<u8> {
    std::fs::read("tests/fixtures/x").unwrap_or_default()
}
#[cfg(test)]
mod tests {
    fn dotdot() -> Vec<u8> {
        std::fs::read("../x").unwrap_or_default()
    }
    fn absolute() -> Vec<u8> {
        std::fs::read("/tmp/x").unwrap_or_default()
    }
    fn computed(n: &str) -> Vec<u8> {
        std::fs::read(format!("tests/{n}")).unwrap_or_default()
    }
}
pub fn home() -> Option<std::ffi::OsString> {
    std::env::var_os("HOME")
}

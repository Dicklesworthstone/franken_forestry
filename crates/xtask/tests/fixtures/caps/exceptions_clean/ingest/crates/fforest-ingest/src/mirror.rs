pub fn fetch() -> bool {
    std::process::Command::new("true").status().is_ok()
}

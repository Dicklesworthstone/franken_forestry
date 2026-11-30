pub fn harness() -> bool {
    let _ = std::time::Instant::now();
    std::process::Command::new("true").status().is_ok()
}

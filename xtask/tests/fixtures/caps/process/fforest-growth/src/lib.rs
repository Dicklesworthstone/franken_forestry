mod helper;
pub fn run() {
    let _ = std::process::Command::new("true");
    let _ = helper::Command::new("true");
}

pub fn run() {
    let _ = asupersync::Cx::current();
    let _ = std::thread::spawn(|| ());
    std::thread::scope(|_| ());
    let _ = std::thread::Builder::new();
    let _ = std::time::Instant::now();
    let _ = std::process::Command::new("true");
    let _ = rand::random::<u64>();
}

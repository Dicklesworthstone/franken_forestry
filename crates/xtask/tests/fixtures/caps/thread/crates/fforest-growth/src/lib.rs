use std::thread as t;
pub struct Pool {
    pub builder: std::thread::Builder,
}
pub fn run() {
    let _ = std::thread::spawn(|| ());
    let _ = t::Builder::new();
    std::thread::scope(|_| ());
}

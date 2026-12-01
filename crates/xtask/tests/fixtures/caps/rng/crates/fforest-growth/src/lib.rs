use fastrand as f;
pub fn draws(buf: &mut [u8]) -> u64 {
    let _ = getrandom::getrandom(buf);
    let _ = rand_core::OsRng;
    let _ = f::alphanumeric();
    rand::random::<u64>()
}

use std::time::Instant as I;
pub fn elapsed() -> bool {
    I::now().elapsed().as_nanos() > 0
}

use std::collections::hash_map::RandomState as R;
pub fn seed() -> u64 {
    let _ = R::new();
    let _ = std::hash::RandomState::new();
    ahash_like::seed()
}

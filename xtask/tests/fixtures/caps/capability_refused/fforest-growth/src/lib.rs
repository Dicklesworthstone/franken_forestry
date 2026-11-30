mod caps;
pub fn evidence() -> fforest_claim::CalibrationEvidence {
    fforest_claim::CalibrationEvidence::verified()
}
pub fn leaf() -> fforest_claim::TransformCap {
    let _ = fforest_claim::TransformCap::assertion();
    caps::T::leaf()
}

pub struct CalibrationEvidence;
impl CalibrationEvidence {
    pub fn verified() -> Self {
        CalibrationEvidence
    }
}
pub struct VerifiedHumanAct;
impl VerifiedHumanAct {
    pub fn verified() -> Self {
        VerifiedHumanAct
    }
}
pub struct TransformCap;
impl TransformCap {
    pub fn leaf() -> Self {
        TransformCap
    }
    pub fn assertion() -> Self {
        TransformCap
    }
}
pub fn mint() -> CalibrationEvidence {
    CalibrationEvidence::verified()
}

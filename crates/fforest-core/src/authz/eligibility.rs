//! §28.4 S0 `RealEligibility`, `EligibilityDecision` (`FMT-REALELIG-1`), scope digest
//! (`FMT-REALELIG-1/scope`), and pure eligibility checker (BD-734).
//!
//! No signing or verification keys live in S0; `signer_verified` and
//! `approver_authorized` are supplied by the caller (B3D-WP-01b-31).

use super::ratify::AnchoredTime;
use crate::{
    canonical::{self, Canonical, Error as CanonicalError, Value, obj, require_fields, variant},
    ids::{ClaimId, Digest32, Principal, TenantId, WorldKind},
    refusal::{self, RefusalCode},
};

/// Wire domain for signed `EligibilityDecision` P-8 bytes (§28.4).
pub const FMT_REALELIG_DOMAIN: &str = "FMT-REALELIG-1";
/// Wire domain for `EligibilityScope` P-8 preimage bytes (B3D-WP-01b-26).
pub const FMT_REALELIG_SCOPE_DOMAIN: &str = "FMT-REALELIG-1/scope";

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum RealEligibility {
    RealSourceData,
    RealOutcomeClaim,
    RealAction,
}

impl RealEligibility {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::RealSourceData => "RealSourceData",
            Self::RealOutcomeClaim => "RealOutcomeClaim",
            Self::RealAction => "RealAction",
        }
    }

    fn scope_refusal(self) -> RefusalCode {
        match self {
            Self::RealAction => refusal::code(325),
            Self::RealSourceData | Self::RealOutcomeClaim => refusal::code(319),
        }
    }
}

impl Canonical for RealEligibility {
    fn to_value(&self) -> Value {
        Value::str(self.as_str())
    }
    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        match value.as_str() {
            Some("RealSourceData") => Ok(Self::RealSourceData),
            Some("RealOutcomeClaim") => Ok(Self::RealOutcomeClaim),
            Some("RealAction") => Ok(Self::RealAction),
            _ => Err(CanonicalError::new(0, "invalid RealEligibility")),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum EligibilityVerdict {
    Eligible,
    Denied(RefusalCode),
}

impl Canonical for EligibilityVerdict {
    fn to_value(&self) -> Value {
        match self {
            Self::Eligible => Value::str("Eligible"),
            Self::Denied(code) => variant("Denied", Value::Int(i128::from(code.0))),
        }
    }
    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        if value.as_str() == Some("Eligible") {
            return Ok(Self::Eligible);
        }
        let fields = value
            .as_object()
            .filter(|f| f.len() == 1 && f[0].0 == "Denied")
            .ok_or_else(|| CanonicalError::new(0, "invalid EligibilityVerdict"))?;
        let raw = fields[0]
            .1
            .as_int()
            .and_then(|v| u16::try_from(v).ok())
            .ok_or_else(|| CanonicalError::new(0, "invalid Denied refusal code"))?;
        let code = RefusalCode::parse(&format!("FFOREST-REF-{raw:03}"))
            .ok()
            .filter(|c| !c.is_retired())
            .ok_or_else(|| CanonicalError::new(0, "unregistered or retired Denied refusal code"))?;
        Ok(Self::Denied(code))
    }
}

/// Enum-tagged subject inside `FMT-REALELIG-1/scope` preimage (B3D-WP-01b-26).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EligibilitySubject {
    Snapshot(Digest32),
    Claim(ClaimId),
    TrialIntent(Digest32),
}

impl Canonical for EligibilitySubject {
    fn to_value(&self) -> Value {
        match self {
            Self::Snapshot(d) => variant("Snapshot", d.to_value()),
            Self::Claim(c) => variant("Claim", c.to_value()),
            Self::TrialIntent(d) => variant("TrialIntent", d.to_value()),
        }
    }
    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        let fields = value
            .as_object()
            .filter(|f| f.len() == 1)
            .ok_or_else(|| CanonicalError::new(0, "expected one-key EligibilitySubject"))?;
        match fields[0].0.as_str() {
            "Snapshot" => Ok(Self::Snapshot(Digest32::from_value(&fields[0].1)?)),
            "Claim" => Ok(Self::Claim(ClaimId::from_value(&fields[0].1)?)),
            "TrialIntent" => Ok(Self::TrialIntent(Digest32::from_value(&fields[0].1)?)),
            _ => Err(CanonicalError::new(0, "invalid EligibilitySubject variant")),
        }
    }
}

/// Scope preimage `{"purpose","subject","tenant"}` hashed under `FMT-REALELIG-1/scope`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EligibilityScope {
    pub tenant: TenantId,
    pub purpose: String,
    pub subject: EligibilitySubject,
}

impl EligibilityScope {
    pub fn digest(&self) -> Result<Digest32, CanonicalError> {
        Ok(Digest32::derive(
            FMT_REALELIG_SCOPE_DOMAIN,
            &canonical::to_bytes(self)?,
        ))
    }
}

impl Canonical for EligibilityScope {
    fn to_value(&self) -> Value {
        obj([
            ("purpose", Value::str(self.purpose.clone())),
            ("subject", self.subject.to_value()),
            ("tenant", self.tenant.to_value()),
        ])
    }
    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        require_fields(value, &["purpose", "subject", "tenant"])?;
        let purpose = value
            .get("purpose")
            .and_then(Value::as_str)
            .ok_or_else(|| CanonicalError::new(0, "expected string purpose"))?
            .to_owned();
        Ok(Self {
            tenant: TenantId::from_value(value.get("tenant").expect("validated"))?,
            purpose,
            subject: EligibilitySubject::from_value(value.get("subject").expect("validated"))?,
        })
    }
}

/// FMT-REALELIG-1 canonical P-8 signed decision record (§28.4).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EligibilityDecision {
    pub kind: RealEligibility,
    pub scope: Digest32,
    pub world: WorldKind,
    pub basis: Digest32,
    pub approved_by: Principal,
    pub expires_at: AnchoredTime,
    pub verdict: EligibilityVerdict,
}

impl EligibilityDecision {
    pub fn digest(&self) -> Result<Digest32, CanonicalError> {
        Ok(Digest32::derive(
            FMT_REALELIG_DOMAIN,
            &canonical::to_bytes(self)?,
        ))
    }
}

impl Canonical for EligibilityDecision {
    fn to_value(&self) -> Value {
        obj([
            ("approved_by", self.approved_by.to_value()),
            ("basis", self.basis.to_value()),
            ("expires_at", self.expires_at.to_value()),
            ("kind", self.kind.to_value()),
            ("scope", self.scope.to_value()),
            ("verdict", self.verdict.to_value()),
            ("world", self.world.to_value()),
        ])
    }
    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        require_fields(
            value,
            &[
                "approved_by",
                "basis",
                "expires_at",
                "kind",
                "scope",
                "verdict",
                "world",
            ],
        )?;
        Ok(Self {
            approved_by: Principal::from_value(value.get("approved_by").expect("validated"))?,
            basis: Digest32::from_value(value.get("basis").expect("validated"))?,
            expires_at: AnchoredTime::from_value(value.get("expires_at").expect("validated"))?,
            kind: RealEligibility::from_value(value.get("kind").expect("validated"))?,
            scope: Digest32::from_value(value.get("scope").expect("validated"))?,
            verdict: EligibilityVerdict::from_value(value.get("verdict").expect("validated"))?,
            world: WorldKind::from_value(value.get("world").expect("validated"))?,
        })
    }
}

/// Caller-supplied runtime facts checked purely in S0 (B3D-WP-01b-26, -31, B3D-WP-19-03).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EligibilityUse<'a> {
    pub kind: RealEligibility,
    pub scope: Digest32,
    pub world: &'a WorldKind,
    pub implicit_real: bool,
    pub effect: bool,
    pub now: AnchoredTime,
    pub rights_current: bool,
    pub revoked: bool,
    pub deployment_open: bool,
    pub decision_grade: bool,
    pub within_tolerance: Option<bool>,
    pub evidence_synthetic: bool,
    pub signer_verified: Option<bool>,
    pub approver_authorized: Option<bool>,
}

/// Evaluate all §28.4 eligibility checks in canonical step order (0..=7), returning
/// the first failure as the verdict along with every failure code in order.
pub fn check_eligibility_traced(
    d: &EligibilityDecision,
    u: &EligibilityUse<'_>,
) -> (EligibilityVerdict, Vec<RefusalCode>) {
    let mut failures = Vec::new();
    // Step 0: recorded Denied verdict propagates first.
    if let EligibilityVerdict::Denied(code) = d.verdict {
        failures.push(code);
    }

    let mut push = |code: u16| failures.push(refusal::code(code));

    // Step 1: world check.
    match d.kind {
        RealEligibility::RealSourceData => {
            // B3D-WP-19-03 + B3D-FINAL-24: d.world must be explicit Real { tenant };
            // u.world must be Replay or Shadow { tenant } (Sim/Real -> 308; other-tenant Shadow -> 319).
            if u.implicit_real {
                push(308);
            } else {
                match (&d.world, u.world) {
                    (WorldKind::Real { tenant: dt }, WorldKind::Shadow { tenant: ut }) => {
                        if dt != ut {
                            push(319);
                        }
                    }
                    (WorldKind::Real { .. }, WorldKind::Replay { .. }) => {}
                    _ => push(308),
                }
            }
        }
        RealEligibility::RealOutcomeClaim | RealEligibility::RealAction => {
            let d_real = matches!(d.world, WorldKind::Real { .. });
            let u_real = matches!(u.world, WorldKind::Real { .. });
            if u.implicit_real || !d_real || !u_real {
                push(308);
            }
        }
    }

    // Step 2: kind check (a data-only record never admits RealOutcomeClaim or RealAction).
    if u.kind != d.kind {
        if u.effect && d.kind != RealEligibility::RealAction {
            push(325);
        } else {
            push(319);
        }
    }

    let kind_code = u.kind.scope_refusal().0;

    // Step 3: signature and approver (B3D-WP-01b-31: None or Some(false) denies).
    if u.signer_verified != Some(true) || u.approver_authorized != Some(true) {
        push(kind_code);
    }

    // Step 4: scope (tenant, purpose, subject digest).
    if u.scope != d.scope {
        push(kind_code);
    }

    // Step 5: expiry (at or past expires_at).
    if u.now.at >= d.expires_at.at {
        push(kind_code);
    }

    // Step 6: current rights, revocation, and RealAction deployment open.
    if !u.rights_current
        || u.revoked
        || (u.kind == RealEligibility::RealAction && !u.deployment_open)
    {
        push(kind_code);
    }

    // Step 7: kind-specific evidence.
    if u.kind == RealEligibility::RealOutcomeClaim
        && u.decision_grade
        && u.within_tolerance != Some(true)
    {
        push(213);
    }
    if u.evidence_synthetic {
        push(114);
    }

    let verdict = match failures.first().copied() {
        None => EligibilityVerdict::Eligible,
        Some(first) => EligibilityVerdict::Denied(first),
    };
    (verdict, failures)
}

/// Pure §28.4 eligibility check returning the first failing verdict or `Eligible`.
pub fn check_eligibility(d: &EligibilityDecision, u: &EligibilityUse<'_>) -> EligibilityVerdict {
    check_eligibility_traced(d, u).0
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        ids::{
            Anchor, AnchorPoint, AnchorRef, CELL_EVID, FamilyDigest, HostId, PersonId, RoleId,
            TruthCommitment, WorldId,
        },
        time::ForestTime,
    };

    pub(super) fn tenant(name: &str) -> TenantId {
        TenantId::new(name).unwrap()
    }
    pub(super) fn real(name: &str) -> WorldKind {
        WorldKind::Real {
            tenant: tenant(name),
        }
    }
    pub(super) fn shadow(name: &str) -> WorldKind {
        WorldKind::Shadow {
            tenant: tenant(name),
        }
    }
    pub(super) fn replay() -> WorldKind {
        let anchor = Anchor::new(vec![(CELL_EVID, 1, Digest32([0xaa; 32]))]).unwrap();
        WorldKind::Replay {
            as_of: AnchorRef::new(AnchorPoint::new(ForestTime::EPOCH, anchor, None)),
        }
    }
    pub(super) fn sim() -> WorldKind {
        WorldKind::Sim {
            world: WorldId(Digest32([0x01; 32])),
            truth: TruthCommitment::new(
                FamilyDigest(Digest32([1; 32])),
                Digest32([2; 32]),
                vec![],
                HostId::new("sealer-1").unwrap(),
            )
            .unwrap(),
        }
    }
    fn human() -> Principal {
        Principal::Human {
            person: PersonId("owner-1".into()),
            role: RoleId("owner".into()),
        }
    }
    pub(super) fn at(secs: i64) -> AnchoredTime {
        AnchoredTime {
            at: ForestTime::from_micros(secs * 1_000_000),
            witness: Some(Digest32([0x55; 32])),
        }
    }
    pub(super) fn scope_for(t: &str, purpose: &str, subject: EligibilitySubject) -> Digest32 {
        EligibilityScope {
            tenant: tenant(t),
            purpose: purpose.into(),
            subject,
        }
        .digest()
        .unwrap()
    }
    pub(super) fn decision(kind: RealEligibility, scope: Digest32, world: WorldKind) -> EligibilityDecision {
        EligibilityDecision {
            kind,
            scope,
            world,
            basis: Digest32([0x33; 32]),
            approved_by: human(),
            expires_at: at(1_000),
            verdict: EligibilityVerdict::Eligible,
        }
    }
    pub(super) fn ok_use<'a>(
        kind: RealEligibility,
        scope: Digest32,
        world: &'a WorldKind,
    ) -> EligibilityUse<'a> {
        EligibilityUse {
            kind,
            scope,
            world,
            implicit_real: false,
            effect: kind == RealEligibility::RealAction,
            now: at(500),
            rights_current: true,
            revoked: false,
            deployment_open: true,
            decision_grade: kind == RealEligibility::RealOutcomeClaim,
            within_tolerance: Some(true),
            evidence_synthetic: false,
            signer_verified: Some(true),
            approver_authorized: Some(true),
        }
    }

    #[test]
    fn goldens_and_digest_sensitivity() {
        let s_data = scope_for("p-alpha", "shadow-ingest", EligibilitySubject::Snapshot(Digest32([1; 32])));
        let s_claim = scope_for("p-alpha", "valuation", EligibilitySubject::Claim(ClaimId(Digest32([2; 32]))));
        let s_act = scope_for("p-alpha", "trial-release", EligibilitySubject::TrialIntent(Digest32([3; 32])));

        for (kind, scope) in [
            (RealEligibility::RealSourceData, s_data),
            (RealEligibility::RealOutcomeClaim, s_claim),
            (RealEligibility::RealAction, s_act),
        ] {
            let d = decision(kind, scope, real("p-alpha"));
            let bytes = canonical::to_bytes(&d).unwrap();
            assert_eq!(
                canonical::from_bytes::<EligibilityDecision>(&bytes).unwrap(),
                d
            );
            let dig = d.digest().unwrap();
            assert_eq!(dig, Digest32::derive(FMT_REALELIG_DOMAIN, &bytes));

            // Changing each field changes the digest.
            let mut d1 = d.clone();
            d1.scope = Digest32([9; 32]);
            assert_ne!(d1.digest().unwrap(), dig);
            let mut d2 = d.clone();
            d2.basis = Digest32([8; 32]);
            assert_ne!(d2.digest().unwrap(), dig);
            let mut d3 = d.clone();
            d3.expires_at = at(2_000);
            assert_ne!(d3.digest().unwrap(), dig);
            let mut d4 = d.clone();
            d4.world = real("p-beta");
            assert_ne!(d4.digest().unwrap(), dig);
            let mut d5 = d.clone();
            d5.verdict = EligibilityVerdict::Denied(refusal::code(319));
            assert_ne!(d5.digest().unwrap(), dig);
        }
    }

    #[test]
    fn scope_preimage_golden_sensitivity() {
        let sc = EligibilityScope {
            tenant: tenant("p-alpha"),
            purpose: "shadow-ingest".into(),
            subject: EligibilitySubject::Snapshot(Digest32([1; 32])),
        };
        let bytes = canonical::to_bytes(&sc).unwrap();
        assert_eq!(
            canonical::from_bytes::<EligibilityScope>(&bytes).unwrap(),
            sc
        );
        let d = sc.digest().unwrap();
        assert_eq!(d, Digest32::derive(FMT_REALELIG_SCOPE_DOMAIN, &bytes));
        let mut sc_t = sc.clone();
        sc_t.tenant = tenant("p-beta");
        assert_ne!(sc_t.digest().unwrap(), d);
        let mut sc_p = sc.clone();
        sc_p.purpose = "other".into();
        assert_ne!(sc_p.digest().unwrap(), d);
        let mut sc_s = sc;
        sc_s.subject = EligibilitySubject::TrialIntent(Digest32([1; 32]));
        assert_ne!(sc_s.digest().unwrap(), d);
    }

    #[test]
    fn real_source_data_shadow_replay_and_denials_wp19_03() {
        let sc = scope_for("p-alpha", "research", EligibilitySubject::Snapshot(Digest32([1; 32])));
        let d = decision(RealEligibility::RealSourceData, sc, real("p-alpha"));

        let sh_ok = shadow("p-alpha");
        assert_eq!(
            check_eligibility(&d, &ok_use(RealEligibility::RealSourceData, sc, &sh_ok)),
            EligibilityVerdict::Eligible
        );
        let rp = replay();
        assert_eq!(
            check_eligibility(&d, &ok_use(RealEligibility::RealSourceData, sc, &rp)),
            EligibilityVerdict::Eligible
        );
        // Other tenant Shadow -> 319
        let sh_other = shadow("p-beta");
        assert_eq!(
            check_eligibility(&d, &ok_use(RealEligibility::RealSourceData, sc, &sh_other)),
            EligibilityVerdict::Denied(refusal::code(319))
        );
        // Sim or Real use world -> 308 (B3D-FINAL-24)
        let w_sim = sim();
        assert_eq!(
            check_eligibility(&d, &ok_use(RealEligibility::RealSourceData, sc, &w_sim)),
            EligibilityVerdict::Denied(refusal::code(308))
        );
        let w_real = real("p-alpha");
        assert_eq!(
            check_eligibility(&d, &ok_use(RealEligibility::RealSourceData, sc, &w_real)),
            EligibilityVerdict::Denied(refusal::code(308))
        );
        // Implicit real -> 308
        let mut u_imp = ok_use(RealEligibility::RealSourceData, sc, &sh_ok);
        u_imp.implicit_real = true;
        assert_eq!(
            check_eligibility(&d, &u_imp),
            EligibilityVerdict::Denied(refusal::code(308))
        );
        // Data-only never admits RealOutcomeClaim (319) or RealAction effect (325)
        let mut u_claim = ok_use(RealEligibility::RealOutcomeClaim, sc, &sh_ok);
        u_claim.effect = false;
        assert_eq!(
            check_eligibility(&d, &u_claim),
            EligibilityVerdict::Denied(refusal::code(319))
        );
        let mut u_act = ok_use(RealEligibility::RealAction, sc, &sh_ok);
        u_act.effect = true;
        assert_eq!(
            check_eligibility(&d, &u_act),
            EligibilityVerdict::Denied(refusal::code(325))
        );
    }

    #[test]
    fn all_denial_cells_and_order_and_consumers() {
        let w_real = real("p-alpha");
        let w_sim = sim();
        let sc_claim = scope_for("p-alpha", "val", EligibilitySubject::Claim(ClaimId(Digest32([2; 32]))));
        let sc_act = scope_for("p-alpha", "trial", EligibilitySubject::TrialIntent(Digest32([3; 32])));
        let d_claim = decision(RealEligibility::RealOutcomeClaim, sc_claim, w_real.clone());
        let d_act = decision(RealEligibility::RealAction, sc_act, w_real.clone());

        // Consumer trial release admits bound intent, denies different intent with 325.
        assert_eq!(
            check_eligibility(&d_act, &ok_use(RealEligibility::RealAction, sc_act, &w_real)),
            EligibilityVerdict::Eligible
        );
        assert_eq!(
            check_eligibility(&d_act, &ok_use(RealEligibility::RealAction, Digest32([9; 32]), &w_real)),
            EligibilityVerdict::Denied(refusal::code(325))
        );

        // Step 0: recorded Denied propagates first.
        let mut d_den = d_claim.clone();
        d_den.verdict = EligibilityVerdict::Denied(refusal::code(319));
        assert_eq!(
            check_eligibility(&d_den, &ok_use(RealEligibility::RealOutcomeClaim, sc_claim, &w_real)),
            EligibilityVerdict::Denied(refusal::code(319))
        );

        // Step 3: signer/approver None or false -> 319 (claim/data) or 325 (action), before scope!
        let mut u_sig = ok_use(RealEligibility::RealOutcomeClaim, Digest32([9; 32]), &w_real);
        u_sig.signer_verified = Some(false);
        let (v, tr) = check_eligibility_traced(&d_claim, &u_sig);
        assert_eq!(v, EligibilityVerdict::Denied(refusal::code(319)));
        assert_eq!(tr, vec![refusal::code(319), refusal::code(319)]);

        let mut u_app = ok_use(RealEligibility::RealAction, sc_act, &w_real);
        u_app.approver_authorized = None;
        assert_eq!(
            check_eligibility(&d_act, &u_app),
            EligibilityVerdict::Denied(refusal::code(325))
        );

        // Step 5 (expiry) before step 7 (WithinTolerance 213)
        let mut u_two = ok_use(RealEligibility::RealOutcomeClaim, sc_claim, &w_real);
        u_two.now = at(1_000); // == expires_at -> expired
        u_two.within_tolerance = Some(false);
        let (v2, tr2) = check_eligibility_traced(&d_claim, &u_two);
        assert_eq!(v2, EligibilityVerdict::Denied(refusal::code(319)));
        assert_eq!(tr2, vec![refusal::code(319), refusal::code(213)]);

        // Step 1 (world 308) before step 2 (kind 319)
        let mut u_wk = ok_use(RealEligibility::RealAction, sc_claim, &w_sim);
        u_wk.effect = false;
        let (v3, tr3) = check_eligibility_traced(&d_claim, &u_wk);
        assert_eq!(v3, EligibilityVerdict::Denied(refusal::code(308)));
        assert_eq!(tr3[0], refusal::code(308));
        assert!(tr3.contains(&refusal::code(319)));

        // Step 6: deployment closed -> 325; rights lapsed -> 319
        let mut u_dep = ok_use(RealEligibility::RealAction, sc_act, &w_real);
        u_dep.deployment_open = false;
        assert_eq!(
            check_eligibility(&d_act, &u_dep),
            EligibilityVerdict::Denied(refusal::code(325))
        );
        let mut u_rig = ok_use(RealEligibility::RealOutcomeClaim, sc_claim, &w_real);
        u_rig.rights_current = false;
        assert_eq!(
            check_eligibility(&d_claim, &u_rig),
            EligibilityVerdict::Denied(refusal::code(319))
        );

        // Step 7: missing WithinTolerance -> 213; synthetic evidence -> 114
        let mut u_cal = ok_use(RealEligibility::RealOutcomeClaim, sc_claim, &w_real);
        u_cal.within_tolerance = None;
        assert_eq!(
            check_eligibility(&d_claim, &u_cal),
            EligibilityVerdict::Denied(refusal::code(213))
        );
        let mut u_syn = ok_use(RealEligibility::RealOutcomeClaim, sc_claim, &w_real);
        u_syn.evidence_synthetic = true;
        assert_eq!(
            check_eligibility(&d_claim, &u_syn),
            EligibilityVerdict::Denied(refusal::code(114))
        );
    }
}

#[cfg(test)]
mod props;

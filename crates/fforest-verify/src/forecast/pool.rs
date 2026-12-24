//! §10.8 / §10.6 structural forecast pooling (`INV-FCST-5`, `ADR-LEDGER-05`, `FMT-FORECASTER-1`,
//! `FFOREST-REF-229`) and certificate-scope exact matching (`BD-280`, `B3D-WP-02a-02`,
//! `B3D-WP-02a-08`, `B3D-WP-02a-26`, `B3D-WP-08-36`, `B3D-WP-08-39`, `B3D-WP-08-62`).
//!
//! Pure K4 kernel: zero I/O, zero clocks, zero `fforest-ledger` imports, zero bare `f64`
//! parameters (`INV-CX-1`).
//!
//! `PoolMember` accepts only v2 [`SegmentKey`]; a legacy v1 [`crate::forecast::LegacyAuthorSegment`]
//! is rejected by the Rust type system (`legacy_segment_rejected_by_type`):
//!
//! ```compile_fail
//! use fforest_core::ids::{BaselineId, Digest32, ForecastId, Principal};
//! use fforest_verify::forecast::LegacyAuthorSegment;
//! use fforest_verify::forecast::pool::PoolMember;
//! let _ = PoolMember {
//!     forecast: ForecastId(Digest32([1; 32])),
//!     segment: LegacyAuthorSegment(Digest32([2; 32])),
//!     author: Principal::Baseline { id: BaselineId::new("b-1").unwrap() },
//!     manifest: Digest32([3; 32]),
//! };
//! ```
//!
//! No `SegmentKey` may be derived from a `Principal` (`no_key_from_principal`):
//!
//! ```compile_fail
//! use fforest_core::ids::{Principal, SessionId};
//! use fforest_verify::forecast::SegmentKey;
//! let principal = Principal::Agent {
//!     program: "p".into(),
//!     model: "m".into(),
//!     version: "1".into(),
//!     session: SessionId::new("s0").unwrap(),
//! };
//! let _key: SegmentKey = SegmentKey::from(principal);
//! ```

use crate::forecast::calcert::FORMAT_SEGMENT_V2;
use crate::forecast::{
    ForecasterIdentity, REF_POOLED_PROCEDURES, SegmentKey, execution_manifest_digest,
    pooling_rule_digest,
};
use fforest_core::canonical::{self, Canonical, Error as CanonicalError, Value, obj, require_fields};
use fforest_core::ids::{Digest32, ForecastId, InputManifestDigest, Principal, SessionId};
use fforest_core::refusal::Refusal;

fn r229(locator: impl Into<String>) -> Refusal {
    Refusal::at(REF_POOLED_PROCEDURES, locator.into()).expect("owned refusal 229")
}

fn seg_digest(segment: &SegmentKey) -> Digest32 {
    let bytes = segment
        .p8_bytes()
        .expect("SegmentKey P-8 encoding is infallible");
    Digest32::derive(FORMAT_SEGMENT_V2, &bytes)
}

/// Canonical string descriptor of a [`Principal`] matched against [`PoolingRuleDoc::executions`]
/// patterns (never enters [`SegmentKey`]).
pub fn principal_descriptor(principal: &Principal) -> String {
    match principal {
        Principal::Agent {
            program,
            model,
            version,
            session,
        } => format!("agent:{program}:{model}:{version}:{}", session.as_str()),
        Principal::Model { id, version } => format!(
            "model:{}:{}.{}.{}",
            id.as_str(),
            version.major,
            version.minor,
            version.patch
        ),
        Principal::Human { person, role } => {
            format!("human:{}:{}", person.as_str(), role.as_str())
        }
        Principal::Reference {
            institution,
            series,
        } => format!("reference:{}:{}", institution.as_str(), series.as_str()),
        Principal::Baseline { id } => format!("baseline:{}", id.as_str()),
    }
}

fn pattern_matches(pattern: &str, descriptor: &str) -> bool {
    if pattern == "*" {
        return true;
    }
    let pat_parts: Vec<&str> = pattern.split(':').collect();
    let desc_parts: Vec<&str> = descriptor.split(':').collect();
    if pat_parts.len() != desc_parts.len() {
        return false;
    }
    pat_parts
        .iter()
        .zip(desc_parts.iter())
        .all(|(p, d)| *p == "*" || p == d)
}

/// Canonical P-8 pooling-rule document addressed by `ForecasterIdentity.pooling_rule`
/// under `derive_key("FMT-FORECASTER-1/pooling-rule")` (`B3D-WP-08-39`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PoolingRuleDoc {
    /// Principal patterns admitted to pool under this procedure (e.g. `"agent:p:m:1:*"`).
    pub executions: Vec<String>,
    /// Allowed `StudyId` or `QuestionId` digests bound by this rule.
    pub slots: Vec<Digest32>,
    /// `FMT-NULL-1` [`crate::monitors::NullContract`] digest bound by this rule.
    pub null: Digest32,
}

impl PoolingRuleDoc {
    pub fn validate(&self) -> Result<(), CanonicalError> {
        if self.executions.is_empty() {
            return Err(CanonicalError::new(
                0,
                "PoolingRuleDoc.executions must be non-empty",
            ));
        }
        for pat in &self.executions {
            if pat.is_empty() || pat.chars().any(char::is_control) {
                return Err(CanonicalError::new(
                    0,
                    "PoolingRuleDoc execution pattern must be non-empty without control characters",
                ));
            }
        }
        if self.slots.is_empty() {
            return Err(CanonicalError::new(
                0,
                "PoolingRuleDoc.slots must be non-empty",
            ));
        }
        Ok(())
    }

    pub fn p8_bytes(&self) -> Result<Vec<u8>, CanonicalError> {
        self.validate()?;
        canonical::encode(&self.to_value())
    }

    pub fn from_p8(bytes: &[u8]) -> Result<Self, CanonicalError> {
        let value = canonical::decode(bytes)?;
        let doc = Self::from_value(&value)?;
        doc.validate()?;
        if doc.p8_bytes()? != bytes {
            return Err(CanonicalError::new(0, "noncanonical PoolingRuleDoc bytes"));
        }
        Ok(doc)
    }

    /// Derive `ForecasterIdentity.pooling_rule` under `FMT-FORECASTER-1/pooling-rule`.
    pub fn digest(&self) -> Result<Digest32, CanonicalError> {
        pooling_rule_digest(&self.p8_bytes()?)
    }

    /// True iff `principal` matches at least one preregistered execution pattern.
    pub fn admits_principal(&self, principal: &Principal) -> bool {
        let desc = principal_descriptor(principal);
        self.executions.iter().any(|pat| pattern_matches(pat, &desc))
    }

    /// True iff `slot` (`StudyId` or `QuestionId` digest) is in the preregistered slot set.
    pub fn admits_slot(&self, slot: Digest32) -> bool {
        self.slots.contains(&slot)
    }
}

impl Canonical for PoolingRuleDoc {
    fn to_value(&self) -> Value {
        obj([
            (
                "executions",
                Value::Array(self.executions.iter().map(Value::str).collect()),
            ),
            ("null", self.null.to_value()),
            ("slots", self.slots.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        require_fields(value, &["executions", "null", "slots"])?;
        Ok(Self {
            executions: Vec::<String>::from_value(value.get("executions").expect("checked"))?,
            slots: Vec::<Digest32>::from_value(value.get("slots").expect("checked"))?,
            null: Digest32::from_value(value.get("null").expect("checked"))?,
        })
    }
}

/// Canonical P-8 per-batch execution manifest hashed under
/// `derive_key("FMT-FORECASTER-1/execution")` (`B3D-WP-08-39`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ExecutionManifest {
    pub session: SessionId,
    /// `FMT-FORECASTER-1` id of the executing [`ForecasterIdentity`].
    pub forecaster: Digest32,
    pub info_set: InputManifestDigest,
}

impl ExecutionManifest {
    pub fn p8_bytes(&self) -> Result<Vec<u8>, CanonicalError> {
        canonical::encode(&self.to_value())
    }

    pub fn from_p8(bytes: &[u8]) -> Result<Self, CanonicalError> {
        let value = canonical::decode(bytes)?;
        let m = Self::from_value(&value)?;
        if m.p8_bytes()? != bytes {
            return Err(CanonicalError::new(
                0,
                "noncanonical ExecutionManifest bytes",
            ));
        }
        Ok(m)
    }

    /// Derive the manifest digest under `FMT-FORECASTER-1/execution`.
    pub fn digest(&self) -> Result<Digest32, CanonicalError> {
        execution_manifest_digest(&self.p8_bytes()?)
    }
}

impl Canonical for ExecutionManifest {
    fn to_value(&self) -> Value {
        obj([
            ("forecaster", self.forecaster.to_value()),
            ("info_set", self.info_set.to_value()),
            ("session", self.session.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        require_fields(value, &["forecaster", "info_set", "session"])?;
        Ok(Self {
            session: SessionId::from_value(value.get("session").expect("checked"))?,
            forecaster: Digest32::from_value(value.get("forecaster").expect("checked"))?,
            info_set: InputManifestDigest::from_value(value.get("info_set").expect("checked"))?,
        })
    }
}

/// One candidate forecast member offered to [`pool`] (`BD-280`).
///
/// Accepts only v2 [`SegmentKey`]; a v1 `LegacyAuthorSegment` cannot be passed.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PoolMember {
    pub forecast: ForecastId,
    pub segment: SegmentKey,
    pub author: Principal,
    pub manifest: Digest32,
}

/// Verified homogeneous pool within one registered [`SegmentKey`], preserving every member's
/// exact [`Principal`] attribution (`INV-FCST-5`, `ADR-LEDGER-05`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Pool {
    segment: SegmentKey,
    members: Vec<PoolMember>,
    authors: Vec<Principal>,
}

impl Pool {
    pub fn segment(&self) -> &SegmentKey {
        &self.segment
    }

    pub fn members(&self) -> &[PoolMember] {
        &self.members
    }

    /// Exact author attribution of every member in pool order (never part of `SegmentKey`).
    pub fn authors(&self) -> &[Principal] {
        &self.authors
    }

    /// Distinct exact [`Principal`]s participating in this pool, in first-seen order.
    pub fn distinct_authors(&self) -> Vec<Principal> {
        let mut out = Vec::new();
        for author in &self.authors {
            if !out.contains(author) {
                out.push(author.clone());
            }
        }
        out
    }
}

/// Pool members strictly within one identical [`SegmentKey`] (`INV-FCST-5`).
///
/// Refuses `FFOREST-REF-229` (`PooledProcedures`, exit 3) if empty or if any two members
/// differ in any field of [`SegmentKey`] (including `procedure` or `correction`), naming the
/// first two differing segment digests in the refusal locator.
pub fn pool(members: &[PoolMember]) -> Result<Pool, Refusal> {
    let Some(first) = members.first() else {
        return Err(r229("forecast.pool.empty"));
    };
    let first_seg = &first.segment;
    for member in &members[1..] {
        if &member.segment != first_seg {
            let d0 = seg_digest(first_seg);
            let d1 = seg_digest(&member.segment);
            return Err(r229(format!(
                "forecast.pool.segment_mismatch={}:{}",
                d0.to_hex(),
                d1.to_hex()
            )));
        }
    }
    let authors = members.iter().map(|m| m.author.clone()).collect();
    Ok(Pool {
        segment: first_seg.clone(),
        members: members.to_vec(),
        authors,
    })
}

/// Pool members under a preregistered [`ForecasterIdentity`] and its [`PoolingRuleDoc`]
/// (`B3D-WP-08-39`), verifying the pooling-rule digest, procedure id, principal admission,
/// and exact segment homogeneity before returning [`Pool`].
pub fn pool_under_rule(
    members: &[PoolMember],
    identity: &ForecasterIdentity,
    rule: &PoolingRuleDoc,
) -> Result<Pool, Refusal> {
    let rule_digest = rule
        .digest()
        .map_err(|_| r229("forecast.pool.invalid_pooling_rule"))?;
    if rule_digest != identity.pooling_rule() {
        return Err(r229("forecast.pool.pooling_rule_digest_mismatch"));
    }
    let expected_proc = identity.id();
    for member in members {
        if member.segment.procedure != expected_proc {
            return Err(r229(format!(
                "forecast.pool.procedure_mismatch={}:{}",
                expected_proc.to_hex(),
                member.segment.procedure.to_hex()
            )));
        }
        if !rule.admits_principal(&member.author) {
            return Err(r229("forecast.pool.execution_not_admitted"));
        }
    }
    pool(members)
}

/// Exact-equality calibration-certificate scope matcher (`BD-280`, `INV-FCST-5`).
///
/// No fallback by family, lane, author, or display name: any material procedure or correction
/// change starts a fresh segment with zero inherited certificate.
pub fn certificate_applies(cert_segment: &SegmentKey, segment: &SegmentKey) -> bool {
    cert_segment == segment
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::forecast::CorrectionTag;
    use fforest_core::ids::{ClaimId, LaneId, RegionId};
    use fforest_core::time::Days;
    use fforest_core::units::{FamilyKind, MeasurandId};

    fn sample_rule() -> PoolingRuleDoc {
        PoolingRuleDoc {
            executions: vec!["agent:p:m:1:*".to_owned()],
            slots: vec![Digest32([0xbb; 32])],
            null: Digest32([0xaa; 32]),
        }
    }

    fn sample_identity(rule: &PoolingRuleDoc) -> ForecasterIdentity {
        ForecasterIdentity::new(
            Digest32([0x11; 32]),
            Digest32([0x22; 32]),
            Digest32([0x33; 32]),
            Digest32([0x44; 32]),
            Digest32([0x55; 32]),
            rule.digest().expect("rule digest"),
        )
    }

    fn sample_segment(identity: &ForecasterIdentity, correction: CorrectionTag) -> SegmentKey {
        SegmentKey::for_forecaster(
            FamilyKind::World,
            MeasurandId::new(
                fforest_core::units::QuantityKind::Volume,
                fforest_core::ids::MethodEditionId::new("pine.sawtimber.stumpage").expect("m"),
                fforest_core::units::BasisSet::new(),
            )
            .expect("meas"),
            LaneId::new("tx.ttpt.stumpage").expect("lane"),
            RegionId::new("tx-east").expect("region"),
            Days(60),
            identity,
            correction,
        )
    }

    fn agent_session(i: u8) -> Principal {
        Principal::Agent {
            program: "p".into(),
            model: "m".into(),
            version: "1".into(),
            session: SessionId::new(format!("s{i}")).expect("session"),
        }
    }

    #[test]
    fn ten_sessions_one_procedure_pool() {
        let rule = sample_rule();
        let id = sample_identity(&rule);
        let seg = sample_segment(&id, CorrectionTag::Raw);

        let members: Vec<PoolMember> = (0u8..10)
            .map(|i| {
                let manifest = ExecutionManifest {
                    session: SessionId::new(format!("s{i}")).expect("session"),
                    forecaster: id.id(),
                    info_set: InputManifestDigest(Digest32([0x90 + i; 32])),
                };
                PoolMember {
                    forecast: ForecastId(Digest32([0x10 + i; 32])),
                    segment: seg.clone(),
                    author: agent_session(i),
                    manifest: manifest.digest().expect("manifest digest"),
                }
            })
            .collect();

        let pooled = pool_under_rule(&members, &id, &rule).expect("ten sessions pool");
        assert_eq!(pooled.segment(), &seg);
        assert_eq!(pooled.members().len(), 10);
        assert_eq!(pooled.distinct_authors().len(), 10);
        for i in 0u8..10 {
            assert!(pooled.authors().contains(&agent_session(i)));
        }
    }

    #[test]
    fn pooling_rule_digest_golden() {
        let rule = sample_rule();
        let golden_bytes = include_bytes!("../../tests/golden/segments/pooling_rule.json");
        let golden_digest = include_str!("../../tests/golden/segments/pooling_rule.digest").trim();

        let encoded = rule.p8_bytes().expect("p8");
        assert_eq!(encoded.as_slice(), golden_bytes);
        let digest = rule.digest().expect("digest");
        assert_eq!(digest.to_hex(), golden_digest);
        assert_eq!(PoolingRuleDoc::from_p8(golden_bytes).expect("decode"), rule);

        let mut changed_exec = rule.clone();
        changed_exec.executions = vec!["agent:p:m:2:*".into()];
        assert_ne!(changed_exec.digest().expect("d"), digest);

        let mut changed_slots = rule.clone();
        changed_slots.slots = vec![Digest32([0xbc; 32])];
        assert_ne!(changed_slots.digest().expect("d"), digest);

        let mut changed_null = rule;
        changed_null.null = Digest32([0xab; 32]);
        assert_ne!(changed_null.digest().expect("d"), digest);
    }

    #[test]
    fn execution_manifest_digest_golden() {
        let manifest = ExecutionManifest {
            session: SessionId::new("s0").expect("session"),
            forecaster: Digest32([0xcc; 32]),
            info_set: InputManifestDigest(Digest32([0xdd; 32])),
        };
        let golden_bytes = include_bytes!("../../tests/golden/segments/execution_manifest.json");
        let golden_digest =
            include_str!("../../tests/golden/segments/execution_manifest.digest").trim();

        let encoded = manifest.p8_bytes().expect("p8");
        assert_eq!(encoded.as_slice(), golden_bytes);
        let digest = manifest.digest().expect("digest");
        assert_eq!(digest.to_hex(), golden_digest);
        assert_eq!(
            ExecutionManifest::from_p8(golden_bytes).expect("decode"),
            manifest
        );
    }

    #[test]
    fn changed_field_new_segment() {
        let rule = sample_rule();
        let base_id = sample_identity(&rule);
        let base_seg = sample_segment(&base_id, CorrectionTag::Raw);
        let base_member = PoolMember {
            forecast: ForecastId(Digest32([1; 32])),
            segment: base_seg.clone(),
            author: agent_session(0),
            manifest: Digest32([0x71; 32]),
        };

        let variants = [
            ForecasterIdentity::new(
                Digest32([0x99; 32]),
                base_id.prompt_and_config(),
                base_id.tools(),
                base_id.fitting_and_update(),
                base_id.data_contract(),
                base_id.pooling_rule(),
            ),
            ForecasterIdentity::new(
                base_id.model(),
                Digest32([0x99; 32]),
                base_id.tools(),
                base_id.fitting_and_update(),
                base_id.data_contract(),
                base_id.pooling_rule(),
            ),
            ForecasterIdentity::new(
                base_id.model(),
                base_id.prompt_and_config(),
                Digest32([0x99; 32]),
                base_id.fitting_and_update(),
                base_id.data_contract(),
                base_id.pooling_rule(),
            ),
            ForecasterIdentity::new(
                base_id.model(),
                base_id.prompt_and_config(),
                base_id.tools(),
                Digest32([0x99; 32]),
                base_id.data_contract(),
                base_id.pooling_rule(),
            ),
            ForecasterIdentity::new(
                base_id.model(),
                base_id.prompt_and_config(),
                base_id.tools(),
                base_id.fitting_and_update(),
                Digest32([0x99; 32]),
                base_id.pooling_rule(),
            ),
            ForecasterIdentity::new(
                base_id.model(),
                base_id.prompt_and_config(),
                base_id.tools(),
                base_id.fitting_and_update(),
                base_id.data_contract(),
                Digest32([0x99; 32]),
            ),
        ];

        for variant in variants {
            assert_ne!(variant.id(), base_id.id());
            let new_seg = sample_segment(&variant, CorrectionTag::Raw);
            assert_ne!(new_seg, base_seg);
            let other = PoolMember {
                forecast: ForecastId(Digest32([2; 32])),
                segment: new_seg.clone(),
                author: agent_session(1),
                manifest: Digest32([0x72; 32]),
            };
            let err = pool(&[base_member.clone(), other]).expect_err("must refuse 229");
            assert_eq!(err.code(), REF_POOLED_PROCEDURES);
            assert_eq!(err.exit().0, 3);
            assert!(err.where_().as_str().contains(&seg_digest(&base_seg).to_hex()));
            assert!(err.where_().as_str().contains(&seg_digest(&new_seg).to_hex()));
        }
    }

    #[test]
    fn raw_with_corrected_refuses_229() {
        let rule = sample_rule();
        let id = sample_identity(&rule);
        let raw_seg = sample_segment(&id, CorrectionTag::Raw);
        let corr_seg = sample_segment(
            &id,
            CorrectionTag::Corrected {
                correction: ClaimId(Digest32([0xc1; 32])),
            },
        );
        let err = pool(&[
            PoolMember {
                forecast: ForecastId(Digest32([1; 32])),
                segment: raw_seg,
                author: agent_session(0),
                manifest: Digest32([0x71; 32]),
            },
            PoolMember {
                forecast: ForecastId(Digest32([2; 32])),
                segment: corr_seg,
                author: agent_session(1),
                manifest: Digest32([0x72; 32]),
            },
        ])
        .expect_err("raw + corrected must refuse 229");
        assert_eq!(err.code(), REF_POOLED_PROCEDURES);
        assert_eq!(err.exit().0, 3);
    }

    #[test]
    fn two_corrections_refuse_229() {
        let rule = sample_rule();
        let id = sample_identity(&rule);
        let c1 = sample_segment(
            &id,
            CorrectionTag::Corrected {
                correction: ClaimId(Digest32([0xc1; 32])),
            },
        );
        let c2 = sample_segment(
            &id,
            CorrectionTag::Corrected {
                correction: ClaimId(Digest32([0xc2; 32])),
            },
        );
        let err = pool(&[
            PoolMember {
                forecast: ForecastId(Digest32([1; 32])),
                segment: c1,
                author: agent_session(0),
                manifest: Digest32([0x71; 32]),
            },
            PoolMember {
                forecast: ForecastId(Digest32([2; 32])),
                segment: c2,
                author: agent_session(1),
                manifest: Digest32([0x72; 32]),
            },
        ])
        .expect_err("two corrections must refuse 229");
        assert_eq!(err.code(), REF_POOLED_PROCEDURES);
        assert_eq!(err.exit().0, 3);
    }

    #[test]
    fn corrected_is_separate_segment() {
        let rule = sample_rule();
        let id = sample_identity(&rule);
        let c1 = ClaimId(Digest32([0xc1; 32]));
        let corr_seg = sample_segment(&id, CorrectionTag::Corrected { correction: c1 });
        let raw_seg = sample_segment(&id, CorrectionTag::Raw);

        let m1 = PoolMember {
            forecast: ForecastId(Digest32([1; 32])),
            segment: corr_seg.clone(),
            author: agent_session(0),
            manifest: Digest32([0x71; 32]),
        };
        let m2 = PoolMember {
            forecast: ForecastId(Digest32([2; 32])),
            segment: corr_seg.clone(),
            author: agent_session(1),
            manifest: Digest32([0x72; 32]),
        };
        let p = pool_under_rule(&[m1.clone(), m2], &id, &rule).expect("same correction pools");
        assert_eq!(p.segment(), &corr_seg);
        assert_eq!(p.members().len(), 2);

        let raw_m = PoolMember {
            forecast: ForecastId(Digest32([3; 32])),
            segment: raw_seg,
            author: agent_session(2),
            manifest: Digest32([0x73; 32]),
        };
        let err = pool(&[m1, raw_m]).expect_err("corrected + raw refuses 229");
        assert_eq!(err.code(), REF_POOLED_PROCEDURES);
        assert_eq!(err.exit().0, 3);
    }

    #[test]
    fn no_inherited_certificate() {
        let rule = sample_rule();
        let base_id = sample_identity(&rule);
        let base_seg = sample_segment(&base_id, CorrectionTag::Raw);
        assert!(certificate_applies(&base_seg, &base_seg));

        // Every single ForecasterIdentity field change breaks certificate applicability.
        for changed in [
            ForecasterIdentity::new(
                Digest32([0x88; 32]),
                base_id.prompt_and_config(),
                base_id.tools(),
                base_id.fitting_and_update(),
                base_id.data_contract(),
                base_id.pooling_rule(),
            ),
            ForecasterIdentity::new(
                base_id.model(),
                Digest32([0x88; 32]),
                base_id.tools(),
                base_id.fitting_and_update(),
                base_id.data_contract(),
                base_id.pooling_rule(),
            ),
            ForecasterIdentity::new(
                base_id.model(),
                base_id.prompt_and_config(),
                Digest32([0x88; 32]),
                base_id.fitting_and_update(),
                base_id.data_contract(),
                base_id.pooling_rule(),
            ),
            ForecasterIdentity::new(
                base_id.model(),
                base_id.prompt_and_config(),
                base_id.tools(),
                Digest32([0x88; 32]),
                base_id.data_contract(),
                base_id.pooling_rule(),
            ),
            ForecasterIdentity::new(
                base_id.model(),
                base_id.prompt_and_config(),
                base_id.tools(),
                base_id.fitting_and_update(),
                Digest32([0x88; 32]),
                base_id.pooling_rule(),
            ),
            ForecasterIdentity::new(
                base_id.model(),
                base_id.prompt_and_config(),
                base_id.tools(),
                base_id.fitting_and_update(),
                base_id.data_contract(),
                Digest32([0x88; 32]),
            ),
        ] {
            let new_seg = sample_segment(&changed, CorrectionTag::Raw);
            assert!(!certificate_applies(&base_seg, &new_seg));
        }

        // Changing correction or any structural field also breaks applicability.
        let corr_seg = sample_segment(
            &base_id,
            CorrectionTag::Corrected {
                correction: ClaimId(Digest32([0xc1; 32])),
            },
        );
        assert!(!certificate_applies(&base_seg, &corr_seg));

        let mut other_horizon = base_seg.clone();
        other_horizon.horizon = Days(90);
        assert!(!certificate_applies(&base_seg, &other_horizon));
    }
}

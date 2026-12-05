//! Research-track label `Track` and research-output rules (§40.1 ADR-TRACK-01, BD-600).
//!
//! # Construction Guards (Doctests)
//!
//! `Track` intentionally has no `Default`, so callers cannot omit it:
//!
//! ```compile_fail
//! use fforest_core::claim::Track;
//! let _t: Track = Track::default();
//! ```
//!
//! Omitting `Track` when constructing a [`TrackRecord`] fails to compile:
//!
//! ```compile_fail
//! use fforest_core::claim::TrackRecord;
//! let _r = TrackRecord::new("brief", "m0-slice");
//! ```
//!
//! Positive twin (passing an explicit `Track` compiles and encodes the top-level `"track"` key):
//!
//! ```
//! use fforest_core::canonical::{self, Canonical};
//! use fforest_core::claim::{Track, TrackRecord};
//! let rec = TrackRecord::new(Track::UnqualifiedResearch, "brief", "m0-slice");
//! let bytes = canonical::to_bytes(&rec).expect("canonical P-8 encoding");
//! assert!(std::str::from_utf8(&bytes).unwrap().contains(r#""track":"UnqualifiedResearch""#));
//! ```

use core::fmt;

use crate::canonical::{Canonical, Error as CanonError, Value, obj, require_fields};
use crate::ids::WorldKind;
use crate::refusal::{REF_114, REF_240, REF_316, Refusal};

/// Research-track vs qualified label (DESIGN §40.1, ADR-TRACK-01).
///
/// Intentionally does not implement `Default`. P-8 JSON and §30.6 TOML both use the
/// exact unit-variant spellings `"Qualified"` and `"UnqualifiedResearch"`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Ord, PartialOrd)]
pub enum Track {
    Qualified,
    UnqualifiedResearch,
}

impl Track {
    /// Exact canonical P-8 JSON and §30.6 TOML spelling.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Qualified => "Qualified",
            Self::UnqualifiedResearch => "UnqualifiedResearch",
        }
    }

    /// Parse exact canonical variant spelling (`"Qualified"` or `"UnqualifiedResearch"`).
    /// Any other string fails with an error naming `track`.
    pub fn parse(raw: &str) -> Result<Self, CanonError> {
        match raw {
            "Qualified" => Ok(Self::Qualified),
            "UnqualifiedResearch" => Ok(Self::UnqualifiedResearch),
            _ => Err(CanonError::new(
                0,
                "invalid track value; expected Qualified or UnqualifiedResearch",
            )),
        }
    }

    /// Decode the required top-level `"track"` field from a P-8 object.
    /// Fails with a typed error naming `"track"` when absent or invalid.
    pub fn from_p8_object(value: &Value) -> Result<Self, CanonError> {
        let Some(field) = value.get("track") else {
            return Err(CanonError::new(0, "missing required `track` field"));
        };
        Self::from_value(field)
    }
}

impl fmt::Display for Track {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl Canonical for Track {
    fn to_value(&self) -> Value {
        Value::str(self.as_str())
    }

    fn from_value(value: &Value) -> Result<Self, CanonError> {
        let Some(raw) = value.as_str() else {
            return Err(CanonError::new(
                0,
                "invalid track field; expected canonical string Qualified or UnqualifiedResearch",
            ));
        };
        Self::parse(raw)
    }
}

/// Minimal P-8 research/qualified artifact header pinning top-level `"track"` (B3D-WP-18-03).
///
/// Every constructor requires an explicit [`Track`]; decoding fails naming `"track"` when
/// the `"track"` key is omitted or unknown.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TrackRecord {
    pub kind: String,
    pub subject: String,
    pub track: Track,
}

impl TrackRecord {
    pub fn new(track: Track, kind: impl Into<String>, subject: impl Into<String>) -> Self {
        Self {
            kind: kind.into(),
            subject: subject.into(),
            track,
        }
    }
}

impl Canonical for TrackRecord {
    fn to_value(&self) -> Value {
        obj([
            ("kind", Value::str(self.kind.clone())),
            ("subject", Value::str(self.subject.clone())),
            ("track", self.track.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, CanonError> {
        // Check `track` first so a deleted `track` key always surfaces a `track`-naming error.
        let track = Track::from_p8_object(value)?;
        require_fields(value, &["kind", "subject", "track"])?;
        let kind = String::from_value(value.get("kind").expect("validated"))?;
        let subject = String::from_value(value.get("subject").expect("validated"))?;
        Ok(Self {
            kind,
            subject,
            track,
        })
    }
}

/// Mandatory banner text printed first by renderers on research-track outputs (§40.1).
pub const fn track_banner(t: Track) -> &'static str {
    match t {
        Track::Qualified => "QUALIFIED",
        Track::UnqualifiedResearch => {
            "UNQUALIFIED RESEARCH: no authority, not gate evidence for a qualified scope"
        }
    }
}

/// Gate-evidence admission predicate (§40.1, B3D-WP-18-03).
///
/// `Qualified` always passes. `UnqualifiedResearch` passes iff the consuming gate is itself
/// a research gate (`gate_is_research == true`, e.g. `GATE-SLICE-01`); otherwise it refuses
/// `FFOREST-REF-240` (`GateRecordRejected`, exit 8).
pub fn admit_as_gate_evidence(input: Track, gate_is_research: bool) -> Result<(), Refusal> {
    match input {
        Track::Qualified => Ok(()),
        Track::UnqualifiedResearch if gate_is_research => Ok(()),
        Track::UnqualifiedResearch => {
            Err(Refusal::at(REF_240, "claim.track.gate_evidence").expect("registered 240 refusal"))
        }
    }
}

/// Authority-input admission predicate (§40.1, B3D-WP-18-03).
///
/// `UnqualifiedResearch` is never an authority input and always refuses `FFOREST-REF-316`
/// (`Receipt kind carries no release authority`, exit 7).
pub fn admit_as_authority_input(input: Track) -> Result<(), Refusal> {
    match input {
        Track::Qualified => Ok(()),
        Track::UnqualifiedResearch => Err(
            Refusal::at(REF_316, "claim.track.authority_input").expect("registered 316 refusal"),
        ),
    }
}

/// Realized-value world honesty guard (§40.1 A08, ADR-TRACK-01).
///
/// Refuses `FFOREST-REF-114` (`ClaimWorldMismatch`, exit 3) whenever a `WorldKind::Sim`
/// or `WorldKind::Replay` value is offered to be rendered or labelled as realized.
/// `WorldKind::Real` passes (real-outcome eligibility checks belong to their own owner).
pub fn admit_realized(world: &WorldKind) -> Result<(), Refusal> {
    match world {
        WorldKind::Sim { .. } | WorldKind::Replay { .. } => {
            Err(Refusal::at(REF_114, "claim.track.realized").expect("registered 114 refusal"))
        }
        WorldKind::Real { .. } | WorldKind::Shadow { .. } => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::canonical;
    use crate::ids::{
        Anchor, AnchorPoint, AnchorRef, ClassCommitment, Digest32, FamilyDigest, HostId, TenantId,
        TruthCommitment, WorldId,
    };
    use crate::time::ForestTime;

    const GOLDEN_TRACK_JSON: &[u8] = include_bytes!("../../tests/golden/track.json");
    const MISSING_TRACK_JSON: &[u8] = include_bytes!("../../tests/fixtures/track/missing_track.json");

    fn sim_world(seed: u8) -> WorldKind {
        WorldKind::Sim {
            world: WorldId(Digest32([seed; 32])),
            truth: TruthCommitment::new(
                FamilyDigest(Digest32([seed.wrapping_add(1); 32])),
                Digest32([seed.wrapping_add(2); 32]),
                vec![ClassCommitment::new(
                    "class-a",
                    Digest32([seed.wrapping_add(3); 32]),
                )],
                HostId::new("sealer-01").unwrap(),
            )
            .unwrap(),
        }
    }

    fn replay_world(micros: i64) -> WorldKind {
        WorldKind::Replay {
            as_of: AnchorRef::new(AnchorPoint::new(
                ForestTime::from_micros(micros),
                Anchor::new(vec![]).unwrap(),
                None,
            )),
        }
    }

    fn real_world(tenant: &str) -> WorldKind {
        WorldKind::Real {
            tenant: TenantId::new(tenant).unwrap(),
        }
    }

    fn trim_nl(bytes: &[u8]) -> &[u8] {
        bytes.strip_suffix(b"\n").unwrap_or(bytes)
    }

    #[test]
    fn track_label_required() {
        // 1. Planted label-less fixture fails decode naming `track`.
        let err = canonical::from_bytes::<TrackRecord>(trim_nl(MISSING_TRACK_JSON))
            .expect_err("record missing `track` must fail decode");
        assert!(
            err.to_string().contains("track"),
            "decode error must name `track`: {err}"
        );

        // 2. Unknown or wrongly-cased spellings fail decode.
        for bad in [r#""Research""#, r#""qualified""#, r#""unqualified_research""#, r#""""#, "123", "null"] {
            let err = canonical::from_bytes::<Track>(bad.as_bytes())
                .expect_err(&format!("spelling {bad} must fail decode"));
            assert!(
                err.to_string().contains("track"),
                "error for {bad} must name `track`: {err}"
            );
        }
    }

    #[test]
    fn research_never_qualified() {
        // Gate evidence: UnqualifiedResearch refused 240 (exit 8) for qualified gates.
        let g_err = admit_as_gate_evidence(Track::UnqualifiedResearch, false)
            .expect_err("UnqualifiedResearch must not pass qualified gate");
        assert_eq!(g_err.code(), REF_240);
        assert_eq!(g_err.exit().0, 8);

        // GATE-SLICE-01 research gate passes UnqualifiedResearch.
        assert!(admit_as_gate_evidence(Track::UnqualifiedResearch, true).is_ok());

        // Authority input: UnqualifiedResearch always refused 316 (exit 7).
        let a_err = admit_as_authority_input(Track::UnqualifiedResearch)
            .expect_err("UnqualifiedResearch must never be an authority input");
        assert_eq!(a_err.code(), REF_316);
        assert_eq!(a_err.exit().0, 7);

        // Qualified passes both predicates.
        assert!(admit_as_gate_evidence(Track::Qualified, false).is_ok());
        assert!(admit_as_gate_evidence(Track::Qualified, true).is_ok());
        assert!(admit_as_authority_input(Track::Qualified).is_ok());

        // Top-level "track" key pinned in golden fixture.
        let golden_val = canonical::decode(trim_nl(GOLDEN_TRACK_JSON)).expect("valid golden P-8");
        let rec_val = golden_val.get("record").expect("golden record");
        assert_eq!(
            Track::from_p8_object(rec_val).unwrap(),
            Track::UnqualifiedResearch
        );
    }

    #[test]
    fn sim_replay_realized_refused_114() {
        let sim_err = admit_realized(&sim_world(0x11))
            .expect_err("Sim world must refuse 114 when labelled realized");
        assert_eq!(sim_err.code(), REF_114);
        assert_eq!(sim_err.exit().0, 3);

        let rep_err = admit_realized(&replay_world(1_700_000_000_000_000))
            .expect_err("Replay world must refuse 114 when labelled realized");
        assert_eq!(rep_err.code(), REF_114);
        assert_eq!(rep_err.exit().0, 3);

        assert!(admit_realized(&real_world("owner-a")).is_ok());
    }

    #[test]
    fn track_p8_golden() {
        let q = Track::Qualified;
        let u = Track::UnqualifiedResearch;
        let rec = TrackRecord::new(u, "brief", "m0-slice");
        let expected = obj([
            ("qualified", q.to_value()),
            ("record", rec.to_value()),
            ("unqualified_research", u.to_value()),
        ]);
        let encoded = canonical::encode(&expected).expect("encode golden");
        assert_eq!(
            encoded.as_slice(),
            GOLDEN_TRACK_JSON.strip_suffix(b"\n").unwrap_or(GOLDEN_TRACK_JSON),
            "Track P-8 golden mismatch"
        );
        // Round-trip both variants and record from golden bytes.
        let decoded = canonical::decode(
            GOLDEN_TRACK_JSON.strip_suffix(b"\n").unwrap_or(GOLDEN_TRACK_JSON),
        )
        .unwrap();
        assert_eq!(Track::from_value(decoded.get("qualified").unwrap()).unwrap(), q);
        assert_eq!(
            Track::from_value(decoded.get("unqualified_research").unwrap()).unwrap(),
            u
        );
        assert_eq!(
            TrackRecord::from_value(decoded.get("record").unwrap()).unwrap(),
            rec
        );
    }

    #[test]
    fn track_banner_text() {
        assert_eq!(track_banner(Track::Qualified), "QUALIFIED");
        assert_eq!(
            track_banner(Track::UnqualifiedResearch),
            "UNQUALIFIED RESEARCH: no authority, not gate evidence for a qualified scope"
        );
    }

    mod prop {
        use super::*;
        use crate::lift::philox::philox4x32_10;

        #[test]
        fn prop_track_roundtrip_and_missing_track_fails() {
            for i in 0u32..1_000 {
                let w = philox4x32_10([i, 0, 0, 600], [0xBD60_0001, 0xA11A_5EED]);
                let track = if (w[0] & 1) == 0 {
                    Track::Qualified
                } else {
                    Track::UnqualifiedResearch
                };
                let kind = format!("art-{}", w[1] % 17);
                let subject = format!("subj-{:08x}", w[2]);
                let rec = TrackRecord::new(track, kind.clone(), subject.clone());

                let bytes = canonical::to_bytes(&rec).expect("encode");
                let decoded: TrackRecord = canonical::from_bytes(&bytes).expect("decode");
                assert_eq!(decoded, rec);

                // Deleting `track` always fails decode naming `track`.
                let stripped = obj([
                    ("kind", Value::str(kind)),
                    ("subject", Value::str(subject)),
                ]);
                let err = TrackRecord::from_value(&stripped)
                    .expect_err("stripped record without `track` must fail");
                assert!(err.to_string().contains("track"));
            }
        }

        #[test]
        fn prop_admit_realized_refuses_exact_sim_and_replay() {
            for i in 0u32..1_000 {
                let w = philox4x32_10([i, 1, 0, 600], [0xBD60_0002, 0xA11A_5EED]);
                match w[0] % 4 {
                    0 => {
                        let err = admit_realized(&sim_world((w[1] & 0xFF) as u8)).unwrap_err();
                        assert_eq!(err.code(), REF_114);
                        assert_eq!(err.exit().0, 3);
                    }
                    1 => {
                        let err = admit_realized(&replay_world(i64::from(w[1]))).unwrap_err();
                        assert_eq!(err.code(), REF_114);
                        assert_eq!(err.exit().0, 3);
                    }
                    2 => {
                        assert!(admit_realized(&real_world(&format!("ten-{}", w[1] % 97))).is_ok());
                    }
                    _ => {
                        let sh = WorldKind::Shadow {
                            tenant: TenantId::new(format!("ten-{}", w[1] % 97)).unwrap(),
                        };
                        assert!(admit_realized(&sh).is_ok());
                    }
                }
            }
        }

        #[test]
        fn prop_admit_as_gate_evidence_biconditional() {
            for i in 0u32..1_000 {
                let w = philox4x32_10([i, 2, 0, 600], [0xBD60_0003, 0xA11A_5EED]);
                let track = if (w[0] & 1) == 0 {
                    Track::Qualified
                } else {
                    Track::UnqualifiedResearch
                };
                let gate_is_research = (w[1] & 1) == 1;
                let res = admit_as_gate_evidence(track, gate_is_research);
                let expect_ok = track == Track::Qualified || gate_is_research;
                assert_eq!(res.is_ok(), expect_ok);
                if let Err(err) = res {
                    assert_eq!(err.code(), REF_240);
                    assert_eq!(err.exit().0, 8);
                }
            }
        }
    }
}

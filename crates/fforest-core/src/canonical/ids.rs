//! Primitive identifier adapters for the §10.6 P-8 forms.
//!
//! Persisted digests are full lowercase hexadecimal strings, without CLI
//! prefixes. One-field numeric and string newtypes use their inner values.
//! Decode delegates grammar checks to the identifier constructors; to_bytes
//! reuses these checks before encoding, including for public tuple wrappers.
//! Registry membership and digest provenance remain the consuming DTO's job.

use super::{Canonical, Error, Value, obj, require_fields};
use crate::ids::*;

fn wire_text<'a>(value: &'a Value, kind: &str) -> Result<&'a str, Error> {
    value
        .as_str()
        .ok_or_else(|| Error::new(0, format!("{kind} requires a string")))
}

fn invalid(kind: &str) -> Error {
    Error::new(0, format!("invalid canonical {kind}"))
}

impl Canonical for Digest32 {
    fn to_value(&self) -> Value {
        Value::str(self.to_hex())
    }

    fn from_value(value: &Value) -> Result<Self, Error> {
        Self::from_hex_full(wire_text(value, "Digest32")?).map_err(|_| invalid("Digest32"))
    }
}

impl Canonical for Sha256 {
    fn to_value(&self) -> Value {
        Value::str(self.to_hex())
    }

    fn from_value(value: &Value) -> Result<Self, Error> {
        Self::from_hex_full(wire_text(value, "Sha256")?).map_err(|_| invalid("Sha256"))
    }
}

macro_rules! digest_newtypes {
    ($($name:ident),+ $(,)?) => {
        $(
            impl Canonical for $name {
                fn to_value(&self) -> Value {
                    self.0.to_value()
                }

                fn from_value(value: &Value) -> Result<Self, Error> {
                    Digest32::from_value(value).map(Self)
                }
            }
        )+

        #[cfg(test)]
        #[test]
        fn every_digest_newtype_uses_the_inner_hex_form() {
            use super::{from_bytes, to_bytes};
            let expected = b"\"a5a5a5a5a5a5a5a5a5a5a5a5a5a5a5a5a5a5a5a5a5a5a5a5a5a5a5a5a5a5a5a5\"";
            $(
                let value = $name(Digest32([0xa5; 32]));
                assert_eq!(to_bytes(&value).unwrap(), expected, stringify!($name));
                assert_eq!(from_bytes::<$name>(expected).unwrap(), value);
                assert_eq!(
                    $name::from_value(&Value::str("a5".repeat(6))).unwrap_err().code(),
                    218,
                    "{} must reject a CLI abbreviation on disk", stringify!($name)
                );
            )+
        }
    };
}

// Keep the implementations explicit by Rust type: no digest kind can be
// converted into another kind merely because its persisted bytes agree.
digest_newtypes!(
    AccessEventId,
    AoaId,
    BenchmarkCaseId,
    BoundRef,
    BuildDigest,
    BuildId,
    BundleId,
    CalibRecordId,
    CanonicalTermsDigest,
    CapacityPathId,
    CardRef,
    CashPathRef,
    CertRef,
    CharterId,
    ClimateDrawRef,
    ContinuationDigest,
    ControllerDigest,
    CorpusId,
    CorridorRef,
    CoverageRef,
    CurveRef,
    DecisionCardRef,
    DisturbancePathId,
    DrawId,
    EffectDigest,
    EntityGraphRef,
    EvaluatorId,
    EventId,
    EventRef,
    ExposureRef,
    FamilyDigest,
    ForecastRef,
    GateRecordRef,
    GrowthFamilyId,
    InputManifestDigest,
    InterpreterDigest,
    InterventionId,
    JustificationId,
    KeyId,
    LossRef,
    LotId,
    MarketEventRef,
    MetricsRef,
    ModellingDecisionRef,
    MonitorRef,
    NdaId,
    ObligationId,
    ObligationRef,
    ObsModelRef,
    ParamVecRef,
    PolicyRef,
    PrincipalId,
    PriorSetRef,
    RatePathId,
    ProductEnvelopeRef,
    ProjectionPolicyId,
    ProvenanceRef,
    QuoteBookId,
    RampRef,
    ReceiptRef,
    RecourseRef,
    RefusalRef,
    RegimeColumnRef,
    RegimeContrastRef,
    RegimeId,
    RegimePathId,
    RequirementId,
    RequirementRef,
    RightsBundleRef,
    RowRef,
    ScenarioDrawId,
    ScenarioFamilyRef,
    ScenarioIndexRef,
    ScenarioPathRef,
    SeedPlanId,
    SemanticsDigest,
    SlateDigest,
    SnapshotDigest,
    SourceRef,
    SpecId,
    StandSliceRef,
    SubjectRef,
    SupportRef,
    SurfaceRef,
    TallyRef,
    TaskContractDigest,
    TornadoRef,
    UnitColumnRef,
    UntrustedRef,
    UuTermRef,
    ValueChangeRef,
    VintageSplitId,
    WcModelRef,
    WeightsDigest,
    WitnessDigest,
    WorldId,
    ClaimId,
    ForecastId,
    SnapshotId,
    StudyId,
    QuestionId,
    RealizationSpaceId,
    CaseId,
    SpecHash,
    PolicyDigest,
    EvidenceCutId,
    RealizationSetId,
    BranchRef,
    DrawKey,
    HumanActId,
    LandbaseId,
    PlanDigest,
    MandateId,
    OccurrenceId,
    CampaignId,
);

impl Canonical for BranchSpec {
    fn to_value(&self) -> Value {
        obj([
            ("at", self.at.to_value()),
            ("draw", self.draw.to_value()),
            ("intervention", self.intervention.to_value()),
            ("world", self.world.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, Error> {
        require_fields(value, &["at", "draw", "intervention", "world"])?;
        Ok(Self {
            world: WorldId::from_value(value.get("world").expect("validated field set"))?,
            at: crate::time::ForestTime::from_value(
                value.get("at").expect("validated field set"),
            )?,
            intervention: InterventionId::from_value(
                value.get("intervention").expect("validated field set"),
            )?,
            draw: DrawKey::from_value(value.get("draw").expect("validated field set"))?,
        })
    }
}

macro_rules! string_newtypes {
    ($($name:ident),+ $(,)?) => {
        $(
            impl Canonical for $name {
                fn to_value(&self) -> Value {
                    Value::str(self.as_str())
                }

                fn from_value(value: &Value) -> Result<Self, Error> {
                    Self::new(wire_text(value, stringify!($name))?)
                        .map_err(|_| invalid(stringify!($name)))
                }
            }
        )+

        #[cfg(test)]
        #[test]
        fn every_string_newtype_checks_its_constructor() {
            use super::{from_bytes, to_bytes};
            $(
                let value = $name::new("forest-key-7").unwrap();
                assert_eq!(
                    to_bytes(&value).unwrap(), b"\"forest-key-7\"", stringify!($name)
                );
                assert_eq!(from_bytes::<$name>(b"\"forest-key-7\"").unwrap(), value);
                assert_eq!(
                    from_bytes::<$name>(b"\"\"").unwrap_err().code(), 218,
                    stringify!($name)
                );
                // Public tuple fields must not bypass admission at the byte boundary.
                assert_eq!(
                    to_bytes(&$name(String::new())).unwrap_err().code(), 218,
                    stringify!($name)
                );
            )+
        }
    };
}

string_newtypes!(
    AccountId,
    ActionClassId,
    AgentId,
    AnalysisRegionId,
    AssetRef,
    BaselineId,
    BasketId,
    BlockId,
    BoundaryId,
    CardId,
    ClusterId,
    CodeClassId,
    CodeId,
    ColumnRef,
    ConditionId,
    ContractId,
    CoverClassId,
    EdgeId,
    EnergyRef,
    EntityId,
    EstimatorId,
    EvalId,
    ExternalOpeningId,
    FilerId,
    FormatId,
    FundId,
    GateRef,
    GradeId,
    GridId,
    HumanId,
    InstitutionId,
    JobId,
    KernelId,
    KernelRef,
    KillSwitchRef,
    LaneId,
    LoadId,
    MemberId,
    MarketNodeId,
    MeasurementId,
    MethodEditionId,
    MetricRef,
    MixRuleId,
    ModelId,
    NationId,
    NodeId,
    NodeRef,
    OutletRef,
    OwnershipId,
    ParcelId,
    PartyId,
    PermitId,
    PersonId,
    PlanLineId,
    PlotId,
    ProjectId,
    QtpId,
    QuantityId,
    RecipientRef,
    RefClassRef,
    RegionId,
    RegionRef,
    RegistryRef,
    ReleaseId,
    ResolverId,
    RoleId,
    RoundingSiteId,
    ScheduleId,
    SchemaId,
    SectionId,
    SeriesId,
    ServiceId,
    SessionId,
    SignatureActId,
    SmzId,
    SoilComponentId,
    SpeciesId,
    StageId,
    StandId,
    StateId,
    StreamId,
    SurveyId,
    TaxRuleId,
    TenantId,
    TerrainClassId,
    TractId,
    TrancheId,
    TransferId,
    TypedId,
    VerbId,
    WallId,
    RuleId,
    PortfolioId,
    SaleId,
    RefClassId,
    SourceId,
    ContractorId,
    ReservationId,
    ScaleTicketRef,
    GateId,
    KillId,
    BeadId,
    HostId,
    SectionRef,
);

macro_rules! uint_newtypes {
    ($($name:ident),+ $(,)?) => {
        $(
            impl Canonical for $name {
                fn to_value(&self) -> Value {
                    self.0.to_value()
                }

                fn from_value(value: &Value) -> Result<Self, Error> {
                    u32::from_value(value).map(Self)
                }
            }
        )+
    };
}

uint_newtypes!(RealizationIdx, UnitId);

impl Canonical for Fips {
    fn to_value(&self) -> Value {
        Value::str(self.as_str())
    }

    fn from_value(value: &Value) -> Result<Self, Error> {
        Self::new(wire_text(value, "Fips")?).map_err(|_| invalid("Fips"))
    }
}

impl Canonical for Url {
    fn to_value(&self) -> Value {
        Value::str(self.as_str())
    }

    fn from_value(value: &Value) -> Result<Self, Error> {
        Self::parse(wire_text(value, "Url")?).map_err(|_| invalid("Url"))
    }
}

impl Canonical for LedgerCell {
    fn to_value(&self) -> Value {
        self.get().to_value()
    }

    fn from_value(value: &Value) -> Result<Self, Error> {
        Self::new(u16::from_value(value)?).map_err(|_| invalid("LedgerCell"))
    }
}

impl Canonical for TileId {
    fn to_value(&self) -> Value {
        obj([("x", self.x.to_value()), ("y", self.y.to_value())])
    }

    fn from_value(value: &Value) -> Result<Self, Error> {
        require_fields(value, &["x", "y"])?;
        Ok(Self {
            x: i32::from_value(value.get("x").expect("validated field set"))?,
            y: i32::from_value(value.get("y").expect("validated field set"))?,
        })
    }
}

impl Canonical for CellId {
    fn to_value(&self) -> Value {
        obj([
            ("col", self.col.to_value()),
            ("row", self.row.to_value()),
            ("tile", self.tile.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, Error> {
        require_fields(value, &["col", "row", "tile"])?;
        Ok(Self {
            tile: TileId::from_value(value.get("tile").expect("validated field set"))?,
            row: u16::from_value(value.get("row").expect("validated field set"))?,
            col: u16::from_value(value.get("col").expect("validated field set"))?,
        })
    }
}

impl super::Canonical for crate::ids::ClaimRef {
    fn to_value(&self) -> super::Value {
        super::obj([
            ("id", self.id.to_value()),
            ("assessment", self.assessment.to_value()),
        ])
    }
    fn from_value(value: &super::Value) -> Result<Self, super::Error> {
        super::require_fields(value, &["id", "assessment"])?;
        Ok(Self {
            id: crate::ids::ClaimId::from_value(value.get("id").expect("checked fields"))?,
            assessment: Option::<crate::ids::Digest32>::from_value(
                value.get("assessment").expect("checked fields"),
            )?,
        })
    }
}

impl super::Canonical for crate::ids::EvidenceRef {
    fn to_value(&self) -> super::Value {
        super::obj([("digest", self.digest.to_value())])
    }
    fn from_value(value: &super::Value) -> Result<Self, super::Error> {
        super::require_fields(value, &["digest"])?;
        Ok(Self {
            digest: crate::ids::Digest32::from_value(value.get("digest").expect("checked fields"))?,
        })
    }
}

impl super::Canonical for crate::ids::FootprintGranularity {
    fn to_value(&self) -> super::Value {
        match self {
            Self::ExactFaces { faces } => {
                super::variant("ExactFaces", super::obj([("faces", faces.to_value())]))
            }
            Self::ConservativeEnvelope {
                faces,
                area_slack_cm2,
            } => super::variant(
                "ConservativeEnvelope",
                super::obj([
                    ("area_slack_cm2", area_slack_cm2.to_value()),
                    ("faces", faces.to_value()),
                ]),
            ),
        }
    }

    fn from_value(value: &super::Value) -> Result<Self, super::Error> {
        let fields = value
            .as_object()
            .filter(|f| f.len() == 1)
            .ok_or_else(|| super::Error::new(0, "FootprintGranularity must be a one-key variant object"))?;
        let (tag, payload) = &fields[0];
        match tag.as_str() {
            "ExactFaces" => {
                super::require_fields(payload, &["faces"])?;
                Ok(Self::ExactFaces {
                    faces: crate::ids::Digest32::from_value(
                        payload.get("faces").expect("checked fields"),
                    )?,
                })
            }
            "ConservativeEnvelope" => {
                super::require_fields(payload, &["area_slack_cm2", "faces"])?;
                Ok(Self::ConservativeEnvelope {
                    faces: crate::ids::Digest32::from_value(
                        payload.get("faces").expect("checked fields"),
                    )?,
                    area_slack_cm2: u64::from_value(
                        payload.get("area_slack_cm2").expect("checked fields"),
                    )?,
                })
            }
            _ => Err(super::Error::new(0, "unknown FootprintGranularity variant")),
        }
    }
}

impl super::Canonical for crate::ids::FootprintRef {
    fn to_value(&self) -> super::Value {
        super::obj([
            ("atoms", self.atoms.to_value()),
            ("granularity", self.granularity.to_value()),
            ("landbase", self.landbase.to_value()),
        ])
    }

    fn from_value(value: &super::Value) -> Result<Self, super::Error> {
        super::require_fields(value, &["atoms", "granularity", "landbase"])?;
        Ok(Self {
            landbase: crate::ids::LandbaseId::from_value(
                value.get("landbase").expect("checked fields"),
            )?,
            atoms: crate::ids::Digest32::from_value(value.get("atoms").expect("checked fields"))?,
            granularity: crate::ids::FootprintGranularity::from_value(
                value.get("granularity").expect("checked fields"),
            )?,
        })
    }
}

impl Canonical for Milestone {
    fn to_value(&self) -> Value {
        Value::str(self.as_str())
    }

    fn from_value(value: &Value) -> Result<Self, Error> {
        wire_text(value, "Milestone")?
            .parse()
            .map_err(|_| invalid("Milestone"))
    }
}

impl Canonical for OracleId {
    fn to_value(&self) -> Value {
        match self {
            Self::Tool { row } => super::variant("Tool", obj([("row", row.to_value())])),
            Self::Published { source } => {
                super::variant("Published", obj([("source", source.to_value())]))
            }
        }
    }

    fn from_value(value: &Value) -> Result<Self, Error> {
        let fields = value
            .as_object()
            .filter(|f| f.len() == 1)
            .ok_or_else(|| Error::new(0, "OracleId must be a one-key variant object"))?;
        let (tag, payload) = &fields[0];
        match tag.as_str() {
            "Tool" => {
                require_fields(payload, &["row"])?;
                let row = String::from_value(payload.get("row").expect("validated"))?;
                if !valid_key(&row) {
                    return Err(invalid("OracleId::Tool.row"));
                }
                Ok(Self::Tool { row })
            }
            "Published" => {
                require_fields(payload, &["source"])?;
                let source = SourceId::from_value(payload.get("source").expect("validated"))?;
                Ok(Self::Published { source })
            }
            _ => Err(Error::new(0, "unknown OracleId variant")),
        }
    }
}

impl crate::ids::PrincipalId {
    /// §12.4 / B3D-WP-01a-18: BLAKE3 `derive_key("PrincipalId")` over the P-8 canonical Principal bytes.
    pub fn of(principal: &crate::ids::Principal) -> Result<Self, super::Error> {
        let bytes = super::to_bytes(principal)?;
        Ok(Self(crate::ids::Digest32::derive("PrincipalId", &bytes)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::canonical::{encode, from_bytes, to_bytes};
    use std::collections::BTreeSet;

    fn rejects<T: Canonical>(value: Value) {
        let bytes = encode(&value).unwrap();
        let error = from_bytes::<T>(&bytes)
            .err()
            .expect("invalid identifier accepted");
        assert_eq!(error.code(), 218);
        assert_eq!(error.exit_code(), 8);
    }

    #[test]
    fn digest_and_external_checksum_are_full_lowercase_hex() {
        let raw = std::array::from_fn(|i| i as u8);
        let expected = b"\"000102030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f\"";
        assert_eq!(to_bytes(&Digest32(raw)).unwrap(), expected);
        assert_eq!(to_bytes(&Sha256(raw)).unwrap(), expected);
        assert_eq!(from_bytes::<Digest32>(expected).unwrap().0, raw);
        assert_eq!(from_bytes::<Sha256>(expected).unwrap().0, raw);
        // GateRecordId is the specified Digest32 alias, so it has this same codec.
        assert_eq!(from_bytes::<GateRecordId>(expected).unwrap().0, raw);

        for text in [
            "",
            "ab",
            &"ab".repeat(6),
            &"ab".repeat(31),
            &"ab".repeat(33),
            &"AB".repeat(32),
            &format!("C-{}", "ab".repeat(32)),
            &format!("0x{}", "ab".repeat(32)),
            &format!(" {}", "ab".repeat(32)),
            &format!("{} ", "ab".repeat(32)),
            &format!("{}g0", "ab".repeat(31)),
        ] {
            rejects::<Digest32>(Value::str(text));
            rejects::<Sha256>(Value::str(text));
            rejects::<ClaimId>(Value::str(text));
        }
        for value in [
            Value::Null,
            Value::Int(0),
            Value::Array(vec![Value::Int(0); 32]),
        ] {
            rejects::<Digest32>(value.clone());
            rejects::<Sha256>(value);
        }
    }

    #[test]
    fn keys_preserve_utf8_and_internal_space_without_cli_adornment() {
        let key = JobId::new("Åland 🌲/2026 part 2").unwrap();
        let bytes = "\"Åland 🌲/2026 part 2\"".as_bytes();
        assert_eq!(to_bytes(&key).unwrap(), bytes);
        assert_eq!(from_bytes::<JobId>(bytes).unwrap(), key);
        assert_eq!(
            to_bytes(&TypedId::new("JOB-job 7").unwrap()).unwrap(),
            b"\"JOB-job 7\""
        );
        let composed = ModelId::new("é").unwrap();
        let decomposed = ModelId::new("e\u{301}").unwrap();
        assert_ne!(to_bytes(&composed).unwrap(), to_bytes(&decomposed).unwrap());
        for bad in [
            "",
            " leading",
            "trailing ",
            "line\nbreak",
            "tab\tinside",
            "nul\0",
            "\u{7f}",
        ] {
            rejects::<JobId>(Value::str(bad));
            assert_eq!(to_bytes(&JobId(bad.into())).unwrap_err().code(), 218);
        }
        rejects::<JobId>(Value::Int(7));
        rejects::<JobId>(Value::Null);
    }

    #[test]
    fn slug_ids_use_their_stricter_grammar() {
        for good in ["syn-a", "forest-7", "0", "a1-b2"] {
            let bytes = encode(&Value::str(good)).unwrap();
            assert_eq!(from_bytes::<TenantId>(&bytes).unwrap().as_str(), good);
            assert_eq!(from_bytes::<KernelId>(&bytes).unwrap().as_str(), good);
            assert_eq!(from_bytes::<MemberId>(&bytes).unwrap().as_str(), good);
        }
        for bad in ["Forest", "two words", "a--b", "-a", "a-", "a_b", "é"] {
            rejects::<TenantId>(Value::str(bad));
            rejects::<KernelId>(Value::str(bad));
            rejects::<MemberId>(Value::str(bad));
            assert_eq!(to_bytes(&TenantId(bad.into())).unwrap_err().code(), 218);
            assert_eq!(to_bytes(&KernelId(bad.into())).unwrap_err().code(), 218);
            assert_eq!(to_bytes(&MemberId(bad.into())).unwrap_err().code(), 218);
        }
    }

    #[test]
    fn nested_public_tuple_bypasses_refuse_before_encoding() {
        let vector = vec![JobId::new("valid").unwrap(), JobId(" ".into())];
        assert_eq!(to_bytes(&vector).unwrap_err().code(), 218);
        let optional = Some(TenantId("Invalid Slug".into()));
        assert_eq!(to_bytes(&optional).unwrap_err().code(), 218);
        let nested = vec![None, Some(KernelId("a--b".into()))];
        assert_eq!(to_bytes(&nested).unwrap_err().code(), 218);
        let set = BTreeSet::from([MemberId("Invalid".into())]);
        assert_eq!(to_bytes(&set).unwrap_err().code(), 218);
        assert_eq!(to_bytes(&None::<TenantId>).unwrap(), b"null");
    }

    #[test]
    fn unsigned_ids_are_numbers_with_exact_u32_bounds() {
        for (n, text) in [(0, "0"), (1, "1"), (u32::MAX, "4294967295")] {
            assert_eq!(to_bytes(&RealizationIdx(n)).unwrap(), text.as_bytes());
            assert_eq!(from_bytes::<RealizationIdx>(text.as_bytes()).unwrap().0, n);
            assert_eq!(to_bytes(&UnitId(n)).unwrap(), text.as_bytes());
            assert_eq!(from_bytes::<UnitId>(text.as_bytes()).unwrap().0, n);
        }
        for text in ["-1", "4294967296", "1.0", "01", "\"1\"", "true", "null"] {
            assert_eq!(
                from_bytes::<RealizationIdx>(text.as_bytes())
                    .unwrap_err()
                    .code(),
                218
            );
            assert_eq!(
                from_bytes::<UnitId>(text.as_bytes()).unwrap_err().code(),
                218
            );
        }
        assert!(RealizationIdx::from_value(&Value::Float(1.0)).is_err());
    }

    #[test]
    fn fips_keeps_five_ascii_digits_and_leading_zeroes() {
        for text in ["00000", "01001", "48001", "99999"] {
            let expected = encode(&Value::str(text)).unwrap();
            let value = Fips::new(text).unwrap();
            assert_eq!(to_bytes(&value).unwrap(), expected);
            assert_eq!(from_bytes::<Fips>(&expected).unwrap(), value);
        }
        for text in ["0101", "001001", "01a01", " 01001", "01001 ", "０１００１"] {
            rejects::<Fips>(Value::str(text));
        }
        rejects::<Fips>(Value::Int(1001));
        rejects::<Fips>(Value::Array(vec![Value::Int(48); 5]));
    }

    #[test]
    fn urls_keep_exact_uri_bytes_and_validate_syntax() {
        for text in ["HtTpS://EXAMPLE.test/a%2fb?q=é", "urn:forest:one", "x:a"] {
            let value = Url::parse(text).unwrap();
            let expected = encode(&Value::str(text)).unwrap();
            assert_eq!(to_bytes(&value).unwrap(), expected);
            assert_eq!(from_bytes::<Url>(&expected).unwrap().as_str(), text);
        }
        for text in [
            "relative/path",
            "scheme:",
            "1bad:x",
            "https://a b",
            "x:%",
            "x:%0",
            "x:%gg",
            "x:\n",
        ] {
            rejects::<Url>(Value::str(text));
        }
        rejects::<Url>(Value::Null);
    }

    #[test]
    fn ledger_cell_decode_checks_the_registered_numeric_range() {
        for n in 1..=8 {
            let value = LedgerCell::new(n).unwrap();
            let bytes = n.to_string().into_bytes();
            assert_eq!(to_bytes(&value).unwrap(), bytes);
            assert_eq!(from_bytes::<LedgerCell>(&bytes).unwrap(), value);
        }
        for text in ["0", "9", "65535", "65536", "-1", "\"1\"", "1.0", "null"] {
            assert_eq!(
                from_bytes::<LedgerCell>(text.as_bytes())
                    .unwrap_err()
                    .code(),
                218
            );
        }
    }
}

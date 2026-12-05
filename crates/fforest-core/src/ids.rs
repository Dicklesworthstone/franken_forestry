//! S0 identifiers and exact replay anchors (BD-030, plan sections 8.4 and 12.4).
//!
//! An external SHA-256 is deliberately not convertible into a BLAKE3 address.
//! Digest wrappers are distinct Rust types even when their byte layout agrees.
//! CLI prefixes may abbreviate a digest; persisted digests always use all 64
//! lowercase hexadecimal digits.
//!
//! ```compile_fail
//! use fforest_core::ids::{ClaimId, ForecastId, Digest32};
//! fn read_claim(_: ClaimId) {}
//! read_claim(ForecastId(Digest32([0; 32])));
//! ```
//!
//! ```compile_fail
//! use fforest_core::ids::{Digest32, Sha256};
//! let internal: Digest32 = Sha256([0; 32]).into();
//! ```

use crate::refusal::RefusalCode;
pub use crate::snapshot::{DocRef, Snapshot};
use std::collections::BTreeSet;
use std::fmt;
use std::str::FromStr;

/// A domain-separated internal BLAKE3 content address.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct Digest32(pub [u8; 32]);

/// An external-file checksum. It is never an internal content address.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct Sha256(pub [u8; 32]);

macro_rules! hex_digest {
    ($name:ident) => {
        impl $name {
            pub fn to_hex(self) -> String {
                encode_hex(&self.0)
            }
            pub fn from_hex_full(s: &str) -> Result<Self, IdError> {
                decode_hex(s).map(Self)
            }
        }
        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(&self.to_hex())
            }
        }
        impl FromStr for $name {
            type Err = IdError;
            fn from_str(s: &str) -> Result<Self, Self::Err> {
                Self::from_hex_full(s)
            }
        }
    };
}
hex_digest!(Digest32);
hex_digest!(Sha256);

impl Digest32 {
    /// BLAKE3 derive-key mode, not a plain hash with a prepended label.
    pub fn derive(context: &'static str, bytes: &[u8]) -> Self {
        Self(crate::lift::hash::hash_domain(context, bytes).0)
    }
}

fn encode_hex(bytes: &[u8; 32]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(64);
    for &byte in bytes {
        out.push(HEX[usize::from(byte >> 4)] as char);
        out.push(HEX[usize::from(byte & 15)] as char);
    }
    out
}

fn is_hex(s: &str) -> bool {
    s.bytes()
        .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

fn decode_hex(s: &str) -> Result<[u8; 32], IdError> {
    if s.len() != 64 || !is_hex(s) {
        return Err(bad("digest"));
    }
    fn nibble(b: u8) -> u8 {
        if b <= b'9' { b - b'0' } else { b - b'a' + 10 }
    }
    let mut out = [0; 32];
    for (i, pair) in s.as_bytes().as_chunks::<2>().0.iter().enumerate() {
        out[i] = nibble(pair[0]) * 16 + nibble(pair[1]);
    }
    Ok(out)
}

macro_rules! digest_ids {
    ($($name:ident),+ $(,)?) => {$(
        #[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
        pub struct $name(pub Digest32);
    )+};
}
digest_ids!(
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
    CampaignId
);

macro_rules! string_ids {
    ($($name:ident),+ $(,)?) => {$(
        #[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
        pub struct $name(pub String);
        impl $name {
            pub fn new(value: impl Into<String>) -> Result<Self, IdError> {
                let value = value.into();
                let valid = match stringify!($name) {
                    "TenantId" | "KernelId" | "MemberId" => valid_slug(&value),
                    _ => valid_key(&value),
                };
                if valid { Ok(Self(value)) } else { Err(bad(stringify!($name))) }
            }
            pub fn as_str(&self) -> &str { &self.0 }
        }
    )+};
}
string_ids!(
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
    SectionRef
);

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct RealizationIdx(pub u32);
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct UnitId(pub u32);
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct TileId {
    pub y: i32,
    pub x: i32,
}
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct CellId {
    pub tile: TileId,
    pub row: u16,
    pub col: u16,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ClaimRef {
    pub id: ClaimId,
    pub assessment: Option<Digest32>,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct EvidenceRef {
    pub digest: Digest32,
}
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct SemVer {
    pub major: u16,
    pub minor: u16,
    pub patch: u16,
}
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum Milestone {
    M0,
    M1,
    M2,
    M3,
    M4,
}
impl Milestone {
    pub const ALL: &'static [Self] = &[Self::M0, Self::M1, Self::M2, Self::M3, Self::M4];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::M0 => "M0",
            Self::M1 => "M1",
            Self::M2 => "M2",
            Self::M3 => "M3",
            Self::M4 => "M4",
        }
    }
}
impl fmt::Display for Milestone {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}
impl FromStr for Milestone {
    type Err = IdError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "M0" => Ok(Self::M0),
            "M1" => Ok(Self::M1),
            "M2" => Ok(Self::M2),
            "M3" => Ok(Self::M3),
            "M4" => Ok(Self::M4),
            _ => Err(bad("Milestone")),
        }
    }
}
pub type GateRecordId = Digest32;

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Principal {
    Model {
        id: ModelId,
        version: SemVer,
    },
    Agent {
        program: String,
        model: String,
        version: String,
        session: SessionId,
    },
    Human {
        person: PersonId,
        role: RoleId,
    },
    Reference {
        institution: InstitutionId,
        series: SeriesId,
    },
    Baseline {
        id: BaselineId,
    },
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum OracleId {
    Tool { row: String },
    Published { source: SourceId },
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FootprintGranularity {
    ExactFaces {
        faces: Digest32,
    },
    ConservativeEnvelope {
        faces: Digest32,
        area_slack_cm2: u64,
    },
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct FootprintRef {
    pub landbase: LandbaseId,
    pub atoms: Digest32,
    pub granularity: FootprintGranularity,
}

/// ASCII state and county digits; leading zeroes are significant.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct Fips([u8; 5]);
impl Fips {
    pub fn new(s: &str) -> Result<Self, IdError> {
        if s.len() != 5 || !s.bytes().all(|b| b.is_ascii_digit()) {
            return Err(bad("Fips"));
        }
        Ok(Self(s.as_bytes().try_into().expect("checked length")))
    }
    pub fn as_str(&self) -> &str {
        std::str::from_utf8(&self.0).expect("Fips constructor accepts only ASCII")
    }
}

/// A scheme-qualified locator using the plan's minimal URI grammar.
/// Checks the scheme, nonempty body, controls, whitespace and percent escapes;
/// it neither validates a host nor retrieves the referenced resource.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct Url(String);
impl Url {
    pub fn parse(s: &str) -> Result<Self, IdError> {
        let (scheme, body) = s.split_once(':').ok_or_else(|| bad("Url"))?;
        if body.is_empty()
            || !scheme
                .as_bytes()
                .first()
                .is_some_and(u8::is_ascii_alphabetic)
            || !scheme
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"+-.".contains(&b))
            || s.chars().any(|c| c.is_control() || c.is_whitespace())
        {
            return Err(bad("Url"));
        }
        let bytes = s.as_bytes();
        for (i, b) in bytes.iter().enumerate() {
            if *b == b'%'
                && (i + 2 >= bytes.len()
                    || !bytes[i + 1].is_ascii_hexdigit()
                    || !bytes[i + 2].is_ascii_hexdigit())
            {
                return Err(bad("Url"));
            }
        }
        Ok(Self(s.to_owned()))
    }
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum IdError {
    WrongKind { expected: String, got: String },
    BadGrammar { kind: String },
    UnknownPrefix,
    Ambiguous { matches: usize },
    TooShort { digits: usize },
    NotFound,
}
fn bad(kind: &str) -> IdError {
    IdError::BadGrammar { kind: kind.into() }
}
impl IdError {
    pub const fn code(&self) -> RefusalCode {
        RefusalCode(110)
    }
}
impl fmt::Display for IdError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} UsageError: {self:?}", self.code())
    }
}
impl std::error::Error for IdError {}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum IdStorage {
    Digest,
    Utf8,
    U32,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum IdGrammar {
    Hex,
    Key,
    Slug,
    Uint,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct IdRow {
    pub type_name: String,
    pub storage: IdStorage,
    pub grammar: IdGrammar,
    pub prefix: Option<String>,
    pub explain: Option<VerbId>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct IdRegistryError {
    pub message: String,
}
impl IdRegistryError {
    pub const fn code(&self) -> RefusalCode {
        RefusalCode(218)
    }
}
impl fmt::Display for IdRegistryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} invalid identifier registry: {}",
            self.code(),
            self.message
        )
    }
}
impl std::error::Error for IdRegistryError {}

fn registry_error(message: impl Into<String>) -> IdRegistryError {
    IdRegistryError {
        message: message.into(),
    }
}

/// Parse the FMT-IDS-1 registry through the shared closed TOML subset.
/// Absent optional properties mean None; TOML has no null token.
pub fn load_id_rows(toml: &str) -> Result<Vec<IdRow>, IdRegistryError> {
    use crate::registry::{Table, Value};
    fn str_field<'a>(table: &'a Table, key: &str) -> Result<&'a str, IdRegistryError> {
        match table.get(key) {
            Some(Value::Str(s)) if !s.is_empty() => Ok(s),
            _ => Err(registry_error(format!("missing or invalid {key}"))),
        }
    }
    fn optional(table: &Table, key: &str) -> Result<Option<String>, IdRegistryError> {
        if table.get(key).is_none() {
            return Ok(None);
        }
        str_field(table, key).map(|s| Some(s.to_owned()))
    }
    let doc = crate::registry::parse("registries/ids.toml", toml.as_bytes())
        .map_err(|e| registry_error(e.to_string()))?;
    if doc.root.entries.iter().any(|(k, _)| k != "id") {
        return Err(registry_error("unknown root property"));
    }
    let Some(Value::Array(raw)) = doc.root.get("id") else {
        return Err(registry_error("expected [[id]] rows"));
    };
    let mut rows = Vec::with_capacity(raw.len());
    let mut types = BTreeSet::new();
    let mut prefixes = BTreeSet::new();
    for value in raw {
        let Value::Table(table) = value else {
            return Err(registry_error("id must be a table"));
        };
        if table.entries.iter().any(|(k, _)| {
            !["type_name", "storage", "grammar", "prefix", "explain"].contains(&k.as_str())
        }) {
            return Err(registry_error("unknown id property"));
        }
        let type_name = str_field(table, "type_name")?.to_owned();
        if !valid_key(&type_name) || !types.insert(type_name.clone()) {
            return Err(registry_error(format!(
                "invalid or duplicate type_name {type_name}"
            )));
        }
        let storage = match str_field(table, "storage")? {
            "digest" => IdStorage::Digest,
            "string" => IdStorage::Utf8,
            "u32" => IdStorage::U32,
            s => return Err(registry_error(format!("unknown storage {s}"))),
        };
        let grammar = match str_field(table, "grammar")? {
            "hex" => IdGrammar::Hex,
            "key" => IdGrammar::Key,
            "slug" => IdGrammar::Slug,
            "uint" => IdGrammar::Uint,
            s => return Err(registry_error(format!("unknown grammar {s}"))),
        };
        if !matches!(
            (storage, grammar),
            (IdStorage::Digest, IdGrammar::Hex)
                | (IdStorage::U32, IdGrammar::Uint)
                | (IdStorage::Utf8, IdGrammar::Key | IdGrammar::Slug)
        ) {
            return Err(registry_error(format!(
                "storage/grammar mismatch for {type_name}"
            )));
        }
        let prefix = optional(table, "prefix")?;
        let explain = optional(table, "explain")?.map(VerbId);
        if explain.as_ref().is_some_and(|s| !valid_key(&s.0))
            || (explain.is_some() && prefix.is_none())
        {
            return Err(registry_error(
                "explain must be nonempty and requires a prefix",
            ));
        }
        if let Some(p) = &prefix
            && (!p
                .bytes()
                .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit())
                || !prefixes.insert(p.clone()))
        {
            return Err(registry_error(format!("invalid or duplicate prefix {p}")));
        }
        rows.push(IdRow {
            type_name,
            storage,
            grammar,
            prefix,
            explain,
        });
    }
    Ok(rows)
}

pub fn valid_key(s: &str) -> bool {
    !s.is_empty() && s.trim() == s && !s.chars().any(char::is_control)
}
pub fn valid_slug(s: &str) -> bool {
    !s.is_empty()
        && s.split('-').all(|part| {
            !part.is_empty()
                && part
                    .bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
        })
}
pub fn parse_uint(s: &str) -> Result<u32, IdError> {
    if s.is_empty() || !s.bytes().all(|b| b.is_ascii_digit()) || (s.len() > 1 && s.starts_with('0'))
    {
        return Err(bad("uint"));
    }
    s.parse().map_err(|_| bad("uint"))
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ParsedId {
    pub prefix: String,
    pub type_name: String,
    pub storage: IdStorage,
    pub body: String,
}

/// Parse a CLI identifier, using the plan's PREFIX-body spelling.
pub fn parse_typed(s: &str, rows: &[IdRow]) -> Result<ParsedId, IdError> {
    let (prefix, body) = s.split_once('-').ok_or(IdError::UnknownPrefix)?;
    let mut matching = rows
        .iter()
        .filter(|row| row.prefix.as_deref() == Some(prefix));
    let row = matching.next().ok_or(IdError::UnknownPrefix)?;
    if matching.next().is_some() {
        return Err(bad("duplicate prefix"));
    }
    match row.grammar {
        IdGrammar::Hex => {
            if !is_hex(body) || body.len() > 64 {
                return Err(bad("digest"));
            }
            if body.len() < 12 {
                return Err(IdError::TooShort { digits: body.len() });
            }
        }
        IdGrammar::Key if !valid_key(body) => return Err(bad(&row.type_name)),
        IdGrammar::Slug if !valid_slug(body) => return Err(bad(&row.type_name)),
        IdGrammar::Uint => {
            parse_uint(body)?;
        }
        _ => (),
    }
    Ok(ParsedId {
        prefix: prefix.to_owned(),
        type_name: row.type_name.clone(),
        storage: row.storage,
        body: body.to_owned(),
    })
}

pub fn expect_kind(parsed: &ParsedId, wanted: &str) -> Result<(), IdError> {
    if parsed.type_name == wanted {
        Ok(())
    } else {
        Err(IdError::WrongKind {
            expected: wanted.into(),
            got: parsed.type_name.clone(),
        })
    }
}

/// Resolve against a set of known, full addresses. Duplicate input entries are
/// one address, not ambiguity. The order of the supplied roster is irrelevant.
pub fn resolve_digest_prefix(hex: &str, known: &[Digest32]) -> Result<Digest32, IdError> {
    if !is_hex(hex) || hex.len() > 64 {
        return Err(bad("digest"));
    }
    if hex.len() < 12 {
        return Err(IdError::TooShort { digits: hex.len() });
    }
    let found: BTreeSet<_> = known
        .iter()
        .copied()
        .filter(|id| id.to_hex().starts_with(hex))
        .collect();
    match found.len() {
        0 => Err(IdError::NotFound),
        1 => Ok(*found.first().expect("one element")),
        matches => Err(IdError::Ambiguous { matches }),
    }
}

/// Ledger cells are a closed set. Landbase CellId is a separate type.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct LedgerCell(u16);
impl LedgerCell {
    pub fn new(n: u16) -> Result<Self, IdError> {
        if (1..=8).contains(&n) {
            Ok(Self(n))
        } else {
            Err(bad("LedgerCell"))
        }
    }
    pub const fn get(self) -> u16 {
        self.0
    }
}
impl FromStr for LedgerCell {
    type Err = IdError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let n = parse_uint(s)?;
        u16::try_from(n)
            .map_err(|_| bad("LedgerCell"))
            .and_then(Self::new)
    }
}
pub const CELL_EVID: LedgerCell = LedgerCell(1);
pub const CELL_CLAIM: LedgerCell = LedgerCell(2);
pub const CELL_FCST: LedgerCell = LedgerCell(3);
pub const CELL_PLAN: LedgerCell = LedgerCell(4);
pub const CELL_EFFECT: LedgerCell = LedgerCell(5);
pub const CELL_QUAR: LedgerCell = LedgerCell(6);
pub const CELL_GYM: LedgerCell = LedgerCell(7);
pub const CELL_OBL: LedgerCell = LedgerCell(8);

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum AnchorError {
    Duplicate { cell: u16 },
    OutOfOrder { at_row: usize },
    ReservedCell0,
    UnlistedCell { n: u16 },
    Short { need: usize, have: usize },
    Trailing { extra: usize },
    CountMismatch,
}
impl AnchorError {
    pub const fn code(&self) -> RefusalCode {
        RefusalCode(218)
    }
}
impl fmt::Display for AnchorError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} DigestMismatch: anchor {self:?}", self.code())
    }
}
impl std::error::Error for AnchorError {}

/// FMT-ANCHOR-1: u32 little-endian row count, then 42 bytes per row.
/// Construction rejects reordering instead of silently canonicalizing it.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Anchor(Vec<(LedgerCell, u64, Digest32)>);
impl Anchor {
    pub fn new(rows: Vec<(LedgerCell, u64, Digest32)>) -> Result<Self, AnchorError> {
        let mut seen = BTreeSet::new();
        for (at_row, &(cell, _, _)) in rows.iter().enumerate() {
            if cell.get() == 0 {
                return Err(AnchorError::ReservedCell0);
            }
            if !(1..=8).contains(&cell.get()) {
                return Err(AnchorError::UnlistedCell { n: cell.get() });
            }
            if !seen.insert(cell) {
                return Err(AnchorError::Duplicate { cell: cell.get() });
            }
            if at_row > 0 && rows[at_row - 1].0 > cell {
                return Err(AnchorError::OutOfOrder { at_row });
            }
        }
        Ok(Self(rows))
    }
    pub fn rows(&self) -> &[(LedgerCell, u64, Digest32)] {
        &self.0
    }
    pub fn seq_of(&self, cell: LedgerCell) -> Option<(u64, Digest32)> {
        self.0
            .binary_search_by_key(&cell, |row| row.0)
            .ok()
            .map(|i| (self.0[i].1, self.0[i].2))
    }
    pub fn encode(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(4 + 42 * self.0.len());
        out.extend_from_slice(&(self.0.len() as u32).to_le_bytes());
        for (cell, seq, digest) in &self.0 {
            out.extend_from_slice(&cell.get().to_le_bytes());
            out.extend_from_slice(&seq.to_le_bytes());
            out.extend_from_slice(&digest.0);
        }
        out
    }
    pub fn decode(bytes: &[u8]) -> Result<Self, AnchorError> {
        if bytes.len() < 4 {
            return Err(AnchorError::Short {
                need: 4,
                have: bytes.len(),
            });
        }
        let count = u32::from_le_bytes(bytes[..4].try_into().expect("four bytes")) as usize;
        // Eight registered cells is also a strict allocation limit.
        if count > 8 {
            return Err(AnchorError::CountMismatch);
        }
        let need = 4 + count * 42;
        if bytes.len() < need {
            return Err(AnchorError::Short {
                need,
                have: bytes.len(),
            });
        }
        if bytes.len() > need {
            return Err(AnchorError::Trailing {
                extra: bytes.len() - need,
            });
        }
        let mut rows = Vec::with_capacity(count);
        for row in bytes[4..].as_chunks::<42>().0 {
            let n = u16::from_le_bytes(row[..2].try_into().expect("two bytes"));
            if n == 0 {
                return Err(AnchorError::ReservedCell0);
            }
            let cell = LedgerCell::new(n).map_err(|_| AnchorError::UnlistedCell { n })?;
            let seq = u64::from_le_bytes(row[2..10].try_into().expect("eight bytes"));
            let digest = Digest32(row[10..].try_into().expect("32 bytes"));
            rows.push((cell, seq, digest));
        }
        Self::new(rows)
    }
    pub fn digest(&self) -> Digest32 {
        Digest32::derive("FMT-ANCHOR-1", &self.encode())
    }
}

/// §22.6 sealed-branch specification (S0 data type; B3D-WP-01a-51).
///
/// The `DrawKey` stays inside the sealer; only [`BranchRef::of`] enters claim
/// bodies.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct BranchSpec {
    pub world: WorldId,
    pub at: crate::time::ForestTime,
    pub intervention: InterventionId,
    pub draw: DrawKey,
}

impl BranchRef {
    /// Content-address a [`BranchSpec`] under BLAKE3 context `"BranchRef"` over
    /// its §10.6 P-8 JSON bytes (B3D-WP-01a-51, BD-046).
    pub fn of(spec: &BranchSpec) -> Self {
        let bytes = crate::canonical::to_bytes(spec).expect("BranchSpec P-8 encoding succeeds");
        Self(Digest32::derive("BranchRef", &bytes))
    }
}

#[path = "ids/context.rs"]
mod context;
pub use context::{AnchorPoint, AnchorRef, ClassCommitment, TruthCommitment, WorldKind};

#[cfg(test)]
#[path = "ids/tests.rs"]
mod tests;

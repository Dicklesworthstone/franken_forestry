//! Pinned HURDAT2 tracks, NOAA Storm Events reports, and separated MVC-1 USDM drought
//! covariate quarantine intake (`ff-wp-11-a07.4`, `ff-wp-11-a07.5`, §§21.4–21.5, 33.8 MVC-1,
//! ADR-RISK-02; upstream interface for `BD-380`).
//!
//! Pure Layer-V quarantine conversion & provenance binding:
//! - Preserves many-to-many links between storm tracks and county-date event reports;
//! - Separates pre-1984 HURDAT2 tracks strictly into a hurricane marginal prior, while
//!   joint 2- or 3-year contiguous blocks span 1984–2025 only;
//! - Never treats a track as a wind footprint (derived swaths carry explicit assumptions);
//! - Never zero-fills missing county-weeks or backcasts USDM before 2000;
//! - Holds USDM with a typed scoped hold when T3 terms or support are absent while
//!   allowing storm-only runs to proceed cleanly;
//! - Deduplicates byte-identical retransmissions under aliases, preserves withdrawn
//!   corrections on earlier as-of cuts, catches re-encoded held-out storms via
//!   pre-split canonical content identities, enforces order invariance, refuses future
//!   releases (`258`), holds changed terms with identical bytes (`268`), refuses synthetic
//!   promotion to real event sets (`259`), and keeps restricted payloads out of logs.

use std::collections::{BTreeMap, BTreeSet};

use fforest_core::{
    canonical::{self, Value},
    ids::{Digest32, Sha256},
    refusal::{self, Refusal},
    sha256::sha256,
};

pub const JOINT_WINDOW_START_YEAR: i32 = 1984;
pub const JOINT_WINDOW_END_YEAR: i32 = 2025;
pub const USDM_START_YEAR: i32 = 2000;
pub const HAZARD_INTAKE_SCHEMA: &str = "FMT-HAZARD-QUAR-1";
pub const PARSER_VERSION: &str = "hazard-intake-v1";
pub const TRANSFORM_VERSION: &str = "hazard-norm-v1";

/// Source family discriminator preventing cross-family consumption (e.g., USDM expert
/// drought classification cannot be consumed as a hurricane observation).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum HazardSourceKind {
    Hurdat2Track,
    NoaaStormEvents,
    UsdmWeeklyDrought,
}

impl HazardSourceKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Hurdat2Track => "hurdat2_track",
            Self::NoaaStormEvents => "noaa_storm_events",
            Self::UsdmWeeklyDrought => "usdm_weekly_drought",
        }
    }
}

/// Licence tier tag mirroring S0/Appendix E tiers.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum HazardLicenceTier {
    T1Public,
    T2Attribution,
    T3Restricted,
}

impl HazardLicenceTier {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::T1Public => "T1",
            Self::T2Attribution => "T2",
            Self::T3Restricted => "T3",
        }
    }
}

/// Complete provenance pin bound to `FMT-DATASRC-1` and `SourcePin.snapshot`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HazardSourcePin {
    pub kind: HazardSourceKind,
    pub provider: String,
    pub source_key: String,
    /// ISO-8601 integer YYYYMMDD release date.
    pub release_ymd: i32,
    /// ISO-8601 integer YYYYMMDD evaluation as-of cut.
    pub as_of_ymd: i32,
    pub retrieval_sha256: Sha256,
    pub edition: String,
    pub terms_sha256: Sha256,
    pub expected_terms_sha256: Sha256,
    pub payload_sha256: Sha256,
    pub cas_root: Digest32,
    pub parser_version: String,
    pub transform_version: String,
    pub geographic_support: String,
    pub licence_tier: HazardLicenceTier,
    pub terms_approved: bool,
    pub synthetic_fixture: bool,
}

impl HazardSourcePin {
    /// Validate pin metadata and temporal/terms guards.
    /// - Future release (`release_ymd > as_of_ymd`) -> `FFOREST-REF-258`
    /// - Changed terms with identical bytes (`terms_sha256 != expected_terms_sha256`) -> `FFOREST-REF-268`
    /// - Empty provenance fields -> `FFOREST-REF-218`
    pub fn validate(&self) -> Result<(), Refusal> {
        if self.provider.is_empty()
            || self.source_key.is_empty()
            || self.edition.is_empty()
            || self.parser_version.is_empty()
            || self.transform_version.is_empty()
            || self.geographic_support.is_empty()
        {
            return Err(Refusal::at(refusal::REF_218, "ingest.hazard.pin.empty_field")
                .expect("REF_218"));
        }
        if self.release_ymd > self.as_of_ymd {
            return Err(Refusal::at(refusal::REF_258, "ingest.hazard.pin.future_release")
                .expect("REF_258"));
        }
        if self.terms_sha256 != self.expected_terms_sha256 {
            return Err(Refusal::at(refusal::REF_268, "ingest.hazard.pin.terms_changed")
                .expect("REF_268"));
        }
        Ok(())
    }
}

/// Explicit derived wind-swath metadata. A HURDAT2 track point is NOT a wind footprint;
/// any derived swath must mark `derived = true` and state explicit parametric assumptions.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DerivedWindSwath {
    pub radius_nm: u32,
    pub model_name: String,
    pub assumptions: String,
}

/// One raw HURDAT2 storm track observation entering quarantine.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Hurdat2TrackRow {
    pub storm_id: String,
    pub revision: u32,
    pub published_ymd: i32,
    pub withdrawn_ymd: Option<i32>,
    pub year: i32,
    pub month: u8,
    pub day: u8,
    pub county_fips: String,
    pub max_wind_kt: u32,
    pub derived_swath: Option<DerivedWindSwath>,
    /// Optional raw source kind tag to guard against misrouted USDM rows.
    pub declared_kind: HazardSourceKind,
}

impl Hurdat2TrackRow {
    /// Canonical content identity invariant to revision labels and serialization order.
    pub fn canonical_content_id(&self) -> Digest32 {
        let v = canonical::obj([
            ("county_fips", Value::str(&self.county_fips)),
            ("day", Value::Int(i128::from(self.day))),
            ("kind", Value::str("hurdat2_track")),
            ("max_wind_kt", Value::Int(i128::from(self.max_wind_kt))),
            ("month", Value::Int(i128::from(self.month))),
            ("year", Value::Int(i128::from(self.year))),
        ]);
        Digest32::derive("FMT-HAZARD-CONTENT-1", &canonical::encode(&v).expect("canonical P-8 encode"))
    }

    /// Pre-split lineage identity for holdout tracking.
    pub fn lineage_id(&self) -> Digest32 {
        let v = canonical::obj([
            ("content_id", Value::str(self.canonical_content_id().to_hex())),
            ("storm_id", Value::str(&self.storm_id)),
        ]);
        Digest32::derive("FMT-HAZARD-LINEAGE-1", &canonical::encode(&v).expect("canonical P-8 encode"))
    }
}

/// One raw NOAA Storm Events county damage report entering quarantine.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StormEventReportRow {
    pub report_id: String,
    pub alias_of: Option<String>,
    pub published_ymd: i32,
    pub withdrawn_ymd: Option<i32>,
    pub supersedes_report_id: Option<String>,
    pub year: i32,
    pub month: u8,
    pub day: u8,
    pub county_fips: String,
    pub damage_cents: i64,
    /// Many-to-many links: one report may link to >=1 storm tracks, and one storm
    /// track may produce multiple reports.
    pub linked_storm_ids: Vec<String>,
    pub canonical_payload: Vec<u8>,
    pub declared_kind: HazardSourceKind,
}

impl StormEventReportRow {
    /// Canonical byte-identity digest across retransmissions under aliases.
    pub fn canonical_content_id(&self) -> Digest32 {
        let mut sorted_storms = self.linked_storm_ids.clone();
        sorted_storms.sort();
        sorted_storms.dedup();
        let storms_val: Vec<Value> = sorted_storms.iter().map(|s| Value::str(s.as_str())).collect();
        let v = canonical::obj([
            ("county_fips", Value::str(&self.county_fips)),
            ("damage_cents", Value::Int(i128::from(self.damage_cents))),
            ("day", Value::Int(i128::from(self.day))),
            ("kind", Value::str("noaa_storm_events")),
            ("linked_storm_ids", Value::Array(storms_val)),
            ("month", Value::Int(i128::from(self.month))),
            ("payload_sha256", Value::str(sha256(&self.canonical_payload).to_hex())),
            ("year", Value::Int(i128::from(self.year))),
        ]);
        Digest32::derive("FMT-HAZARD-CONTENT-1", &canonical::encode(&v).expect("canonical P-8 encode"))
    }
}

/// US Drought Monitor weekly categorical index (2000+, D0–D4).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum UsdmCategory {
    D0,
    D1,
    D2,
    D3,
    D4,
}

impl UsdmCategory {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::D0 => "D0",
            Self::D1 => "D1",
            Self::D2 => "D2",
            Self::D3 => "D3",
            Self::D4 => "D4",
        }
    }
}

/// One weekly USDM county observation (or explicit missing week).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UsdmWeeklyRow {
    pub county_fips: String,
    pub week_ymd: i32,
    pub year: i32,
    /// `None` encodes an explicit missing county-week (never zero-filled as calm).
    pub category: Option<UsdmCategory>,
    /// Sensitive T3 payload that MUST NEVER enter ordinary stores or diagnostic logs.
    pub restricted_note: Option<String>,
}

/// Typed scoped hold state for the optional USDM covariate path.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UsdmCovariateStatus {
    /// USDM admitted for covariate attachment (only with approved T3 terms and valid 2000+ support).
    Admitted {
        observed_weeks: usize,
        missing_weeks: usize,
        digest: Sha256,
    },
    /// Typed scoped hold: storm-only runs remain valid; only USDM-dependent claims hold.
    Held {
        refusal_code: u16,
        reason: String,
        storm_only_allowed: bool,
    },
}

/// Pre-split held-out storm manifest binding lineage & canonical content identity.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HoldoutManifest {
    pub held_out_storm_ids: BTreeSet<String>,
    pub held_out_content_ids: BTreeSet<Digest32>,
    pub held_out_lineage_ids: BTreeSet<Digest32>,
}

impl HoldoutManifest {
    pub fn from_held_out_tracks(tracks: &[Hurdat2TrackRow]) -> Self {
        let mut storm_ids = BTreeSet::new();
        let mut content_ids = BTreeSet::new();
        let mut lineage_ids = BTreeSet::new();
        for t in tracks {
            storm_ids.insert(t.storm_id.clone());
            content_ids.insert(t.canonical_content_id());
            lineage_ids.insert(t.lineage_id());
        }
        Self {
            held_out_storm_ids: storm_ids,
            held_out_content_ids: content_ids,
            held_out_lineage_ids: lineage_ids,
        }
    }

    pub fn is_held_out_track(&self, row: &Hurdat2TrackRow) -> bool {
        self.held_out_storm_ids.contains(&row.storm_id)
            || self.held_out_content_ids.contains(&row.canonical_content_id())
            || self.held_out_lineage_ids.contains(&row.lineage_id())
    }
}

/// Many-to-many link edge between a storm track and an eligible event report.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct TrackReportLink {
    pub storm_id: String,
    pub report_content_id: Digest32,
    pub county_fips: String,
    pub event_ymd: i32,
    pub damage_cents: i64,
}

/// Preserved provenance entry for a withdrawn or superseded correction.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct WithdrawnProvenance {
    pub kind: HazardSourceKind,
    pub record_id: String,
    pub content_id: Digest32,
    pub published_ymd: i32,
    pub withdrawn_ymd: i32,
}

/// Contiguous 2- or 3-year joint block within 1984–2025.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct JointDrawBlock {
    pub start_year: i32,
    pub end_year: i32,
    pub track_content_ids: Vec<Digest32>,
    pub report_content_ids: Vec<Digest32>,
    pub links: Vec<TrackReportLink>,
    pub missing_county_weeks: Vec<(String, i32)>,
}

/// Promotion target boundary: synthetic fixtures may promote ONLY inside an isolated test root.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PromotionScope {
    IsolatedTestRoot,
    RealEventSet,
}

/// Quarantined hazard intake bundle handed off to `BD-380` partition/fitting.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HazardIntakeBundle {
    pub schema: String,
    pub as_of_ymd: i32,
    pub block_span_years: u8,
    pub synthetic_fixture: bool,
    pub hurdat_pin_digest: Sha256,
    pub storm_events_pin_digest: Sha256,
    /// Pre-1984 HURDAT2 tracks kept strictly in the separate hurricane marginal prior.
    pub hurricane_marginal_prior: Vec<Digest32>,
    /// Contiguous 2- or 3-year joint blocks over 1984–2025.
    pub joint_blocks: Vec<JointDrawBlock>,
    /// Deduplicated many-to-many track-report links in canonical order.
    pub many_to_many_links: Vec<TrackReportLink>,
    /// Explicit missing county-weeks (never zero-filled as calm weather).
    pub missing_county_weeks: Vec<(String, i32)>,
    /// Tracks with explicit derived swath flags (`true` = derived, `false` = track-only).
    pub swath_derived_flags: BTreeMap<String, bool>,
    /// Withdrawn corrections retained for historical as-of auditability.
    pub withdrawn_provenance: Vec<WithdrawnProvenance>,
    /// Count of byte-identical alias retransmissions deduplicated.
    pub deduped_retransmissions: usize,
    /// Separated optional USDM drought covariate status (Admitted or typed Held).
    pub usdm_status: UsdmCovariateStatus,
    /// Canonical order-invariant digest over the released quarantine view.
    pub canonical_digest: Sha256,
}

impl HazardIntakeBundle {
    /// Enforce promotion boundary: synthetic fixtures can NEVER admit the real event set (`259`).
    pub fn verify_promotion_permitted(&self, scope: PromotionScope) -> Result<(), Refusal> {
        if self.synthetic_fixture && scope == PromotionScope::RealEventSet {
            return Err(Refusal::at(refusal::REF_259, "ingest.hazard.promote.synthetic_real")
                .expect("REF_259"));
        }
        Ok(())
    }

    /// Encode canonical P-8 bytes for independent-reader round-trip verification.
    /// Deliberately excludes any restricted T3 payload text.
    pub fn to_canonical_bytes(&self) -> Vec<u8> {
        let prior_val: Vec<Value> = self
            .hurricane_marginal_prior
            .iter()
            .map(|d| Value::str(d.to_hex()))
            .collect();
        let links_val: Vec<Value> = self
            .many_to_many_links
            .iter()
            .map(|l| {
                canonical::obj([
                    ("county_fips", Value::str(&l.county_fips)),
                    ("damage_cents", Value::Int(i128::from(l.damage_cents))),
                    ("event_ymd", Value::Int(i128::from(l.event_ymd))),
                    ("report_content_id", Value::str(l.report_content_id.to_hex())),
                    ("storm_id", Value::str(&l.storm_id)),
                ])
            })
            .collect();
        let missing_val: Vec<Value> = self
            .missing_county_weeks
            .iter()
            .map(|(c, w)| {
                canonical::obj([
                    ("county_fips", Value::str(c)),
                    ("week_ymd", Value::Int(i128::from(*w))),
                ])
            })
            .collect();
        let withdrawn_val: Vec<Value> = self
            .withdrawn_provenance
            .iter()
            .map(|w| {
                canonical::obj([
                    ("content_id", Value::str(w.content_id.to_hex())),
                    ("kind", Value::str(w.kind.as_str())),
                    ("published_ymd", Value::Int(i128::from(w.published_ymd))),
                    ("record_id", Value::str(&w.record_id)),
                    ("withdrawn_ymd", Value::Int(i128::from(w.withdrawn_ymd))),
                ])
            })
            .collect();
        let blocks_val: Vec<Value> = self
            .joint_blocks
            .iter()
            .map(|b| {
                canonical::obj([
                    ("end_year", Value::Int(i128::from(b.end_year))),
                    (
                        "report_content_ids",
                        Value::Array(
                            b.report_content_ids
                                .iter()
                                .map(|d| Value::str(d.to_hex()))
                                .collect(),
                        ),
                    ),
                    ("start_year", Value::Int(i128::from(b.start_year))),
                    (
                        "track_content_ids",
                        Value::Array(
                            b.track_content_ids
                                .iter()
                                .map(|d| Value::str(d.to_hex()))
                                .collect(),
                        ),
                    ),
                ])
            })
            .collect();
        let usdm_val = match &self.usdm_status {
            UsdmCovariateStatus::Admitted {
                observed_weeks,
                missing_weeks,
                digest,
            } => canonical::obj([
                ("digest", Value::str(digest.to_hex())),
                ("missing_weeks", Value::Int(*missing_weeks as i128)),
                ("observed_weeks", Value::Int(*observed_weeks as i128)),
                ("state", Value::str("admitted")),
            ]),
            UsdmCovariateStatus::Held {
                refusal_code,
                reason,
                storm_only_allowed,
            } => canonical::obj([
                ("reason", Value::str(reason)),
                ("refusal_code", Value::Int(i128::from(*refusal_code))),
                ("state", Value::str("held")),
                ("storm_only_allowed", Value::Bool(*storm_only_allowed)),
            ]),
        };

        let obj = canonical::obj([
            ("as_of_ymd", Value::Int(i128::from(self.as_of_ymd))),
            ("block_span_years", Value::Int(i128::from(self.block_span_years))),
            ("deduped_retransmissions", Value::Int(self.deduped_retransmissions as i128)),
            ("hurricane_marginal_prior", Value::Array(prior_val)),
            ("hurdat_pin_digest", Value::str(self.hurdat_pin_digest.to_hex())),
            ("joint_blocks", Value::Array(blocks_val)),
            ("many_to_many_links", Value::Array(links_val)),
            ("missing_county_weeks", Value::Array(missing_val)),
            ("schema", Value::str(&self.schema)),
            ("storm_events_pin_digest", Value::str(self.storm_events_pin_digest.to_hex())),
            ("synthetic_fixture", Value::Bool(self.synthetic_fixture)),
            ("usdm_status", usdm_val),
            ("withdrawn_provenance", Value::Array(withdrawn_val)),
        ]);
        canonical::encode(&obj).expect("canonical P-8 encode")
    }

    /// Independent canonical reader verification: recomputes canonical bytes and verifies
    /// digest integrity and absence of leaked restricted strings.
    pub fn verify_released_view(
        &self,
        expected_bytes: &[u8],
        restricted_canaries: &[&str],
    ) -> Result<Sha256, Refusal> {
        let actual = self.to_canonical_bytes();
        if actual != expected_bytes {
            return Err(Refusal::at(refusal::REF_218, "ingest.hazard.reader.bytes_mismatch")
                .expect("REF_218"));
        }
        let digest = sha256(&actual);
        if digest != self.canonical_digest {
            return Err(Refusal::at(refusal::REF_218, "ingest.hazard.reader.digest_mismatch")
                .expect("REF_218"));
        }
        let text = String::from_utf8_lossy(&actual);
        for canary in restricted_canaries {
            if !canary.is_empty() && text.contains(canary) {
                return Err(Refusal::at(refusal::REF_264, "ingest.hazard.reader.restricted_leak")
                    .expect("REF_264"));
            }
        }
        Ok(digest)
    }
}

/// Complete request to run quarantine intake over HURDAT2, Storm Events, and optional USDM.
#[derive(Clone, Debug)]
pub struct HazardIntakeRequest<'a> {
    pub as_of_ymd: i32,
    pub block_span_years: u8,
    pub hurdat_pin: &'a HazardSourcePin,
    pub storm_events_pin: &'a HazardSourcePin,
    pub usdm_pin: Option<&'a HazardSourcePin>,
    pub tracks: &'a [Hurdat2TrackRow],
    pub reports: &'a [StormEventReportRow],
    pub missing_storm_county_weeks: &'a [(String, i32)],
    pub usdm_rows: &'a [UsdmWeeklyRow],
    pub holdout: &'a HoldoutManifest,
}

fn pin_digest(pin: &HazardSourcePin) -> Sha256 {
    let v = canonical::obj([
        ("as_of_ymd", Value::Int(i128::from(pin.as_of_ymd))),
        ("cas_root", Value::str(pin.cas_root.to_hex())),
        ("edition", Value::str(&pin.edition)),
        ("geographic_support", Value::str(&pin.geographic_support)),
        ("kind", Value::str(pin.kind.as_str())),
        ("licence_tier", Value::str(pin.licence_tier.as_str())),
        ("parser_version", Value::str(&pin.parser_version)),
        ("payload_sha256", Value::str(pin.payload_sha256.to_hex())),
        ("provider", Value::str(&pin.provider)),
        ("release_ymd", Value::Int(i128::from(pin.release_ymd))),
        ("retrieval_sha256", Value::str(pin.retrieval_sha256.to_hex())),
        ("source_key", Value::str(&pin.source_key)),
        ("terms_sha256", Value::str(pin.terms_sha256.to_hex())),
        ("transform_version", Value::str(&pin.transform_version)),
    ]);
    sha256(&canonical::encode(&v).expect("canonical P-8 encode"))
}

/// Run pinned quarantine intake over HURDAT2 tracks, NOAA Storm Events reports,
/// and the separated optional MVC-1 USDM drought covariate.
pub fn run_hazard_intake(req: &HazardIntakeRequest<'_>) -> Result<HazardIntakeBundle, Refusal> {
    if req.block_span_years != 2 && req.block_span_years != 3 {
        return Err(Refusal::at(refusal::REF_218, "ingest.hazard.block_span")
            .expect("REF_218"));
    }
    if req.hurdat_pin.kind != HazardSourceKind::Hurdat2Track
        || req.storm_events_pin.kind != HazardSourceKind::NoaaStormEvents
    {
        return Err(Refusal::at(refusal::REF_256, "ingest.hazard.pin.source_kind")
            .expect("REF_256"));
    }
    req.hurdat_pin.validate()?;
    req.storm_events_pin.validate()?;
    if req.hurdat_pin.release_ymd > req.as_of_ymd
        || req.storm_events_pin.release_ymd > req.as_of_ymd
    {
        return Err(Refusal::at(refusal::REF_258, "ingest.hazard.as_of.future_release")
            .expect("REF_258"));
    }

    // 1. Validate & classify HURDAT2 tracks (order-invariant via BTreeMap/BTreeSet).
    let mut prior_ids: BTreeSet<Digest32> = BTreeSet::new();
    let mut joint_tracks_by_year: BTreeMap<i32, BTreeSet<Digest32>> = BTreeMap::new();
    let mut swath_derived_flags: BTreeMap<String, bool> = BTreeMap::new();
    let mut withdrawn: BTreeSet<WithdrawnProvenance> = BTreeSet::new();

    // Sort tracks canonically so input order never alters output or revision selection.
    let mut ordered_tracks: Vec<&Hurdat2TrackRow> = req.tracks.iter().collect();
    ordered_tracks.sort_by(|a, b| {
        a.storm_id
            .cmp(&b.storm_id)
            .then_with(|| a.revision.cmp(&b.revision))
            .then_with(|| a.published_ymd.cmp(&b.published_ymd))
            .then_with(|| a.county_fips.cmp(&b.county_fips))
    });

    // Keep latest eligible revision per (storm_id, county_fips, year, month, day) as of `as_of_ymd`.
    let mut latest_tracks: BTreeMap<(String, String, i32, u8, u8), &Hurdat2TrackRow> =
        BTreeMap::new();

    for t in ordered_tracks {
        // Refuse USDM drought classification misrouted into hurricane tracks.
        if t.declared_kind != HazardSourceKind::Hurdat2Track {
            return Err(Refusal::at(
                refusal::REF_256,
                "ingest.hazard.track.wrong_source_kind",
            )
            .expect("REF_256"));
        }
        // Refuse any held-out storm (including re-encoded clones sharing canonical content ID).
        if req.holdout.is_held_out_track(t) {
            return Err(Refusal::at(
                refusal::REF_218,
                "ingest.hazard.track.holdout_leakage",
            )
            .expect("REF_218"));
        }
        if t.published_ymd > req.as_of_ymd {
            continue;
        }
        if let Some(w_ymd) = t.withdrawn_ymd
            && w_ymd <= req.as_of_ymd
        {
            withdrawn.insert(WithdrawnProvenance {
                kind: HazardSourceKind::Hurdat2Track,
                record_id: format!("{}#r{}", t.storm_id, t.revision),
                content_id: t.canonical_content_id(),
                published_ymd: t.published_ymd,
                withdrawn_ymd: w_ymd,
            });
            continue;
        }
        let key = (
            t.storm_id.clone(),
            t.county_fips.clone(),
            t.year,
            t.month,
            t.day,
        );
        latest_tracks.insert(key, t);
    }

    for t in latest_tracks.values() {
        let cid = t.canonical_content_id();
        swath_derived_flags.insert(t.storm_id.clone(), t.derived_swath.is_some());
        if t.year < JOINT_WINDOW_START_YEAR {
            // Strictly separated hurricane marginal prior only.
            prior_ids.insert(cid);
        } else if t.year <= JOINT_WINDOW_END_YEAR {
            joint_tracks_by_year.entry(t.year).or_default().insert(cid);
        }
    }

    // 2. Validate & deduplicate NOAA Storm Events reports (many-to-many track-report links).
    let mut ordered_reports: Vec<&StormEventReportRow> = req.reports.iter().collect();
    ordered_reports.sort_by(|a, b| {
        a.published_ymd
            .cmp(&b.published_ymd)
            .then_with(|| a.report_id.cmp(&b.report_id))
    });

    // Identify superseded report IDs as of `as_of_ymd`.
    let mut superseded_ids: BTreeSet<&str> = BTreeSet::new();
    for r in &ordered_reports {
        if r.published_ymd <= req.as_of_ymd
            && r.withdrawn_ymd.is_none_or(|w| w > req.as_of_ymd)
            && let Some(ref sup) = r.supersedes_report_id
        {
            superseded_ids.insert(sup.as_str());
        }
    }

    let mut seen_report_cids: BTreeSet<Digest32> = BTreeSet::new();
    let mut deduped_retransmissions: usize = 0;
    let mut joint_reports_by_year: BTreeMap<i32, BTreeSet<Digest32>> = BTreeMap::new();
    let mut all_links: BTreeSet<TrackReportLink> = BTreeSet::new();

    for r in ordered_reports {
        if r.declared_kind != HazardSourceKind::NoaaStormEvents {
            return Err(Refusal::at(
                refusal::REF_256,
                "ingest.hazard.report.wrong_source_kind",
            )
            .expect("REF_256"));
        }
        if r.linked_storm_ids
            .iter()
            .any(|s| req.holdout.held_out_storm_ids.contains(s))
        {
            return Err(Refusal::at(
                refusal::REF_218,
                "ingest.hazard.report.holdout_leakage",
            )
            .expect("REF_218"));
        }
        if r.published_ymd > req.as_of_ymd {
            continue;
        }
        let cid = r.canonical_content_id();
        if let Some(w_ymd) = r.withdrawn_ymd
            && w_ymd <= req.as_of_ymd
        {
            withdrawn.insert(WithdrawnProvenance {
                kind: HazardSourceKind::NoaaStormEvents,
                record_id: r.report_id.clone(),
                content_id: cid,
                published_ymd: r.published_ymd,
                withdrawn_ymd: w_ymd,
            });
            continue;
        }
        if superseded_ids.contains(r.report_id.as_str()) {
            continue;
        }
        // Only joint-window years (1984..=2025) enter the joint index.
        if !(JOINT_WINDOW_START_YEAR..=JOINT_WINDOW_END_YEAR).contains(&r.year) {
            continue;
        }
        // Byte-identical retransmission under an alias counts once.
        if !seen_report_cids.insert(cid) {
            deduped_retransmissions += 1;
            continue;
        }
        joint_reports_by_year.entry(r.year).or_default().insert(cid);
        let event_ymd = r.year * 10_000 + i32::from(r.month) * 100 + i32::from(r.day);
        let mut unique_storms: BTreeSet<&str> = BTreeSet::new();
        for sid in &r.linked_storm_ids {
            if unique_storms.insert(sid.as_str()) {
                all_links.insert(TrackReportLink {
                    storm_id: sid.clone(),
                    report_content_id: cid,
                    county_fips: r.county_fips.clone(),
                    event_ymd,
                    damage_cents: r.damage_cents,
                });
            }
        }
    }

    // 3. Preserve explicit missing county-weeks (sorted, deduplicated, never zero-filled).
    let mut missing_set: BTreeSet<(String, i32)> = BTreeSet::new();
    for (county, week_ymd) in req.missing_storm_county_weeks {
        missing_set.insert((county.clone(), *week_ymd));
    }
    let missing_county_weeks: Vec<(String, i32)> = missing_set.into_iter().collect();

    // 4. Partition 1984..=2025 into contiguous 2- or 3-year joint blocks.
    let span = i32::from(req.block_span_years);
    let mut joint_blocks = Vec::new();
    let mut y = JOINT_WINDOW_START_YEAR;
    while y <= JOINT_WINDOW_END_YEAR {
        let end_y = (y + span - 1).min(JOINT_WINDOW_END_YEAR);
        let mut t_ids = Vec::new();
        let mut r_ids = Vec::new();
        for yr in y..=end_y {
            if let Some(ts) = joint_tracks_by_year.get(&yr) {
                t_ids.extend(ts.iter().copied());
            }
            if let Some(rs) = joint_reports_by_year.get(&yr) {
                r_ids.extend(rs.iter().copied());
            }
        }
        let b_links: Vec<TrackReportLink> = all_links
            .iter()
            .filter(|l| {
                let yr = l.event_ymd / 10_000;
                (y..=end_y).contains(&yr)
            })
            .cloned()
            .collect();
        let b_missing: Vec<(String, i32)> = missing_county_weeks
            .iter()
            .filter(|(_, w)| {
                let yr = *w / 10_000;
                (y..=end_y).contains(&yr)
            })
            .cloned()
            .collect();
        if !t_ids.is_empty() || !r_ids.is_empty() || !b_missing.is_empty() {
            joint_blocks.push(JointDrawBlock {
                start_year: y,
                end_year: end_y,
                track_content_ids: t_ids,
                report_content_ids: r_ids,
                links: b_links,
                missing_county_weeks: b_missing,
            });
        }
        y += span;
    }

    // 5. Evaluate optional USDM drought covariate independently (typed scoped hold when
    // terms or support are absent; never blocks a storm-only run).
    let usdm_status = evaluate_usdm_covariate(req.usdm_pin, req.usdm_rows, req.as_of_ymd)?;

    let synthetic_fixture = req.hurdat_pin.synthetic_fixture
        || req.storm_events_pin.synthetic_fixture
        || req.usdm_pin.is_some_and(|p| p.synthetic_fixture);

    let mut bundle = HazardIntakeBundle {
        schema: HAZARD_INTAKE_SCHEMA.to_owned(),
        as_of_ymd: req.as_of_ymd,
        block_span_years: req.block_span_years,
        synthetic_fixture,
        hurdat_pin_digest: pin_digest(req.hurdat_pin),
        storm_events_pin_digest: pin_digest(req.storm_events_pin),
        hurricane_marginal_prior: prior_ids.into_iter().collect(),
        joint_blocks,
        many_to_many_links: all_links.into_iter().collect(),
        missing_county_weeks,
        swath_derived_flags,
        withdrawn_provenance: withdrawn.into_iter().collect(),
        deduped_retransmissions,
        usdm_status,
        canonical_digest: sha256(b""),
    };
    let bytes = bundle.to_canonical_bytes();
    bundle.canonical_digest = sha256(&bytes);
    Ok(bundle)
}

fn evaluate_usdm_covariate(
    pin: Option<&HazardSourcePin>,
    rows: &[UsdmWeeklyRow],
    as_of_ymd: i32,
) -> Result<UsdmCovariateStatus, Refusal> {
    let Some(pin) = pin else {
        return Ok(UsdmCovariateStatus::Held {
            refusal_code: 268,
            reason: "usdm_pin_absent: storm-only intake permitted".to_owned(),
            storm_only_allowed: true,
        });
    };
    if pin.kind != HazardSourceKind::UsdmWeeklyDrought {
        return Err(Refusal::at(refusal::REF_256, "ingest.hazard.usdm.wrong_kind")
            .expect("REF_256"));
    }
    if pin.release_ymd > as_of_ymd {
        return Ok(UsdmCovariateStatus::Held {
            refusal_code: 258,
            reason: "usdm_future_release_held".to_owned(),
            storm_only_allowed: true,
        });
    }
    if pin.terms_sha256 != pin.expected_terms_sha256 {
        return Ok(UsdmCovariateStatus::Held {
            refusal_code: 268,
            reason: "usdm_terms_changed_identical_bytes_held".to_owned(),
            storm_only_allowed: true,
        });
    }
    if pin.licence_tier == HazardLicenceTier::T3Restricted && !pin.terms_approved {
        return Ok(UsdmCovariateStatus::Held {
            refusal_code: 264,
            reason: "usdm_t3_terms_pending_review: storm-only intake permitted".to_owned(),
            storm_only_allowed: true,
        });
    }
    if rows.is_empty() {
        return Ok(UsdmCovariateStatus::Held {
            refusal_code: 254,
            reason: "usdm_support_absent: no zero-fill or backcast".to_owned(),
            storm_only_allowed: true,
        });
    }
    // Enforce no synthetic backcast before 2000.
    for r in rows {
        if r.year < USDM_START_YEAR {
            return Err(Refusal::at(refusal::REF_258, "ingest.hazard.usdm.pre_2000_backcast")
                .expect("REF_258"));
        }
    }
    // Order-invariant canonical digest over categorical D0-D4 / missing markers only
    // (explicitly excluding restricted_note payloads!).
    let mut canonical_rows: Vec<(String, i32, &str)> = rows
        .iter()
        .map(|r| {
            (
                r.county_fips.clone(),
                r.week_ymd,
                r.category.map_or("MISSING", UsdmCategory::as_str),
            )
        })
        .collect();
    canonical_rows.sort();
    canonical_rows.dedup();
    let observed_weeks = canonical_rows.iter().filter(|(_, _, c)| *c != "MISSING").count();
    let missing_weeks = canonical_rows.len() - observed_weeks;
    let val = Value::Array(
        canonical_rows
            .iter()
            .map(|(f, w, c)| {
                canonical::obj([
                    ("category", Value::str(*c)),
                    ("county_fips", Value::str(f)),
                    ("week_ymd", Value::Int(i128::from(*w))),
                ])
            })
            .collect(),
    );
    let digest = sha256(&canonical::encode(&val).expect("canonical P-8 encode"));
    Ok(UsdmCovariateStatus::Admitted {
        observed_weeks,
        missing_weeks,
        digest,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mk_pin(kind: HazardSourceKind, release_ymd: i32, as_of_ymd: i32, approved: bool) -> HazardSourcePin {
        let terms = sha256(b"terms-v1");
        HazardSourcePin {
            kind,
            provider: match kind {
                HazardSourceKind::Hurdat2Track => "NOAA-NHC".to_owned(),
                HazardSourceKind::NoaaStormEvents => "NOAA-NCEI".to_owned(),
                HazardSourceKind::UsdmWeeklyDrought => "NDMC-USDM".to_owned(),
            },
            source_key: format!("src.{}", kind.as_str()),
            release_ymd,
            as_of_ymd,
            retrieval_sha256: sha256(b"retrieval-v1"),
            edition: "2026-q1".to_owned(),
            terms_sha256: terms,
            expected_terms_sha256: terms,
            payload_sha256: sha256(b"payload-v1"),
            cas_root: Digest32::derive("FMT-CAS-1", b"cas-v1"),
            parser_version: PARSER_VERSION.to_owned(),
            transform_version: TRANSFORM_VERSION.to_owned(),
            geographic_support: "US-SE-COUNTIES-FIPS".to_owned(),
            licence_tier: if kind == HazardSourceKind::UsdmWeeklyDrought {
                HazardLicenceTier::T3Restricted
            } else {
                HazardLicenceTier::T1Public
            },
            terms_approved: approved,
            synthetic_fixture: true,
        }
    }

    #[test]
    fn separates_pre_1984_prior_preserves_many_to_many_and_holds_unapproved_usdm() {
        let hp = mk_pin(HazardSourceKind::Hurdat2Track, 20260115, 20260201, true);
        let sp = mk_pin(HazardSourceKind::NoaaStormEvents, 20260115, 20260201, true);
        let up = mk_pin(HazardSourceKind::UsdmWeeklyDrought, 20260115, 20260201, false);

        let tracks = vec![
            // Pre-1984 -> hurricane marginal prior only
            Hurdat2TrackRow {
                storm_id: "AL011979".to_owned(),
                revision: 1,
                published_ymd: 20250101,
                withdrawn_ymd: None,
                year: 1979,
                month: 9,
                day: 12,
                county_fips: "48403".to_owned(),
                max_wind_kt: 110,
                derived_swath: None,
                declared_kind: HazardSourceKind::Hurdat2Track,
            },
            // Two distinct 2005 storms sharing same county & date (many-to-many)
            Hurdat2TrackRow {
                storm_id: "AL122005".to_owned(),
                revision: 1,
                published_ymd: 20250101,
                withdrawn_ymd: None,
                year: 2005,
                month: 9,
                day: 24,
                county_fips: "48403".to_owned(),
                max_wind_kt: 100,
                derived_swath: Some(DerivedWindSwath {
                    radius_nm: 35,
                    model_name: "holland-v1".to_owned(),
                    assumptions: "parametric_wind_radius_not_observed_footprint".to_owned(),
                }),
                declared_kind: HazardSourceKind::Hurdat2Track,
            },
            Hurdat2TrackRow {
                storm_id: "AL182005".to_owned(),
                revision: 1,
                published_ymd: 20250101,
                withdrawn_ymd: None,
                year: 2005,
                month: 9,
                day: 24,
                county_fips: "48403".to_owned(),
                max_wind_kt: 85,
                derived_swath: None,
                declared_kind: HazardSourceKind::Hurdat2Track,
            },
        ];

        // One storm produces two county reports; second report is retransmitted under an alias.
        let reports = vec![
            StormEventReportRow {
                report_id: "RPT-001".to_owned(),
                alias_of: None,
                published_ymd: 20250101,
                withdrawn_ymd: None,
                supersedes_report_id: None,
                year: 2005,
                month: 9,
                day: 24,
                county_fips: "48403".to_owned(),
                damage_cents: 500_000,
                linked_storm_ids: vec!["AL122005".to_owned(), "AL182005".to_owned()],
                canonical_payload: b"sabine-wind-loss".to_vec(),
                declared_kind: HazardSourceKind::NoaaStormEvents,
            },
            StormEventReportRow {
                report_id: "RPT-001-ALIAS".to_owned(),
                alias_of: Some("RPT-001".to_owned()),
                published_ymd: 20250102,
                withdrawn_ymd: None,
                supersedes_report_id: None,
                year: 2005,
                month: 9,
                day: 24,
                county_fips: "48403".to_owned(),
                damage_cents: 500_000,
                linked_storm_ids: vec!["AL182005".to_owned(), "AL122005".to_owned()],
                canonical_payload: b"sabine-wind-loss".to_vec(),
                declared_kind: HazardSourceKind::NoaaStormEvents,
            },
            StormEventReportRow {
                report_id: "RPT-002".to_owned(),
                alias_of: None,
                published_ymd: 20250101,
                withdrawn_ymd: None,
                supersedes_report_id: None,
                year: 2005,
                month: 9,
                day: 24,
                county_fips: "22085".to_owned(),
                damage_cents: 500_000,
                linked_storm_ids: vec!["AL122005".to_owned()],
                canonical_payload: b"sabine-parish-wind-loss".to_vec(),
                declared_kind: HazardSourceKind::NoaaStormEvents,
            },
        ];

        let missing = vec![("48403".to_owned(), 20050918)];
        let usdm = vec![UsdmWeeklyRow {
            county_fips: "48403".to_owned(),
            week_ymd: 20050920,
            year: 2005,
            category: Some(UsdmCategory::D3),
            restricted_note: Some("SECRET-T3-USDM-CANARY".to_owned()),
        }];
        let holdout = HoldoutManifest::from_held_out_tracks(&[]);

        let b1 = run_hazard_intake(&HazardIntakeRequest {
            as_of_ymd: 20260201,
            block_span_years: 2,
            hurdat_pin: &hp,
            storm_events_pin: &sp,
            usdm_pin: Some(&up),
            tracks: &tracks,
            reports: &reports,
            missing_storm_county_weeks: &missing,
            usdm_rows: &usdm,
            holdout: &holdout,
        })
        .unwrap();

        assert_eq!(b1.hurricane_marginal_prior.len(), 1);
        assert_eq!(b1.deduped_retransmissions, 1);
        // 2 links from RPT-001 (AL122005 + AL182005) + 1 link from RPT-002 (AL122005) = 3 edges!
        assert_eq!(b1.many_to_many_links.len(), 3);
        assert_eq!(b1.missing_county_weeks.len(), 1);
        assert!(matches!(
            b1.usdm_status,
            UsdmCovariateStatus::Held {
                refusal_code: 264,
                storm_only_allowed: true,
                ..
            }
        ));
        assert_eq!(b1.swath_derived_flags.get("AL122005"), Some(&true));
        assert_eq!(b1.swath_derived_flags.get("AL182005"), Some(&false));

        // Restricted T3 canary never enters canonical bytes; isolated promotion succeeds, real promotion refuses 259.
        let bytes = b1.to_canonical_bytes();
        b1.verify_released_view(&bytes, &["SECRET-T3-USDM-CANARY"]).unwrap();
        b1.verify_promotion_permitted(PromotionScope::IsolatedTestRoot).unwrap();
        let err_real = b1
            .verify_promotion_permitted(PromotionScope::RealEventSet)
            .expect_err("synthetic fixture cannot promote to real event set");
        assert_eq!(err_real.code(), refusal::REF_259);

        // Shuffled input order yields byte-identical canonical support!
        let mut rev_tracks = tracks.clone();
        rev_tracks.reverse();
        let mut rev_reports = reports.clone();
        rev_reports.reverse();
        let b2 = run_hazard_intake(&HazardIntakeRequest {
            as_of_ymd: 20260201,
            block_span_years: 2,
            hurdat_pin: &hp,
            storm_events_pin: &sp,
            usdm_pin: Some(&up),
            tracks: &rev_tracks,
            reports: &rev_reports,
            missing_storm_county_weeks: &missing,
            usdm_rows: &usdm,
            holdout: &holdout,
        })
        .unwrap();
        assert_eq!(b1.canonical_digest, b2.canonical_digest);
        assert_eq!(b1.to_canonical_bytes(), b2.to_canonical_bytes());
    }

    #[test]
    fn refuses_reencoded_holdout_usdm_as_hurricane_future_release_and_changed_terms() {
        let hp = mk_pin(HazardSourceKind::Hurdat2Track, 20260115, 20260201, true);
        let sp = mk_pin(HazardSourceKind::NoaaStormEvents, 20260115, 20260201, true);

        let held_track = Hurdat2TrackRow {
            storm_id: "AL992020".to_owned(),
            revision: 1,
            published_ymd: 20250101,
            withdrawn_ymd: None,
            year: 2020,
            month: 8,
            day: 27,
            county_fips: "22019".to_owned(),
            max_wind_kt: 130,
            derived_swath: None,
            declared_kind: HazardSourceKind::Hurdat2Track,
        };
        let holdout = HoldoutManifest::from_held_out_tracks(std::slice::from_ref(&held_track));

        // Re-encoded held-out storm under a new storm_id must still refuse 218 via canonical content ID!
        let mut reencoded = held_track.clone();
        reencoded.storm_id = "AL992020-RENAMED".to_owned();
        let err_hold = run_hazard_intake(&HazardIntakeRequest {
            as_of_ymd: 20260201,
            block_span_years: 3,
            hurdat_pin: &hp,
            storm_events_pin: &sp,
            usdm_pin: None,
            tracks: &[reencoded],
            reports: &[],
            missing_storm_county_weeks: &[],
            usdm_rows: &[],
            holdout: &holdout,
        })
        .expect_err("re-encoded holdout must refuse 218");
        assert_eq!(err_hold.code(), refusal::REF_218);

        // USDM expert drought row passed as hurricane track must refuse 256!
        let mut bad_kind = held_track;
        bad_kind.storm_id = "USDM-DROUGHT-2020".to_owned();
        bad_kind.year = 2011;
        bad_kind.declared_kind = HazardSourceKind::UsdmWeeklyDrought;
        let err_kind = run_hazard_intake(&HazardIntakeRequest {
            as_of_ymd: 20260201,
            block_span_years: 3,
            hurdat_pin: &hp,
            storm_events_pin: &sp,
            usdm_pin: None,
            tracks: &[bad_kind],
            reports: &[],
            missing_storm_county_weeks: &[],
            usdm_rows: &[],
            holdout: &HoldoutManifest::from_held_out_tracks(&[]),
        })
        .expect_err("USDM row in track stream must refuse 256");
        assert_eq!(err_kind.code(), refusal::REF_256);

        // Future release refuses 258; changed terms with identical bytes holds 268.
        let future_hp = mk_pin(HazardSourceKind::Hurdat2Track, 20260301, 20260201, true);
        let err_fut = run_hazard_intake(&HazardIntakeRequest {
            as_of_ymd: 20260201,
            block_span_years: 2,
            hurdat_pin: &future_hp,
            storm_events_pin: &sp,
            usdm_pin: None,
            tracks: &[],
            reports: &[],
            missing_storm_county_weeks: &[],
            usdm_rows: &[],
            holdout: &HoldoutManifest::from_held_out_tracks(&[]),
        })
        .expect_err("future release must refuse 258");
        assert_eq!(err_fut.code(), refusal::REF_258);

        let mut terms_hp = hp.clone();
        terms_hp.terms_sha256 = sha256(b"terms-v2-changed");
        let err_terms = run_hazard_intake(&HazardIntakeRequest {
            as_of_ymd: 20260201,
            block_span_years: 2,
            hurdat_pin: &terms_hp,
            storm_events_pin: &sp,
            usdm_pin: None,
            tracks: &[],
            reports: &[],
            missing_storm_county_weeks: &[],
            usdm_rows: &[],
            holdout: &HoldoutManifest::from_held_out_tracks(&[]),
        })
        .expect_err("changed terms must refuse 268");
        assert_eq!(err_terms.code(), refusal::REF_268);
    }
}

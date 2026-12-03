//! §14.4 S0 FIA pair-corpus wire DTOs and FMT-FIAPAIR-1 P-8 golden reader
//! (BD-700; B3D-WP-05a-01, -03, -41, -42, B3D-WP-05b-02, B3D-LEAD-10, B3D-LEAD-13).
//!
//! Pure std-only wire DTOs crossing ingest -> main under INV-SUB-1.
//! S0 holds NO ingest key and exposes NO derivation for `id` or `lineage`;
//! both are carried as opaque 32-byte digests.

use std::collections::BTreeSet;

use crate::{
    canonical::{self, Canonical, Error, Value, obj, require_fields, unit_variant, variant},
    data_contract::EcoUnitCode,
    ids::{CardRef, Digest32, Fips, Sha256, SourceId},
    refusal::{REF_218, Refusal},
    sha256::sha256,
    time::ForestTime,
    units::{Interval, Known, MeasUnit, QtyValue, Ratio},
};

/// Domain string for BLAKE3 `derive_key` digests of `FiaPairCorpus` and `FiaHoldoutManifest`.
pub const FMT_FIAPAIR_1_DOMAIN: &str = "FMT-FIAPAIR-1";

/// Fixed unit IDs enforced on FIA DTO `QtyValue` fields (B3D-WP-05a-03).
/// Length units match `registries/units.toml` (5=metres, 6=feet, 7=inches).
/// Compound FIA units occupy dedicated non-colliding IDs 1001..=1003 so the
/// 21-row seed `registries/units.toml` remains unchanged.
pub const FIA_UNIT_METRES: MeasUnit = MeasUnit(5);
pub const FIA_UNIT_FEET: MeasUnit = MeasUnit(6);
pub const FIA_UNIT_INCHES: MeasUnit = MeasUnit(7);
pub const FIA_UNIT_TREES_PER_ACRE: MeasUnit = MeasUnit(1001);
pub const FIA_UNIT_SQFT_PER_ACRE: MeasUnit = MeasUnit(1002);
pub const FIA_UNIT_MM_PER_YEAR: MeasUnit = MeasUnit(1003);

fn ref218(where_: &str) -> Refusal {
    Refusal::at(REF_218, where_).expect("fixed refusal 218")
}

fn check_qty_unit(q: &QtyValue, expected: MeasUnit, field: &str) -> Result<(), Error> {
    if !q.v.is_finite() {
        return Err(Error::new(0, format!("{field}: nonfinite QtyValue")));
    }
    if q.unit != expected {
        return Err(Error::new(
            0,
            format!(
                "{field}: expected unit {} but got {}",
                expected.0, q.unit.0
            ),
        ));
    }
    Ok(())
}

fn check_known_qty_unit(q: &Known<QtyValue>, expected: MeasUnit, field: &str) -> Result<(), Error> {
    if let Known::Is(v) = q {
        check_qty_unit(v, expected, field)?;
    }
    Ok(())
}

/// FIA numeric species code (SPCD).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SpeciesCode(pub u16);

impl Canonical for SpeciesCode {
    fn to_value(&self) -> Value {
        self.0.to_value()
    }
    fn from_value(v: &Value) -> Result<Self, Error> {
        u16::from_value(v).map(Self)
    }
}

/// Two-letter uppercase ASCII state postal code (e.g., `"TX"`, `"LA"`, `"MS"`, `"AL"`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct StateCode(pub [u8; 2]);

impl StateCode {
    pub fn new(code: &str) -> Result<Self, Refusal> {
        let bytes = code.as_bytes();
        if bytes.len() != 2 || !bytes.iter().all(u8::is_ascii_uppercase) {
            return Err(ref218("data_contract.fia.state_code"));
        }
        Ok(Self([bytes[0], bytes[1]]))
    }

    pub fn validate(&self) -> Result<(), Error> {
        if !self.0.iter().all(u8::is_ascii_uppercase) {
            return Err(Error::new(
                0,
                "StateCode must be two uppercase ASCII letters",
            ));
        }
        Ok(())
    }

    pub fn as_str(&self) -> Result<&str, Error> {
        self.validate()?;
        std::str::from_utf8(&self.0).map_err(|_| Error::new(0, "invalid StateCode UTF-8"))
    }
}

impl Canonical for StateCode {
    fn to_value(&self) -> Value {
        match std::str::from_utf8(&self.0) {
            Ok(s) => Value::str(s),
            Err(_) => Value::str("\0\0"),
        }
    }
    fn from_value(v: &Value) -> Result<Self, Error> {
        let s = v
            .as_str()
            .ok_or_else(|| Error::new(0, "StateCode must be a 2-letter ASCII string"))?;
        let bytes = s.as_bytes();
        if bytes.len() != 2 || !bytes.iter().all(u8::is_ascii_uppercase) {
            return Err(Error::new(
                0,
                "StateCode must be two uppercase ASCII letters",
            ));
        }
        Ok(Self([bytes[0], bytes[1]]))
    }
}

/// FIA `POP_EVAL` evaluation type. One EVALID per `(StateCode, EvalType)`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum EvalType {
    ExpCurr,
    ExpGrow,
    ExpMort,
    ExpRemv,
}

impl Canonical for EvalType {
    fn to_value(&self) -> Value {
        unit_variant(match self {
            Self::ExpCurr => "ExpCurr",
            Self::ExpGrow => "ExpGrow",
            Self::ExpMort => "ExpMort",
            Self::ExpRemv => "ExpRemv",
        })
    }
    fn from_value(v: &Value) -> Result<Self, Error> {
        match v.as_str() {
            Some("ExpCurr") => Ok(Self::ExpCurr),
            Some("ExpGrow") => Ok(Self::ExpGrow),
            Some("ExpMort") => Ok(Self::ExpMort),
            Some("ExpRemv") => Ok(Self::ExpRemv),
            _ => Err(Error::new(0, "unknown EvalType")),
        }
    }
}

/// One BD-099 state capture pinned inside a `FiaPairCorpus` or `FiaHoldoutManifest`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FiaSnapshotRef {
    pub state: StateCode,
    pub source: SourceId,
    pub release: String,
    pub content_sha256: Sha256,
}

impl FiaSnapshotRef {
    pub fn validate(&self) -> Result<(), Error> {
        self.state.validate()?;
        SourceId::from_value(&self.source.to_value())?;
        if self.release.is_empty() {
            return Err(Error::new(0, "FiaSnapshotRef.release must be nonempty"));
        }
        Ok(())
    }
}

impl Canonical for FiaSnapshotRef {
    fn to_value(&self) -> Value {
        obj([
            ("content_sha256", self.content_sha256.to_value()),
            ("release", self.release.to_value()),
            ("source", self.source.to_value()),
            ("state", self.state.to_value()),
        ])
    }
    fn from_value(v: &Value) -> Result<Self, Error> {
        require_fields(v, &["content_sha256", "release", "source", "state"])?;
        let out = Self {
            state: StateCode::from_value(v.get("state").expect("checked"))?,
            source: SourceId::from_value(v.get("source").expect("checked"))?,
            release: String::from_value(v.get("release").expect("checked"))?,
            content_sha256: Sha256::from_value(v.get("content_sha256").expect("checked"))?,
        };
        out.validate()?;
        Ok(out)
    }
}

fn validate_snapshots(
    snapshots: &[FiaSnapshotRef],
    declared_sha256: Sha256,
) -> Result<(), Error> {
    for snap in snapshots {
        snap.validate()?;
    }
    for pair in snapshots.windows(2) {
        if pair[0].state >= pair[1].state {
            return Err(Error::new(
                0,
                "snapshots must be strictly sorted by state with no duplicates",
            ));
        }
    }
    let bytes = canonical::to_bytes(&snapshots.to_vec())?;
    let expected = sha256(&bytes);
    if declared_sha256 != expected {
        return Err(Error::new(
            0,
            "snapshot_sha256 does not equal SHA-256 of snapshots P-8 bytes",
        ));
    }
    Ok(())
}

fn validate_evalids(evalids: &[(StateCode, EvalType, u32)]) -> Result<(), Error> {
    let mut seen = BTreeSet::new();
    for (state, eval_type, _) in evalids {
        state.validate()?;
        if !seen.insert((*state, *eval_type)) {
            return Err(Error::new(
                0,
                "duplicate (state, EvalType) in EVALID list",
            ));
        }
    }
    Ok(())
}

fn evalids_to_value(evalids: &[(StateCode, EvalType, u32)]) -> Value {
    Value::Array(
        evalids
            .iter()
            .map(|(st, et, id)| Value::Array(vec![st.to_value(), et.to_value(), id.to_value()]))
            .collect(),
    )
}

fn evalids_from_value(v: &Value) -> Result<Vec<(StateCode, EvalType, u32)>, Error> {
    let rows = v
        .as_array()
        .ok_or_else(|| Error::new(0, "evalids must be an array"))?;
    let mut out = Vec::with_capacity(rows.len());
    for row in rows {
        let elems = row
            .as_array()
            .filter(|a| a.len() == 3)
            .ok_or_else(|| Error::new(0, "evalid entry must be a 3-tuple"))?;
        out.push((
            StateCode::from_value(&elems[0])?,
            EvalType::from_value(&elems[1])?,
            u32::from_value(&elems[2])?,
        ));
    }
    validate_evalids(&out)?;
    Ok(out)
}

/// FIA SITREE record (fixed units: `dbh` in inches, `ht` in feet).
#[derive(Clone, Debug, PartialEq)]
pub struct FiaSiteTree {
    pub species: SpeciesCode,
    pub dbh: QtyValue,
    pub ht: QtyValue,
    pub age_at_dbh_y: u16,
}

impl FiaSiteTree {
    pub fn validate(&self) -> Result<(), Error> {
        check_qty_unit(&self.dbh, FIA_UNIT_INCHES, "FiaSiteTree.dbh")?;
        check_qty_unit(&self.ht, FIA_UNIT_FEET, "FiaSiteTree.ht")?;
        Ok(())
    }

    pub fn new(
        species: SpeciesCode,
        dbh: QtyValue,
        ht: QtyValue,
        age_at_dbh_y: u16,
    ) -> Result<Self, Refusal> {
        let out = Self {
            species,
            dbh,
            ht,
            age_at_dbh_y,
        };
        out.validate()
            .map_err(|_| ref218("data_contract.fia.site_tree"))?;
        Ok(out)
    }
}

impl Canonical for FiaSiteTree {
    fn to_value(&self) -> Value {
        obj([
            ("age_at_dbh_y", self.age_at_dbh_y.to_value()),
            ("dbh", self.dbh.to_value()),
            ("ht", self.ht.to_value()),
            ("species", self.species.to_value()),
        ])
    }
    fn from_value(v: &Value) -> Result<Self, Error> {
        require_fields(v, &["age_at_dbh_y", "dbh", "ht", "species"])?;
        let out = Self {
            species: SpeciesCode::from_value(v.get("species").expect("checked"))?,
            dbh: QtyValue::from_value(v.get("dbh").expect("checked"))?,
            ht: QtyValue::from_value(v.get("ht").expect("checked"))?,
            age_at_dbh_y: u16::from_value(v.get("age_at_dbh_y").expect("checked"))?,
        };
        out.validate()?;
        Ok(out)
    }
}

/// FIA condition record on a remeasured pair (fixed unit: `si_ft` in feet).
#[derive(Clone, Debug, PartialEq)]
pub struct FiaPairCond {
    pub cond_id: u8,
    pub condprop: Ratio,
    pub slope_pct: Known<u16>,
    pub aspect_deg: Known<u16>,
    pub si_ft: Known<QtyValue>,
    pub stdage_y: Known<u16>,
    pub siteclcd: Known<u8>,
    pub fortypcd: u16,
    pub stdorgcd: u8,
    pub trtcd: [u8; 3],
    pub site_trees: Vec<FiaSiteTree>,
}

impl FiaPairCond {
    pub fn validate(&self) -> Result<(), Error> {
        check_known_qty_unit(&self.si_ft, FIA_UNIT_FEET, "FiaPairCond.si_ft")?;
        for tree in &self.site_trees {
            tree.validate()?;
        }
        Ok(())
    }

    pub fn check(self) -> Result<Self, Refusal> {
        self.validate()
            .map_err(|_| ref218("data_contract.fia.pair_cond"))?;
        Ok(self)
    }
}

impl Canonical for FiaPairCond {
    fn to_value(&self) -> Value {
        obj([
            ("aspect_deg", self.aspect_deg.to_value()),
            ("cond_id", self.cond_id.to_value()),
            ("condprop", self.condprop.to_value()),
            ("fortypcd", self.fortypcd.to_value()),
            ("si_ft", self.si_ft.to_value()),
            ("site_trees", self.site_trees.to_value()),
            ("siteclcd", self.siteclcd.to_value()),
            ("slope_pct", self.slope_pct.to_value()),
            ("stdage_y", self.stdage_y.to_value()),
            ("stdorgcd", self.stdorgcd.to_value()),
            (
                "trtcd",
                Value::Array(self.trtcd.iter().map(Canonical::to_value).collect()),
            ),
        ])
    }
    fn from_value(v: &Value) -> Result<Self, Error> {
        require_fields(
            v,
            &[
                "aspect_deg",
                "cond_id",
                "condprop",
                "fortypcd",
                "si_ft",
                "site_trees",
                "siteclcd",
                "slope_pct",
                "stdage_y",
                "stdorgcd",
                "trtcd",
            ],
        )?;
        let trt_arr = v
            .get("trtcd")
            .and_then(Value::as_array)
            .filter(|a| a.len() == 3)
            .ok_or_else(|| Error::new(0, "FiaPairCond.trtcd must be a 3-element array"))?;
        let trtcd = [
            u8::from_value(&trt_arr[0])?,
            u8::from_value(&trt_arr[1])?,
            u8::from_value(&trt_arr[2])?,
        ];
        let out = Self {
            cond_id: u8::from_value(v.get("cond_id").expect("checked"))?,
            condprop: Ratio::from_value(v.get("condprop").expect("checked"))?,
            slope_pct: Known::<u16>::from_value(v.get("slope_pct").expect("checked"))?,
            aspect_deg: Known::<u16>::from_value(v.get("aspect_deg").expect("checked"))?,
            si_ft: Known::<QtyValue>::from_value(v.get("si_ft").expect("checked"))?,
            stdage_y: Known::<u16>::from_value(v.get("stdage_y").expect("checked"))?,
            siteclcd: Known::<u8>::from_value(v.get("siteclcd").expect("checked"))?,
            fortypcd: u16::from_value(v.get("fortypcd").expect("checked"))?,
            stdorgcd: u8::from_value(v.get("stdorgcd").expect("checked"))?,
            trtcd,
            site_trees: Vec::<FiaSiteTree>::from_value(v.get("site_trees").expect("checked"))?,
        };
        out.validate()?;
        Ok(out)
    }
}

/// Tree status at current visit. Rule (B3D-WP-05a-01): `prev_dbh` is `None` iff `Ingrowth`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FiaTreeStatus {
    Survivor,
    Dead,
    Removed,
    Unmatched,
    Ingrowth,
}

impl Canonical for FiaTreeStatus {
    fn to_value(&self) -> Value {
        unit_variant(match self {
            Self::Survivor => "Survivor",
            Self::Dead => "Dead",
            Self::Removed => "Removed",
            Self::Unmatched => "Unmatched",
            Self::Ingrowth => "Ingrowth",
        })
    }
    fn from_value(v: &Value) -> Result<Self, Error> {
        match v.as_str() {
            Some("Survivor") => Ok(Self::Survivor),
            Some("Dead") => Ok(Self::Dead),
            Some("Removed") => Ok(Self::Removed),
            Some("Unmatched") => Ok(Self::Unmatched),
            Some("Ingrowth") => Ok(Self::Ingrowth),
            _ => Err(Error::new(0, "unknown FiaTreeStatus")),
        }
    }
}

/// FS-05 stem censoring classification.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CensoringRecord {
    Uncensored,
    IntervalDetected { lo_y: Ratio, hi_y: Ratio },
    TimedRemoval { removal_y: Ratio },
    UntimedRemoval,
    MissingStatus,
}

impl Canonical for CensoringRecord {
    fn to_value(&self) -> Value {
        match self {
            Self::Uncensored => unit_variant("Uncensored"),
            Self::IntervalDetected { lo_y, hi_y } => variant(
                "IntervalDetected",
                obj([("hi_y", hi_y.to_value()), ("lo_y", lo_y.to_value())]),
            ),
            Self::TimedRemoval { removal_y } => {
                variant("TimedRemoval", obj([("removal_y", removal_y.to_value())]))
            }
            Self::UntimedRemoval => unit_variant("UntimedRemoval"),
            Self::MissingStatus => unit_variant("MissingStatus"),
        }
    }
    fn from_value(v: &Value) -> Result<Self, Error> {
        if let Some(s) = v.as_str() {
            return match s {
                "Uncensored" => Ok(Self::Uncensored),
                "UntimedRemoval" => Ok(Self::UntimedRemoval),
                "MissingStatus" => Ok(Self::MissingStatus),
                _ => Err(Error::new(0, "unknown CensoringRecord unit variant")),
            };
        }
        let fields = v
            .as_object()
            .filter(|f| f.len() == 1)
            .ok_or_else(|| Error::new(0, "CensoringRecord requires one variant"))?;
        match fields[0].0.as_str() {
            "IntervalDetected" => {
                let p = &fields[0].1;
                require_fields(p, &["hi_y", "lo_y"])?;
                Ok(Self::IntervalDetected {
                    lo_y: Ratio::from_value(p.get("lo_y").expect("checked"))?,
                    hi_y: Ratio::from_value(p.get("hi_y").expect("checked"))?,
                })
            }
            "TimedRemoval" => {
                let p = &fields[0].1;
                require_fields(p, &["removal_y"])?;
                Ok(Self::TimedRemoval {
                    removal_y: Ratio::from_value(p.get("removal_y").expect("checked"))?,
                })
            }
            _ => Err(Error::new(0, "unknown CensoringRecord variant")),
        }
    }
}

/// Cause-of-death / status edition metadata.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CauseProtocol {
    pub cause_code: Known<u16>,
    pub status_edition: String,
}

impl Canonical for CauseProtocol {
    fn to_value(&self) -> Value {
        obj([
            ("cause_code", self.cause_code.to_value()),
            ("status_edition", self.status_edition.to_value()),
        ])
    }
    fn from_value(v: &Value) -> Result<Self, Error> {
        require_fields(v, &["cause_code", "status_edition"])?;
        Ok(Self {
            cause_code: Known::<u16>::from_value(v.get("cause_code").expect("checked"))?,
            status_edition: String::from_value(v.get("status_edition").expect("checked"))?,
        })
    }
}

/// DBH height protocol (`ExceptionalHeight.height_m` fixed unit: metres).
#[derive(Clone, Debug, PartialEq)]
pub enum DbhProtocol {
    FiaBreastHeight4_5Ft,
    BcBreastHeight1_3m,
    RootCollar,
    ExceptionalHeight { height_m: QtyValue },
}

impl DbhProtocol {
    pub fn validate(&self) -> Result<(), Error> {
        if let Self::ExceptionalHeight { height_m } = self {
            check_qty_unit(height_m, FIA_UNIT_METRES, "DbhProtocol.height_m")?;
        }
        Ok(())
    }

    pub fn check(self) -> Result<Self, Refusal> {
        self.validate()
            .map_err(|_| ref218("data_contract.fia.dbh_protocol"))?;
        Ok(self)
    }
}

impl Canonical for DbhProtocol {
    fn to_value(&self) -> Value {
        match self {
            Self::FiaBreastHeight4_5Ft => unit_variant("FiaBreastHeight4_5Ft"),
            Self::BcBreastHeight1_3m => unit_variant("BcBreastHeight1_3m"),
            Self::RootCollar => unit_variant("RootCollar"),
            Self::ExceptionalHeight { height_m } => variant(
                "ExceptionalHeight",
                obj([("height_m", height_m.to_value())]),
            ),
        }
    }
    fn from_value(v: &Value) -> Result<Self, Error> {
        if let Some(s) = v.as_str() {
            return match s {
                "FiaBreastHeight4_5Ft" => Ok(Self::FiaBreastHeight4_5Ft),
                "BcBreastHeight1_3m" => Ok(Self::BcBreastHeight1_3m),
                "RootCollar" => Ok(Self::RootCollar),
                _ => Err(Error::new(0, "unknown DbhProtocol unit variant")),
            };
        }
        let fields = v
            .as_object()
            .filter(|f| f.len() == 1)
            .ok_or_else(|| Error::new(0, "DbhProtocol requires one variant"))?;
        match fields[0].0.as_str() {
            "ExceptionalHeight" => {
                let p = &fields[0].1;
                require_fields(p, &["height_m"])?;
                let out = Self::ExceptionalHeight {
                    height_m: QtyValue::from_value(p.get("height_m").expect("checked"))?,
                };
                out.validate()?;
                Ok(out)
            }
            _ => Err(Error::new(0, "unknown DbhProtocol variant")),
        }
    }
}

/// Stem measurement protocol metadata.
#[derive(Clone, Debug, PartialEq)]
pub struct StemMeasurementProtocol {
    pub dbh_protocol: DbhProtocol,
    pub uphill_leaning_rule: String,
    pub bark_basis: String,
    pub age_ref: String,
    pub measured: bool,
}

impl StemMeasurementProtocol {
    pub fn validate(&self) -> Result<(), Error> {
        self.dbh_protocol.validate()
    }
}

impl Canonical for StemMeasurementProtocol {
    fn to_value(&self) -> Value {
        obj([
            ("age_ref", self.age_ref.to_value()),
            ("bark_basis", self.bark_basis.to_value()),
            ("dbh_protocol", self.dbh_protocol.to_value()),
            ("measured", self.measured.to_value()),
            ("uphill_leaning_rule", self.uphill_leaning_rule.to_value()),
        ])
    }
    fn from_value(v: &Value) -> Result<Self, Error> {
        require_fields(
            v,
            &[
                "age_ref",
                "bark_basis",
                "dbh_protocol",
                "measured",
                "uphill_leaning_rule",
            ],
        )?;
        let out = Self {
            dbh_protocol: DbhProtocol::from_value(v.get("dbh_protocol").expect("checked"))?,
            uphill_leaning_rule: String::from_value(
                v.get("uphill_leaning_rule").expect("checked"),
            )?,
            bark_basis: String::from_value(v.get("bark_basis").expect("checked"))?,
            age_ref: String::from_value(v.get("age_ref").expect("checked"))?,
            measured: bool::from_value(v.get("measured").expect("checked"))?,
        };
        out.validate()?;
        Ok(out)
    }
}

/// Remeasured stem record on a `FiaPairRow` (FS-05).
#[derive(Clone, Debug, PartialEq)]
pub struct FiaPairTree {
    pub species: SpeciesCode,
    pub cond_id: u8,
    pub prev_dbh: Option<QtyValue>,
    pub dbh: Known<QtyValue>,
    pub prev_ht: Known<QtyValue>,
    pub ht: Known<QtyValue>,
    pub prev_cr_pct: Known<u8>,
    pub tpa: QtyValue,
    pub condition_ba: QtyValue,
    pub status: FiaTreeStatus,
    pub at_risk_y: Interval<Ratio>,
    pub censoring: CensoringRecord,
    pub cause: CauseProtocol,
    pub meas_protocol: StemMeasurementProtocol,
}

impl FiaPairTree {
    pub fn validate(&self) -> Result<(), Error> {
        let is_ingrowth = self.status == FiaTreeStatus::Ingrowth;
        if self.prev_dbh.is_none() != is_ingrowth {
            return Err(Error::new(
                0,
                "FiaPairTree.prev_dbh must be None iff status is Ingrowth",
            ));
        }
        if let Some(prev) = &self.prev_dbh {
            check_qty_unit(prev, FIA_UNIT_INCHES, "FiaPairTree.prev_dbh")?;
        }
        check_known_qty_unit(&self.dbh, FIA_UNIT_INCHES, "FiaPairTree.dbh")?;
        check_known_qty_unit(&self.prev_ht, FIA_UNIT_FEET, "FiaPairTree.prev_ht")?;
        check_known_qty_unit(&self.ht, FIA_UNIT_FEET, "FiaPairTree.ht")?;
        check_qty_unit(&self.tpa, FIA_UNIT_TREES_PER_ACRE, "FiaPairTree.tpa")?;
        check_qty_unit(
            &self.condition_ba,
            FIA_UNIT_SQFT_PER_ACRE,
            "FiaPairTree.condition_ba",
        )?;
        self.meas_protocol.validate()?;
        Ok(())
    }

    pub fn check(self) -> Result<Self, Refusal> {
        self.validate()
            .map_err(|_| ref218("data_contract.fia.pair_tree"))?;
        Ok(self)
    }
}

impl Canonical for FiaPairTree {
    fn to_value(&self) -> Value {
        obj([
            ("at_risk_y", self.at_risk_y.to_value()),
            ("cause", self.cause.to_value()),
            ("censoring", self.censoring.to_value()),
            ("cond_id", self.cond_id.to_value()),
            ("condition_ba", self.condition_ba.to_value()),
            ("dbh", self.dbh.to_value()),
            ("ht", self.ht.to_value()),
            ("meas_protocol", self.meas_protocol.to_value()),
            ("prev_cr_pct", self.prev_cr_pct.to_value()),
            ("prev_dbh", self.prev_dbh.to_value()),
            ("prev_ht", self.prev_ht.to_value()),
            ("species", self.species.to_value()),
            ("status", self.status.to_value()),
            ("tpa", self.tpa.to_value()),
        ])
    }
    fn from_value(v: &Value) -> Result<Self, Error> {
        require_fields(
            v,
            &[
                "at_risk_y",
                "cause",
                "censoring",
                "cond_id",
                "condition_ba",
                "dbh",
                "ht",
                "meas_protocol",
                "prev_cr_pct",
                "prev_dbh",
                "prev_ht",
                "species",
                "status",
                "tpa",
            ],
        )?;
        let out = Self {
            species: SpeciesCode::from_value(v.get("species").expect("checked"))?,
            cond_id: u8::from_value(v.get("cond_id").expect("checked"))?,
            prev_dbh: Option::<QtyValue>::from_value(v.get("prev_dbh").expect("checked"))?,
            dbh: Known::<QtyValue>::from_value(v.get("dbh").expect("checked"))?,
            prev_ht: Known::<QtyValue>::from_value(v.get("prev_ht").expect("checked"))?,
            ht: Known::<QtyValue>::from_value(v.get("ht").expect("checked"))?,
            prev_cr_pct: Known::<u8>::from_value(v.get("prev_cr_pct").expect("checked"))?,
            tpa: QtyValue::from_value(v.get("tpa").expect("checked"))?,
            condition_ba: QtyValue::from_value(v.get("condition_ba").expect("checked"))?,
            status: FiaTreeStatus::from_value(v.get("status").expect("checked"))?,
            at_risk_y: Interval::<Ratio>::from_value(v.get("at_risk_y").expect("checked"))?,
            censoring: CensoringRecord::from_value(v.get("censoring").expect("checked"))?,
            cause: CauseProtocol::from_value(v.get("cause").expect("checked"))?,
            meas_protocol: StemMeasurementProtocol::from_value(
                v.get("meas_protocol").expect("checked"),
            )?,
        };
        out.validate()?;
        Ok(out)
    }
}

/// Remeasured plot pair row. `id` and `lineage` are opaque 32-byte digests in S0.
#[derive(Clone, Debug, PartialEq)]
pub struct FiaPairRow {
    pub id: Digest32,
    pub lineage: Digest32,
    pub county: Fips,
    pub prev_meas_year: u16,
    pub meas_year: u16,
    pub remper_y: Ratio,
    pub water_mm_y: Known<QtyValue>,
    pub site: Known<CardRef>,
    pub eco_unit: Known<EcoUnitCode>,
    pub conds: Vec<FiaPairCond>,
    pub stems: Vec<FiaPairTree>,
}

impl FiaPairRow {
    pub fn validate(&self) -> Result<(), Error> {
        check_known_qty_unit(&self.water_mm_y, FIA_UNIT_MM_PER_YEAR, "FiaPairRow.water_mm_y")?;
        if let Known::Is(code) = &self.eco_unit {
            EcoUnitCode::from_value(&code.to_value())?;
        }
        for c in &self.conds {
            c.validate()?;
        }
        for s in &self.stems {
            s.validate()?;
        }
        Ok(())
    }

    pub fn check(self) -> Result<Self, Refusal> {
        self.validate()
            .map_err(|_| ref218("data_contract.fia.pair_row"))?;
        Ok(self)
    }
}

impl Canonical for FiaPairRow {
    fn to_value(&self) -> Value {
        obj([
            ("conds", self.conds.to_value()),
            ("county", self.county.to_value()),
            ("eco_unit", self.eco_unit.to_value()),
            ("id", self.id.to_value()),
            ("lineage", self.lineage.to_value()),
            ("meas_year", self.meas_year.to_value()),
            ("prev_meas_year", self.prev_meas_year.to_value()),
            ("remper_y", self.remper_y.to_value()),
            ("site", self.site.to_value()),
            ("stems", self.stems.to_value()),
            ("water_mm_y", self.water_mm_y.to_value()),
        ])
    }
    fn from_value(v: &Value) -> Result<Self, Error> {
        require_fields(
            v,
            &[
                "conds",
                "county",
                "eco_unit",
                "id",
                "lineage",
                "meas_year",
                "prev_meas_year",
                "remper_y",
                "site",
                "stems",
                "water_mm_y",
            ],
        )?;
        let out = Self {
            id: Digest32::from_value(v.get("id").expect("checked"))?,
            lineage: Digest32::from_value(v.get("lineage").expect("checked"))?,
            county: Fips::from_value(v.get("county").expect("checked"))?,
            prev_meas_year: u16::from_value(v.get("prev_meas_year").expect("checked"))?,
            meas_year: u16::from_value(v.get("meas_year").expect("checked"))?,
            remper_y: Ratio::from_value(v.get("remper_y").expect("checked"))?,
            water_mm_y: Known::<QtyValue>::from_value(v.get("water_mm_y").expect("checked"))?,
            site: Known::<CardRef>::from_value(v.get("site").expect("checked"))?,
            eco_unit: Known::<EcoUnitCode>::from_value(v.get("eco_unit").expect("checked"))?,
            conds: Vec::<FiaPairCond>::from_value(v.get("conds").expect("checked"))?,
            stems: Vec::<FiaPairTree>::from_value(v.get("stems").expect("checked"))?,
        };
        out.validate()?;
        Ok(out)
    }
}

/// Pre-outcome holdout manifest row (weather and pair calendar years only).
#[derive(Clone, Debug, PartialEq)]
pub struct FiaEpochEntry {
    pub id: Digest32,
    pub lineage: Digest32,
    pub county: Fips,
    pub prev_meas_year: u16,
    pub meas_year: u16,
    pub water_mm_y: Known<QtyValue>,
}

impl FiaEpochEntry {
    pub fn validate(&self) -> Result<(), Error> {
        check_known_qty_unit(
            &self.water_mm_y,
            FIA_UNIT_MM_PER_YEAR,
            "FiaEpochEntry.water_mm_y",
        )
    }

    pub fn check(self) -> Result<Self, Refusal> {
        self.validate()
            .map_err(|_| ref218("data_contract.fia.epoch_entry"))?;
        Ok(self)
    }
}

impl Canonical for FiaEpochEntry {
    fn to_value(&self) -> Value {
        obj([
            ("county", self.county.to_value()),
            ("id", self.id.to_value()),
            ("lineage", self.lineage.to_value()),
            ("meas_year", self.meas_year.to_value()),
            ("prev_meas_year", self.prev_meas_year.to_value()),
            ("water_mm_y", self.water_mm_y.to_value()),
        ])
    }
    fn from_value(v: &Value) -> Result<Self, Error> {
        require_fields(
            v,
            &[
                "county",
                "id",
                "lineage",
                "meas_year",
                "prev_meas_year",
                "water_mm_y",
            ],
        )?;
        let out = Self {
            id: Digest32::from_value(v.get("id").expect("checked"))?,
            lineage: Digest32::from_value(v.get("lineage").expect("checked"))?,
            county: Fips::from_value(v.get("county").expect("checked"))?,
            prev_meas_year: u16::from_value(v.get("prev_meas_year").expect("checked"))?,
            meas_year: u16::from_value(v.get("meas_year").expect("checked"))?,
            water_mm_y: Known::<QtyValue>::from_value(v.get("water_mm_y").expect("checked"))?,
        };
        out.validate()?;
        Ok(out)
    }
}

/// Pre-outcome holdout slice manifest (§14.8, FMT-FIAPAIR-1).
/// `manifest_digest` = `BLAKE3 derive_key("FMT-FIAPAIR-1")` over P-8 bytes with `manifest_digest` omitted.
#[derive(Clone, Debug, PartialEq)]
pub struct FiaHoldoutManifest {
    pub snapshot_sha256: Sha256,
    pub snapshots: Vec<FiaSnapshotRef>,
    pub train_as_of: ForestTime,
    pub volume_edition: String,
    pub holdout_evalids: Vec<(StateCode, EvalType, u32)>,
    pub entries: Vec<FiaEpochEntry>,
    pub manifest_digest: Digest32,
}

impl FiaHoldoutManifest {
    /// Compute `snapshot_sha256` from sorted state snapshots.
    pub fn compute_snapshot_sha256(snapshots: &[FiaSnapshotRef]) -> Result<Sha256, Refusal> {
        for snap in snapshots {
            snap.validate()
                .map_err(|_| ref218("data_contract.fia.snapshots"))?;
        }
        for pair in snapshots.windows(2) {
            if pair[0].state >= pair[1].state {
                return Err(ref218("data_contract.fia.snapshots.order"));
            }
        }
        let bytes = canonical::to_bytes(&snapshots.to_vec())
            .map_err(|_| ref218("data_contract.fia.snapshots"))?;
        Ok(sha256(&bytes))
    }

    fn body_without_manifest_digest(&self) -> Value {
        obj([
            ("entries", self.entries.to_value()),
            ("holdout_evalids", evalids_to_value(&self.holdout_evalids)),
            ("snapshot_sha256", self.snapshot_sha256.to_value()),
            ("snapshots", self.snapshots.to_value()),
            ("train_as_of", self.train_as_of.to_value()),
            ("volume_edition", self.volume_edition.to_value()),
        ])
    }

    /// Compute `derive_key("FMT-FIAPAIR-1")` over P-8 bytes with `manifest_digest` omitted.
    pub fn compute_manifest_digest(&self) -> Result<Digest32, Refusal> {
        let bytes = canonical::encode(&self.body_without_manifest_digest())
            .map_err(|_| ref218("data_contract.fia.manifest_digest"))?;
        Ok(Digest32::derive(FMT_FIAPAIR_1_DOMAIN, &bytes))
    }

    /// Construct a validated `FiaHoldoutManifest`, deriving `snapshot_sha256` and `manifest_digest`.
    pub fn new(
        snapshots: Vec<FiaSnapshotRef>,
        train_as_of: ForestTime,
        volume_edition: String,
        holdout_evalids: Vec<(StateCode, EvalType, u32)>,
        entries: Vec<FiaEpochEntry>,
    ) -> Result<Self, Refusal> {
        let snapshot_sha256 = Self::compute_snapshot_sha256(&snapshots)?;
        let mut out = Self {
            snapshot_sha256,
            snapshots,
            train_as_of,
            volume_edition,
            holdout_evalids,
            entries,
            manifest_digest: Digest32([0; 32]),
        };
        out.manifest_digest = out.compute_manifest_digest()?;
        out.validate()
            .map_err(|_| ref218("data_contract.fia.holdout_manifest"))?;
        Ok(out)
    }

    pub fn validate(&self) -> Result<(), Error> {
        if self.volume_edition.is_empty() {
            return Err(Error::new(
                0,
                "FiaHoldoutManifest.volume_edition must be nonempty",
            ));
        }
        validate_snapshots(&self.snapshots, self.snapshot_sha256)?;
        validate_evalids(&self.holdout_evalids)?;
        for entry in &self.entries {
            entry.validate()?;
        }
        let body_bytes = canonical::encode(&self.body_without_manifest_digest())?;
        let expected = Digest32::derive(FMT_FIAPAIR_1_DOMAIN, &body_bytes);
        if self.manifest_digest != expected {
            return Err(Error::new(
                0,
                "FiaHoldoutManifest.manifest_digest mismatch",
            ));
        }
        Ok(())
    }

    pub fn to_p8(&self) -> Result<Vec<u8>, Refusal> {
        canonical::to_bytes(self).map_err(|_| ref218("data_contract.fia.holdout_manifest"))
    }

    pub fn from_p8(bytes: &[u8]) -> Result<Self, Refusal> {
        canonical::from_bytes(bytes).map_err(|_| ref218("data_contract.fia.holdout_manifest"))
    }
}

impl Canonical for FiaHoldoutManifest {
    fn to_value(&self) -> Value {
        obj([
            ("entries", self.entries.to_value()),
            ("holdout_evalids", evalids_to_value(&self.holdout_evalids)),
            ("manifest_digest", self.manifest_digest.to_value()),
            ("snapshot_sha256", self.snapshot_sha256.to_value()),
            ("snapshots", self.snapshots.to_value()),
            ("train_as_of", self.train_as_of.to_value()),
            ("volume_edition", self.volume_edition.to_value()),
        ])
    }
    fn from_value(v: &Value) -> Result<Self, Error> {
        require_fields(
            v,
            &[
                "entries",
                "holdout_evalids",
                "manifest_digest",
                "snapshot_sha256",
                "snapshots",
                "train_as_of",
                "volume_edition",
            ],
        )?;
        let out = Self {
            snapshot_sha256: Sha256::from_value(v.get("snapshot_sha256").expect("checked"))?,
            snapshots: Vec::<FiaSnapshotRef>::from_value(v.get("snapshots").expect("checked"))?,
            train_as_of: ForestTime::from_value(v.get("train_as_of").expect("checked"))?,
            volume_edition: String::from_value(v.get("volume_edition").expect("checked"))?,
            holdout_evalids: evalids_from_value(v.get("holdout_evalids").expect("checked"))?,
            entries: Vec::<FiaEpochEntry>::from_value(v.get("entries").expect("checked"))?,
            manifest_digest: Digest32::from_value(v.get("manifest_digest").expect("checked"))?,
        };
        out.validate()?;
        Ok(out)
    }
}

/// FIA pair corpus crossing ingest -> main (FMT-FIAPAIR-1).
#[derive(Clone, Debug, PartialEq)]
pub struct FiaPairCorpus {
    pub snapshot_sha256: Sha256,
    pub snapshots: Vec<FiaSnapshotRef>,
    pub as_of: ForestTime,
    pub volume_edition: String,
    pub evalids: Vec<(StateCode, EvalType, u32)>,
    pub holdout: Digest32,
    pub pairs: Vec<FiaPairRow>,
}

impl FiaPairCorpus {
    /// Compute `snapshot_sha256` from sorted state snapshots.
    pub fn compute_snapshot_sha256(snapshots: &[FiaSnapshotRef]) -> Result<Sha256, Refusal> {
        FiaHoldoutManifest::compute_snapshot_sha256(snapshots)
    }

    /// Construct a validated `FiaPairCorpus`, deriving `snapshot_sha256`.
    pub fn new(
        snapshots: Vec<FiaSnapshotRef>,
        as_of: ForestTime,
        volume_edition: String,
        evalids: Vec<(StateCode, EvalType, u32)>,
        holdout: Digest32,
        pairs: Vec<FiaPairRow>,
    ) -> Result<Self, Refusal> {
        let snapshot_sha256 = Self::compute_snapshot_sha256(&snapshots)?;
        let out = Self {
            snapshot_sha256,
            snapshots,
            as_of,
            volume_edition,
            evalids,
            holdout,
            pairs,
        };
        out.validate()
            .map_err(|_| ref218("data_contract.fia.pair_corpus"))?;
        Ok(out)
    }

    pub fn validate(&self) -> Result<(), Error> {
        if self.volume_edition.is_empty() {
            return Err(Error::new(
                0,
                "FiaPairCorpus.volume_edition must be nonempty",
            ));
        }
        validate_snapshots(&self.snapshots, self.snapshot_sha256)?;
        validate_evalids(&self.evalids)?;
        for row in &self.pairs {
            row.validate()?;
        }
        Ok(())
    }

    pub fn to_p8(&self) -> Result<Vec<u8>, Refusal> {
        canonical::to_bytes(self).map_err(|_| ref218("data_contract.fia.pair_corpus"))
    }

    pub fn from_p8(bytes: &[u8]) -> Result<Self, Refusal> {
        canonical::from_bytes(bytes).map_err(|_| ref218("data_contract.fia.pair_corpus"))
    }

    /// `BLAKE3 derive_key("FMT-FIAPAIR-1")` over the P-8 bytes of this corpus.
    pub fn digest(&self) -> Result<Digest32, Refusal> {
        let bytes = self.to_p8()?;
        Ok(Digest32::derive(FMT_FIAPAIR_1_DOMAIN, &bytes))
    }
}

impl Canonical for FiaPairCorpus {
    fn to_value(&self) -> Value {
        obj([
            ("as_of", self.as_of.to_value()),
            ("evalids", evalids_to_value(&self.evalids)),
            ("holdout", self.holdout.to_value()),
            ("pairs", self.pairs.to_value()),
            ("snapshot_sha256", self.snapshot_sha256.to_value()),
            ("snapshots", self.snapshots.to_value()),
            ("volume_edition", self.volume_edition.to_value()),
        ])
    }
    fn from_value(v: &Value) -> Result<Self, Error> {
        require_fields(
            v,
            &[
                "as_of",
                "evalids",
                "holdout",
                "pairs",
                "snapshot_sha256",
                "snapshots",
                "volume_edition",
            ],
        )?;
        let out = Self {
            snapshot_sha256: Sha256::from_value(v.get("snapshot_sha256").expect("checked"))?,
            snapshots: Vec::<FiaSnapshotRef>::from_value(v.get("snapshots").expect("checked"))?,
            as_of: ForestTime::from_value(v.get("as_of").expect("checked"))?,
            volume_edition: String::from_value(v.get("volume_edition").expect("checked"))?,
            evalids: evalids_from_value(v.get("evalids").expect("checked"))?,
            holdout: Digest32::from_value(v.get("holdout").expect("checked"))?,
            pairs: Vec::<FiaPairRow>::from_value(v.get("pairs").expect("checked"))?,
        };
        out.validate()?;
        Ok(out)
    }
}

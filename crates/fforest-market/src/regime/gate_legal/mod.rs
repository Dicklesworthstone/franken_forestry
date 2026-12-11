//! `GATE-REG-LEGAL-01` (Known answer, M1; §15.8, `BD-182`, `B3D-WP-05b-13`, `B3D-WP-05b-14`,
//! `B3D-WP-05b-24`, `B3D-LEAD-09`).
//!
//! Evaluates 60 hand-authored regime specs (30 legal, 30 illegal) across the six legality
//! families (`order`, `age`, `regeneration_window`, `missing_lawful_exit_or_waste`,
//! `trigger_observability`, `missing_card`) against independent hand-authored dispositions
//! loaded by [`fixtures`] (which imports zero `regime` compiler code).
//!
//! Pure K2 module (zero filesystem or env I/O; embeds frozen fixtures and reviewed library).

pub mod fixtures;

use super::admission::{
    FamilyKillSwitch, KillRegLegalGuard, LegalityFamily, ReviewedLibraryManifest,
    StandTreatmentContext, compile_admit_regime, compile_admit_with_kill_switch,
};
use super::legality::{self, SimEditionTable};
use super::types::{
    Action, Cmp, ObsSource, RegimeCurrency, RegimeSpec, Trigger, read_field,
};
use fforest_core::canonical::{self, Canonical, Value, obj};
use fforest_core::evidence_outcome::KillAssessment;
use fforest_core::ids::{
    Digest32, FamilyDigest, HostId, MemberId, QuantityId, RegimeId, SeriesId, Sha256, SourceRef,
    SupportRef, TruthCommitment, WorldId, WorldKind,
};
use fforest_core::lift::det;
use fforest_core::refusal::{REF_218, Refusal};
use fforest_core::sha256::sha256;
use fforest_core::time::ForestTime;
use fforest_core::units::{EvidenceClass, Interval, Known, QtyValue, RuleEditionId};
use fforest_growth::cards::{
    CardLineage, CardSet, ClimateClassSet, GrowthValidity, InteractionRule, RegimeClassSet,
    ReleaseSupport, ResponseCard, ResponseCardEnvelope, ResponseForm, ResponseTarget, StandFacts,
    StandMetrics, TreatmentKind,
};
use fixtures::{
    DispositionRow, DispositionsTable, GATE_EDITIONS_BYTES, GATE_EDITIONS_DIGEST_HEX,
    load_dispositions, load_rule_texts,
};
use std::collections::{BTreeMap, BTreeSet};
use std::str::FromStr;

/// Frozen reviewed-library manifest (`docs/delivery/gates/GATE-REG-LEGAL-01/library/manifest.json`).
pub const REVIEWED_LIBRARY_MANIFEST_BYTES: &[u8] =
    include_bytes!("../../../../../docs/delivery/gates/GATE-REG-LEGAL-01/library/manifest.json");

/// Six frozen reviewed canonical P-8 `RegimeSpec` files backing `KILL-REG-LEGAL` (`B3D-WP-05b-13`).
pub const REVIEWED_LIBRARY_FILES: [(&str, &[u8]); 6] = [
    (
        "age_legal_01.json",
        include_bytes!("../../../../../docs/delivery/gates/GATE-REG-LEGAL-01/library/age_legal_01.json"),
    ),
    (
        "card_legal_04.json",
        include_bytes!("../../../../../docs/delivery/gates/GATE-REG-LEGAL-01/library/card_legal_04.json"),
    ),
    (
        "mandatory_legal_03.json",
        include_bytes!(
            "../../../../../docs/delivery/gates/GATE-REG-LEGAL-01/library/mandatory_legal_03.json"
        ),
    ),
    (
        "order_legal_01.json",
        include_bytes!(
            "../../../../../docs/delivery/gates/GATE-REG-LEGAL-01/library/order_legal_01.json"
        ),
    ),
    (
        "regen_legal_01.json",
        include_bytes!(
            "../../../../../docs/delivery/gates/GATE-REG-LEGAL-01/library/regen_legal_01.json"
        ),
    ),
    (
        "trigger_legal_01.json",
        include_bytes!(
            "../../../../../docs/delivery/gates/GATE-REG-LEGAL-01/library/trigger_legal_01.json"
        ),
    ),
];

/// Pinned stand class keys for `GATE-REG-LEGAL-01`'s `missing_card` testpit (`B3D-WP-05b-14`).
pub const GATE_CLASS_LOBLOLLY: &str = "loblolly|si60-80|age0-35|planted";
pub const GATE_CLASS_SLASH: &str = "slash|si60-80|age0-35|planted";
pub const GATE_CLIMATE_GULF: &str = "gulf-coastal-plain";
pub const GATE_ACTIVE_MEMBER: &str = "m-fvs-sn-v1";

fn ref_218(locator: &str) -> Refusal {
    Refusal::at(REF_218, locator).expect("registered REF_218")
}

/// One-sided 95% Clopper-Pearson upper bound on misdisposition rate at `0/n` (`BD-182`, §15.8):
/// `1 - 0.05^(1/n)`. For `n = 60`, equals `0.048703...` (`4.9%`).
pub fn legal01_upper_bound_95(n_specs: u32) -> f64 {
    if n_specs == 0 {
        return 1.0;
    }
    1.0 - det::pow(0.05_f64, 1.0_f64 / f64::from(n_specs))
}

/// Deterministic `WorldKind::Sim` used by `GATE-REG-LEGAL-01` (`B3D-WP-05b-13`).
#[allow(clippy::result_large_err)]
pub fn gate_sim_world() -> Result<WorldKind, Refusal> {
    let host = HostId::new("sim-gate-reg-legal").map_err(|_| ref_218("gate_legal.sim_host"))?;
    let truth = TruthCommitment::new(
        FamilyDigest(Digest32::derive("GATE-REG-LEGAL-01", b"family")),
        Digest32::derive("GATE-REG-LEGAL-01", b"truth"),
        Vec::new(),
        host,
    )
    .map_err(|_| ref_218("gate_legal.sim_truth"))?;
    Ok(WorldKind::Sim {
        world: WorldId(Digest32::derive("GATE-REG-LEGAL-01", b"world")),
        truth,
    })
}

/// Load and digest-verify the `GATE-REG-LEGAL-01` synthetic Sim edition table (`B3D-WP-05b-13`).
#[allow(clippy::result_large_err)]
pub fn load_gate_editions() -> Result<SimEditionTable, Refusal> {
    let expected =
        Digest32::from_str(GATE_EDITIONS_DIGEST_HEX).map_err(|_| ref_218("gate_legal.ed_hex"))?;
    SimEditionTable::load_bytes_checked(GATE_EDITIONS_BYTES, expected)
}

/// Load and SHA-256 / `RegimeId` verify the frozen `KILL-REG-LEGAL` reviewed library
/// (`docs/delivery/gates/GATE-REG-LEGAL-01/library/`).
#[allow(clippy::result_large_err)]
pub fn load_reviewed_library() -> Result<ReviewedLibraryManifest, Refusal> {
    let manifest = ReviewedLibraryManifest::from_p8_bytes(REVIEWED_LIBRARY_MANIFEST_BYTES)?;
    if manifest.entries.len() != REVIEWED_LIBRARY_FILES.len() {
        return Err(ref_218("gate_legal.reviewed_library.count_mismatch"));
    }
    for &(file, bytes) in &REVIEWED_LIBRARY_FILES {
        let _ = manifest.verify_entry_bytes(file, bytes)?;
    }
    Ok(manifest)
}

/// Admitted testpit FS-1 response-card set covering `GATE_CLASS_LOBLOLLY` (SitePrep, Herbicide,
/// FertilizeNP, Thin) and `GATE_CLASS_SLASH` (SitePrep only), leaving uncovered class keys,
/// out-of-box age/SI stands, and `Prune` cleanly refused with `FFOREST-REF-143` (`B3D-WP-05b-14`).
#[allow(clippy::result_large_err)]
pub fn gate_card_set() -> Result<CardSet, Refusal> {
    let mut climate = BTreeSet::new();
    climate.insert(GATE_CLIMATE_GULF.to_owned());
    let climate_set = ClimateClassSet(climate);
    let support = SupportRef(Digest32::derive("GATE-REG-LEGAL-01", b"card-support"));
    let release = ReleaseSupport::new(
        vec![(40, 25)],
        Digest32::derive("GATE-REG-LEGAL-01", b"release-fit"),
    )?;
    let source = SourceRef(Digest32::derive("GATE-REG-LEGAL-01", b"assumed-card-source"));
    let active_member =
        MemberId::new(GATE_ACTIVE_MEMBER).map_err(|_| ref_218("gate_legal.active_member"))?;

    let mk_validity = |regimes: &[&str], age_lo: f64, age_hi: f64| -> Result<GrowthValidity, Refusal> {
        let set: BTreeSet<String> = regimes.iter().map(|s| (*s).to_owned()).collect();
        Ok(GrowthValidity {
            site_index: Interval::new(60.0, 80.0)
                .map_err(|_| ref_218("gate_legal.card.si_interval"))?,
            age_y: Interval::new(age_lo, age_hi)
                .map_err(|_| ref_218("gate_legal.card.age_interval"))?,
            dbh_in_max: 24.0,
            ba_ft2_ac: Interval::new(0.0, 220.0)
                .map_err(|_| ref_218("gate_legal.card.ba_interval"))?,
            sdi_max: 450.0,
            release: release.clone(),
            regimes: RegimeClassSet(set),
            climate: climate_set.clone(),
            support,
        })
    };

    let site_prep = ResponseCard::new(
        TreatmentKind::SitePrep,
        ResponseTarget::TotalEffect,
        None,
        InteractionRule::AdditiveBand,
        ResponseForm::SiteIndexShift(2.0),
        Interval::new(0.5, 3.5).map_err(|_| ref_218("gate_legal.card.band"))?,
        25,
        None,
        mk_validity(&[GATE_CLASS_LOBLOLLY, GATE_CLASS_SLASH], 0.0, 2.0)?,
        source,
        EvidenceClass::Assumed,
        None,
    )?;

    let herbicide = ResponseCard::new(
        TreatmentKind::Herbicide,
        ResponseTarget::TotalEffect,
        None,
        InteractionRule::AdditiveBand,
        ResponseForm::SurvivalShift(0.08),
        Interval::new(0.02, 0.12).map_err(|_| ref_218("gate_legal.card.band"))?,
        5,
        None,
        mk_validity(&[GATE_CLASS_LOBLOLLY], 0.0, 5.0)?,
        source,
        EvidenceClass::Assumed,
        None,
    )?;

    let fertilize = ResponseCard::new(
        TreatmentKind::FertilizeNP,
        ResponseTarget::TotalEffect,
        None,
        InteractionRule::AdditiveBand,
        ResponseForm::DdsMultiplierPath(vec![(0, 1.18), (6, 1.0)]),
        Interval::new(1.05, 1.25).map_err(|_| ref_218("gate_legal.card.band"))?,
        8,
        None,
        mk_validity(&[GATE_CLASS_LOBLOLLY], 8.0, 22.0)?,
        source,
        EvidenceClass::Assumed,
        None,
    )?;

    let thin = ResponseCard::new(
        TreatmentKind::Thin,
        ResponseTarget::ResidualOverReference {
            ref_model: active_member,
        },
        None,
        InteractionRule::AdditiveBand,
        ResponseForm::DdsMultiplierPath(vec![(0, 1.12), (5, 1.0)]),
        Interval::new(1.02, 1.18).map_err(|_| ref_218("gate_legal.card.band"))?,
        6,
        None,
        mk_validity(&[GATE_CLASS_LOBLOLLY], 10.0, 22.0)?,
        source,
        EvidenceClass::Assumed,
        None,
    )?;

    let entries = vec![
        ResponseCardEnvelope::new(site_prep, CardLineage::Assumed, Vec::new())?.into_entry()?,
        ResponseCardEnvelope::new(herbicide, CardLineage::Assumed, Vec::new())?.into_entry()?,
        ResponseCardEnvelope::new(fertilize, CardLineage::Assumed, Vec::new())?.into_entry()?,
        ResponseCardEnvelope::new(thin, CardLineage::Assumed, Vec::new())?.into_entry()?,
    ];
    CardSet::new(entries)
}

/// Build the caller-supplied [`StandTreatmentContext`] from a fixture row (`B3D-WP-05b-14`).
#[allow(clippy::result_large_err)]
pub fn stand_context_for_row(row: &DispositionRow) -> Result<StandTreatmentContext, Refusal> {
    let active_member =
        MemberId::new(GATE_ACTIVE_MEMBER).map_err(|_| ref_218("gate_legal.active_member"))?;
    Ok(StandTreatmentContext::new(StandFacts {
        metrics: StandMetrics {
            site_index_ft: Known::Is(row.site_index_ft),
            age_y: Some(row.stand_age_y),
            max_dbh_in: 12.0,
            ba_ft2_ac: 110.0,
            sdi: 260.0,
            regime_class: row.class_key.clone(),
            climate_class: GATE_CLIMATE_GULF.to_owned(),
        },
        removal: None,
        active_member: Some(active_member),
        supports_counterfactual_covariates: true,
        dose: None,
        planting_entries: Vec::new(),
        years_since_treatment: 0,
        prior_applications: Vec::new(),
    }))
}

/// Construct a [`Trigger`] directly from a raw P-8 `Value` without running decode-time
/// observability validation, so illegal `trigger_observability` fixtures reach `legality::check`
/// and trigger `FFOREST-REF-142` inside the checker itself.
#[allow(clippy::result_large_err)]
fn raw_trigger_from_value(value: &Value) -> Result<Trigger, Refusal> {
    let fields = value
        .as_object()
        .filter(|f| f.len() == 1)
        .ok_or_else(|| ref_218("gate_legal.raw_trigger.not_variant"))?;
    match fields[0].0.as_str() {
        "Age" => {
            let age =
                u16::from_value(&fields[0].1).map_err(|_| ref_218("gate_legal.raw_trigger.age"))?;
            Ok(Trigger::Age(age))
        }
        "Date" => {
            let dt = ForestTime::from_value(&fields[0].1)
                .map_err(|_| ref_218("gate_legal.raw_trigger.date"))?;
            Ok(Trigger::Date(dt))
        }
        "Observed" => {
            let obj_val = &fields[0].1;
            let quantity: QuantityId =
                read_field(obj_val, "quantity").map_err(|_| ref_218("gate_legal.raw_trigger.q"))?;
            let op: Cmp =
                read_field(obj_val, "op").map_err(|_| ref_218("gate_legal.raw_trigger.op"))?;
            let at: QtyValue =
                read_field(obj_val, "at").map_err(|_| ref_218("gate_legal.raw_trigger.at"))?;
            let source: ObsSource =
                read_field(obj_val, "source").map_err(|_| ref_218("gate_legal.raw_trigger.src"))?;
            let max_vintage_d: u32 = read_field(obj_val, "max_vintage_d")
                .map_err(|_| ref_218("gate_legal.raw_trigger.vintage"))?;
            Ok(Trigger::Observed {
                quantity,
                op,
                at,
                source,
                max_vintage_d,
            })
        }
        "PriceBand" => {
            let obj_val = &fields[0].1;
            let series: SeriesId = read_field(obj_val, "series")
                .map_err(|_| ref_218("gate_legal.raw_trigger.series"))?;
            let band: Interval<f64> = read_field(obj_val, "band")
                .map_err(|_| ref_218("gate_legal.raw_trigger.band"))?;
            Ok(Trigger::PriceBand { series, band })
        }
        _ => Err(ref_218("gate_legal.raw_trigger.unknown_variant")),
    }
}

#[allow(clippy::result_large_err)]
fn raw_action_from_value(value: &Value) -> Result<Action, Refusal> {
    let fields = value
        .as_object()
        .filter(|f| f.len() == 1)
        .ok_or_else(|| ref_218("gate_legal.raw_action.not_variant"))?;
    if fields[0].0 == "Defer" {
        let until_val = fields[0]
            .1
            .get("until")
            .ok_or_else(|| ref_218("gate_legal.raw_action.defer_until"))?;
        let until = raw_trigger_from_value(until_val)?;
        return Ok(Action::Defer { until });
    }
    Action::from_value(value).map_err(|_| ref_218("gate_legal.raw_action.decode"))
}

/// Convert a fixture row's raw P-8 `spec_value` into a [`RegimeSpec`] while preserving unobservable
/// triggers so `legality::check` evaluates them directly.
#[allow(clippy::result_large_err)]
pub fn spec_from_fixture_row(row: &DispositionRow) -> Result<RegimeSpec, Refusal> {
    let v = &row.spec_value;
    let id: RegimeId = read_field(v, "id").map_err(|_| ref_218("gate_legal.spec.id"))?;
    let edition: RuleEditionId =
        read_field(v, "edition").map_err(|_| ref_218("gate_legal.spec.edition"))?;
    let currency: RegimeCurrency =
        read_field(v, "currency").map_err(|_| ref_218("gate_legal.spec.currency"))?;
    let continuation: Digest32 =
        read_field(v, "continuation").map_err(|_| ref_218("gate_legal.spec.continuation"))?;
    let steps_arr = v
        .get("steps")
        .and_then(Value::as_array)
        .ok_or_else(|| ref_218("gate_legal.spec.steps"))?;
    let mut steps = Vec::with_capacity(steps_arr.len());
    for pair_val in steps_arr {
        let pair = pair_val
            .as_array()
            .filter(|a| a.len() == 2)
            .ok_or_else(|| ref_218("gate_legal.spec.step_pair"))?;
        let trig = raw_trigger_from_value(&pair[0])?;
        let act = raw_action_from_value(&pair[1])?;
        steps.push((trig, act));
    }
    Ok(RegimeSpec {
        id,
        steps,
        edition,
        currency,
        continuation,
    })
}

/// Outcome of evaluating one hand-authored spec against its independent expected disposition.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SpecEvaluation {
    pub spec_id: String,
    pub family: LegalityFamily,
    pub legal: bool,
    pub input_sha256: Sha256,
    pub expected: String,
    pub observed: String,
    pub observed_code: Option<u16>,
    pub exit_code: u8,
    pub matched: bool,
    pub rule_text_locator: String,
}

impl SpecEvaluation {
    pub fn verdict_str(&self) -> &'static str {
        if self.matched { "PASS" } else { "FAIL" }
    }
}

/// Per-family measurement counts for `GATE-REG-LEGAL-01` (§15.8).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FamilyCounts {
    pub total: u32,
    pub legal_accepted: u32,
    pub illegal_refused_right_code: u32,
    pub misdispositions: u32,
}

/// Verdict of `GATE-REG-LEGAL-01`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LegalGateVerdict {
    Pass,
    Fail,
}

impl LegalGateVerdict {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Pass => "Pass",
            Self::Fail => "Fail",
        }
    }
}

/// Full report of a `GATE-REG-LEGAL-01` run.
#[derive(Clone, Debug)]
pub struct GateLegalReport {
    pub dispositions_digest: Digest32,
    pub editions_digest: Digest32,
    pub library_manifest_sha256: Sha256,
    pub total_specs: u32,
    pub legal_specs: u32,
    pub illegal_specs: u32,
    pub matched_specs: u32,
    pub misdispositions: u32,
    pub upper_bound_95: f64,
    pub per_family: BTreeMap<LegalityFamily, FamilyCounts>,
    pub kill_switch: FamilyKillSwitch,
    pub kill_assessments: Vec<(LegalityFamily, KillAssessment)>,
    pub evaluations: Vec<SpecEvaluation>,
    pub verdict: LegalGateVerdict,
}

impl GateLegalReport {
    /// Encode this report's measurements and kill assessments as canonical P-8 JSON.
    #[allow(clippy::result_large_err)]
    pub fn to_p8_results_json(&self) -> Result<String, Refusal> {
        let mut fam_entries = Vec::new();
        for (&fam, c) in &self.per_family {
            fam_entries.push(obj([
                ("family", Value::str(fam.as_str())),
                (
                    "illegal_refused_right_code",
                    u64::from(c.illegal_refused_right_code).to_value(),
                ),
                ("legal_accepted", u64::from(c.legal_accepted).to_value()),
                ("misdispositions", u64::from(c.misdispositions).to_value()),
                ("total", u64::from(c.total).to_value()),
            ]));
        }
        let mut kill_entries = Vec::new();
        for (fam, ka) in &self.kill_assessments {
            kill_entries.push(obj([
                ("disposition", ka.disposition.to_value()),
                ("family", Value::str(fam.as_str())),
                ("kill", Value::str(ka.kill.as_str())),
                ("outcome", ka.outcome.to_value()),
                ("support", ka.support.to_value()),
            ]));
        }
        let doc = obj([
            ("dispositions_digest", self.dispositions_digest.to_value()),
            ("editions_digest", self.editions_digest.to_value()),
            ("illegal_specs", u64::from(self.illegal_specs).to_value()),
            ("kill_assessments", Value::Array(kill_entries)),
            ("legal_specs", u64::from(self.legal_specs).to_value()),
            (
                "library_manifest_sha256",
                self.library_manifest_sha256.to_value(),
            ),
            ("matched_specs", u64::from(self.matched_specs).to_value()),
            (
                "misdispositions",
                u64::from(self.misdispositions).to_value(),
            ),
            ("per_family", Value::Array(fam_entries)),
            ("total_specs", u64::from(self.total_specs).to_value()),
            ("upper_bound_95", self.upper_bound_95.to_value()),
            ("verdict", Value::str(self.verdict.as_str())),
        ]);
        let bytes = canonical::encode(&doc).map_err(|_| ref_218("gate_legal.report.encode"))?;
        String::from_utf8(bytes).map_err(|_| ref_218("gate_legal.report.utf8"))
    }
}

/// Evaluate one disposition row through `legality::check` (or `compile_admit_regime` for
/// `missing_card`) and compare against its hand-authored expectation.
#[allow(clippy::result_large_err)]
pub fn evaluate_row(
    row: &DispositionRow,
    world: &WorldKind,
    editions: &SimEditionTable,
    cards: &CardSet,
) -> Result<SpecEvaluation, Refusal> {
    let family = LegalityFamily::from_name(&row.family)
        .ok_or_else(|| ref_218("gate_legal.unknown_family"))?;
    let spec = spec_from_fixture_row(row)?;
    let input_sha256 = sha256(&row.spec_p8_bytes);

    let res = match family {
        LegalityFamily::MissingCard => {
            let stand = stand_context_for_row(row)?;
            compile_admit_regime(&spec, world, editions, &stand, cards).map(|c| c.receipt)
        }
        LegalityFamily::Order
        | LegalityFamily::Age
        | LegalityFamily::RegenerationWindow
        | LegalityFamily::MissingLawfulExitOrWaste
        | LegalityFamily::TriggerObservability => legality::check(&spec, world, editions),
    };

    let (observed, observed_code, exit_code) = match res {
        Ok(receipt) => {
            if receipt.spec != spec.id
                || receipt.edition != spec.edition
                || receipt.evidence() != EvidenceClass::Assumed
            {
                return Err(ref_218("gate_legal.evaluate_row.invalid_receipt"));
            }
            ("accept".to_owned(), None, 0u8)
        }
        Err(err) => (err.code().to_string(), Some(err.code().0), err.exit().0),
    };

    let matched = if row.legal {
        observed_code.is_none() && exit_code == 0 && row.expected == "accept"
    } else {
        observed_code == row.expected_code
            && exit_code == row.expected_exit
            && observed == row.expected
    };

    Ok(SpecEvaluation {
        spec_id: row.spec_id.clone(),
        family,
        legal: row.legal,
        input_sha256,
        expected: row.expected.clone(),
        observed,
        observed_code,
        exit_code,
        matched,
        rule_text_locator: row.rule_text_locator.clone(),
    })
}

/// Run `GATE-REG-LEGAL-01` over an arbitrary slice of [`DispositionRow`]s (used both by the full
/// 60-spec gate run and by order-invariance / planted-misdisposition tests).
#[allow(clippy::result_large_err)]
pub fn evaluate_table(
    table: &DispositionsTable,
    rows: &[DispositionRow],
) -> Result<GateLegalReport, Refusal> {
    let world = gate_sim_world()?;
    let editions = load_gate_editions()?;
    let cards = gate_card_set()?;
    let _library = load_reviewed_library()?;
    let library_manifest_sha256 = sha256(REVIEWED_LIBRARY_MANIFEST_BYTES);

    let mut per_family: BTreeMap<LegalityFamily, FamilyCounts> = BTreeMap::new();
    for fam in LegalityFamily::ALL {
        per_family.insert(fam, FamilyCounts::default());
    }
    let mut misdisposed_by_family: BTreeMap<LegalityFamily, Vec<String>> = BTreeMap::new();
    let mut kill_switch = FamilyKillSwitch::new();
    let mut evaluations = Vec::with_capacity(rows.len());

    let mut legal_specs = 0u32;
    let mut illegal_specs = 0u32;
    let mut matched_specs = 0u32;
    let mut misdispositions = 0u32;

    for row in rows {
        let ev = evaluate_row(row, &world, &editions, &cards)?;
        let counts = per_family.entry(ev.family).or_default();
        counts.total += 1;
        if ev.legal {
            legal_specs += 1;
        } else {
            illegal_specs += 1;
        }
        if ev.matched {
            matched_specs += 1;
            if ev.legal {
                counts.legal_accepted += 1;
            } else {
                counts.illegal_refused_right_code += 1;
            }
        } else {
            misdispositions += 1;
            counts.misdispositions += 1;
            kill_switch.mark_killed(ev.family);
            misdisposed_by_family
                .entry(ev.family)
                .or_default()
                .push(ev.spec_id.clone());
        }
        evaluations.push(ev);
    }

    let kill_assessments = FamilyKillSwitch::build_kill_assessments(&misdisposed_by_family)?;
    let total_specs = rows.len() as u32;
    let verdict = if total_specs == 60
        && legal_specs == 30
        && illegal_specs == 30
        && matched_specs == 60
        && misdispositions == 0
    {
        LegalGateVerdict::Pass
    } else {
        LegalGateVerdict::Fail
    };

    Ok(GateLegalReport {
        dispositions_digest: table.digest,
        editions_digest: editions.digest,
        library_manifest_sha256,
        total_specs,
        legal_specs,
        illegal_specs,
        matched_specs,
        misdispositions,
        upper_bound_95: legal01_upper_bound_95(total_specs),
        per_family,
        kill_switch,
        kill_assessments,
        evaluations,
        verdict,
    })
}

/// Run the full 60-spec `GATE-REG-LEGAL-01` suite over the embedded hand-authored dispositions.
#[allow(clippy::result_large_err)]
pub fn run_gate_reg_legal() -> Result<GateLegalReport, Refusal> {
    let table = load_dispositions()?;
    evaluate_table(&table, &table.specs)
}

/// Verify that `KILL-REG-LEGAL` disables compilation for a killed family and admits only specs
/// pinned in the frozen reviewed-library manifest (`B3D-WP-05b-13`).
#[allow(clippy::result_large_err)]
pub fn run_killed_family_check(
    family: LegalityFamily,
    in_manifest_spec_id: &str,
    outside_manifest_spec_id: &str,
) -> Result<(), Refusal> {
    let table = load_dispositions()?;
    let world = gate_sim_world()?;
    let editions = load_gate_editions()?;
    let cards = gate_card_set()?;
    let library = load_reviewed_library()?;

    let mut kill_switch = FamilyKillSwitch::new();
    kill_switch.mark_killed(family);
    let guard = KillRegLegalGuard {
        kill_switch: &kill_switch,
        library: &library,
    };

    let in_row = table
        .specs
        .iter()
        .find(|r| r.spec_id == in_manifest_spec_id)
        .ok_or_else(|| ref_218("gate_legal.killed_check.missing_in_spec"))?;
    let out_row = table
        .specs
        .iter()
        .find(|r| r.spec_id == outside_manifest_spec_id)
        .ok_or_else(|| ref_218("gate_legal.killed_check.missing_out_spec"))?;

    let in_spec = spec_from_fixture_row(in_row)?;
    let in_stand = stand_context_for_row(in_row)?;
    let _admitted = compile_admit_with_kill_switch(
        family, &in_spec, &world, &editions, &in_stand, &cards, guard,
    )?;

    let out_spec = spec_from_fixture_row(out_row)?;
    let out_stand = stand_context_for_row(out_row)?;
    let err = compile_admit_with_kill_switch(
        family, &out_spec, &world, &editions, &out_stand, &cards, guard,
    )
    .err()
    .ok_or_else(|| ref_218("gate_legal.killed_check.outside_spec_unexpectedly_ran"))?;
    if err.code().0 != 146 || err.exit().0 != 3 {
        return Err(ref_218("gate_legal.killed_check.wrong_refusal"));
    }
    Ok(())
}

/// Verify every spec in `GATE-REG-LEGAL-01` cites a synthetic Sim edition whose rule-text digest
/// equals the BLAKE3 digest of its hand-authored rule text and whose section locator appears in
/// that rule text (`B3D-WP-05b-13`).
#[allow(clippy::result_large_err)]
pub fn verify_synthetic_edition_bindings() -> Result<usize, Refusal> {
    let table = load_dispositions()?;
    let editions = load_gate_editions()?;
    let rule_texts = load_rule_texts()?;
    let mut text_by_edition = BTreeMap::new();
    for rt in &rule_texts {
        text_by_edition.insert(rt.edition.as_str(), rt);
    }

    for row in &table.specs {
        let ed_id = RuleEditionId(row.edition.clone());
        let spec = spec_from_fixture_row(row)?;
        if spec.edition != ed_id {
            return Err(ref_218("gate_legal.edition_binding.spec_edition_mismatch"));
        }
        if spec.recomputed_id()? != spec.id {
            return Err(ref_218("gate_legal.edition_binding.spec_id_mismatch"));
        }
        let ed = editions
            .get(&ed_id)
            .ok_or_else(|| ref_218("gate_legal.edition_binding.missing_edition"))?;
        if ed.evidence != EvidenceClass::Assumed {
            return Err(ref_218("gate_legal.edition_binding.non_assumed"));
        }
        let rt = text_by_edition
            .get(row.edition.as_str())
            .ok_or_else(|| ref_218("gate_legal.edition_binding.missing_rule_text"))?;
        if ed.rule_text != rt.digest {
            return Err(ref_218("gate_legal.edition_binding.rule_text_digest_mismatch"));
        }
        let Some((loc_ed, loc_sec)) = row.rule_text_locator.split_once('#') else {
            return Err(ref_218("gate_legal.edition_binding.malformed_locator"));
        };
        if loc_ed != row.edition || !rt.text.contains(&format!("[{loc_sec}]")) {
            return Err(ref_218("gate_legal.edition_binding.missing_locator_section"));
        }
    }
    Ok(table.specs.len())
}

/// `GATE-REG-LEGAL-01` ignored gate test (`BD-182`, §15.8):
/// `xtask gate record GATE-REG-LEGAL-01 --milestone M1 --scope testpit:regime-legal-60 --bead BD-182 -- cargo test -p fforest-market --release -- --ignored gate_reg_legal_01`
#[cfg(test)]
#[test]
#[ignore]
pub fn gate_reg_legal_01() {
    let bound_count = verify_synthetic_edition_bindings().expect("edition bindings");
    assert_eq!(bound_count, 60);
    let report = run_gate_reg_legal().expect("GATE-REG-LEGAL-01 execution");
    let results_json = report.to_p8_results_json().expect("P-8 results JSON");

    let mut fam_results = Vec::new();
    for (&fam, c) in &report.per_family {
        fam_results.push(Value::Array(vec![
            Value::str(format!("family_{}", fam.as_str())),
            Value::str(format!(
                "legal={}/5 illegal={}/5 misdispositions={}",
                c.legal_accepted, c.illegal_refused_right_code, c.misdispositions
            )),
            (c.misdispositions == 0 && c.legal_accepted == 5 && c.illegal_refused_right_code == 5)
                .to_value(),
        ]));
    }
    fam_results.push(Value::Array(vec![
        Value::str("total_dispositions"),
        Value::str(format!(
            "{}/{} misdispositions={} upper_bound_95={:.6}",
            report.matched_specs,
            report.total_specs,
            report.misdispositions,
            report.upper_bound_95
        )),
        (report.matched_specs == 60 && report.misdispositions == 0).to_value(),
    ]));
    fam_results.push(Value::Array(vec![
        Value::str("dispositions_and_library_digests"),
        Value::str(format!(
            "dispositions={} editions={} library_manifest_sha256={}",
            report.dispositions_digest.to_hex(),
            report.editions_digest.to_hex(),
            report.library_manifest_sha256.to_hex(),
        )),
        true.to_value(),
    ]));

    let measure = obj([
        ("controls", Value::Array(Vec::new())),
        (
            "inputs",
            Value::Array(vec![
                Value::str("crates/fforest-market/tests/fixtures/gate_reg_legal/dispositions.json"),
                Value::str("crates/fforest-market/tests/fixtures/gate_reg_legal/editions_gate.json"),
                Value::str("crates/fforest-market/tests/fixtures/gate_reg_legal/rule_texts.json"),
                Value::str("docs/delivery/gates/GATE-REG-LEGAL-01/library/manifest.json"),
                Value::str("crates/fforest-market/src/regime/legality.rs"),
                Value::str("crates/fforest-market/src/regime/admission.rs"),
                Value::str("crates/fforest-market/src/regime/gate_legal/mod.rs"),
            ]),
        ),
        ("n", u64::from(report.total_specs).to_value()),
        ("n_eff", Value::Null),
        ("results", Value::Array(fam_results)),
        ("synthetic", true.to_value()),
        (
            "thresholds",
            Value::Array(vec![
                Value::Array(vec![
                    Value::str("dispositions"),
                    Value::str("60/60 (30 legal, 30 illegal, 0 misdispositions)"),
                ]),
                Value::Array(vec![
                    Value::str("upper_bound_95"),
                    Value::str("<= 0.049 (1 - 0.05^(1/60) = 0.048703)"),
                ]),
                Value::Array(vec![
                    Value::str("kill_switch"),
                    Value::str(super::admission::KILL_REG_LEGAL_ID),
                ]),
            ]),
        ),
    ]);
    let measure_bytes = canonical::encode(&measure).expect("canonical measure");
    println!(
        "GATE_MEASURE_JSON:{}",
        String::from_utf8(measure_bytes).expect("utf8")
    );
    println!("GATE_RESULTS_JSON:{results_json}");

    assert_eq!(report.verdict, LegalGateVerdict::Pass);
    assert_eq!(report.matched_specs, 60);
    assert_eq!(report.misdispositions, 0);
    assert!(report.kill_switch.is_empty());
    assert!(report.kill_assessments.is_empty());
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::regime::fmt_regime::{decode_action, encode_action};
    use fforest_core::evidence_outcome::EvidenceOutcome;
    use fforest_core::rand;

    #[test]
    fn legal01_sixty_specs_thirty_thirty() {
        let table = load_dispositions().unwrap();
        assert_eq!(table.gate, "GATE-REG-LEGAL-01");
        assert_eq!(table.digest.to_hex(), fixtures::DISPOSITIONS_DIGEST_HEX);
        assert_eq!(table.specs.len(), 60);
        let legal = table.specs.iter().filter(|r| r.legal).count();
        let illegal = table.specs.iter().filter(|r| !r.legal).count();
        assert_eq!(legal, 30);
        assert_eq!(illegal, 30);
    }

    #[test]
    fn legal01_each_family_present() {
        let table = load_dispositions().unwrap();
        let mut counts: BTreeMap<LegalityFamily, (usize, usize)> = BTreeMap::new();
        for row in &table.specs {
            let fam = LegalityFamily::from_name(&row.family).unwrap();
            let entry = counts.entry(fam).or_insert((0, 0));
            if row.legal {
                entry.0 += 1;
            } else {
                entry.1 += 1;
            }
        }
        assert_eq!(counts.len(), 6);
        for fam in LegalityFamily::ALL {
            assert_eq!(
                counts.get(&fam),
                Some(&(5, 5)),
                "family {} must have 5 legal and 5 illegal specs",
                fam.as_str()
            );
        }
    }

    #[test]
    fn legal01_legal_accepted() {
        let report = run_gate_reg_legal().unwrap();
        let legal_evals: Vec<&SpecEvaluation> =
            report.evaluations.iter().filter(|e| e.legal).collect();
        assert_eq!(legal_evals.len(), 30);
        for ev in legal_evals {
            assert!(
                ev.matched && ev.observed == "accept" && ev.exit_code == 0,
                "legal spec {} failed: observed={} exit={}",
                ev.spec_id,
                ev.observed,
                ev.exit_code
            );
        }
    }

    #[test]
    fn legal01_illegal_family_code_exit3() {
        let report = run_gate_reg_legal().unwrap();
        let illegal_evals: Vec<&SpecEvaluation> =
            report.evaluations.iter().filter(|e| !e.legal).collect();
        assert_eq!(illegal_evals.len(), 30);
        for ev in illegal_evals {
            let expected_code = ev.family.expected_refusal_code();
            assert!(
                ev.matched
                    && ev.observed_code == Some(expected_code)
                    && ev.exit_code == 3,
                "illegal spec {} (family={}) expected FFOREST-REF-{} exit 3, got {} exit {}",
                ev.spec_id,
                ev.family.as_str(),
                expected_code,
                ev.observed,
                ev.exit_code
            );
        }
    }

    #[test]
    fn legal01_mandatory_action_only_cases() {
        let table = load_dispositions().unwrap();
        let report = run_gate_reg_legal().unwrap();
        let by_id: BTreeMap<&str, &SpecEvaluation> = report
            .evaluations
            .iter()
            .map(|e| (e.spec_id.as_str(), e))
            .collect();

        let mandatory_legal: Vec<&DispositionRow> = table
            .specs
            .iter()
            .filter(|r| {
                r.mandatory_action_only
                    && r.family == "missing_lawful_exit_or_waste"
                    && r.legal
            })
            .collect();
        assert!(
            mandatory_legal.len() >= 3,
            "expected >= 3 mandatory-action-only legal cases under 144"
        );
        for row in mandatory_legal {
            let ev = by_id[row.spec_id.as_str()];
            assert!(ev.matched && ev.observed == "accept" && ev.exit_code == 0);
        }

        // Mandatory-action-only without declared waste must refuse 144 (exit 3).
        let no_waste = by_id["mandatory_illegal_03"];
        assert!(no_waste.matched);
        assert_eq!(no_waste.observed_code, Some(144));
        assert_eq!(no_waste.exit_code, 3);
    }

    #[test]
    fn legal01_misdisposition_logs_kill_per_family() {
        let table = load_dispositions().unwrap();
        let mut planted_rows = table.specs.clone();
        // Flip expected dispositions on one order spec and one missing_card spec to simulate
        // compiler misdispositions in two distinct families.
        for row in &mut planted_rows {
            if row.spec_id == "order_legal_01" {
                row.legal = false;
                row.expected = "FFOREST-REF-140".to_owned();
                row.expected_code = Some(140);
                row.expected_exit = 3;
            } else if row.spec_id == "card_illegal_01" {
                row.legal = true;
                row.expected = "accept".to_owned();
                row.expected_code = None;
                row.expected_exit = 0;
            }
        }
        let report = evaluate_table(&table, &planted_rows).unwrap();
        assert_eq!(report.verdict, LegalGateVerdict::Fail);
        assert_eq!(report.misdispositions, 2);
        assert!(report.kill_switch.is_killed(LegalityFamily::Order));
        assert!(report.kill_switch.is_killed(LegalityFamily::MissingCard));
        assert!(!report.kill_switch.is_killed(LegalityFamily::Age));
        assert_eq!(report.kill_assessments.len(), 2);
        for (fam, ka) in &report.kill_assessments {
            assert_eq!(ka.kill.as_str(), super::super::admission::KILL_REG_LEGAL_ID);
            assert_eq!(ka.outcome, EvidenceOutcome::InvalidMechanism);
            assert!(ka.reentry.is_some());
            assert!(matches!(
                fam,
                LegalityFamily::Order | LegalityFamily::MissingCard
            ));
        }
    }

    #[test]
    fn legal01_dispositions_independent_of_compiler() {
        let src = include_str!("fixtures.rs");
        for forbidden in [
            "crate::regime",
            "super::",
            "legality",
            "admission",
            "fmt_regime",
            "RegimeSpec",
        ] {
            // Allow documentation comments to mention concepts, but forbid any code import/use.
            for line in src.lines() {
                let trimmed = line.trim();
                if trimmed.starts_with("//") {
                    continue;
                }
                assert!(
                    !trimmed.contains(forbidden),
                    "fixtures.rs code line must not depend on compiler (`{forbidden}`): {trimmed}"
                );
            }
        }
        let table = load_dispositions().unwrap();
        assert_eq!(table.specs.len(), 60);
    }

    #[test]
    fn legal01_specs_cite_synthetic_editions() {
        let verified = verify_synthetic_edition_bindings().unwrap();
        assert_eq!(verified, 60);
    }

    #[test]
    fn legal01_missing_card_class_key_coverage() {
        let report = run_gate_reg_legal().unwrap();
        let by_id: BTreeMap<&str, &SpecEvaluation> = report
            .evaluations
            .iter()
            .map(|e| (e.spec_id.as_str(), e))
            .collect();

        // No card covers stand's class_key (`longleaf|si50-65|age0-40|natural`).
        let no_class_key = by_id["card_illegal_01"];
        assert!(no_class_key.matched);
        assert_eq!(no_class_key.observed_code, Some(143));
        assert_eq!(no_class_key.exit_code, 3);

        // Class key covered (`loblolly|si60-80|age0-35|planted`), age 26 out of box [10, 22].
        let out_of_age_box = by_id["card_illegal_03"];
        assert!(out_of_age_box.matched);
        assert_eq!(out_of_age_box.observed_code, Some(143));
        assert_eq!(out_of_age_box.exit_code, 3);

        // Class key covered, site index 92 out of box [60, 80].
        let out_of_si_box = by_id["card_illegal_04"];
        assert!(out_of_si_box.matched);
        assert_eq!(out_of_si_box.observed_code, Some(143));
        assert_eq!(out_of_si_box.exit_code, 3);
    }

    #[test]
    fn legal01_plant_steps_name_species() {
        let table = load_dispositions().unwrap();
        let mut total_plant_steps = 0usize;
        for row in &table.specs {
            let spec = spec_from_fixture_row(row).unwrap();
            let mut spec_plants = 0usize;
            for (_, action) in &spec.steps {
                if let Action::Plant { species, tpa, stock } = action {
                    assert!(
                        species.0 > 0,
                        "spec {} Plant must name positive FIA SPCD",
                        row.spec_id
                    );
                    assert!(tpa > &0, "spec {} Plant must have positive TPA", row.spec_id);
                    let encoded = encode_action(action).unwrap();
                    let decoded = decode_action(&encoded).unwrap();
                    assert_eq!(
                        decoded,
                        Action::Plant {
                            species: *species,
                            tpa: *tpa,
                            stock: *stock,
                        }
                    );
                    spec_plants += 1;
                    total_plant_steps += 1;
                }
            }
            assert!(
                spec_plants >= 1,
                "spec {} must contain at least one Plant step with named species",
                row.spec_id
            );
        }
        assert!(total_plant_steps >= 60);
        // Confirm all 60 dispositions remain 60/60 unchanged.
        let report = run_gate_reg_legal().unwrap();
        assert_eq!(report.matched_specs, 60);
    }

    #[test]
    fn legal01_killed_family_runs_only_manifest_specs() {
        // Test across all 6 families: the manifest-pinned spec runs cleanly, while a non-manifest
        // legal spec in the same family is refused FFOREST-REF-146 (exit 3).
        let cases = [
            (LegalityFamily::Order, "order_legal_01", "order_legal_02"),
            (LegalityFamily::Age, "age_legal_01", "age_legal_02"),
            (
                LegalityFamily::RegenerationWindow,
                "regen_legal_01",
                "regen_legal_02",
            ),
            (
                LegalityFamily::MissingLawfulExitOrWaste,
                "mandatory_legal_03",
                "mandatory_legal_04",
            ),
            (
                LegalityFamily::TriggerObservability,
                "trigger_legal_01",
                "trigger_legal_02",
            ),
            (LegalityFamily::MissingCard, "card_legal_04", "card_legal_01"),
        ];
        for (fam, in_manifest, outside_manifest) in cases {
            run_killed_family_check(fam, in_manifest, outside_manifest).unwrap_or_else(|e| {
                panic!(
                    "killed family check failed for {} ({in_manifest} vs {outside_manifest}): {e}",
                    fam.as_str()
                )
            });
        }
    }

    #[test]
    fn legal01_bound_kat() {
        let bound = legal01_upper_bound_95(60);
        assert!(
            (bound - 0.048_703).abs() < 1e-6,
            "1 - 0.05^(1/60) expected 0.048703, got {bound:.9}"
        );
    }

    #[test]
    fn legal01_order_invariance_property() {
        let table = load_dispositions().unwrap();
        let baseline = evaluate_table(&table, &table.specs).unwrap();
        let base_map: BTreeMap<&str, &SpecEvaluation> = baseline
            .evaluations
            .iter()
            .map(|e| (e.spec_id.as_str(), e))
            .collect();

        let (_, key) = rand::seed_root("bd182/order-invariance", 1);
        for rep in 0u64..32 {
            let mut shuffled = table.specs.clone();
            for i in (1..shuffled.len()).rev() {
                let words = rand::draw(&key, rep * 100 + i as u64);
                let j = (words[0] as usize) % (i + 1);
                shuffled.swap(i, j);
            }
            let run = evaluate_table(&table, &shuffled).unwrap();
            assert_eq!(run.verdict, baseline.verdict);
            assert_eq!(run.matched_specs, baseline.matched_specs);
            assert_eq!(run.misdispositions, baseline.misdispositions);
            assert_eq!(run.per_family, baseline.per_family);
            for ev in &run.evaluations {
                let b = base_map[ev.spec_id.as_str()];
                assert_eq!(ev, b, "order drift on {} at rep={rep}", ev.spec_id);
            }
        }
    }

    #[test]
    fn legal01_killed_family_blocks_cross_family_manifest_spec() {
        let table = load_dispositions().unwrap();
        let world = gate_sim_world().unwrap();
        let editions = load_gate_editions().unwrap();
        let cards = gate_card_set().unwrap();
        let library = load_reviewed_library().unwrap();

        let mut kill_switch = FamilyKillSwitch::new();
        kill_switch.mark_killed(LegalityFamily::Age);
        let guard = KillRegLegalGuard {
            kill_switch: &kill_switch,
            library: &library,
        };

        // `order_legal_01` is in the reviewed manifest for `order`, NOT `age`:
        // submitting it under killed family `age` must refuse FFOREST-REF-146 (exit 3).
        let order_row = table
            .specs
            .iter()
            .find(|r| r.spec_id == "order_legal_01")
            .unwrap();
        let order_spec = spec_from_fixture_row(order_row).unwrap();
        let stand = stand_context_for_row(order_row).unwrap();
        let err = compile_admit_with_kill_switch(
            LegalityFamily::Age,
            &order_spec,
            &world,
            &editions,
            &stand,
            &cards,
            guard,
        )
        .unwrap_err();
        assert_eq!(err.code().0, 146);
        assert_eq!(err.exit().0, 3);
    }

    #[test]
    fn legal01_missing_age_not_fabricated_on_observed_trigger() {
        let table = load_dispositions().unwrap();
        let world = gate_sim_world().unwrap();
        let editions = load_gate_editions().unwrap();
        let cards = gate_card_set().unwrap();

        let trig_row = table
            .specs
            .iter()
            .find(|r| r.spec_id == "trigger_legal_01")
            .unwrap();
        let spec = spec_from_fixture_row(trig_row).unwrap();
        let mut stand = stand_context_for_row(trig_row).unwrap();
        // Stand has no live planted/natural cohort age (`age_y = None`): must refuse 143
        // (`BoxEdge::AgeMissing`), never fabricate `window.min_y`.
        stand.stand_facts.metrics.age_y = None;

        let err = compile_admit_regime(&spec, &world, &editions, &stand, &cards).unwrap_err();
        assert_eq!(err.code().0, 143);
        assert_eq!(err.exit().0, 3);
    }

    #[test]
    fn legal01_kill_assessment_order_invariant_multi_spec() {
        let mut m1 = BTreeMap::new();
        m1.insert(
            LegalityFamily::Order,
            vec!["order_legal_01".to_owned(), "order_legal_02".to_owned()],
        );
        let mut m2 = BTreeMap::new();
        m2.insert(
            LegalityFamily::Order,
            vec!["order_legal_02".to_owned(), "order_legal_01".to_owned()],
        );
        let a1 = FamilyKillSwitch::build_kill_assessments(&m1).unwrap();
        let a2 = FamilyKillSwitch::build_kill_assessments(&m2).unwrap();
        assert_eq!(a1.len(), 1);
        assert_eq!(a1[0].1.support, a2[0].1.support);
        assert_eq!(a1[0].1.disposition, a2[0].1.disposition);
    }
}

//! §15.4–§15.6 regime legality checker and frozen synthetic Sim edition table (`BD-180`,
//! `ADR-REG-02`, `ADR-REG-05`, `INV-REG-1`, `INV-REG-2`, `INV-REG-3`, `B3D-WP-05b-13`).
//!
//! Checks every `RegimeSpec` against its rule edition before any cash line exists, enforcing:
//! - `FFOREST-REF-146` (`RuleEditionUnknown`, exit 3): unknown edition or synthetic edition outside
//!   `WorldKind::Sim`;
//! - `FFOREST-REF-142` (`TriggerUnobservable`, exit 3): unobservable quantity, unsupported source,
//!   zero `max_vintage_d`, or sealed-truth trigger;
//! - `FFOREST-REF-218` (`MalformedInput`, exit 2): wrong `Observed.at` unit or tampered `spec.id`;
//! - `FFOREST-REF-140` (`IllegalActionSequence`, exit 3): non-monotone sequence, infeasible age
//!   window, harvest/thin before establishment, unlawful `Defer` where hold is illegal, or
//!   zero-dose planting / invalid retention share;
//! - `FFOREST-REF-141` (`RegenerationOmitted`, exit 3): missing or overdue `Regenerate` after
//!   `FinalHarvest`;
//! - `FFOREST-REF-144` (`MissingHoldColumn`, exit 3): missing lawful hold/defer outside option
//!   where hold is lawful, missing mandatory harvest where hold is illegal, or missing
//!   `WastePolicy` on `FinalHarvest`.
//!
//! Violations are returned in a fixed deterministic precedence (`146 < 142 < 218 < 140 < 141 < 144`)
//! independent of check evaluation order.

use super::fmt_regime::{FMT_REGIME_1_CHECKS_DOMAIN, FMT_REGIME_1_EDITIONS_SIM_DOMAIN};
use super::types::{
    Action, LegalityReceipt, RegimeSpec, ThinTarget, Trigger, read_field, validate_trigger,
};
use fforest_core::canonical::{self, Canonical, Error as CanonicalError, Value, obj, require_fields};
use fforest_core::ids::{Digest32, WorldKind};
use fforest_core::refusal::{REF_140, REF_141, REF_144, REF_146, REF_218, Refusal};
use fforest_core::time::ForestTime;
use fforest_core::units::{EvidenceClass, RuleEditionId};
use std::collections::BTreeMap;
use std::str::FromStr;

/// Frozen canonical P-8 JSON table of M0–M1 synthetic Sim editions (`B3D-WP-05b-13`).
pub const SIM_EDITIONS_BYTES: &[u8] = include_bytes!("editions_sim.json");

/// Pinned `Digest32::derive("FMT-REGIME-1/editions-sim", SIM_EDITIONS_BYTES)` hex digest.
pub const SIM_EDITIONS_DIGEST_HEX: &str =
    "46b2730e0166969d9f6a2f89a280d81bf6208a2a45fd4179d3532182e0b62d70";

/// Default synthetic Sim edition where hold/defer is lawful and regeneration is due within 3 years.
pub const SIM_EDITION_DEFAULT: &str = "sim:gulf-south-default:v1";
/// Synthetic Sim edition where hold/defer is illegal and mandatory harvest + waste satisfies 144.
pub const SIM_EDITION_MANDATORY_SALVAGE: &str = "sim:gulf-south-mandatory-salvage:v1";
/// Synthetic Sim edition with a stricter 1-year regeneration window.
pub const SIM_EDITION_STRICT_REGEN: &str = "sim:gulf-south-strict-regen:v1";

fn ref_140(locator: &str) -> Refusal {
    Refusal::at(REF_140, locator).expect("registered REF_140")
}

fn ref_141(locator: &str) -> Refusal {
    Refusal::at(REF_141, locator).expect("registered REF_141")
}

fn ref_144(locator: &str) -> Refusal {
    Refusal::at(REF_144, locator).expect("registered REF_144")
}

fn ref_146(locator: &str) -> Refusal {
    Refusal::at(REF_146, locator).expect("registered REF_146")
}

fn ref_218(locator: &str) -> Refusal {
    Refusal::at(REF_218, locator).expect("registered REF_218")
}

/// One synthetic Sim rule edition (`B3D-WP-05b-13`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SyntheticEdition {
    pub id: RuleEditionId,
    pub rule_text: Digest32,
    pub evidence: EvidenceClass,
    pub hold_lawful: bool,
    pub regen_required_within_d: Option<u32>,
    pub min_thin_age_y: u16,
    pub min_harvest_age_y: u16,
    pub max_rotation_age_y: u16,
}

impl Canonical for SyntheticEdition {
    fn to_value(&self) -> Value {
        let regen_val = match self.regen_required_within_d {
            Some(d) => d.to_value(),
            None => Value::Null,
        };
        obj([
            ("evidence", self.evidence.to_value()),
            ("hold_lawful", self.hold_lawful.to_value()),
            ("id", self.id.to_value()),
            ("max_rotation_age_y", self.max_rotation_age_y.to_value()),
            ("min_harvest_age_y", self.min_harvest_age_y.to_value()),
            ("min_thin_age_y", self.min_thin_age_y.to_value()),
            ("regen_required_within_d", regen_val),
            ("rule_text", self.rule_text.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        require_fields(
            value,
            &[
                "evidence",
                "hold_lawful",
                "id",
                "max_rotation_age_y",
                "min_harvest_age_y",
                "min_thin_age_y",
                "regen_required_within_d",
                "rule_text",
            ],
        )?;
        let regen_raw = value.get("regen_required_within_d").expect("required");
        let regen_required_within_d = if matches!(regen_raw, Value::Null) {
            None
        } else {
            Some(u32::from_value(regen_raw)?)
        };
        Ok(Self {
            id: read_field(value, "id")?,
            rule_text: read_field(value, "rule_text")?,
            evidence: read_field(value, "evidence")?,
            hold_lawful: read_field(value, "hold_lawful")?,
            regen_required_within_d,
            min_thin_age_y: read_field(value, "min_thin_age_y")?,
            min_harvest_age_y: read_field(value, "min_harvest_age_y")?,
            max_rotation_age_y: read_field(value, "max_rotation_age_y")?,
        })
    }
}

/// Digest-verified table of synthetic Sim rule editions (`B3D-WP-05b-13`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SimEditionTable {
    pub rows: BTreeMap<RuleEditionId, SyntheticEdition>,
    pub digest: Digest32,
}

impl SimEditionTable {
    /// Expected pinned BLAKE3 digest of [`SIM_EDITIONS_BYTES`].
    pub fn pinned_digest() -> Digest32 {
        Digest32::from_str(SIM_EDITIONS_DIGEST_HEX).expect("valid pinned SIM_EDITIONS_DIGEST_HEX")
    }

    /// Load and digest-verify the embedded `regime/editions_sim.json` table.
    #[allow(clippy::result_large_err)]
    pub fn load_builtin() -> Result<Self, Refusal> {
        Self::load_bytes_checked(SIM_EDITIONS_BYTES, Self::pinned_digest())
    }

    /// Load a synthetic Sim edition table from canonical P-8 bytes, refusing `FFOREST-REF-218`
    /// if the bytes fail the pinned digest check, canonical P-8 check, or `Assumed`-only rule.
    #[allow(clippy::result_large_err)]
    pub fn load_bytes_checked(bytes: &[u8], expected_digest: Digest32) -> Result<Self, Refusal> {
        let actual = Digest32::derive(FMT_REGIME_1_EDITIONS_SIM_DOMAIN, bytes);
        if actual != expected_digest {
            return Err(ref_218("regime.editions.digest_mismatch"));
        }
        let val = canonical::decode(bytes).map_err(|_| ref_218("regime.editions.decode"))?;
        let arr = val
            .as_array()
            .ok_or_else(|| ref_218("regime.editions.not_array"))?;
        let mut rows = BTreeMap::new();
        for item in arr {
            let row =
                SyntheticEdition::from_value(item).map_err(|_| ref_218("regime.editions.row"))?;
            if row.evidence != EvidenceClass::Assumed {
                return Err(ref_218("regime.editions.non_assumed_evidence"));
            }
            if row.min_thin_age_y > row.max_rotation_age_y
                || row.min_harvest_age_y > row.max_rotation_age_y
            {
                return Err(ref_218("regime.editions.invalid_age_bounds"));
            }
            if rows.insert(row.id.clone(), row).is_some() {
                return Err(ref_218("regime.editions.duplicate_id"));
            }
        }
        if rows.is_empty() {
            return Err(ref_218("regime.editions.empty"));
        }
        Ok(Self {
            rows,
            digest: actual,
        })
    }

    /// Look up one synthetic edition by [`RuleEditionId`].
    pub fn get(&self, id: &RuleEditionId) -> Option<&SyntheticEdition> {
        self.rows.get(id)
    }
}

/// Independent legality-check axes used to enforce fixed refusal precedence regardless of
/// evaluation order (`BD-180` property test).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum CheckKind {
    Edition,
    Triggers,
    SpecId,
    Sequence,
    Regeneration,
    HoldOrWaste,
}

impl CheckKind {
    pub const CANONICAL_ORDER: [Self; 6] = [
        Self::Edition,
        Self::Triggers,
        Self::SpecId,
        Self::Sequence,
        Self::Regeneration,
        Self::HoldOrWaste,
    ];
}

/// Fixed refusal precedence rank: `146 < 142 < 218 < 140 < 141 < 144`.
fn precedence_rank(refusal: &Refusal) -> u8 {
    match refusal.code().0 {
        146 => 0,
        142 => 1,
        218 => 2,
        140 => 3,
        141 => 4,
        144 => 5,
        _ => 255,
    }
}

fn world_kind_tag(world: &WorldKind) -> &'static str {
    match world {
        WorldKind::Sim { .. } => "Sim",
        WorldKind::Replay { .. } => "Replay",
        WorldKind::Shadow { .. } => "Shadow",
        WorldKind::Real { .. } => "Real",
    }
}

#[allow(clippy::result_large_err)]
fn check_edition<'a>(
    spec: &RegimeSpec,
    world: &WorldKind,
    editions: &'a SimEditionTable,
) -> Result<&'a SyntheticEdition, Refusal> {
    if !matches!(world, WorldKind::Sim { .. }) {
        return Err(ref_146("regime.legality.synthetic_edition_sim_only"));
    }
    let Some(ed) = editions.get(&spec.edition) else {
        return Err(ref_146("regime.legality.unknown_rule_edition"));
    };
    if ed.evidence != EvidenceClass::Assumed {
        return Err(ref_146("regime.legality.non_assumed_synthetic_edition"));
    }
    Ok(ed)
}

fn check_triggers(spec: &RegimeSpec) -> Vec<Refusal> {
    let mut errs = Vec::new();
    for (trig, act) in &spec.steps {
        if let Err(r) = validate_trigger(trig) {
            errs.push(r);
        }
        if let Action::Defer { until } = act
            && let Err(r) = validate_trigger(until)
        {
            errs.push(r);
        }
    }
    errs
}

fn check_spec_id(spec: &RegimeSpec) -> Option<Refusal> {
    match spec.recomputed_id() {
        Ok(expected) if expected == spec.id => None,
        Ok(_) => Some(ref_218("regime.legality.spec_id_mismatch")),
        Err(r) => Some(r),
    }
}

fn check_sequence(spec: &RegimeSpec, edition: &SyntheticEdition) -> Option<Refusal> {
    if spec.steps.is_empty() {
        return Some(ref_140("regime.legality.empty_steps"));
    }
    let mut prev_age: Option<u16> = None;
    let mut prev_date: Option<ForestTime> = None;
    let mut established = false;

    for (trig, act) in &spec.steps {
        match trig {
            Trigger::Age(age) => {
                if let Some(prev) = prev_age
                    && *age < prev
                {
                    return Some(ref_140("regime.legality.nonmonotone_age"));
                }
                prev_age = Some(*age);
            }
            Trigger::Date(dt) => {
                if let Some(prev) = prev_date
                    && *dt < prev
                {
                    return Some(ref_140("regime.legality.nonmonotone_date"));
                }
                prev_date = Some(*dt);
            }
            Trigger::Observed { .. } | Trigger::PriceBand { .. } => {}
        }

        match act {
            Action::SitePrep { .. } | Action::Herbicide { .. } | Action::Fertilize { .. } => {}
            Action::Plant { tpa, .. } => {
                if *tpa == 0 {
                    return Some(ref_140("regime.legality.zero_plant_tpa"));
                }
                established = true;
            }
            Action::Regenerate { within_d, .. } => {
                if *within_d == 0 {
                    return Some(ref_140("regime.legality.zero_regen_window"));
                }
                established = true;
            }
            Action::Thin {
                window, target, ..
            } => {
                if !established {
                    return Some(ref_140("regime.legality.thin_before_establishment"));
                }
                if window.min_y > window.max_y
                    || window.min_y < edition.min_thin_age_y
                    || window.max_y > edition.max_rotation_age_y
                {
                    return Some(ref_140("regime.legality.thin_window_infeasible"));
                }
                if let Trigger::Age(age) = trig
                    && !window.contains(*age)
                {
                    return Some(ref_140("regime.legality.thin_age_outside_window"));
                }
                if let ThinTarget::RemovalSharePermille(p) = target
                    && (*p == 0 || *p > 1000)
                {
                    return Some(ref_140("regime.legality.thin_share_out_of_range"));
                }
            }
            Action::Prune { lift_ft } => {
                if !established || *lift_ft == 0 {
                    return Some(ref_140("regime.legality.invalid_prune"));
                }
            }
            Action::Defer { .. } => {
                if !edition.hold_lawful {
                    return Some(ref_140("regime.legality.unlawful_defer_under_edition"));
                }
            }
            Action::FinalHarvest { window, .. } => {
                if !established {
                    return Some(ref_140("regime.legality.harvest_before_establishment"));
                }
                if window.min_y > window.max_y
                    || window.min_y < edition.min_harvest_age_y
                    || window.max_y > edition.max_rotation_age_y
                {
                    return Some(ref_140("regime.legality.harvest_window_infeasible"));
                }
                if let Trigger::Age(age) = trig
                    && !window.contains(*age)
                {
                    return Some(ref_140("regime.legality.harvest_age_outside_window"));
                }
                established = false;
            }
            Action::Retain { share_permille, .. } => {
                if *share_permille == 0 || *share_permille > 1000 {
                    return Some(ref_140("regime.legality.retain_share_out_of_range"));
                }
            }
        }
    }
    None
}

fn check_regeneration(spec: &RegimeSpec, edition: &SyntheticEdition) -> Option<Refusal> {
    let max_d = edition.regen_required_within_d?;
    let mut pending_regen = false;
    for (_, act) in &spec.steps {
        match act {
            Action::FinalHarvest { .. } => {
                if pending_regen {
                    return Some(ref_141("regime.legality.repeated_harvest_without_regen"));
                }
                pending_regen = true;
            }
            Action::Regenerate { within_d, .. } if pending_regen => {
                if *within_d > max_d {
                    return Some(ref_141("regime.legality.regen_window_exceeds_edition"));
                }
                pending_regen = false;
            }
            _ => {}
        }
    }
    if pending_regen {
        return Some(ref_141("regime.legality.regeneration_omitted"));
    }
    None
}

fn check_hold_or_waste(spec: &RegimeSpec, edition: &SyntheticEdition) -> Option<Refusal> {
    let mut has_defer = false;
    let mut has_mandatory_harvest = false;
    for (_, act) in &spec.steps {
        match act {
            Action::Defer { .. } => has_defer = true,
            Action::FinalHarvest { waste, .. } => {
                if waste.is_none() {
                    return Some(ref_144("regime.legality.missing_waste_policy"));
                }
                has_mandatory_harvest = true;
            }
            _ => {}
        }
    }
    if edition.hold_lawful {
        if !has_defer {
            return Some(ref_144("regime.legality.missing_lawful_hold_option"));
        }
    } else if !has_mandatory_harvest {
        return Some(ref_144("regime.legality.missing_mandatory_action_with_waste"));
    }
    None
}

/// Evaluate legality checks in the supplied `order`, returning the highest-precedence refusal
/// (`146 < 142 < 218 < 140 < 141 < 144`) or an admitted [`LegalityReceipt`].
#[allow(clippy::result_large_err)]
pub(crate) fn check_with_order(
    spec: &RegimeSpec,
    world: &WorldKind,
    editions: &SimEditionTable,
    order: &[CheckKind; 6],
) -> Result<LegalityReceipt, Refusal> {
    let resolved_edition = check_edition(spec, world, editions).ok();
    let mut findings: Vec<(u8, Refusal)> = Vec::new();

    for &kind in order {
        match kind {
            CheckKind::Edition => {
                if let Err(r) = check_edition(spec, world, editions) {
                    findings.push((precedence_rank(&r), r));
                }
            }
            CheckKind::Triggers => {
                for r in check_triggers(spec) {
                    findings.push((precedence_rank(&r), r));
                }
            }
            CheckKind::SpecId => {
                if let Some(r) = check_spec_id(spec) {
                    findings.push((precedence_rank(&r), r));
                }
            }
            CheckKind::Sequence => {
                if let Some(ed) = resolved_edition
                    && let Some(r) = check_sequence(spec, ed)
                {
                    findings.push((precedence_rank(&r), r));
                }
            }
            CheckKind::Regeneration => {
                if let Some(ed) = resolved_edition
                    && let Some(r) = check_regeneration(spec, ed)
                {
                    findings.push((precedence_rank(&r), r));
                }
            }
            CheckKind::HoldOrWaste => {
                if let Some(ed) = resolved_edition
                    && let Some(r) = check_hold_or_waste(spec, ed)
                {
                    findings.push((precedence_rank(&r), r));
                }
            }
        }
    }

    if !findings.is_empty() {
        findings.sort_by_key(|(rank, r)| (*rank, r.code().0));
        return Err(findings.remove(0).1);
    }

    let ed = resolved_edition.expect("edition check passed");
    let check_summary = obj([
        ("edition", ed.id.to_value()),
        ("editions_digest", editions.digest.to_value()),
        ("evidence", ed.evidence.to_value()),
        ("rule_text", ed.rule_text.to_value()),
        ("spec", spec.id.to_value()),
        ("steps", (spec.steps.len() as u64).to_value()),
        ("world", Value::str(world_kind_tag(world))),
    ]);
    let summary_bytes =
        canonical::encode(&check_summary).map_err(|_| ref_218("regime.legality.checks_encode"))?;
    let checks = Digest32::derive(FMT_REGIME_1_CHECKS_DOMAIN, &summary_bytes);

    Ok(LegalityReceipt::new_admitted(
        spec.id,
        spec.edition.clone(),
        checks,
        ed.evidence.clone(),
    ))
}

/// Check legality of a [`RegimeSpec`] against `world` and `editions` before any cash line exists
/// (`ADR-REG-02`, `INV-REG-1`, `BD-180`).
#[allow(clippy::result_large_err)]
pub fn check(
    spec: &RegimeSpec,
    world: &WorldKind,
    editions: &SimEditionTable,
) -> Result<LegalityReceipt, Refusal> {
    check_with_order(spec, world, editions, &CheckKind::CANONICAL_ORDER)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::regime::fmt_regime::{
        FmtRegimeBundle, decode_bundle, decode_spec, decode_trigger, encode_action, encode_bundle,
        encode_column_digest, encode_receipt, encode_spec, encode_trigger, receipt_digest,
        decode_action, decode_column_digest, decode_receipt,
    };
    use crate::regime::types::{
        AdmittedRegimeCashLine, AgeWindow, Cmp, HerbicideKind, ObsSource, QTY_BA_FT2_AC,
        QTY_QMD_IN, QTY_SDI_REINEKE, QTY_TPA, RegenMethod, RegimeColumnDigest, RegimeCurrency,
        RegimeRuleId, RetentionKind, Sign, SitePrepKind, ThinKind, ThinTarget, UNIT_INCHES,
        UNIT_SQFT_PER_ACRE, UNIT_TREES_PER_ACRE, WastePolicy, observed_quantities, observed_quantity,
    };
    use fforest_core::data_contract::SpeciesCode;
    use fforest_core::refusal::REF_142;
    use fforest_core::ids::{
        Anchor, AnchorPoint, AnchorRef, CELL_EVID, FamilyDigest, HostId, QuantityId,
        RegimeColumnRef, RegimeId, RuleId, TenantId, TruthCommitment, WorldId,
    };
    use fforest_core::rand;
    use fforest_core::units::{BasisSet, MeasUnit, QtyValue};
    use fforest_growth::inventory::contrast::PhysicalCurrency;
    use fforest_growth::state::StockClass;

    const GOLDEN_FMT_REGIME_1: &[u8] =
        include_bytes!("../../tests/golden/regime/fmt_regime_1.json");

    fn qty(v: f64, unit: MeasUnit) -> QtyValue {
        QtyValue {
            v,
            unit,
            bases: BasisSet::new(),
        }
    }

    fn sim_world() -> WorldKind {
        WorldKind::Sim {
            world: WorldId(Digest32::derive("test/bd180", b"world")),
            truth: TruthCommitment::new(
                FamilyDigest(Digest32::derive("test/bd180", b"family")),
                Digest32::derive("test/bd180", b"truth"),
                Vec::new(),
                HostId::new("sim-sealer").unwrap(),
            )
            .unwrap(),
        }
    }

    fn shadow_world() -> WorldKind {
        WorldKind::Shadow {
            tenant: TenantId::new("tenant-alpha").unwrap(),
        }
    }

    fn replay_world() -> WorldKind {
        WorldKind::Replay {
            as_of: AnchorRef::new(AnchorPoint::new(
                ForestTime::from_str("2026-01-01T00:00:00.000000Z").unwrap(),
                Anchor::new(vec![(
                    CELL_EVID,
                    1,
                    Digest32::derive("test/bd180", b"replay-head"),
                )])
                .unwrap(),
                None,
            )),
        }
    }

    fn cont_digest() -> Digest32 {
        Digest32::derive("test/bd180", b"continuation-spec-v1")
    }

    fn legal_default_spec() -> RegimeSpec {
        let ba_trigger = Trigger::observed(
            QuantityId::new(QTY_BA_FT2_AC).unwrap(),
            Cmp::Ge,
            qty(120.0, UNIT_SQFT_PER_ACRE),
            ObsSource::CruisePlot,
            365,
        )
        .unwrap();
        let steps = vec![
            (
                Trigger::Age(0),
                Action::SitePrep {
                    kind: SitePrepKind::MechanicalBed,
                },
            ),
            (
                Trigger::Age(0),
                Action::Plant {
                    species: SpeciesCode(131),
                    tpa: 600,
                    stock: StockClass::BareRootCmc,
                },
            ),
            (
                Trigger::Age(1),
                Action::Herbicide {
                    kind: HerbicideKind::HerbaceousBand,
                },
            ),
            (
                ba_trigger,
                Action::Thin {
                    kind: ThinKind::RowPlusFromBelow,
                    target: ThinTarget::ResidualBaFt2Ac(70),
                    window: AgeWindow::new(12, 20).unwrap(),
                },
            ),
            (
                Trigger::Age(24),
                Action::Defer {
                    until: Trigger::Age(28),
                },
            ),
            (
                Trigger::Age(28),
                Action::FinalHarvest {
                    window: AgeWindow::new(25, 35).unwrap(),
                    waste: Some(WastePolicy::LeaveOnSite),
                },
            ),
            (
                Trigger::Age(29),
                Action::Regenerate {
                    method: RegenMethod::Plant,
                    within_d: 365,
                },
            ),
        ];
        RegimeSpec::new(
            steps,
            RuleEditionId(SIM_EDITION_DEFAULT.into()),
            RegimeCurrency::Physical(PhysicalCurrency::Cubic),
            cont_digest(),
        )
        .unwrap()
    }

    #[test]
    fn illegal_sequence_refused() {
        let editions = SimEditionTable::load_builtin().unwrap();
        let world = sim_world();

        // 1. FinalHarvest before Plant (with named species on Plant).
        let harvest_before_plant = RegimeSpec::new(
            vec![
                (
                    Trigger::Age(25),
                    Action::FinalHarvest {
                        window: AgeWindow::new(20, 35).unwrap(),
                        waste: Some(WastePolicy::LeaveOnSite),
                    },
                ),
                (
                    Trigger::Age(26),
                    Action::Plant {
                        species: SpeciesCode(131),
                        tpa: 600,
                        stock: StockClass::BareRootCmc,
                    },
                ),
                (
                    Trigger::Age(26),
                    Action::Defer {
                        until: Trigger::Age(30),
                    },
                ),
                (
                    Trigger::Age(27),
                    Action::Regenerate {
                        method: RegenMethod::Plant,
                        within_d: 365,
                    },
                ),
            ],
            RuleEditionId(SIM_EDITION_DEFAULT.into()),
            RegimeCurrency::Physical(PhysicalCurrency::Cubic),
            cont_digest(),
        )
        .unwrap();
        let err = check(&harvest_before_plant, &world, &editions).unwrap_err();
        assert_eq!(err.code(), REF_140);
        assert_eq!(err.exit().0, 3);

        // 2. Thin window outside feasible edition age (min_y = 5 < edition.min_thin_age_y = 10).
        let infeasible_thin = RegimeSpec::new(
            vec![
                (
                    Trigger::Age(0),
                    Action::Plant {
                        species: SpeciesCode(131),
                        tpa: 600,
                        stock: StockClass::BareRootCmc,
                    },
                ),
                (
                    Trigger::Age(5),
                    Action::Thin {
                        kind: ThinKind::FromBelow,
                        target: ThinTarget::ResidualBaFt2Ac(75),
                        window: AgeWindow::new(5, 8).unwrap(),
                    },
                ),
                (
                    Trigger::Age(24),
                    Action::Defer {
                        until: Trigger::Age(28),
                    },
                ),
                (
                    Trigger::Age(28),
                    Action::FinalHarvest {
                        window: AgeWindow::new(25, 35).unwrap(),
                        waste: Some(WastePolicy::LopAndScatter),
                    },
                ),
                (
                    Trigger::Age(29),
                    Action::Regenerate {
                        method: RegenMethod::Plant,
                        within_d: 365,
                    },
                ),
            ],
            RuleEditionId(SIM_EDITION_DEFAULT.into()),
            RegimeCurrency::Physical(PhysicalCurrency::Cubic),
            cont_digest(),
        )
        .unwrap();
        let err2 = check(&infeasible_thin, &world, &editions).unwrap_err();
        assert_eq!(err2.code(), REF_140);
        assert_eq!(err2.exit().0, 3);
    }

    #[test]
    fn regeneration_omitted_refused() {
        let editions = SimEditionTable::load_builtin().unwrap();
        let world = sim_world();

        // Missing Regenerate after FinalHarvest -> FFOREST-REF-141.
        let omitted = RegimeSpec::new(
            vec![
                (
                    Trigger::Age(0),
                    Action::Plant {
                        species: SpeciesCode(131),
                        tpa: 550,
                        stock: StockClass::BareRootOpenPollinated,
                    },
                ),
                (
                    Trigger::Age(22),
                    Action::Defer {
                        until: Trigger::Age(26),
                    },
                ),
                (
                    Trigger::Age(26),
                    Action::FinalHarvest {
                        window: AgeWindow::new(20, 35).unwrap(),
                        waste: Some(WastePolicy::LeaveOnSite),
                    },
                ),
            ],
            RuleEditionId(SIM_EDITION_DEFAULT.into()),
            RegimeCurrency::Physical(PhysicalCurrency::GreenTons),
            cont_digest(),
        )
        .unwrap();
        let err = check(&omitted, &world, &editions).unwrap_err();
        assert_eq!(err.code(), REF_141);
        assert_eq!(err.exit().0, 3);

        // Regenerate outside strict edition's 365-day window -> FFOREST-REF-141.
        let late_regen = RegimeSpec::new(
            vec![
                (
                    Trigger::Age(0),
                    Action::Plant {
                        species: SpeciesCode(131),
                        tpa: 550,
                        stock: StockClass::BareRootOpenPollinated,
                    },
                ),
                (
                    Trigger::Age(22),
                    Action::Defer {
                        until: Trigger::Age(26),
                    },
                ),
                (
                    Trigger::Age(26),
                    Action::FinalHarvest {
                        window: AgeWindow::new(20, 35).unwrap(),
                        waste: Some(WastePolicy::LeaveOnSite),
                    },
                ),
                (
                    Trigger::Age(28),
                    Action::Regenerate {
                        method: RegenMethod::Plant,
                        within_d: 730,
                    },
                ),
            ],
            RuleEditionId(SIM_EDITION_STRICT_REGEN.into()),
            RegimeCurrency::Physical(PhysicalCurrency::GreenTons),
            cont_digest(),
        )
        .unwrap();
        let err2 = check(&late_regen, &world, &editions).unwrap_err();
        assert_eq!(err2.code(), REF_141);
        assert_eq!(err2.exit().0, 3);
    }

    #[test]
    fn trigger_on_truth_refused() {
        let editions = SimEditionTable::load_builtin().unwrap();
        let world = sim_world();

        // 1. Observed trigger on an unobserved quantity (no observation operator).
        let unobs_err = Trigger::observed(
            QuantityId::new("dominant_height_ft").unwrap(),
            Cmp::Ge,
            qty(60.0, UNIT_INCHES),
            ObsSource::CruisePlot,
            365,
        )
        .unwrap_err();
        assert_eq!(unobs_err.code(), REF_142);
        assert_eq!(unobs_err.exit().0, 3);

        // 2. Direct struct-constructed sealed-truth Observed trigger refused by check() with 142.
        let truth_spec = RegimeSpec::new(
            vec![
                (
                    Trigger::Age(0),
                    Action::Plant {
                        species: SpeciesCode(131),
                        tpa: 600,
                        stock: StockClass::BareRootCmc,
                    },
                ),
                (
                    Trigger::Observed {
                        quantity: QuantityId::new("sealed_truth_volume").unwrap(),
                        op: Cmp::Ge,
                        at: qty(2500.0, UNIT_SQFT_PER_ACRE),
                        source: ObsSource::CruisePlot,
                        max_vintage_d: 365,
                    },
                    Action::Defer {
                        until: Trigger::Age(25),
                    },
                ),
                (
                    Trigger::Age(28),
                    Action::FinalHarvest {
                        window: AgeWindow::new(20, 35).unwrap(),
                        waste: Some(WastePolicy::LeaveOnSite),
                    },
                ),
                (
                    Trigger::Age(29),
                    Action::Regenerate {
                        method: RegenMethod::Plant,
                        within_d: 365,
                    },
                ),
            ],
            RuleEditionId(SIM_EDITION_DEFAULT.into()),
            RegimeCurrency::Physical(PhysicalCurrency::Cubic),
            cont_digest(),
        )
        .unwrap();
        let err = check(&truth_spec, &world, &editions).unwrap_err();
        assert_eq!(err.code(), REF_142);
        assert_eq!(err.exit().0, 3);
    }

    #[test]
    fn observed_at_threshold_in_quantity_unit() {
        let trig = Trigger::observed(
            QuantityId::new(QTY_BA_FT2_AC).unwrap(),
            Cmp::Ge,
            qty(120.0, UNIT_SQFT_PER_ACRE),
            ObsSource::CruisePlot,
            365,
        )
        .unwrap();
        assert!(trig.fires_on_observation(&qty(121.0, UNIT_SQFT_PER_ACRE)).unwrap());
        assert!(!trig.fires_on_observation(&qty(119.0, UNIT_SQFT_PER_ACRE)).unwrap());

        // Wrong unit (trees/ac instead of ft²/ac) refuses 218 at construction and at decode.
        let err_ctor = Trigger::observed(
            QuantityId::new(QTY_BA_FT2_AC).unwrap(),
            Cmp::Ge,
            qty(120.0, UNIT_TREES_PER_ACRE),
            ObsSource::CruisePlot,
            365,
        )
        .unwrap_err();
        assert_eq!(err_ctor.code(), REF_218);

        let raw_bad_unit = canonical::encode(
            &Trigger::Observed {
                quantity: QuantityId::new(QTY_BA_FT2_AC).unwrap(),
                op: Cmp::Ge,
                at: qty(120.0, UNIT_TREES_PER_ACRE),
                source: ObsSource::CruisePlot,
                max_vintage_d: 365,
            }
            .to_value(),
        )
        .unwrap();
        let err_dec = decode_trigger(&raw_bad_unit).unwrap_err();
        assert_eq!(err_dec.code(), REF_218);
    }

    #[test]
    fn observed_quantity_vocabulary_closed() {
        let expected = [
            (QTY_BA_FT2_AC, UNIT_SQFT_PER_ACRE),
            (QTY_TPA, UNIT_TREES_PER_ACRE),
            (QTY_QMD_IN, UNIT_INCHES),
            (QTY_SDI_REINEKE, UNIT_TREES_PER_ACRE),
        ];
        assert_eq!(observed_quantities().len(), 4);
        for (name, unit) in expected {
            let qid = QuantityId::new(name).unwrap();
            let row = observed_quantity(&qid).expect("registered quantity");
            assert_eq!(row.unit, unit);
            assert_eq!(row.sources, vec![ObsSource::CruisePlot]);

            let trig = Trigger::observed(
                qid,
                Cmp::Ge,
                qty(10.0, unit),
                ObsSource::CruisePlot,
                180,
            )
            .unwrap();
            let bytes = encode_trigger(&trig).unwrap();
            assert_eq!(decode_trigger(&bytes).unwrap(), trig);
        }

        // Unknown id refuses 142 at construction and FMT-REGIME-1 decode.
        let bad_id_err = Trigger::observed(
            QuantityId::new("dominant_height_ft").unwrap(),
            Cmp::Ge,
            qty(50.0, UNIT_INCHES),
            ObsSource::CruisePlot,
            180,
        )
        .unwrap_err();
        assert_eq!(bad_id_err.code(), REF_142);
        let raw_bad_id = canonical::encode(
            &Trigger::Observed {
                quantity: QuantityId::new("dominant_height_ft").unwrap(),
                op: Cmp::Ge,
                at: qty(50.0, UNIT_INCHES),
                source: ObsSource::CruisePlot,
                max_vintage_d: 180,
            }
            .to_value(),
        )
        .unwrap();
        assert_eq!(decode_trigger(&raw_bad_id).unwrap_err().code(), REF_142);

        // Listed id with unsupported source LidarAba refuses 142 at construction and decode.
        let bad_src_err = Trigger::observed(
            QuantityId::new(QTY_BA_FT2_AC).unwrap(),
            Cmp::Ge,
            qty(100.0, UNIT_SQFT_PER_ACRE),
            ObsSource::LidarAba,
            180,
        )
        .unwrap_err();
        assert_eq!(bad_src_err.code(), REF_142);
        let raw_bad_src = canonical::encode(
            &Trigger::Observed {
                quantity: QuantityId::new(QTY_BA_FT2_AC).unwrap(),
                op: Cmp::Ge,
                at: qty(100.0, UNIT_SQFT_PER_ACRE),
                source: ObsSource::LidarAba,
                max_vintage_d: 180,
            }
            .to_value(),
        )
        .unwrap();
        assert_eq!(decode_trigger(&raw_bad_src).unwrap_err().code(), REF_142);
    }

    #[test]
    fn missing_lawful_exit_or_waste_refused() {
        let editions = SimEditionTable::load_builtin().unwrap();
        let world = sim_world();

        // 1. No Defer/Hold under edition where hold is lawful -> FFOREST-REF-144.
        let no_hold = RegimeSpec::new(
            vec![
                (
                    Trigger::Age(0),
                    Action::Plant {
                        species: SpeciesCode(131),
                        tpa: 600,
                        stock: StockClass::BareRootCmc,
                    },
                ),
                (
                    Trigger::Age(28),
                    Action::FinalHarvest {
                        window: AgeWindow::new(25, 35).unwrap(),
                        waste: Some(WastePolicy::LeaveOnSite),
                    },
                ),
                (
                    Trigger::Age(29),
                    Action::Regenerate {
                        method: RegenMethod::Plant,
                        within_d: 365,
                    },
                ),
            ],
            RuleEditionId(SIM_EDITION_DEFAULT.into()),
            RegimeCurrency::Physical(PhysicalCurrency::Cubic),
            cont_digest(),
        )
        .unwrap();
        let err = check(&no_hold, &world, &editions).unwrap_err();
        assert_eq!(err.code(), REF_144);
        assert_eq!(err.exit().0, 3);

        // 2. FinalHarvest with no waste policy -> FFOREST-REF-144.
        let no_waste = RegimeSpec::new(
            vec![
                (
                    Trigger::Age(0),
                    Action::Plant {
                        species: SpeciesCode(131),
                        tpa: 600,
                        stock: StockClass::BareRootCmc,
                    },
                ),
                (
                    Trigger::Age(24),
                    Action::Defer {
                        until: Trigger::Age(28),
                    },
                ),
                (
                    Trigger::Age(28),
                    Action::FinalHarvest {
                        window: AgeWindow::new(25, 35).unwrap(),
                        waste: None,
                    },
                ),
                (
                    Trigger::Age(29),
                    Action::Regenerate {
                        method: RegenMethod::Plant,
                        within_d: 365,
                    },
                ),
            ],
            RuleEditionId(SIM_EDITION_DEFAULT.into()),
            RegimeCurrency::Physical(PhysicalCurrency::Cubic),
            cont_digest(),
        )
        .unwrap();
        let err2 = check(&no_waste, &world, &editions).unwrap_err();
        assert_eq!(err2.code(), REF_144);
        assert_eq!(err2.exit().0, 3);
    }

    #[test]
    fn mandatory_action_satisfies_144_where_hold_illegal() {
        let editions = SimEditionTable::load_builtin().unwrap();
        let world = sim_world();

        // Mandatory lawful FinalHarvest + WastePolicy + Regenerate without Defer passes under
        // SIM_EDITION_MANDATORY_SALVAGE (hold_lawful = false).
        let mandatory = RegimeSpec::new(
            vec![
                (
                    Trigger::Age(0),
                    Action::Plant {
                        species: SpeciesCode(131),
                        tpa: 500,
                        stock: StockClass::ContainerizedVarietal,
                    },
                ),
                (
                    Trigger::Age(14),
                    Action::FinalHarvest {
                        window: AgeWindow::new(10, 20).unwrap(),
                        waste: Some(WastePolicy::PileAndBurn),
                    },
                ),
                (
                    Trigger::Age(15),
                    Action::Regenerate {
                        method: RegenMethod::Plant,
                        within_d: 365,
                    },
                ),
            ],
            RuleEditionId(SIM_EDITION_MANDATORY_SALVAGE.into()),
            RegimeCurrency::Physical(PhysicalCurrency::Cubic),
            cont_digest(),
        )
        .unwrap();
        let receipt = check(&mandatory, &world, &editions).unwrap();
        assert_eq!(receipt.spec, mandatory.id);
        assert_eq!(receipt.evidence(), EvidenceClass::Assumed);

        // Including an unlawful Defer where hold is illegal is refused with FFOREST-REF-140.
        let unlawful_defer = RegimeSpec::new(
            vec![
                (
                    Trigger::Age(0),
                    Action::Plant {
                        species: SpeciesCode(131),
                        tpa: 500,
                        stock: StockClass::ContainerizedVarietal,
                    },
                ),
                (
                    Trigger::Age(12),
                    Action::Defer {
                        until: Trigger::Age(16),
                    },
                ),
                (
                    Trigger::Age(16),
                    Action::FinalHarvest {
                        window: AgeWindow::new(10, 20).unwrap(),
                        waste: Some(WastePolicy::PileAndBurn),
                    },
                ),
                (
                    Trigger::Age(17),
                    Action::Regenerate {
                        method: RegenMethod::Plant,
                        within_d: 365,
                    },
                ),
            ],
            RuleEditionId(SIM_EDITION_MANDATORY_SALVAGE.into()),
            RegimeCurrency::Physical(PhysicalCurrency::Cubic),
            cont_digest(),
        )
        .unwrap();
        assert_eq!(
            check(&unlawful_defer, &world, &editions).unwrap_err().code(),
            REF_140
        );
    }

    #[test]
    fn unknown_rule_edition_refused() {
        let editions = SimEditionTable::load_builtin().unwrap();
        let mut spec = legal_default_spec();
        spec.edition = RuleEditionId("ga:bmp-unknown:2026".into());
        spec.id = spec.recomputed_id().unwrap();
        let err = check(&spec, &sim_world(), &editions).unwrap_err();
        assert_eq!(err.code(), REF_146);
        assert_eq!(err.exit().0, 3);
    }

    #[test]
    fn synthetic_edition_sim_only() {
        let editions = SimEditionTable::load_builtin().unwrap();
        let spec = legal_default_spec();

        let receipt = check(&spec, &sim_world(), &editions).unwrap();
        assert_eq!(receipt.evidence(), EvidenceClass::Assumed);

        let err_replay = check(&spec, &replay_world(), &editions).unwrap_err();
        assert_eq!(err_replay.code(), REF_146);
        assert_eq!(err_replay.exit().0, 3);

        let err_shadow = check(&spec, &shadow_world(), &editions).unwrap_err();
        assert_eq!(err_shadow.code(), REF_146);
        assert_eq!(err_shadow.exit().0, 3);
    }

    #[test]
    fn synthetic_edition_table_digest_checked() {
        assert!(SimEditionTable::load_builtin().is_ok());

        // Mutating one byte of the frozen table refuses 218 on digest check.
        let mut tampered = SIM_EDITIONS_BYTES.to_vec();
        tampered[0] = b' ';
        let err =
            SimEditionTable::load_bytes_checked(&tampered, SimEditionTable::pinned_digest())
                .unwrap_err();
        assert_eq!(err.code(), REF_218);

        // Wrong expected digest also refuses 218.
        let wrong_digest = Digest32([0xaa; 32]);
        assert_eq!(
            SimEditionTable::load_bytes_checked(SIM_EDITIONS_BYTES, wrong_digest)
                .unwrap_err()
                .code(),
            REF_218
        );
    }

    #[test]
    fn legality_receipt_precedes_cash() {
        let editions = SimEditionTable::load_builtin().unwrap();
        let spec = legal_default_spec();
        let receipt = check(&spec, &sim_world(), &editions).unwrap();
        let at = ForestTime::from_str("2054-06-01T00:00:00.000000Z").unwrap();
        let line = AdmittedRegimeCashLine::admit(
            &receipt,
            at,
            5,
            Sign::Positive,
            "final-harvest-proceeds".into(),
        )
        .unwrap();
        assert_eq!(line.spec(), receipt.spec);
        assert_eq!(line.receipt_checks(), receipt.checks);
        assert_eq!(line.sign(), Sign::Positive);
        assert_eq!(line.step_idx(), 5);
        assert_eq!(line.at(), at);
        assert_eq!(line.label(), "final-harvest-proceeds");
    }

    #[test]
    fn regime_id_excludes_id_field() {
        let spec_a = legal_default_spec();
        let mut spec_b = spec_a.clone();
        spec_b.id = RegimeId(Digest32([0xff; 32]));
        // Recomputing id ignores the existing id field and yields the exact same RegimeId.
        assert_eq!(spec_a.recomputed_id().unwrap(), spec_a.id);
        assert_eq!(spec_b.recomputed_id().unwrap(), spec_a.id);
        // Tampered spec_b.id fails legality/decode with REF_218.
        let editions = SimEditionTable::load_builtin().unwrap();
        assert_eq!(check(&spec_b, &sim_world(), &editions).unwrap_err().code(), REF_218);
    }

    #[test]
    fn rule_id_imported_not_defined() {
        // Compile-time type identity check: RegimeRuleId IS fforest_core::ids::RuleId, and
        // StockClass IS fforest_growth::state::StockClass.
        let core_rule: RuleId = RuleId::new("elicit:delphi-v1").unwrap();
        let regime_rule: RegimeRuleId = core_rule.clone();
        assert_eq!(core_rule, regime_rule);

        let s: StockClass = fforest_growth::state::StockClass::ContainerizedVarietal;
        assert_eq!(s.as_str(), "ContainerizedVarietal");
    }

    #[test]
    fn plant_names_one_species() {
        // Two-species mixed planting is two Plant actions, each with its own species and tpa.
        let p_loblolly = Action::Plant {
            species: SpeciesCode(131),
            tpa: 450,
            stock: StockClass::BareRootCmc,
        };
        let p_longleaf = Action::Plant {
            species: SpeciesCode(121),
            tpa: 150,
            stock: StockClass::ContainerizedVarietal,
        };
        let b1 = encode_action(&p_loblolly).unwrap();
        let b2 = encode_action(&p_longleaf).unwrap();
        assert!(std::str::from_utf8(&b1).unwrap().contains("\"species\":131"));
        assert!(std::str::from_utf8(&b2).unwrap().contains("\"species\":121"));
        assert_eq!(decode_action(&b1).unwrap(), p_loblolly);
        assert_eq!(decode_action(&b2).unwrap(), p_longleaf);

        // A Plant record missing `species` fails decode with 218.
        let missing_species = br#"{"Plant":{"stock":"BareRootCmc","tpa":600}}"#;
        assert_eq!(decode_action(missing_species).unwrap_err().code(), REF_218);
    }

    #[test]
    fn fmt_regime_1_round_trip() {
        let editions = SimEditionTable::load_builtin().unwrap();
        let ba_trigger = Trigger::observed(
            QuantityId::new(QTY_BA_FT2_AC).unwrap(),
            Cmp::Ge,
            qty(120.0, UNIT_SQFT_PER_ACRE),
            ObsSource::CruisePlot,
            365,
        )
        .unwrap();
        let spec = RegimeSpec::new(
            vec![
                (
                    Trigger::Age(0),
                    Action::SitePrep {
                        kind: SitePrepKind::MechanicalBed,
                    },
                ),
                (
                    Trigger::Age(0),
                    Action::Plant {
                        species: SpeciesCode(131),
                        tpa: 450,
                        stock: StockClass::BareRootCmc,
                    },
                ),
                (
                    Trigger::Age(0),
                    Action::Plant {
                        species: SpeciesCode(121),
                        tpa: 150,
                        stock: StockClass::ContainerizedVarietal,
                    },
                ),
                (
                    ba_trigger,
                    Action::Thin {
                        kind: ThinKind::RowPlusFromBelow,
                        target: ThinTarget::ResidualBaFt2Ac(70),
                        window: AgeWindow::new(12, 20).unwrap(),
                    },
                ),
                (
                    Trigger::Age(24),
                    Action::Defer {
                        until: Trigger::Age(28),
                    },
                ),
                (
                    Trigger::Age(28),
                    Action::FinalHarvest {
                        window: AgeWindow::new(25, 35).unwrap(),
                        waste: Some(WastePolicy::LeaveOnSite),
                    },
                ),
                (
                    Trigger::Age(29),
                    Action::Regenerate {
                        method: RegenMethod::Plant,
                        within_d: 365,
                    },
                ),
                (
                    Trigger::Age(29),
                    Action::Retain {
                        share_permille: 50,
                        kind: RetentionKind::RipSmzBuffer,
                    },
                ),
            ],
            RuleEditionId(SIM_EDITION_DEFAULT.into()),
            RegimeCurrency::Physical(PhysicalCurrency::Cubic),
            cont_digest(),
        )
        .unwrap();
        let receipt = check(&spec, &sim_world(), &editions).unwrap();
        let col = RegimeColumnDigest {
            spec: spec.id,
            edition: spec.edition.clone(),
            receipt: receipt_digest(&receipt).unwrap(),
            column: RegimeColumnRef(Digest32::derive("test/bd180", b"sample-column-ref")),
        };

        // Individual record byte-identical round-trips.
        let sb = encode_spec(&spec).unwrap();
        assert_eq!(decode_spec(&sb).unwrap(), spec);
        assert_eq!(encode_spec(&decode_spec(&sb).unwrap()).unwrap(), sb);

        let rb = encode_receipt(&receipt).unwrap();
        assert_eq!(decode_receipt(&rb).unwrap(), receipt);
        assert_eq!(encode_receipt(&decode_receipt(&rb).unwrap()).unwrap(), rb);

        let cb = encode_column_digest(&col).unwrap();
        assert_eq!(decode_column_digest(&cb).unwrap(), col);
        assert_eq!(
            encode_column_digest(&decode_column_digest(&cb).unwrap()).unwrap(),
            cb
        );

        // Checked-in FMT-REGIME-1 golden round-trip (spec + receipt + column + closed QuantityId table).
        let golden_raw = GOLDEN_FMT_REGIME_1
            .strip_suffix(b"\n")
            .unwrap_or(GOLDEN_FMT_REGIME_1);
        let expected_bundle = FmtRegimeBundle {
            observed_quantities: observed_quantities().to_vec(),
            spec,
            receipt,
            column: col,
        };
        let encoded_bundle = encode_bundle(&expected_bundle).unwrap();
        assert_eq!(
            std::str::from_utf8(&encoded_bundle).unwrap(),
            std::str::from_utf8(golden_raw).unwrap(),
            "FMT-REGIME-1 golden mismatch"
        );
        let decoded = decode_bundle(golden_raw).unwrap();
        assert_eq!(decoded, expected_bundle);
        assert_eq!(encode_bundle(&decoded).unwrap(), golden_raw);
    }

    #[test]
    fn fixed_precedence_independent_of_check_order() {
        let editions = SimEditionTable::load_builtin().unwrap();
        let world = sim_world();
        let (_, key) = rand::seed_root("bd180/fixed-precedence", 1);

        // Build multi-fault specs triggering distinct combinations of (146, 142, 218, 140, 141, 144).
        // Case A: all 6 faults -> must always return 146.
        let mut fault_all = RegimeSpec::new(
            vec![
                (
                    Trigger::Observed {
                        quantity: QuantityId::new("sealed_truth").unwrap(),
                        op: Cmp::Ge,
                        at: qty(10.0, UNIT_INCHES),
                        source: ObsSource::CruisePlot,
                        max_vintage_d: 365,
                    },
                    Action::FinalHarvest {
                        window: AgeWindow::new(25, 35).unwrap(),
                        waste: None,
                    },
                ),
            ],
            RuleEditionId("unknown:edition:v0".into()),
            RegimeCurrency::Physical(PhysicalCurrency::Cubic),
            cont_digest(),
        )
        .unwrap();
        fault_all.id = RegimeId(Digest32([0x11; 32]));

        // Case B: 142 + 218 + 140 + 141 + 144 (valid edition) -> must always return 142.
        let mut fault_142 = fault_all.clone();
        fault_142.edition = RuleEditionId(SIM_EDITION_DEFAULT.into());

        // Case C: 140 + 141 + 144 (valid edition, triggers, id) -> must always return 140.
        let fault_140 = RegimeSpec::new(
            vec![(
                Trigger::Age(25),
                Action::FinalHarvest {
                    window: AgeWindow::new(25, 35).unwrap(),
                    waste: None,
                },
            )],
            RuleEditionId(SIM_EDITION_DEFAULT.into()),
            RegimeCurrency::Physical(PhysicalCurrency::Cubic),
            cont_digest(),
        )
        .unwrap();

        // Case D: 141 + 144 (valid edition, triggers, id, sequence) -> must always return 141.
        let fault_141 = RegimeSpec::new(
            vec![
                (
                    Trigger::Age(0),
                    Action::Plant {
                        species: SpeciesCode(131),
                        tpa: 600,
                        stock: StockClass::BareRootCmc,
                    },
                ),
                (
                    Trigger::Age(28),
                    Action::FinalHarvest {
                        window: AgeWindow::new(25, 35).unwrap(),
                        waste: None,
                    },
                ),
            ],
            RuleEditionId(SIM_EDITION_DEFAULT.into()),
            RegimeCurrency::Physical(PhysicalCurrency::Cubic),
            cont_digest(),
        )
        .unwrap();

        let cases = [
            (&fault_all, REF_146),
            (&fault_142, REF_142),
            (&fault_140, REF_140),
            (&fault_141, REF_141),
        ];

        // 64 deterministic Fisher-Yates shuffles of CheckKind order via Philox.
        for rep in 0u64..64 {
            let mut order = CheckKind::CANONICAL_ORDER;
            let words = rand::draw(&key, rep);
            for i in (1..order.len()).rev() {
                let w = words[i % words.len()] as usize;
                let j = w % (i + 1);
                order.swap(i, j);
            }
            for &(spec, expected_code) in &cases {
                let err = check_with_order(spec, &world, &editions, &order).unwrap_err();
                assert_eq!(err.code(), expected_code, "rep={rep} order={order:?}");
            }
        }
    }
}

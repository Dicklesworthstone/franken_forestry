//! Exact value projections for supplied cut-stock degradation rules.
//!
//! UTC is explicit: the original cut instant selects the rule's month, and a
//! day is 86,400,000,000 microseconds. Changing the current custody stage never
//! restarts that clock. Projection changes neither quantity nor custody.
//! These local audit records are not ProductSpec or the full FMT-LOT-1 codec.

use super::{
    HaulDenominator, HaulError, HaulEvidence,
    custody::{CustodyCohort, CustodyLocation, CustodyLot, CustodyStage},
};
use fforest_claim::claim::evidence;
use fforest_core::{
    canonical::{self, Canonical, Value, obj, variant},
    ids::{Digest32, EvidenceRef, LotId, WorldKind},
    money::wide::{WideFrac, WideInt, WorkBudget},
    time::{ForestTime, MICROS_PER_DAY, SeasonMask},
    units::{
        EvidenceClass, ExactQty, MeasuredQty, QuantityKind, Ratio, RuleEditionId, UnitRegistry,
        UnitRow,
    },
};
use std::cmp::Ordering;

pub const MAX_DEGRADE_RULES: usize = 256;
pub const MAX_DEGRADE_COHORTS: usize = 4096;
pub const MAX_DEGRADE_RULE_BYTES: usize = 65_536;
pub const MAX_DEGRADE_RECORD_BYTES: usize = 16 * 1024 * 1024;

const RULE_DOMAIN: &str = "FFOREST-SUPPLIED-DEGRADE-RULE-1";
const INPUT_DOMAIN: &str = "FFOREST-DEGRADE-PROJECTION-INPUT-1";
const REPORT_DOMAIN: &str = "FFOREST-DEGRADE-PROJECTION-1";

/// A supplied rule applies either to simulation worlds or to one complete
/// explicitly named world, including its commitments or replay anchor.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum DegradeApplicability {
    SimOnly,
    World(WorldKind),
}
impl DegradeApplicability {
    fn applies(&self, world: &WorldKind) -> bool {
        match self {
            Self::SimOnly => matches!(world, WorldKind::Sim { .. }),
            Self::World(expected) => expected == world,
        }
    }
}

/// All thresholds are measured from the original cut instant. At the
/// downgrade instant the original-product factor is still reported; only
/// strictly later instants reprice. Likewise expiry is strictly after its
/// declared threshold. No quantity-loss rate is implied by this value curve.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DegradeCurve {
    pub stain_days: u16,
    pub downgrade_days: u16,
    pub unmerchantable_days: u16,
    pub daily_value_loss: Ratio,
    pub salvage_product: Option<Digest32>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DegradeRuleSpec {
    pub edition: RuleEditionId,
    pub product: Digest32,
    pub stage: CustodyStage,
    pub season: SeasonMask,
    pub per: HaulDenominator,
    pub curve: DegradeCurve,
    pub evidence: HaulEvidence,
    pub applicability: DegradeApplicability,
}

/// Immutable, structurally checked caller-supplied rule. Its identity retains
/// the whole declared physical coordinate, rule and evidence. It authenticates
/// no source and makes no calibration claim.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DegradeRule {
    spec: DegradeRuleSpec,
    digest: Digest32,
    bytes: Vec<u8>,
}
impl DegradeRule {
    pub fn new(spec: DegradeRuleSpec, registry: &UnitRegistry) -> Result<Self, HaulError> {
        // Bound variable-width fields before validation or canonical output.
        let value = rule_value(&spec);
        check_size(&value, MAX_DEGRADE_RULE_BYTES)?;
        validate_rule(&spec, registry)?;
        let bytes = bounded_encode(&value, MAX_DEGRADE_RULE_BYTES)?;
        let digest = Digest32::derive(RULE_DOMAIN, &bytes);
        Ok(Self {
            spec,
            digest,
            bytes,
        })
    }
    pub fn spec(&self) -> &DegradeRuleSpec {
        &self.spec
    }
    pub fn digest(&self) -> Digest32 {
        self.digest
    }
    pub fn p8_bytes(&self) -> &[u8] {
        &self.bytes
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DegradeIndeterminate {
    /// No supplied edition/product/stage/cut-season/world match.
    NoMatchingRule,
    /// A rule matches the other keys but not this complete unit/method/basis.
    QuantityContextMismatch,
    /// The original product has passed downgrade, but no lower product is named.
    MissingSalvageProduct,
}

/// A stain factor prices only the original product. Reprice deliberately
/// carries no factor: its product requires its own supplied quote. Expiry
/// changes merchantability only; the physical lot still exists.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum DegradeValuation {
    OriginalProduct { factor: WideFrac },
    Reprice { product: Digest32 },
    Expired,
    Indeterminate(DegradeIndeterminate),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CohortDegradation {
    origin: LotId,
    quantity: MeasuredQty,
    cut_at: ForestTime,
    created_at: ForestTime,
    available_at: ForestTime,
    source: HaulEvidence,
    evidence: EvidenceClass,
    elapsed_days: WideFrac,
    rule: Option<Digest32>,
    rule_evidence: Option<HaulEvidence>,
    valuation: DegradeValuation,
}
impl CohortDegradation {
    pub fn origin(&self) -> LotId {
        self.origin
    }
    pub fn quantity(&self) -> &MeasuredQty {
        &self.quantity
    }
    pub fn cut_at(&self) -> ForestTime {
        self.cut_at
    }
    pub fn created_at(&self) -> ForestTime {
        self.created_at
    }
    pub fn available_at(&self) -> ForestTime {
        self.available_at
    }
    pub fn source(&self) -> &HaulEvidence {
        &self.source
    }
    pub fn evidence(&self) -> &EvidenceClass {
        &self.evidence
    }
    pub fn elapsed_days(&self) -> &WideFrac {
        &self.elapsed_days
    }
    pub fn rule(&self) -> Option<Digest32> {
        self.rule
    }
    pub fn rule_evidence(&self) -> Option<&HaulEvidence> {
        self.rule_evidence.as_ref()
    }
    pub fn valuation(&self) -> &DegradeValuation {
        &self.valuation
    }
}

/// All cohorts and all supplied rules pass admission before this immutable
/// result is returned. Audit inputs include unused rules as well as used ones.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DegradationReport {
    lot: LotId,
    world: WorldKind,
    product: Digest32,
    location: CustodyLocation,
    edition: RuleEditionId,
    at: ForestTime,
    quantity: MeasuredQty,
    cohorts: Vec<CohortDegradation>,
    evidence: EvidenceClass,
    inputs: Digest32,
    input_bytes: Vec<u8>,
    digest: Digest32,
    bytes: Vec<u8>,
    work_used: u64,
}
impl DegradationReport {
    pub fn lot(&self) -> LotId {
        self.lot
    }
    pub fn world(&self) -> &WorldKind {
        &self.world
    }
    pub fn product(&self) -> Digest32 {
        self.product
    }
    pub fn location(&self) -> &CustodyLocation {
        &self.location
    }
    pub fn edition(&self) -> &RuleEditionId {
        &self.edition
    }
    pub fn at(&self) -> ForestTime {
        self.at
    }
    pub fn quantity(&self) -> &MeasuredQty {
        &self.quantity
    }
    pub fn cohorts(&self) -> &[CohortDegradation] {
        &self.cohorts
    }
    pub fn evidence(&self) -> &EvidenceClass {
        &self.evidence
    }
    pub fn inputs(&self) -> Digest32 {
        self.inputs
    }
    pub fn inputs_p8(&self) -> &[u8] {
        &self.input_bytes
    }
    pub fn digest(&self) -> Digest32 {
        self.digest
    }
    pub fn p8_bytes(&self) -> &[u8] {
        &self.bytes
    }
    pub fn work_used(&self) -> u64 {
        self.work_used
    }
}

/// Project supplied rules at an explicit UTC instant. A current lot snapshot
/// cannot be projected before its state_valid_from boundary: an earlier stage
/// requires the corresponding earlier custody snapshot. This does not
/// reconstruct movement history or authenticate source availability. Retained
/// availability stamps support the caller's separate as-of admission.
pub fn project_degradation_utc(
    lot: &CustodyLot,
    rules: &[DegradeRule],
    edition: &RuleEditionId,
    at: ForestTime,
    registry: &UnitRegistry,
    work_limit: u64,
) -> Result<DegradationReport, HaulError> {
    if rules.len() > MAX_DEGRADE_RULES || lot.cohorts().len() > MAX_DEGRADE_COHORTS {
        return Err(limit("degrade.roster"));
    }
    let mut work = WorkBudget::new(work_limit)?;
    check_size(&edition.to_value(), MAX_DEGRADE_RULE_BYTES)?;
    canonical::to_bytes(edition)?;
    if at < lot.state_valid_from() {
        return Err(HaulError::new(
            210,
            "degrade.at",
            "projection precedes this custody snapshot; supply the earlier snapshot for its historical stage and state",
        ));
    }
    // Validate the complete rule roster first, including rules outside this
    // edition, product, stage, month or world. No invalid skipped row is hidden.
    let mut ordered_rules: Vec<_> = rules.iter().collect();
    ordered_rules.sort_by_key(|rule| rule.digest);
    let mut input_charge = 0_usize;
    for rule in &ordered_rules {
        charge(&mut input_charge, rule.bytes.len())?;
        validate_rule(&rule.spec, registry)?;
    }
    let lot_data = lot_value(lot);
    charge(
        &mut input_charge,
        bounded_encode(&lot_data, MAX_DEGRADE_RECORD_BYTES)?.len(),
    )?;
    canonical::to_bytes(lot.world())?;
    canonical::to_bytes(&lot.location().node)?;
    canonical::to_bytes(lot.evidence())?;
    physical(lot.quantity(), registry)?;

    let mut ordered_cohorts: Vec<_> = lot.cohorts().iter().collect();
    ordered_cohorts.sort_by_key(|cohort| cohort.origin());
    let mut total = WideFrac::integer(0);
    for (index, cohort) in ordered_cohorts.iter().enumerate() {
        if index > 0 && ordered_cohorts[index - 1].origin() == cohort.origin() {
            return Err(HaulError::new(
                218,
                "degrade.cohort",
                "duplicate original cohort identity",
            ));
        }
        physical(cohort.quantity(), registry)?;
        if !same_coordinate(lot.quantity(), cohort.quantity()) {
            return Err(HaulError::new(
                107,
                "degrade.cohort.quantity",
                "cohort and lot physical coordinates differ",
            ));
        }
        canonical::to_bytes(&cohort.source().class)?;
        if cohort.cut_at() > cohort.created_at()
            || cohort.created_at() > cohort.available_at()
            || cohort.created_at() > lot.created_at()
            || cohort.cut_at() > at
        {
            return Err(HaulError::new(
                210,
                "degrade.cohort.time",
                "original cut, creation and availability clocks are inconsistent",
            ));
        }
        total = total.add(cohort.quantity().fraction(), &mut work)?;
    }
    if total.cmp(lot.quantity().fraction(), &mut work)? != Ordering::Equal {
        return Err(HaulError::new(
            165,
            "degrade.cohorts",
            "cohort quantities do not sum to the unchanged lot quantity",
        ));
    }

    let input = obj([
        ("format", Value::str(INPUT_DOMAIN)),
        ("version", 1_u8.to_value()),
        (
            "time_basis",
            Value::str("UTC; exact 86400000000-microsecond days"),
        ),
        ("edition", edition.to_value()),
        ("at", at.to_value()),
        ("lot", lot_data),
        (
            "rules",
            Value::Array(ordered_rules.iter().map(|rule| rule_record(rule)).collect()),
        ),
    ]);
    let input_bytes = bounded_encode(&input, MAX_DEGRADE_RECORD_BYTES)?;
    let inputs = Digest32::derive(INPUT_DOMAIN, &input_bytes);
    let mut cohorts = Vec::with_capacity(ordered_cohorts.len());
    let mut class = lot.evidence().clone();
    for cohort in ordered_cohorts {
        let month = cohort.cut_at().to_civil().0.month();
        let mut selected: Option<&DegradeRule> = None;
        for rule in &ordered_rules {
            let spec = &rule.spec;
            if spec.edition == *edition
                && spec.product == lot.product()
                && spec.stage == lot.location().stage
                && spec.season.contains_month(month)
                && spec.applicability.applies(lot.world())
            {
                if selected.is_some() {
                    return Err(HaulError::new(
                        218,
                        "degrade.rule.ambiguous",
                        "multiple supplied rules match edition, product, stage, causal UTC month and world",
                    ));
                }
                selected = Some(rule);
            }
        }
        let elapsed_micros = at.micros_since(cohort.cut_at());
        let elapsed_days = WideFrac::new(
            WideInt::from_i128(elapsed_micros),
            WideInt::from_u128(u128::from(MICROS_PER_DAY)),
            &mut work,
        )?;
        // Even an extracted cohort result keeps assumptions introduced by
        // split/merge/route selection in the containing lot's history.
        let mut cohort_class = evidence::meet(lot.evidence(), &cohort.source().class);
        if let Some(rule) = selected {
            cohort_class = evidence::meet(&cohort_class, &rule.spec.evidence.class);
        }
        class = evidence::meet(&class, &cohort_class);
        let valuation = match selected {
            None => DegradeValuation::Indeterminate(DegradeIndeterminate::NoMatchingRule),
            Some(rule) if !rule_coordinate_matches(&rule.spec.per, cohort.quantity()) => {
                DegradeValuation::Indeterminate(DegradeIndeterminate::QuantityContextMismatch)
            }
            Some(rule) => {
                project_curve(&rule.spec.curve, elapsed_micros, &elapsed_days, &mut work)?
            }
        };
        cohorts.push(CohortDegradation {
            origin: cohort.origin(),
            quantity: cohort.quantity().clone(),
            cut_at: cohort.cut_at(),
            created_at: cohort.created_at(),
            available_at: cohort.available_at(),
            source: cohort.source().clone(),
            evidence: cohort_class,
            elapsed_days,
            rule: selected.map(DegradeRule::digest),
            rule_evidence: selected.map(|rule| rule.spec.evidence.clone()),
            valuation,
        });
    }
    let output = obj([
        ("format", Value::str(REPORT_DOMAIN)),
        ("version", 1_u8.to_value()),
        (
            "scope",
            Value::str(
                "supplied rule projection; no physical quantity change, calibrated value or custody authority",
            ),
        ),
        ("inputs", inputs.to_value()),
        ("input_data", input),
        ("quantity", measured(lot.quantity())),
        ("evidence", class.to_value()),
        (
            "cohorts",
            Value::Array(cohorts.iter().map(projection_value).collect()),
        ),
    ]);
    let bytes = bounded_encode(&output, MAX_DEGRADE_RECORD_BYTES)?;
    let digest = Digest32::derive(REPORT_DOMAIN, &bytes);
    Ok(DegradationReport {
        lot: lot.id(),
        world: lot.world().clone(),
        product: lot.product(),
        location: lot.location().clone(),
        edition: edition.clone(),
        at,
        quantity: lot.quantity().clone(),
        cohorts,
        evidence: class,
        inputs,
        input_bytes,
        digest,
        bytes,
        work_used: work.used(),
    })
}

/// Explicit Assumed, Sim-only fixtures from §17.6. This helper requires the
/// caller's product, basis, edition, lower-product identity and source; no
/// fixture is selected automatically for Real or Shadow stock.
pub fn supplied_southern_pine_salvage_rules(
    edition: RuleEditionId,
    product: Digest32,
    stage: CustodyStage,
    per: HaulDenominator,
    salvage_product: Option<Digest32>,
    source: EvidenceRef,
    registry: &UnitRegistry,
) -> Result<[DegradeRule; 2], HaulError> {
    let make = |season, stain_days, downgrade_days, unmerchantable_days, daily_value_loss| {
        DegradeRule::new(
            DegradeRuleSpec {
                edition: edition.clone(),
                product,
                stage,
                season,
                per: per.clone(),
                curve: DegradeCurve {
                    stain_days,
                    downgrade_days,
                    unmerchantable_days,
                    daily_value_loss,
                    salvage_product,
                },
                evidence: HaulEvidence {
                    source,
                    class: EvidenceClass::Assumed,
                },
                applicability: DegradeApplicability::SimOnly,
            },
            registry,
        )
    };
    Ok([
        make(SeasonMask(0x03f8), 14, 30, 90, Ratio::new(3, 200)?)?,
        make(SeasonMask(0x0c07), 45, 90, 180, Ratio::new(1, 200)?)?,
    ])
}

fn project_curve(
    curve: &DegradeCurve,
    micros: i128,
    days: &WideFrac,
    work: &mut WorkBudget,
) -> Result<DegradeValuation, HaulError> {
    let threshold = |days: u16| i128::from(days) * i128::from(MICROS_PER_DAY);
    if micros > threshold(curve.unmerchantable_days) {
        return Ok(DegradeValuation::Expired);
    }
    if micros > threshold(curve.downgrade_days) {
        return Ok(match curve.salvage_product {
            Some(product) => DegradeValuation::Reprice { product },
            None => DegradeValuation::Indeterminate(DegradeIndeterminate::MissingSalvageProduct),
        });
    }
    let factor = if micros <= threshold(curve.stain_days) {
        WideFrac::integer(1)
    } else {
        let elapsed = days.sub(&WideFrac::integer(i128::from(curve.stain_days)), work)?;
        let loss = elapsed.mul(&WideFrac::from_ratio(curve.daily_value_loss), work)?;
        let value = WideFrac::integer(1).sub(&loss, work)?;
        if value.is_negative() {
            WideFrac::integer(0)
        } else {
            value
        }
    };
    Ok(DegradeValuation::OriginalProduct { factor })
}

fn validate_rule(spec: &DegradeRuleSpec, registry: &UnitRegistry) -> Result<(), HaulError> {
    canonical::to_bytes(&spec.edition)?;
    canonical::to_bytes(&spec.evidence.class)?;
    spec.per.measurand().validate()?;
    if let DegradeApplicability::World(world) = &spec.applicability {
        canonical::to_bytes(world)?;
    }
    if !spec.season.is_valid() || spec.season.0 == 0 {
        return Err(HaulError::new(
            110,
            "degrade.rule.season",
            "a nonempty twelve-month season mask is required",
        ));
    }
    if spec.curve.stain_days > spec.curve.downgrade_days
        || spec.curve.downgrade_days >= spec.curve.unmerchantable_days
        || spec.curve.daily_value_loss.num() < 0
    {
        return Err(HaulError::new(
            110,
            "degrade.rule.curve",
            "require stain <= downgrade < expiry and a nonnegative daily value loss",
        ));
    }
    if spec.curve.salvage_product == Some(spec.product) {
        return Err(HaulError::new(
            110,
            "degrade.rule.salvage",
            "the explicitly lower product must differ from the original product",
        ));
    }
    let quantity = spec.per.quantity();
    if !matches!(
        spec.per.measurand().kind,
        QuantityKind::Mass | QuantityKind::Volume
    ) || !quantity
        .unit_definition()
        .si
        .is_some_and(|factor| factor.num() > 0)
        || quantity.value().mantissa <= 0
        || spec.per.measurand().kind != quantity.unit_definition().dimension
        || &spec.per.measurand().bases != quantity.bases()
    {
        return Err(HaulError::new(
            107,
            "degrade.rule.quantity",
            "supply a positive admitted physical mass or volume denominator",
        ));
    }
    if registry.row(quantity.value().unit) != Some(quantity.unit_definition()) {
        return Err(HaulError::new(
            109,
            "degrade.rule.unit",
            "a supplied rule's complete admitted unit definition changed or is absent",
        ));
    }
    registry.validate_exact(&quantity.value(), quantity.bases())?;
    Ok(())
}

fn physical(quantity: &MeasuredQty, registry: &UnitRegistry) -> Result<(), HaulError> {
    quantity.measurand().validate()?;
    if quantity.has_binary64_origin() {
        return Err(HaulError::new(
            121,
            "degrade.quantity",
            "binary64-origin stock requires explicit recorded quantization",
        ));
    }
    if !matches!(
        quantity.measurand().kind,
        QuantityKind::Mass | QuantityKind::Volume
    ) || !quantity
        .unit_definition()
        .si
        .is_some_and(|factor| factor.num() > 0)
        || quantity.fraction().is_negative()
        || quantity.fraction().is_zero()
    {
        return Err(HaulError::new(
            107,
            "degrade.quantity",
            "a strictly positive physical mass or volume stock is required",
        ));
    }
    if registry.row(quantity.unit()) != Some(quantity.unit_definition()) {
        return Err(HaulError::new(
            109,
            "degrade.quantity.unit",
            "the admitted stock unit definition changed or is absent",
        ));
    }
    registry.validate_exact(
        &ExactQty::new(0, 0, quantity.unit()),
        &quantity.measurand().bases,
    )?;
    Ok(())
}
fn same_coordinate(left: &MeasuredQty, right: &MeasuredQty) -> bool {
    left.measurand() == right.measurand() && left.unit_definition() == right.unit_definition()
}
fn rule_coordinate_matches(per: &HaulDenominator, quantity: &MeasuredQty) -> bool {
    per.measurand() == quantity.measurand()
        && per.quantity().unit_definition() == quantity.unit_definition()
        && per.quantity().bases() == &quantity.measurand().bases
}

fn definition(value: &UnitRow) -> Value {
    obj([
        ("id", value.id.to_value()),
        ("dimension", value.dimension.to_value()),
        ("si", value.si.to_value()),
        ("bases", value.bases.to_value()),
    ])
}
fn measured(value: &MeasuredQty) -> Value {
    obj([
        (
            "fraction",
            canonical::hex_bytes(&value.fraction().to_bytes()),
        ),
        ("measurand", value.measurand().to_value()),
        ("unit_definition", definition(value.unit_definition())),
    ])
}
fn denominator(value: &HaulDenominator) -> Value {
    obj([
        ("measurand", value.measurand().to_value()),
        ("quantity", value.quantity().value().to_value()),
        ("bases", value.quantity().bases().to_value()),
        (
            "unit_definition",
            definition(value.quantity().unit_definition()),
        ),
    ])
}
fn source(value: &HaulEvidence) -> Value {
    obj([
        ("source", value.source.digest.to_value()),
        ("evidence", value.class.to_value()),
    ])
}
fn stage(value: CustodyStage) -> Value {
    Value::str(match value {
        CustodyStage::Landing => "Landing",
        CustodyStage::Yard => "Yard",
        CustodyStage::MillYard => "MillYard",
    })
}
fn location(value: &CustodyLocation) -> Value {
    obj([
        ("node", value.node.to_value()),
        ("stage", stage(value.stage)),
    ])
}
fn rule_value(value: &DegradeRuleSpec) -> Value {
    let applicability = match &value.applicability {
        DegradeApplicability::SimOnly => Value::str("SimOnly"),
        DegradeApplicability::World(world) => variant("World", world.to_value()),
    };
    obj([
        ("format", Value::str(RULE_DOMAIN)),
        ("version", 1_u8.to_value()),
        ("edition", value.edition.to_value()),
        ("product", value.product.to_value()),
        ("stage", stage(value.stage)),
        ("season", value.season.to_value()),
        ("per", denominator(&value.per)),
        ("evidence", source(&value.evidence)),
        ("applicability", applicability),
        (
            "curve",
            obj([
                ("stain_days", value.curve.stain_days.to_value()),
                ("downgrade_days", value.curve.downgrade_days.to_value()),
                (
                    "unmerchantable_days",
                    value.curve.unmerchantable_days.to_value(),
                ),
                ("daily_value_loss", value.curve.daily_value_loss.to_value()),
                ("salvage_product", value.curve.salvage_product.to_value()),
            ]),
        ),
    ])
}
fn rule_record(value: &DegradeRule) -> Value {
    obj([
        ("digest", value.digest.to_value()),
        ("rule", rule_value(&value.spec)),
    ])
}
fn cohort_value(value: &CustodyCohort) -> Value {
    obj([
        ("origin", value.origin().to_value()),
        ("quantity", measured(value.quantity())),
        ("cut_at", value.cut_at().to_value()),
        ("created_at", value.created_at().to_value()),
        ("available_at", value.available_at().to_value()),
        ("source", source(value.source())),
    ])
}
fn lot_value(value: &CustodyLot) -> Value {
    let mut cohorts: Vec<_> = value.cohorts().iter().collect();
    cohorts.sort_by_key(|cohort| cohort.origin());
    obj([
        ("id", value.id().to_value()),
        ("world", value.world().to_value()),
        ("product", value.product().to_value()),
        ("quantity", measured(value.quantity())),
        ("location", location(value.location())),
        ("created_at", value.created_at().to_value()),
        ("state_valid_from", value.state_valid_from().to_value()),
        (
            "cohorts",
            Value::Array(cohorts.into_iter().map(cohort_value).collect()),
        ),
        (
            "tickets",
            Value::Array(value.tickets().iter().map(Canonical::to_value).collect()),
        ),
        ("evidence", value.evidence().to_value()),
    ])
}
fn projection_value(value: &CohortDegradation) -> Value {
    let valuation = match &value.valuation {
        DegradeValuation::OriginalProduct { factor } => variant(
            "OriginalProduct",
            obj([("factor", canonical::hex_bytes(&factor.to_bytes()))]),
        ),
        DegradeValuation::Reprice { product } => {
            variant("Reprice", obj([("product", product.to_value())]))
        }
        DegradeValuation::Expired => Value::str("Expired"),
        DegradeValuation::Indeterminate(reason) => variant(
            "Indeterminate",
            Value::str(match reason {
                DegradeIndeterminate::NoMatchingRule => "NoMatchingRule",
                DegradeIndeterminate::QuantityContextMismatch => "QuantityContextMismatch",
                DegradeIndeterminate::MissingSalvageProduct => "MissingSalvageProduct",
            }),
        ),
    };
    obj([
        ("origin", value.origin.to_value()),
        ("quantity", measured(&value.quantity)),
        ("cut_at", value.cut_at.to_value()),
        ("created_at", value.created_at.to_value()),
        ("available_at", value.available_at.to_value()),
        ("source", source(&value.source)),
        ("evidence", value.evidence.to_value()),
        (
            "elapsed_days",
            canonical::hex_bytes(&value.elapsed_days.to_bytes()),
        ),
        ("rule", value.rule.to_value()),
        (
            "rule_evidence",
            value.rule_evidence.as_ref().map_or(Value::Null, source),
        ),
        ("valuation", valuation),
    ])
}

fn limit(field: &str) -> HaulError {
    HaulError::new(
        242,
        field,
        "degradation input or audit record exceeds its resource bound",
    )
}
fn charge(total: &mut usize, amount: usize) -> Result<(), HaulError> {
    *total = total
        .checked_add(amount)
        .filter(|n| *n <= MAX_DEGRADE_RECORD_BYTES)
        .ok_or_else(|| limit("degrade.record"))?;
    Ok(())
}
fn check_size(value: &Value, limit_bytes: usize) -> Result<(), HaulError> {
    // An upper bound on encoded bytes, checked before encoding. JSON escaping
    // is at most six bytes per source byte; integer/float spellings fit in 64.
    fn size(value: &Value, remaining: &mut usize) -> bool {
        let debit = match value {
            Value::Null | Value::Bool(_) => 5,
            Value::Int(_) | Value::BigInt(_) | Value::BigUInt(_) | Value::Float(_) => 64,
            Value::Str(s) => match s.len().checked_mul(6).and_then(|n| n.checked_add(2)) {
                Some(n) => n,
                None => return false,
            },
            Value::Array(values) => {
                if values.len().checked_add(2).is_none_or(|n| n > *remaining) {
                    return false;
                }
                *remaining -= values.len() + 2;
                return values.iter().all(|value| size(value, remaining));
            }
            Value::Object(values) => {
                if values
                    .len()
                    .checked_mul(4)
                    .and_then(|n| n.checked_add(2))
                    .is_none_or(|n| n > *remaining)
                {
                    return false;
                }
                *remaining -= values.len() * 4 + 2;
                for (key, value) in values {
                    let Some(key_size) = key.len().checked_mul(6) else {
                        return false;
                    };
                    if key_size > *remaining {
                        return false;
                    }
                    *remaining -= key_size;
                    if !size(value, remaining) {
                        return false;
                    }
                }
                return true;
            }
        };
        if debit > *remaining {
            return false;
        }
        *remaining -= debit;
        true
    }
    let mut remaining = limit_bytes;
    if !size(value, &mut remaining) {
        return Err(limit("degrade.record"));
    }
    Ok(())
}
fn bounded_encode(value: &Value, limit_bytes: usize) -> Result<Vec<u8>, HaulError> {
    check_size(value, limit_bytes)?;
    let bytes = canonical::encode(value)?;
    if bytes.len() > limit_bytes {
        return Err(limit("degrade.record"));
    }
    Ok(bytes)
}

//! Explicit Assumed Sim-only salvage fixtures; no physical inventory loss.
use fforest_core::{
    canonical::{self, Canonical, Value, obj},
    ids::{
        Digest32, EvidenceRef, FamilyDigest, HostId, LotId, MethodEditionId, NodeRef,
        TruthCommitment, WorldId, WorldKind,
    },
    money::wide::{DEFAULT_WORK_LIMIT, WideFrac},
    time::{CivilDate, ForestTime},
    units::{
        BasisTag, EvidenceClass, ExactQty, MeasUnit, MeasurandId, MeasuredQty, QuantityKind,
        RuleEditionId, UnitRegistry,
    },
};
use fforest_market::woodflow::*;

pub fn digest(value: u8) -> Digest32 {
    Digest32([value; 32])
}
pub fn source(value: u8) -> HaulEvidence {
    HaulEvidence {
        source: EvidenceRef {
            digest: digest(value),
        },
        class: EvidenceClass::Assumed,
    }
}
pub fn instant(month: u8, day: u8) -> ForestTime {
    ForestTime::from_civil(CivilDate::new(2026, month, day).unwrap(), 0).unwrap()
}
pub fn after(at: ForestTime, days: i64) -> ForestTime {
    at.checked_add_days(days).unwrap()
}

pub struct Scenario {
    pub registry: UnitRegistry,
    pub world: WorldKind,
    pub product: Digest32,
    pub salvage: Digest32,
    pub edition: RuleEditionId,
    pub per: HaulDenominator,
    pub cut_at: ForestTime,
}
impl Scenario {
    pub fn new() -> Self {
        let registry = UnitRegistry::embedded().unwrap();
        let measurand = MeasurandId::new(
            QuantityKind::Mass,
            MethodEditionId::new("degrade-probe.green-mass.v1").unwrap(),
            [BasisTag::Green].into_iter().collect(),
        )
        .unwrap();
        let per = HaulDenominator::new(
            measurand.clone(),
            registry
                .bind_exact(ExactQty::new(1, 0, MeasUnit(3)), measurand.bases.clone())
                .unwrap(),
        )
        .unwrap();
        let truth = TruthCommitment::new(
            FamilyDigest(digest(240)),
            digest(241),
            vec![],
            HostId::new("degrade-fixture-host").unwrap(),
        )
        .unwrap();
        Self {
            registry,
            world: WorldKind::Sim {
                world: WorldId(digest(242)),
                truth,
            },
            product: digest(200),
            salvage: digest(201),
            edition: RuleEditionId("supplied-salvage-v1".into()),
            per,
            cut_at: instant(7, 1),
        }
    }
    pub fn quantity(&self, value: i128) -> MeasuredQty {
        MeasuredQty::from_fraction(
            WideFrac::integer(value),
            MeasUnit(3),
            self.per.measurand().clone(),
            &self.registry,
        )
        .unwrap()
    }
    pub fn input(
        &self,
        id: u8,
        cut_at: ForestTime,
        quantity: i128,
        stage: CustodyStage,
    ) -> CutLotInput {
        CutLotInput {
            id: LotId(digest(id)),
            world: self.world.clone(),
            product: self.product,
            quantity: self.quantity(quantity),
            location: CustodyLocation {
                node: NodeRef::new("landing").unwrap(),
                stage,
            },
            cut_at,
            created_at: cut_at,
            available_at: cut_at,
            source: source(id),
        }
    }
    pub fn lot(
        &self,
        id: u8,
        cut_at: ForestTime,
        quantity: i128,
        stage: CustodyStage,
    ) -> CustodyLot {
        CustodyLot::new(self.input(id, cut_at, quantity, stage), &self.registry).unwrap()
    }
    pub fn rules(&self, stage: CustodyStage) -> Vec<DegradeRule> {
        supplied_southern_pine_salvage_rules(
            self.edition.clone(),
            self.product,
            stage,
            self.per.clone(),
            Some(self.salvage),
            source(250).source,
            &self.registry,
        )
        .unwrap()
        .to_vec()
    }
    pub fn project(
        &self,
        lot: &CustodyLot,
        rules: &[DegradeRule],
        at: ForestTime,
    ) -> Result<DegradationReport, HaulError> {
        project_degradation_utc(
            lot,
            rules,
            &self.edition,
            at,
            &self.registry,
            DEFAULT_WORK_LIMIT,
        )
    }
    pub fn opening(&self, lots: &[CustodyLot], at: ForestTime) -> CustodyState {
        let context = CustodyContext::new(
            self.world.clone(),
            MeasUnit(3),
            self.per.measurand().clone(),
            &self.registry,
        )
        .unwrap();
        CustodyState::new(context, at, at, lots, &self.registry, DEFAULT_WORK_LIMIT).unwrap()
    }
    pub fn event(&self, id: u8, at: ForestTime, action: CustodyAction) -> CustodyEvent {
        CustodyEvent {
            id: digest(id),
            world: self.world.clone(),
            at,
            available_at: at,
            evidence: source(id),
            action,
        }
    }
}

impl Default for Scenario {
    fn default() -> Self {
        Self::new()
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let s = Scenario::new();
    let lot = s.lot(1, s.cut_at, 400, CustodyStage::Landing);
    let opening = lot.clone();
    let rules = s.rules(CustodyStage::Landing);
    for day in [0, 14, 21, 30, 31, 90, 91] {
        let report = s.project(&lot, &rules, after(s.cut_at, day))?;
        let result = match report.cohorts()[0].valuation() {
            DegradeValuation::OriginalProduct { factor } => format!(
                "original-product factor {}/{}",
                factor.numerator().to_i128()?,
                factor.denominator().to_i128()?
            ),
            DegradeValuation::Reprice { product } => {
                format!("reprice against supplied product {product}")
            }
            DegradeValuation::Expired => "expired; 400 green short tons remain in custody".into(),
            DegradeValuation::Indeterminate(reason) => format!("indeterminate: {reason:?}"),
        };
        let record = obj([
            ("day", day.to_value()),
            ("result", Value::str(result)),
            (
                "physical_quantity",
                Value::str("400 green short tons, unchanged"),
            ),
            ("snapshot_valid_from", lot.state_valid_from().to_value()),
            ("rule", report.cohorts()[0].rule().to_value()),
            ("projection", report.digest().to_value()),
            ("evidence", report.evidence().to_value()),
        ]);
        println!("{}", String::from_utf8(canonical::encode(&record)?)?);
    }
    assert_eq!(lot, opening);
    Ok(())
}

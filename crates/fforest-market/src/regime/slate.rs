//! §16.4 executable baseline and non-executable analytical comparator enums (`BD-181`,
//! `B3D-WP-05b-12`, `ADR-REG-05`, `INV-REG-3`).
//!
//! Defined once here in `fforest-market::regime::slate` at M1; moves to `fforest-schedule` at M2
//! so `BD-350`, `BD-351`, and `BD-352` import both enums without redefining them.
//!
//! Pure K3 module (zero I/O, zero bare-float public parameters; §31.5).

use super::legality::SyntheticEdition;
use super::types::{Action, LegalityReceipt, RegimeSpec, read_field};
use fforest_core::canonical::{
    self, Canonical, Error as CanonicalError, Value, obj, require_fields, variant,
};
use fforest_core::ids::{RegimeId, RequirementId};
use fforest_core::refusal::{REF_140, REF_144, REF_218, Refusal};
use fforest_core::units::RuleEditionId;

fn ref_140(locator: &str) -> Refusal {
    Refusal::at(REF_140, locator).expect("registered REF_140")
}

fn ref_144(locator: &str) -> Refusal {
    Refusal::at(REF_144, locator).expect("registered REF_144")
}

fn ref_218(locator: &str) -> Refusal {
    Refusal::at(REF_218, locator).expect("registered REF_218")
}

/// §16.4 executable outside-option baseline (`B3D-WP-05b-12`, A13, FS-14B).
///
/// Exactly one baseline belongs to every executable stand slate:
/// - `LawfulHold(RegimeId)` when the active rule edition permits holding/deferring;
/// - `MinimumComplianceAction(RegimeId)` when holding is illegal under the edition and a
///   mandatory compliance action with declared waste is required.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ExecutableBaseline {
    LawfulHold(RegimeId),
    MinimumComplianceAction(RegimeId),
}

impl ExecutableBaseline {
    pub const fn regime(&self) -> RegimeId {
        match self {
            Self::LawfulHold(id) | Self::MinimumComplianceAction(id) => *id,
        }
    }
}

impl Canonical for ExecutableBaseline {
    fn to_value(&self) -> Value {
        match self {
            Self::LawfulHold(id) => variant("LawfulHold", id.to_value()),
            Self::MinimumComplianceAction(id) => variant("MinimumComplianceAction", id.to_value()),
        }
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        let fields = value
            .as_object()
            .filter(|f| f.len() == 1)
            .ok_or_else(|| CanonicalError::new(0, "invalid ExecutableBaseline variant"))?;
        match fields[0].0.as_str() {
            "LawfulHold" => Ok(Self::LawfulHold(RegimeId::from_value(&fields[0].1)?)),
            "MinimumComplianceAction" => Ok(Self::MinimumComplianceAction(RegimeId::from_value(
                &fields[0].1,
            )?)),
            _ => Err(CanonicalError::new(0, "unknown ExecutableBaseline variant")),
        }
    }
}

/// §16.4 labeled non-executable comparator (`B3D-WP-05b-12`, `ADR-REG-05`).
///
/// An illegal hold is barred from the executable slate and may appear **only** as
/// `AnalyticalComparator::InfeasibleHold { regime, barred_by }` for mandate opportunity-cost
/// reporting.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum AnalyticalComparator {
    InfeasibleHold {
        regime: RegimeId,
        barred_by: Vec<RequirementId>,
    },
    CustomNonExecutable {
        regime: RegimeId,
        reason: String,
    },
}

impl AnalyticalComparator {
    pub const fn regime(&self) -> RegimeId {
        match self {
            Self::InfeasibleHold { regime, .. } | Self::CustomNonExecutable { regime, .. } => {
                *regime
            }
        }
    }
}

impl Canonical for AnalyticalComparator {
    fn to_value(&self) -> Value {
        match self {
            Self::InfeasibleHold { regime, barred_by } => variant(
                "InfeasibleHold",
                obj([
                    ("barred_by", barred_by.to_value()),
                    ("regime", regime.to_value()),
                ]),
            ),
            Self::CustomNonExecutable { regime, reason } => variant(
                "CustomNonExecutable",
                obj([
                    ("reason", Value::str(reason)),
                    ("regime", regime.to_value()),
                ]),
            ),
        }
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        let fields = value
            .as_object()
            .filter(|f| f.len() == 1)
            .ok_or_else(|| CanonicalError::new(0, "invalid AnalyticalComparator variant"))?;
        match fields[0].0.as_str() {
            "InfeasibleHold" => {
                require_fields(&fields[0].1, &["barred_by", "regime"])?;
                Ok(Self::InfeasibleHold {
                    regime: read_field(&fields[0].1, "regime")?,
                    barred_by: read_field(&fields[0].1, "barred_by")?,
                })
            }
            "CustomNonExecutable" => {
                require_fields(&fields[0].1, &["reason", "regime"])?;
                Ok(Self::CustomNonExecutable {
                    regime: read_field(&fields[0].1, "regime")?,
                    reason: read_field(&fields[0].1, "reason")?,
                })
            }
            _ => Err(CanonicalError::new(
                0,
                "unknown AnalyticalComparator variant",
            )),
        }
    }
}

/// Admitted executable regime slate for one stand (`BD-181`, `ADR-REG-05`, `INV-REG-3`).
///
/// Guarantees:
/// - `baseline` is either `LawfulHold` (only when `edition.hold_lawful`) or
///   `MinimumComplianceAction` (when `!edition.hold_lawful`);
/// - no illegal hold can enter `baseline` or `candidates` (`FFOREST-REF-140` / `144`);
/// - infeasible holds live strictly in `comparators` as `AnalyticalComparator::InfeasibleHold`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StandRegimeSlate {
    edition: RuleEditionId,
    baseline: ExecutableBaseline,
    candidates: Vec<RegimeId>,
    comparators: Vec<AnalyticalComparator>,
}

impl StandRegimeSlate {
    /// Construct an admitted executable slate by validating the outside-option baseline against
    /// its [`LegalityReceipt`] and [`SyntheticEdition`].
    pub fn new(
        baseline_spec: &RegimeSpec,
        baseline_receipt: &LegalityReceipt,
        edition: &SyntheticEdition,
    ) -> Result<Self, Refusal> {
        if baseline_spec.recomputed_id()? != baseline_spec.id
            || baseline_spec.edition != edition.id
            || baseline_receipt.spec != baseline_spec.id
            || baseline_receipt.edition != edition.id
        {
            return Err(ref_218("regime.slate.baseline_receipt_mismatch"));
        }
        let has_defer = baseline_spec
            .steps
            .iter()
            .any(|(_, a)| matches!(a, Action::Defer { .. }));
        let has_mandatory_harvest_with_waste = baseline_spec
            .steps
            .iter()
            .any(|(_, a)| matches!(a, Action::FinalHarvest { waste: Some(_), .. }));

        let baseline = if edition.hold_lawful {
            if !has_defer {
                return Err(ref_144("regime.slate.missing_lawful_hold_baseline"));
            }
            ExecutableBaseline::LawfulHold(baseline_spec.id)
        } else {
            if has_defer {
                return Err(ref_140("regime.slate.illegal_hold_barred_from_executable"));
            }
            if !has_mandatory_harvest_with_waste {
                return Err(ref_144("regime.slate.missing_mandatory_compliance_baseline"));
            }
            ExecutableBaseline::MinimumComplianceAction(baseline_spec.id)
        };

        Ok(Self {
            edition: edition.id.clone(),
            baseline,
            candidates: Vec::new(),
            comparators: Vec::new(),
        })
    }

    /// Admit an additional executable candidate regime into the slate. Refuses `FFOREST-REF-140`
    /// if the candidate contains a `Defer` under a hold-illegal edition (`ADR-REG-05`).
    pub fn admit_candidate(
        &mut self,
        spec: &RegimeSpec,
        receipt: &LegalityReceipt,
        edition: &SyntheticEdition,
    ) -> Result<(), Refusal> {
        if edition.id != self.edition
            || spec.recomputed_id()? != spec.id
            || spec.edition != edition.id
            || receipt.spec != spec.id
            || receipt.edition != edition.id
        {
            return Err(ref_218("regime.slate.candidate_receipt_mismatch"));
        }
        let has_defer = spec
            .steps
            .iter()
            .any(|(_, a)| matches!(a, Action::Defer { .. }));
        if !edition.hold_lawful && has_defer {
            return Err(ref_140("regime.slate.illegal_hold_barred_from_executable"));
        }
        if self.comparators.iter().any(|c| c.regime() == spec.id) {
            return Err(ref_218("regime.slate.candidate_duplicates_comparator"));
        }
        if spec.id != self.baseline.regime() && !self.candidates.contains(&spec.id) {
            self.candidates.push(spec.id);
        }
        Ok(())
    }

    /// Attach a non-executable analytical comparator (such as `InfeasibleHold { regime, barred_by }`
    /// for mandate opportunity-cost reporting). Never promotes it into the executable slate.
    pub fn push_comparator(&mut self, comparator: AnalyticalComparator) -> Result<(), Refusal> {
        match &comparator {
            AnalyticalComparator::InfeasibleHold { barred_by, .. } if barred_by.is_empty() => {
                return Err(ref_218("regime.slate.infeasible_hold_missing_barred_by"));
            }
            AnalyticalComparator::CustomNonExecutable { reason, .. } if reason.trim().is_empty() => {
                return Err(ref_218("regime.slate.custom_comparator_empty_reason"));
            }
            _ => {}
        }
        if comparator.regime() == self.baseline.regime()
            || self.candidates.contains(&comparator.regime())
        {
            return Err(ref_218("regime.slate.comparator_duplicates_executable"));
        }
        if self
            .comparators
            .iter()
            .any(|c| c.regime() == comparator.regime())
        {
            return Err(ref_218("regime.slate.duplicate_comparator"));
        }
        self.comparators.push(comparator);
        Ok(())
    }

    pub fn edition(&self) -> &RuleEditionId {
        &self.edition
    }

    pub const fn baseline(&self) -> ExecutableBaseline {
        self.baseline
    }

    pub fn candidates(&self) -> &[RegimeId] {
        &self.candidates
    }

    pub fn comparators(&self) -> &[AnalyticalComparator] {
        &self.comparators
    }

    /// Encode this slate to canonical P-8 bytes.
    pub fn to_p8_bytes(&self) -> Result<Vec<u8>, Refusal> {
        let doc = obj([
            ("baseline", self.baseline.to_value()),
            ("candidates", self.candidates.to_value()),
            ("comparators", self.comparators.to_value()),
            ("edition", self.edition.to_value()),
        ]);
        canonical::encode(&doc).map_err(|_| ref_218("regime.slate.encode"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::regime::legality::{
        self, SIM_EDITION_DEFAULT, SIM_EDITION_MANDATORY_SALVAGE, SIM_EDITION_STRICT_REGEN,
        SimEditionTable,
    };
    use crate::regime::types::{
        Action, AgeWindow, RegenMethod, RegimeCurrency, Trigger, WastePolicy,
    };
    use fforest_core::data_contract::SpeciesCode;
    use fforest_core::ids::{Digest32, FamilyDigest, HostId, TruthCommitment, WorldId, WorldKind};
    use fforest_growth::inventory::contrast::PhysicalCurrency;
    use fforest_growth::state::StockClass;

    fn sim_world() -> WorldKind {
        WorldKind::Sim {
            world: WorldId(Digest32::derive("test/bd181/slate", b"world")),
            truth: TruthCommitment::new(
                FamilyDigest(Digest32::derive("test/bd181/slate", b"family")),
                Digest32::derive("test/bd181/slate", b"truth"),
                Vec::new(),
                HostId::new("sim-slate").unwrap(),
            )
            .unwrap(),
        }
    }

    fn make_spec(steps: Vec<(Trigger, Action)>, edition: &str) -> RegimeSpec {
        RegimeSpec::new(
            steps,
            RuleEditionId(edition.into()),
            RegimeCurrency::Physical(PhysicalCurrency::Cubic),
            Digest32::derive("test/bd181/slate", b"continuation"),
        )
        .unwrap()
    }

    #[test]
    fn lawful_outside_option_or_mandatory_action_present() {
        let editions = SimEditionTable::load_builtin().unwrap();
        let world = sim_world();

        // Hold-lawful edition -> ExecutableBaseline::LawfulHold.
        let hold_spec = make_spec(
            vec![
                (
                    Trigger::Age(0),
                    Action::Plant {
                        species: SpeciesCode(131),
                        tpa: 500,
                        stock: StockClass::BareRootCmc,
                    },
                ),
                (
                    Trigger::Age(20),
                    Action::Defer {
                        until: Trigger::Age(25),
                    },
                ),
            ],
            SIM_EDITION_DEFAULT,
        );
        let hold_receipt = legality::check(&hold_spec, &world, &editions).unwrap();
        let ed_def = editions.get(&hold_spec.edition).unwrap();
        let slate_hold = StandRegimeSlate::new(&hold_spec, &hold_receipt, ed_def).unwrap();
        assert_eq!(
            slate_hold.baseline(),
            ExecutableBaseline::LawfulHold(hold_spec.id)
        );
        assert_eq!(slate_hold.edition(), &ed_def.id);

        // Mandatory-salvage edition (hold_lawful = false) -> MinimumComplianceAction.
        let mand_spec = make_spec(
            vec![
                (
                    Trigger::Age(0),
                    Action::Plant {
                        species: SpeciesCode(131),
                        tpa: 500,
                        stock: StockClass::BareRootCmc,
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
            SIM_EDITION_MANDATORY_SALVAGE,
        );
        let mand_receipt = legality::check(&mand_spec, &world, &editions).unwrap();
        let ed_mand = editions.get(&mand_spec.edition).unwrap();
        let slate_mand = StandRegimeSlate::new(&mand_spec, &mand_receipt, ed_mand).unwrap();
        assert_eq!(
            slate_mand.baseline(),
            ExecutableBaseline::MinimumComplianceAction(mand_spec.id)
        );
    }

    #[test]
    fn illegal_hold_barred_from_executable_slate() {
        let editions = SimEditionTable::load_builtin().unwrap();
        let world = sim_world();
        let ed_mand = editions
            .get(&RuleEditionId(SIM_EDITION_MANDATORY_SALVAGE.into()))
            .unwrap();

        let mand_spec = make_spec(
            vec![
                (
                    Trigger::Age(0),
                    Action::Plant {
                        species: SpeciesCode(131),
                        tpa: 500,
                        stock: StockClass::BareRootCmc,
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
            SIM_EDITION_MANDATORY_SALVAGE,
        );
        let mand_receipt = legality::check(&mand_spec, &world, &editions).unwrap();
        let mut slate = StandRegimeSlate::new(&mand_spec, &mand_receipt, ed_mand).unwrap();

        // An illegal hold spec under mandatory salvage refuses FFOREST-REF-140 from legality::check
        // and can NEVER enter the executable slate.
        let illegal_hold = make_spec(
            vec![
                (
                    Trigger::Age(0),
                    Action::Plant {
                        species: SpeciesCode(131),
                        tpa: 500,
                        stock: StockClass::BareRootCmc,
                    },
                ),
                (
                    Trigger::Age(12),
                    Action::Defer {
                        until: Trigger::Age(18),
                    },
                ),
            ],
            SIM_EDITION_MANDATORY_SALVAGE,
        );
        assert_eq!(
            legality::check(&illegal_hold, &world, &editions)
                .unwrap_err()
                .code(),
            REF_140
        );

        // Even as a comparator, it lives strictly as AnalyticalComparator::InfeasibleHold with barred_by.
        let req_id = RequirementId(Digest32::derive("test/bd181/slate", b"salvage-order"));
        slate
            .push_comparator(AnalyticalComparator::InfeasibleHold {
                regime: illegal_hold.id,
                barred_by: vec![req_id],
            })
            .unwrap();
        assert_eq!(slate.candidates().len(), 0);
        assert_eq!(slate.comparators().len(), 1);
    }

    #[test]
    fn slate_enums_match_16_4() {
        let r1 = RegimeId(Digest32::derive("test/bd181/slate", b"r1"));
        let r2 = RegimeId(Digest32::derive("test/bd181/slate", b"r2"));
        let req = RequirementId(Digest32::derive("test/bd181/slate", b"req-1"));

        let b1 = ExecutableBaseline::LawfulHold(r1);
        let b2 = ExecutableBaseline::MinimumComplianceAction(r2);
        assert_eq!(
            canonical::from_bytes::<ExecutableBaseline>(&canonical::to_bytes(&b1).unwrap()).unwrap(),
            b1
        );
        assert_eq!(
            canonical::from_bytes::<ExecutableBaseline>(&canonical::to_bytes(&b2).unwrap()).unwrap(),
            b2
        );

        let c1 = AnalyticalComparator::InfeasibleHold {
            regime: r1,
            barred_by: vec![req],
        };
        let c2 = AnalyticalComparator::CustomNonExecutable {
            regime: r2,
            reason: "illustrative comparator".into(),
        };
        assert_eq!(
            canonical::from_bytes::<AnalyticalComparator>(&canonical::to_bytes(&c1).unwrap())
                .unwrap(),
            c1
        );
        assert_eq!(
            canonical::from_bytes::<AnalyticalComparator>(&canonical::to_bytes(&c2).unwrap())
                .unwrap(),
            c2
        );
    }

    #[test]
    fn slate_rejects_tampered_spec_and_cross_edition_candidate() {
        let editions = SimEditionTable::load_builtin().unwrap();
        let world = sim_world();
        let mut hold_spec = make_spec(
            vec![
                (
                    Trigger::Age(0),
                    Action::Plant {
                        species: SpeciesCode(131),
                        tpa: 500,
                        stock: StockClass::BareRootCmc,
                    },
                ),
                (
                    Trigger::Age(20),
                    Action::Defer {
                        until: Trigger::Age(25),
                    },
                ),
            ],
            SIM_EDITION_DEFAULT,
        );
        let hold_receipt = legality::check(&hold_spec, &world, &editions).unwrap();
        let ed_def = editions.get(&hold_spec.edition).unwrap();

        let mut slate = StandRegimeSlate::new(&hold_spec, &hold_receipt, ed_def).unwrap();

        // Cross-edition candidate is refused with REF_218.
        let strict_spec = make_spec(
            vec![
                (
                    Trigger::Age(0),
                    Action::Plant {
                        species: SpeciesCode(131),
                        tpa: 500,
                        stock: StockClass::BareRootCmc,
                    },
                ),
                (
                    Trigger::Age(20),
                    Action::Defer {
                        until: Trigger::Age(25),
                    },
                ),
            ],
            SIM_EDITION_STRICT_REGEN,
        );
        let strict_receipt = legality::check(&strict_spec, &world, &editions).unwrap();
        let ed_strict = editions.get(&strict_spec.edition).unwrap();
        assert_eq!(
            slate
                .admit_candidate(&strict_spec, &strict_receipt, ed_strict)
                .unwrap_err()
                .code(),
            REF_218
        );

        // Mutating steps after receipt without recomputing id is refused with REF_218.
        hold_spec.steps.pop();
        assert_eq!(
            StandRegimeSlate::new(&hold_spec, &hold_receipt, ed_def)
                .unwrap_err()
                .code(),
            REF_218
        );
    }

    #[test]
    fn slate_admit_candidate_rejects_existing_comparator() {
        let editions = SimEditionTable::load_builtin().unwrap();
        let world = sim_world();
        let ed_def = editions
            .get(&RuleEditionId(SIM_EDITION_DEFAULT.into()))
            .unwrap();
        let hold_spec = make_spec(
            vec![
                (
                    Trigger::Age(0),
                    Action::Plant {
                        species: SpeciesCode(131),
                        tpa: 500,
                        stock: StockClass::BareRootCmc,
                    },
                ),
                (
                    Trigger::Age(20),
                    Action::Defer {
                        until: Trigger::Age(25),
                    },
                ),
            ],
            SIM_EDITION_DEFAULT,
        );
        let alt_spec = make_spec(
            vec![
                (
                    Trigger::Age(0),
                    Action::Plant {
                        species: SpeciesCode(131),
                        tpa: 450,
                        stock: StockClass::BareRootCmc,
                    },
                ),
                (
                    Trigger::Age(20),
                    Action::Defer {
                        until: Trigger::Age(25),
                    },
                ),
            ],
            SIM_EDITION_DEFAULT,
        );
        let hold_receipt = legality::check(&hold_spec, &world, &editions).unwrap();
        let alt_receipt = legality::check(&alt_spec, &world, &editions).unwrap();
        let mut slate = StandRegimeSlate::new(&hold_spec, &hold_receipt, ed_def).unwrap();
        slate
            .push_comparator(AnalyticalComparator::CustomNonExecutable {
                regime: alt_spec.id,
                reason: "held as analytical benchmark only".into(),
            })
            .unwrap();
        // Attempting to admit the same RegimeId into executable candidates must refuse 218.
        assert_eq!(
            slate
                .admit_candidate(&alt_spec, &alt_receipt, ed_def)
                .unwrap_err()
                .code(),
            REF_218
        );
        assert!(slate.candidates().is_empty());
    }
}

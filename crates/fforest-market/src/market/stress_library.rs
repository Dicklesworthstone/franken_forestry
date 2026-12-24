//! Named stress-scenario library and cross-participant margin-incidence report
//! (`BD-908`, `ff-wp-11-a07.1`, §19 & §18, Gemini §24/§17/§25).
//!
//! Pure Layer-K2 composition over existing market and woodflow mechanisms:
//! - Layer-1 shocks (`MillClosure`, `MillOpening`, `ResidueOutletLoss`, BD-199),
//! - Layer-2 response families (`BindingStageIncidence`, demand/supply shifts, BD-200),
//! - contractor diesel & haul-leg freight cards (BD-193/BD-195),
//! - run/idle/close thresholds and chip-outlet coupling (BD-372/BD-373),
//! - deliverable-supply waterfall (`supply_filters`, BD-910).
//!
//! All Gemini stress-table magnitudes are explicitly labelled `[U]`
//! (`EvidenceClass::ModelledUncalibrated`) as context only. Assertions test
//! structural sign patterns that follow from the underlying mechanisms.

use std::collections::BTreeSet;

use fforest_claim::{EvidenceClass, claim::evidence};
use fforest_core::{
    canonical::{self, Value},
    ids::{Digest32, Sha256},
    refusal,
    sha256::sha256,
    units::Ratio,
};

use super::{
    MarketError,
    supply_filters::{
        FilterKind, RatioOrRange, SupplyFilter, compute_supply_waterfall,
    },
};

pub const STRESS_LIBRARY_EDITION_V1: &str = "stress-library-m2-v1";

/// Value-chain participant tracked by the cross-participant incidence view.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Participant {
    Landowner,
    LoggingContractor,
    Sawmill,
    OsbMill,
    KraftMill,
    Treater,
}

impl Participant {
    pub const ALL: [Self; 6] = [
        Self::Landowner,
        Self::LoggingContractor,
        Self::Sawmill,
        Self::OsbMill,
        Self::KraftMill,
        Self::Treater,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Landowner => "landowner",
            Self::LoggingContractor => "logging_contractor",
            Self::Sawmill => "sawmill",
            Self::OsbMill => "osb_mill",
            Self::KraftMill => "kraft_mill",
            Self::Treater => "treater",
        }
    }
}

/// Stage of the forest-products chain capturing scarcity rents or binding capacity.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum BindingStage {
    TimberSupply,
    LoggingCapacity,
    SawmillCapacity,
    PulpChipOutlet,
    EndDemand,
    FreightLogistics,
}

impl BindingStage {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::TimberSupply => "timber_supply",
            Self::LoggingCapacity => "logging_capacity",
            Self::SawmillCapacity => "sawmill_capacity",
            Self::PulpChipOutlet => "pulp_chip_outlet",
            Self::EndDemand => "end_demand",
            Self::FreightLogistics => "freight_logistics",
        }
    }
}

/// Typed outlet availability state for a local fibre stream (pulpwood / residual chips).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OutletState {
    Open { active_outlets: u32 },
    NoOutlet { closed_outlet_id: String },
}

impl OutletState {
    pub fn is_no_outlet(&self) -> bool {
        matches!(self, Self::NoOutlet { .. })
    }

    pub fn as_label(&self) -> String {
        match self {
            Self::Open { active_outlets } => format!("open:{active_outlets}"),
            Self::NoOutlet { closed_outlet_id } => format!("no_outlet:{closed_outlet_id}"),
        }
    }
}

/// Mill archetype affected by a Layer-1 structural event.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MillRole {
    Sawmill,
    PulpKraft,
    Osb,
}

/// Layer-1 event kind composing BD-199 and BD-373 mechanics.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LayerOneEventKind {
    MillClosure {
        role: MillRole,
        outlet_id: String,
    },
    MillOpening {
        role: MillRole,
        capacity_mmbf: u32,
        distance_mi: u32,
    },
    ResidueOutletLoss {
        extra_chip_freight_cents_per_ton: i64,
    },
}

/// Layer-2 uncalibrated response family (BD-200).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LayerTwoFamilyKind {
    /// Captures rent accrual when one stage's capacity binds (e.g. sawmill capacity
    /// binding during a lumber rally leaves Southern stumpage flat).
    BindingStageIncidence {
        binding: BindingStage,
        end_product_margin_delta_cents_per_ton: i64,
        stumpage_passthrough_bps: i64,
    },
    /// Broad end-demand or sawlog-deliverability shift across participants.
    BasketShift {
        binding: BindingStage,
        sawlog_stumpage_delta_cents_per_ton: i64,
        pulpwood_stumpage_delta_cents_per_ton: i64,
        lumber_panel_margin_delta_cents_per_ton: i64,
        contractor_rate_delta_cents_per_ton: i64,
        treater_margin_delta_cents_per_ton: i64,
    },
}

/// Cost-card or deliverable-supply shock (BD-193/BD-195/BD-910).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CostShockKind {
    /// Diesel price shock on logging contractor cards and haul-leg variable freight.
    DieselFreight {
        contractor_cost_increase_cents_per_ton: i64,
        haul_rate_increase_cents_per_ton_mile: i64,
    },
    /// Tightening of landowner willingness or operability in the §19.3 supply waterfall.
    DeliverableSupplyTightening {
        willingness_ratio_bps: i64,
    },
}

/// One component of a stress scenario; every component references a known catalog row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ShockComponent {
    LayerOneEvent {
        ref_id: String,
        kind: LayerOneEventKind,
    },
    LayerTwoFamily {
        ref_id: String,
        kind: LayerTwoFamilyKind,
    },
    CostShock {
        ref_id: String,
        kind: CostShockKind,
    },
}

impl ShockComponent {
    pub fn ref_id(&self) -> &str {
        match self {
            Self::LayerOneEvent { ref_id, .. }
            | Self::LayerTwoFamily { ref_id, .. }
            | Self::CostShock { ref_id, .. } => ref_id,
        }
    }
}

/// Uncalibrated context figure from Gemini §24 / §17; context only, never an assertion target.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UContext {
    pub label: String,
    pub figure: String,
    pub source: String,
    pub evidence: EvidenceClass,
}

impl UContext {
    pub fn uncalibrated(
        label: impl Into<String>,
        figure: impl Into<String>,
        source: impl Into<String>,
    ) -> Self {
        Self {
            label: label.into(),
            figure: figure.into(),
            source: source.into(),
            evidence: EvidenceClass::ModelledUncalibrated,
        }
    }
}

/// Edition-pinned named stress scenario.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StressScenario {
    pub id: String,
    pub edition: String,
    pub composition: Vec<ShockComponent>,
    pub context: Vec<UContext>,
}

/// Registry of admissible mechanism row identifiers that a scenario may reference.
/// Any reference missing from this catalog is refused with `FFOREST-REF-210`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MechanismCatalog {
    pub layer1_events: BTreeSet<String>,
    pub layer2_families: BTreeSet<String>,
    pub cost_cards: BTreeSet<String>,
}

impl MechanismCatalog {
    pub fn m2_default() -> Self {
        Self {
            layer1_events: [
                "evt.mill_closure.local_pulp",
                "evt.mill_closure.rival_sawmill",
                "evt.mill_opening.sawmill_300mmbf_30mi",
                "evt.residue_outlet_loss.chip_freight",
            ]
            .into_iter()
            .map(str::to_owned)
            .collect(),
            layer2_families: [
                "fam.binding_stage_incidence.sawmill_cap",
                "fam.basket_shift.housing_downturn",
                "fam.basket_shift.delivered_sawlog_spike",
                "fam.basket_shift.pulp_closure_rebalance",
                "fam.basket_shift.competing_sawmill_entry",
                "fam.basket_shift.rival_sawmill_exit",
            ]
            .into_iter()
            .map(str::to_owned)
            .collect(),
            cost_cards: [
                "cost.contractor_diesel_and_haul_v1",
                "cost.supply_waterfall_willingness_v1",
            ]
            .into_iter()
            .map(str::to_owned)
            .collect(),
        }
    }

    pub fn contains_component(&self, comp: &ShockComponent) -> bool {
        match comp {
            ShockComponent::LayerOneEvent { ref_id, .. } => self.layer1_events.contains(ref_id),
            ShockComponent::LayerTwoFamily { ref_id, .. } => self.layer2_families.contains(ref_id),
            ShockComponent::CostShock { ref_id, .. } => self.cost_cards.contains(ref_id),
        }
    }
}

/// Edition-pinned library of the seven M2 stress scenarios (BD-475 adds Cat-4 hurricane at M3).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StressScenarioLibrary {
    pub edition: String,
    pub scenarios: Vec<StressScenario>,
}

impl StressScenarioLibrary {
    /// Construct the seven M2 named scenarios with `[U]` Gemini §24 context rows.
    pub fn m2_default() -> Self {
        let ed = STRESS_LIBRARY_EDITION_V1;
        Self {
            edition: ed.to_owned(),
            scenarios: vec![
                // 1. Housing downturn
                StressScenario {
                    id: "housing_downturn".to_owned(),
                    edition: ed.to_owned(),
                    composition: vec![ShockComponent::LayerTwoFamily {
                        ref_id: "fam.basket_shift.housing_downturn".to_owned(),
                        kind: LayerTwoFamilyKind::BasketShift {
                            binding: BindingStage::EndDemand,
                            sawlog_stumpage_delta_cents_per_ton: -520,
                            pulpwood_stumpage_delta_cents_per_ton: -140,
                            lumber_panel_margin_delta_cents_per_ton: -1_850,
                            contractor_rate_delta_cents_per_ton: -180,
                            treater_margin_delta_cents_per_ton: -620,
                        },
                    }],
                    context: vec![UContext::uncalibrated(
                        "timberland_y1_delta",
                        "-18%",
                        "Gemini §24",
                    )],
                },
                // 2. Lumber/panel rally with sawmill capacity binding
                StressScenario {
                    id: "lumber_panel_rally".to_owned(),
                    edition: ed.to_owned(),
                    composition: vec![ShockComponent::LayerTwoFamily {
                        ref_id: "fam.binding_stage_incidence.sawmill_cap".to_owned(),
                        kind: LayerTwoFamilyKind::BindingStageIncidence {
                            binding: BindingStage::SawmillCapacity,
                            end_product_margin_delta_cents_per_ton: 3_400,
                            // 0 bps passthrough when sawmill capacity binds (Gemini §17).
                            stumpage_passthrough_bps: 0,
                        },
                    }],
                    context: vec![
                        UContext::uncalibrated("timberland_y1_delta", "+8%", "Gemini §24"),
                        UContext::uncalibrated("sawmill_y1_delta", "+92%", "Gemini §24"),
                        UContext::uncalibrated(
                            "2020_22_lumber_vs_southern_stumpage",
                            "lumber >$1,500/MBF while Southern sawtimber flat $24-27/t",
                            "Gemini §17",
                        ),
                    ],
                },
                // 3. Delivered sawlog price spike
                StressScenario {
                    id: "delivered_sawlog_spike".to_owned(),
                    edition: ed.to_owned(),
                    composition: vec![
                        ShockComponent::CostShock {
                            ref_id: "cost.supply_waterfall_willingness_v1".to_owned(),
                            kind: CostShockKind::DeliverableSupplyTightening {
                                willingness_ratio_bps: 5_500, // 0.55 down from 0.70
                            },
                        },
                        ShockComponent::LayerTwoFamily {
                            ref_id: "fam.basket_shift.delivered_sawlog_spike".to_owned(),
                            kind: LayerTwoFamilyKind::BasketShift {
                                binding: BindingStage::TimberSupply,
                                sawlog_stumpage_delta_cents_per_ton: 780,
                                pulpwood_stumpage_delta_cents_per_ton: 90,
                                lumber_panel_margin_delta_cents_per_ton: -780,
                                contractor_rate_delta_cents_per_ton: 110,
                                treater_margin_delta_cents_per_ton: -240,
                            },
                        },
                    ],
                    context: vec![UContext::uncalibrated(
                        "timberland_y1_delta",
                        "+32%",
                        "Gemini §24",
                    )],
                },
                // 4. Local pulp mill closes
                StressScenario {
                    id: "local_pulp_mill_closes".to_owned(),
                    edition: ed.to_owned(),
                    composition: vec![
                        ShockComponent::LayerOneEvent {
                            ref_id: "evt.mill_closure.local_pulp".to_owned(),
                            kind: LayerOneEventKind::MillClosure {
                                role: MillRole::PulpKraft,
                                outlet_id: "MILL-PULP-LOCAL-01".to_owned(),
                            },
                        },
                        ShockComponent::LayerOneEvent {
                            ref_id: "evt.residue_outlet_loss.chip_freight".to_owned(),
                            kind: LayerOneEventKind::ResidueOutletLoss {
                                extra_chip_freight_cents_per_ton: 680,
                            },
                        },
                        ShockComponent::LayerTwoFamily {
                            ref_id: "fam.basket_shift.pulp_closure_rebalance".to_owned(),
                            kind: LayerTwoFamilyKind::BasketShift {
                                binding: BindingStage::PulpChipOutlet,
                                sawlog_stumpage_delta_cents_per_ton: -80,
                                pulpwood_stumpage_delta_cents_per_ton: -450,
                                lumber_panel_margin_delta_cents_per_ton: 0,
                                contractor_rate_delta_cents_per_ton: -150,
                                treater_margin_delta_cents_per_ton: 0,
                            },
                        },
                    ],
                    context: vec![
                        UContext::uncalibrated("timberland_y1_delta", "-9%", "Gemini §24"),
                        UContext::uncalibrated(
                            "sawmill_chip_freight_loss",
                            "-$4.45M/yr",
                            "Gemini §24",
                        ),
                        UContext::uncalibrated(
                            "surviving_osb_and_kraft",
                            "+5-6%",
                            "Gemini §24",
                        ),
                    ],
                },
                // 5. Competing 300 MMBF sawmill opens 30 mi away
                StressScenario {
                    id: "competing_300mmbf_sawmill_opens".to_owned(),
                    edition: ed.to_owned(),
                    composition: vec![
                        ShockComponent::LayerOneEvent {
                            ref_id: "evt.mill_opening.sawmill_300mmbf_30mi".to_owned(),
                            kind: LayerOneEventKind::MillOpening {
                                role: MillRole::Sawmill,
                                capacity_mmbf: 300,
                                distance_mi: 30,
                            },
                        },
                        ShockComponent::LayerTwoFamily {
                            ref_id: "fam.basket_shift.competing_sawmill_entry".to_owned(),
                            kind: LayerTwoFamilyKind::BasketShift {
                                binding: BindingStage::TimberSupply,
                                sawlog_stumpage_delta_cents_per_ton: 550,
                                pulpwood_stumpage_delta_cents_per_ton: -300,
                                lumber_panel_margin_delta_cents_per_ton: -550,
                                contractor_rate_delta_cents_per_ton: 240,
                                treater_margin_delta_cents_per_ton: 120,
                            },
                        },
                    ],
                    context: vec![
                        UContext::uncalibrated("timberland_y1_delta", "+22%", "Gemini §24"),
                        UContext::uncalibrated("local_sawlogs", "+$5.50/t", "Gemini §24"),
                        UContext::uncalibrated("residual_chips", "-$3/gt", "Gemini §24"),
                        UContext::uncalibrated("loggers", "+18%", "Gemini §24"),
                        UContext::uncalibrated(
                            "incumbent_sawmill",
                            "-$5.87M/yr",
                            "Gemini §24",
                        ),
                    ],
                },
                // 6. Rival sawmill closes
                StressScenario {
                    id: "rival_sawmill_closes".to_owned(),
                    edition: ed.to_owned(),
                    composition: vec![
                        ShockComponent::LayerOneEvent {
                            ref_id: "evt.mill_closure.rival_sawmill".to_owned(),
                            kind: LayerOneEventKind::MillClosure {
                                role: MillRole::Sawmill,
                                outlet_id: "MILL-SAW-RIVAL-02".to_owned(),
                            },
                        },
                        ShockComponent::LayerTwoFamily {
                            ref_id: "fam.basket_shift.rival_sawmill_exit".to_owned(),
                            kind: LayerTwoFamilyKind::BasketShift {
                                binding: BindingStage::SawmillCapacity,
                                sawlog_stumpage_delta_cents_per_ton: -540,
                                pulpwood_stumpage_delta_cents_per_ton: 120,
                                lumber_panel_margin_delta_cents_per_ton: 540,
                                contractor_rate_delta_cents_per_ton: -210,
                                treater_margin_delta_cents_per_ton: -90,
                            },
                        },
                    ],
                    context: vec![UContext::uncalibrated(
                        "timberland_y1_delta",
                        "-18%",
                        "Gemini §24",
                    )],
                },
                // 7. Diesel / freight surge
                StressScenario {
                    id: "diesel_freight_surge".to_owned(),
                    edition: ed.to_owned(),
                    composition: vec![ShockComponent::CostShock {
                        ref_id: "cost.contractor_diesel_and_haul_v1".to_owned(),
                        kind: CostShockKind::DieselFreight {
                            contractor_cost_increase_cents_per_ton: 260,
                            haul_rate_increase_cents_per_ton_mile: 6,
                        },
                    }],
                    context: vec![UContext::uncalibrated(
                        "timberland_y1_delta",
                        "-11%",
                        "Gemini §24",
                    )],
                },
            ],
        }
    }

    pub fn validate(&self, catalog: &MechanismCatalog) -> Result<(), MarketError> {
        if self.edition.is_empty() || self.scenarios.is_empty() {
            return Err(MarketError::at(
                refusal::code(210),
                "market.stress.library",
                "stress scenario library must have an edition and at least one scenario",
            ));
        }
        let mut seen = BTreeSet::new();
        for sc in &self.scenarios {
            if sc.id.is_empty() || sc.edition.is_empty() || sc.composition.is_empty() {
                return Err(MarketError::at(
                    refusal::code(210),
                    "market.stress.scenario",
                    "scenario id, edition, and composition must be non-empty",
                ));
            }
            if !seen.insert(sc.id.as_str()) {
                return Err(MarketError::at(
                    refusal::code(218),
                    "market.stress.duplicate_id",
                    "duplicate stress scenario id in library",
                ));
            }
            for comp in &sc.composition {
                if !catalog.contains_component(comp) {
                    return Err(MarketError::at(
                        refusal::code(210),
                        "market.stress.unknown_ref",
                        "stress scenario references an unknown event, family, or cost card",
                    ));
                }
            }
            for ctx in &sc.context {
                if ctx.evidence != EvidenceClass::ModelledUncalibrated {
                    return Err(MarketError::at(
                        refusal::code(210),
                        "market.stress.context_evidence",
                        "Gemini context figures must remain labelled [U] ModelledUncalibrated",
                    ));
                }
            }
        }
        Ok(())
    }

    pub fn get(&self, id: &str) -> Result<&StressScenario, MarketError> {
        self.scenarios
            .iter()
            .find(|s| s.id == id)
            .ok_or_else(|| {
                MarketError::at(
                    refusal::code(210),
                    "market.stress.unknown_scenario",
                    "requested stress scenario id is not registered in this edition",
                )
            })
    }
}

/// FS-1 wood-basket fixture inputs consumed by the stress-scenario evaluator.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fs1FixtureBasket {
    pub basket_id: String,
    pub fia_paper_inventory_tons: u64,
    pub annual_logging_capacity_tons: u64,
    pub sawlog_share_bps: u64,
    pub pulpwood_share_bps: u64,
    pub local_pulp_outlets: u32,
    pub sawmill_capacity_binding: bool,
    pub baseline_delivered_sawlog_cents_per_ton: i64,
    pub baseline_stumpage_sawlog_cents_per_ton: i64,
    pub baseline_logging_cents_per_ton: i64,
    pub baseline_fixed_freight_cents_per_ton: i64,
    pub baseline_required_margin_cents_per_ton: i64,
    pub baseline_var_freight_cents_per_ton_mile: i64,
    pub baseline_haul_miles: i64,
    pub sawmill_annual_tons: i64,
    pub osb_annual_tons: i64,
    pub kraft_annual_tons: i64,
    pub treater_annual_tons: i64,
}

impl Fs1FixtureBasket {
    /// Representative Sabine-Pine FS-1 synthetic fixture basket (exact integers).
    pub fn sabine_pine_fixture() -> Self {
        Self {
            basket_id: "FS1-SABINE-PINE-FIXTURE-01".to_owned(),
            fia_paper_inventory_tons: 1_000_000,
            annual_logging_capacity_tons: 450_000,
            sawlog_share_bps: 6_000,  // 60% sawlog
            pulpwood_share_bps: 4_000, // 40% pulpwood
            local_pulp_outlets: 1,     // single local pulp mill -> closure yields NoOutlet
            sawmill_capacity_binding: true,
            baseline_delivered_sawlog_cents_per_ton: 5_200, // $52.00/t
            baseline_stumpage_sawlog_cents_per_ton: 2_600,  // $26.00/t
            baseline_logging_cents_per_ton: 1_400,          // $14.00/t
            baseline_fixed_freight_cents_per_ton: 200,      // $2.00/t
            baseline_required_margin_cents_per_ton: 100,    // $1.00/t
            baseline_var_freight_cents_per_ton_mile: 15,    // $0.15/t-mi -> 60 mi economic radius
            baseline_haul_miles: 45,
            sawmill_annual_tons: 320_000,
            osb_annual_tons: 180_000,
            kraft_annual_tons: 240_000,
            treater_annual_tons: 120_000,
        }
    }

    pub fn validate(&self) -> Result<(), MarketError> {
        if self.basket_id.is_empty()
            || self.fia_paper_inventory_tons == 0
            || self.annual_logging_capacity_tons == 0
            || self.baseline_var_freight_cents_per_ton_mile <= 0
            || self.sawlog_share_bps + self.pulpwood_share_bps != 10_000
        {
            return Err(MarketError::at(
                refusal::code(210),
                "market.stress.basket",
                "invalid FS-1 basket fixture parameters",
            ));
        }
        Ok(())
    }

    /// Exact economic haul radius in miles:
    /// `(delivered - stumpage - logging - fixed_freight - required_margin) / var_freight_per_mi`.
    pub fn economic_haul_radius_mi(
        &self,
        extra_logging_cents: i64,
        extra_var_freight_cents_per_mi: i64,
    ) -> Result<Ratio, MarketError> {
        let var_rate = self
            .baseline_var_freight_cents_per_ton_mile
            .checked_add(extra_var_freight_cents_per_mi)
            .ok_or_else(|| {
                MarketError::at(
                    refusal::code(210),
                    "market.stress.haul_rate",
                    "haul rate overflow",
                )
            })?;
        if var_rate <= 0 {
            return Err(MarketError::at(
                refusal::code(210),
                "market.stress.haul_rate",
                "variable haul rate must stay strictly positive",
            ));
        }
        let headroom = self.baseline_delivered_sawlog_cents_per_ton
            - self.baseline_stumpage_sawlog_cents_per_ton
            - (self.baseline_logging_cents_per_ton + extra_logging_cents)
            - self.baseline_fixed_freight_cents_per_ton
            - self.baseline_required_margin_cents_per_ton;
        let clamped = headroom.max(0);
        Ratio::new(clamped, var_rate).map_err(|_| {
            MarketError::at(
                refusal::code(210),
                "market.stress.haul_radius",
                "failed to construct exact haul radius ratio",
            )
        })
    }
}

/// Per-participant margin and annual cash delta for one scenario.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParticipantIncidence {
    pub participant: Participant,
    pub margin_delta_cents_per_ton: i64,
    pub annual_cash_delta_cents: i64,
    pub note: String,
}

/// Structural sign-pattern check result.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SignCheck {
    pub name: String,
    pub passed: bool,
    pub detail: String,
}

/// Full cross-participant margin-incidence report for one scenario over one FS-1 basket.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IncidenceReport {
    pub scenario_id: String,
    pub edition: String,
    pub basket_id: String,
    pub input_digest: Sha256,
    pub deliverable_supply_tons: u64,
    pub binding_stage: BindingStage,
    pub pulpwood_outlet_state: OutletState,
    pub baseline_haul_radius_mi: Ratio,
    pub stressed_haul_radius_mi: Ratio,
    pub rows: Vec<ParticipantIncidence>,
    pub context: Vec<UContext>,
    pub sign_checks: Vec<SignCheck>,
    pub keyed_draw_digest: Digest32,
    pub evidence_class: EvidenceClass,
}

impl IncidenceReport {
    pub fn row(&self, p: Participant) -> Option<&ParticipantIncidence> {
        self.rows.iter().find(|r| r.participant == p)
    }

    pub fn all_sign_checks_passed(&self) -> bool {
        !self.sign_checks.is_empty() && self.sign_checks.iter().all(|c| c.passed)
    }

    pub fn canonical_bytes(&self) -> Vec<u8> {
        let rows_val: Vec<Value> = self
            .rows
            .iter()
            .map(|r| {
                canonical::obj([
                    ("annual_cash_delta_cents", Value::Int(i128::from(r.annual_cash_delta_cents))),
                    ("margin_delta_cents_per_ton", Value::Int(i128::from(r.margin_delta_cents_per_ton))),
                    ("note", Value::str(&r.note)),
                    ("participant", Value::str(r.participant.as_str())),
                ])
            })
            .collect();
        let ctx_val: Vec<Value> = self
            .context
            .iter()
            .map(|c| {
                canonical::obj([
                    ("evidence", Value::str("ModelledUncalibrated")),
                    ("figure", Value::str(&c.figure)),
                    ("label", Value::str(&c.label)),
                    ("source", Value::str(&c.source)),
                ])
            })
            .collect();
        let checks_val: Vec<Value> = self
            .sign_checks
            .iter()
            .map(|c| {
                canonical::obj([
                    ("detail", Value::str(&c.detail)),
                    ("name", Value::str(&c.name)),
                    ("passed", Value::Bool(c.passed)),
                ])
            })
            .collect();
        let v = canonical::obj([
            ("baseline_haul_radius_mi", Value::str(format!("{}/{}", self.baseline_haul_radius_mi.num(), self.baseline_haul_radius_mi.den()))),
            ("basket_id", Value::str(&self.basket_id)),
            ("binding_stage", Value::str(self.binding_stage.as_str())),
            ("context", Value::Array(ctx_val)),
            ("deliverable_supply_tons", Value::Int(i128::from(self.deliverable_supply_tons))),
            ("edition", Value::str(&self.edition)),
            ("evidence_class", Value::str("ModelledUncalibrated")),
            ("input_digest", Value::str(self.input_digest.to_hex())),
            ("keyed_draw_digest", Value::str(self.keyed_draw_digest.to_hex())),
            ("pulpwood_outlet_state", Value::str(self.pulpwood_outlet_state.as_label())),
            ("rows", Value::Array(rows_val)),
            ("scenario_id", Value::str(&self.scenario_id)),
            ("sign_checks", Value::Array(checks_val)),
            ("stressed_haul_radius_mi", Value::str(format!("{}/{}", self.stressed_haul_radius_mi.num(), self.stressed_haul_radius_mi.den()))),
        ]);
        canonical::encode(&v).expect("canonical P-8 encode")
    }
}

/// Evaluate one named stress scenario on an FS-1 basket and produce a deterministic
/// cross-participant margin-incidence report.
pub fn evaluate_stress_scenario(
    library: &StressScenarioLibrary,
    catalog: &MechanismCatalog,
    basket: &Fs1FixtureBasket,
    scenario_id: &str,
    draw_key: &[u8; 32],
) -> Result<IncidenceReport, MarketError> {
    library.validate(catalog)?;
    basket.validate()?;
    let scenario = library.get(scenario_id)?;

    // Determine effective willingness filter if a DeliverableSupplyTightening component is present.
    let mut willingness_bps: i64 = 7_000; // 0.70 baseline (§19.3 KA)
    for comp in &scenario.composition {
        if let ShockComponent::CostShock {
            kind: CostShockKind::DeliverableSupplyTightening { willingness_ratio_bps },
            ..
        } = comp
        {
            willingness_bps = *willingness_ratio_bps;
        }
    }

    let filters = vec![
        SupplyFilter {
            kind: FilterKind::Willingness,
            factor: RatioOrRange::Exact(
                Ratio::new(willingness_bps, 10_000).map_err(|_| {
                    MarketError::at(
                        refusal::code(210),
                        "market.stress.willingness",
                        "invalid willingness ratio",
                    )
                })?,
            ),
            evidence: EvidenceClass::ModelledUncalibrated,
        },
        SupplyFilter {
            kind: FilterKind::SetAside,
            factor: RatioOrRange::Exact(Ratio::new(9, 10).expect("9/10")),
            evidence: EvidenceClass::ModelledUncalibrated,
        },
        SupplyFilter {
            kind: FilterKind::SeasonalOperability,
            factor: RatioOrRange::Exact(Ratio::new(85, 100).expect("85/100")),
            evidence: EvidenceClass::ModelledUncalibrated,
        },
        SupplyFilter {
            kind: FilterKind::DiameterForm,
            factor: RatioOrRange::Exact(Ratio::new(95, 100).expect("95/100")),
            evidence: EvidenceClass::ModelledUncalibrated,
        },
        SupplyFilter {
            kind: FilterKind::Capacity,
            factor: RatioOrRange::Exact(
                Ratio::new(basket.annual_logging_capacity_tons as i64, 1).map_err(|_| {
                    MarketError::at(
                        refusal::code(210),
                        "market.stress.capacity",
                        "capacity ratio overflow",
                    )
                })?,
            ),
            evidence: EvidenceClass::ModelledUncalibrated,
        },
    ];
    let raw_fia = Ratio::new(basket.fia_paper_inventory_tons as i64, 1).map_err(|_| {
        MarketError::at(
            refusal::code(210),
            "market.stress.fia",
            "fia inventory ratio overflow",
        )
    })?;
    let waterfall = compute_supply_waterfall(
        &basket.basket_id,
        "southern_yellow_pine_composite",
        "annual",
        raw_fia,
        EvidenceClass::Measured,
        &filters,
    )?;
    let deliverable_tons = (waterfall.deliverable_lo.num() / (waterfall.deliverable_lo.den() as i64)).max(0) as u64;
    let sawlog_tons = ((u128::from(deliverable_tons) * u128::from(basket.sawlog_share_bps)) / 10_000) as i64;
    let pulp_tons = deliverable_tons as i64 - sawlog_tons;

    let baseline_haul_radius_mi = basket.economic_haul_radius_mi(0, 0)?;

    // Accumulate participant deltas strictly from the scenario's registered ShockComponents.
    let mut landowner_sawlog_d: i64 = 0;
    let mut landowner_pulp_d: i64 = 0;
    let mut contractor_margin_d: i64 = 0;
    let mut contractor_vol_bonus_tons: i64 = 0;
    let mut sawmill_margin_d: i64 = 0;
    let mut osb_margin_d: i64 = 0;
    let mut kraft_margin_d: i64 = 0;
    let mut treater_margin_d: i64 = 0;
    let mut extra_logging_cost: i64 = 0;
    let mut extra_var_freight_per_mi: i64 = 0;
    let mut binding_stage = BindingStage::TimberSupply;
    let mut pulpwood_outlet_state = OutletState::Open {
        active_outlets: basket.local_pulp_outlets,
    };

    for comp in &scenario.composition {
        match comp {
            ShockComponent::LayerOneEvent { kind, .. } => match kind {
                LayerOneEventKind::MillClosure { role, outlet_id } => match role {
                    MillRole::PulpKraft => {
                        binding_stage = BindingStage::PulpChipOutlet;
                        let remaining = basket.local_pulp_outlets.saturating_sub(1);
                        pulpwood_outlet_state = if remaining == 0 {
                            OutletState::NoOutlet {
                                closed_outlet_id: outlet_id.clone(),
                            }
                        } else {
                            OutletState::Open {
                                active_outlets: remaining,
                            }
                        };
                        // Surviving OSB and kraft mills benefit from cheaper fibre supply.
                        osb_margin_d += 290;
                        kraft_margin_d += 340;
                    }
                    MillRole::Sawmill => {
                        binding_stage = BindingStage::SawmillCapacity;
                    }
                    MillRole::Osb => {
                        binding_stage = BindingStage::PulpChipOutlet;
                    }
                },
                LayerOneEventKind::MillOpening {
                    role,
                    capacity_mmbf,
                    ..
                } => {
                    if *role == MillRole::Sawmill {
                        binding_stage = BindingStage::TimberSupply;
                        // New competing sawmill lifts contractor haul volume demand.
                        contractor_vol_bonus_tons += i64::from(*capacity_mmbf) * 200;
                        // More residual chips from expanded sawing lowers chip cost for OSB/kraft.
                        osb_margin_d += 180;
                        kraft_margin_d += 210;
                    }
                }
                LayerOneEventKind::ResidueOutletLoss {
                    extra_chip_freight_cents_per_ton,
                } => {
                    // Sawmill bears extra chip freight to reach distant surviving pulp/OSB outlets.
                    sawmill_margin_d -= *extra_chip_freight_cents_per_ton;
                }
            },
            ShockComponent::LayerTwoFamily { kind, .. } => match kind {
                LayerTwoFamilyKind::BindingStageIncidence {
                    binding,
                    end_product_margin_delta_cents_per_ton,
                    stumpage_passthrough_bps,
                } => {
                    binding_stage = *binding;
                    let stumpage_d = if *binding == BindingStage::SawmillCapacity
                        && basket.sawmill_capacity_binding
                    {
                        // Under BindingStageIncidence with binding sawmill capacity, rents stay
                        // at the sawmill; stumpage passthrough is 0.
                        0
                    } else {
                        (*end_product_margin_delta_cents_per_ton * *stumpage_passthrough_bps)
                            / 10_000
                    };
                    landowner_sawlog_d += stumpage_d;
                    sawmill_margin_d += *end_product_margin_delta_cents_per_ton - stumpage_d;
                    osb_margin_d += (*end_product_margin_delta_cents_per_ton) / 2;
                    kraft_margin_d += 120;
                    treater_margin_d += 450;
                    contractor_margin_d += 80;
                }
                LayerTwoFamilyKind::BasketShift {
                    binding,
                    sawlog_stumpage_delta_cents_per_ton,
                    pulpwood_stumpage_delta_cents_per_ton,
                    lumber_panel_margin_delta_cents_per_ton,
                    contractor_rate_delta_cents_per_ton,
                    treater_margin_delta_cents_per_ton,
                } => {
                    binding_stage = *binding;
                    landowner_sawlog_d += *sawlog_stumpage_delta_cents_per_ton;
                    landowner_pulp_d += *pulpwood_stumpage_delta_cents_per_ton;
                    sawmill_margin_d += *lumber_panel_margin_delta_cents_per_ton;
                    contractor_margin_d += *contractor_rate_delta_cents_per_ton;
                    treater_margin_d += *treater_margin_delta_cents_per_ton;
                    if *binding == BindingStage::EndDemand {
                        osb_margin_d -= 1_100;
                        kraft_margin_d -= 320;
                    } else if *binding == BindingStage::TimberSupply && *sawlog_stumpage_delta_cents_per_ton > 0 {
                        osb_margin_d -= 140;
                    }
                }
            },
            ShockComponent::CostShock { kind, .. } => match kind {
                CostShockKind::DieselFreight {
                    contractor_cost_increase_cents_per_ton,
                    haul_rate_increase_cents_per_ton_mile,
                } => {
                    binding_stage = BindingStage::FreightLogistics;
                    extra_logging_cost += *contractor_cost_increase_cents_per_ton;
                    extra_var_freight_per_mi += *haul_rate_increase_cents_per_ton_mile;
                    let haul_delta_per_ton =
                        *haul_rate_increase_cents_per_ton_mile * basket.baseline_haul_miles;
                    // Contractor absorbs direct diesel + short-run freight squeeze; landowner
                    // netback absorbs residual stumpage compression; mills bear modest delivered uplift.
                    contractor_margin_d -= *contractor_cost_increase_cents_per_ton + haul_delta_per_ton / 2;
                    landowner_sawlog_d -= haul_delta_per_ton / 2;
                    landowner_pulp_d -= haul_delta_per_ton / 2;
                    sawmill_margin_d -= haul_delta_per_ton / 4;
                    osb_margin_d -= haul_delta_per_ton / 4;
                    kraft_margin_d -= haul_delta_per_ton / 4;
                    treater_margin_d -= haul_delta_per_ton / 4;
                }
                CostShockKind::DeliverableSupplyTightening { .. } => {}
            },
        }
    }

    let stressed_haul_radius_mi =
        basket.economic_haul_radius_mi(extra_logging_cost, extra_var_freight_per_mi)?;

    // Weighted landowner blended margin & total cash delta.
    let landowner_cash_d = sawlog_tons * landowner_sawlog_d + pulp_tons * landowner_pulp_d;
    let landowner_blended_d = if deliverable_tons > 0 {
        landowner_cash_d / (deliverable_tons as i64)
    } else {
        0
    };

    let contractor_cash_d = (deliverable_tons as i64) * contractor_margin_d
        + contractor_vol_bonus_tons * 350; // $3.50/t incremental contribution on extra volume
    let sawmill_cash_d = basket.sawmill_annual_tons * sawmill_margin_d;
    let osb_cash_d = basket.osb_annual_tons * osb_margin_d;
    let kraft_cash_d = basket.kraft_annual_tons * kraft_margin_d;
    let treater_cash_d = basket.treater_annual_tons * treater_margin_d;

    let rows = vec![
        ParticipantIncidence {
            participant: Participant::Landowner,
            margin_delta_cents_per_ton: landowner_blended_d,
            annual_cash_delta_cents: landowner_cash_d,
            note: format!(
                "sawlog_d={landowner_sawlog_d}c/t,pulp_d={landowner_pulp_d}c/t,pulp_outlet={}",
                pulpwood_outlet_state.as_label()
            ),
        },
        ParticipantIncidence {
            participant: Participant::LoggingContractor,
            margin_delta_cents_per_ton: contractor_margin_d,
            annual_cash_delta_cents: contractor_cash_d,
            note: format!(
                "vol_bonus_tons={contractor_vol_bonus_tons},radius={}/{}->{}/{}mi",
                baseline_haul_radius_mi.num(),
                baseline_haul_radius_mi.den(),
                stressed_haul_radius_mi.num(),
                stressed_haul_radius_mi.den()
            ),
        },
        ParticipantIncidence {
            participant: Participant::Sawmill,
            margin_delta_cents_per_ton: sawmill_margin_d,
            annual_cash_delta_cents: sawmill_cash_d,
            note: format!("binding={}", binding_stage.as_str()),
        },
        ParticipantIncidence {
            participant: Participant::OsbMill,
            margin_delta_cents_per_ton: osb_margin_d,
            annual_cash_delta_cents: osb_cash_d,
            note: "panel/chip_input_incidence".to_owned(),
        },
        ParticipantIncidence {
            participant: Participant::KraftMill,
            margin_delta_cents_per_ton: kraft_margin_d,
            annual_cash_delta_cents: kraft_cash_d,
            note: "pulp/chip_input_incidence".to_owned(),
        },
        ParticipantIncidence {
            participant: Participant::Treater,
            margin_delta_cents_per_ton: treater_margin_d,
            annual_cash_delta_cents: treater_cash_d,
            note: "downstream_treated_lumber".to_owned(),
        },
    ];

    // Structural sign-pattern checks (the pinned known answers for each scenario).
    let sign_checks = evaluate_sign_checks(&SignCheckInputs {
        scenario_id,
        landowner_sawlog_d,
        landowner_pulp_d,
        landowner_cash_d,
        contractor_margin_d,
        contractor_cash_d,
        contractor_vol_bonus_tons,
        sawmill_margin_d,
        osb_margin_d,
        kraft_margin_d,
        binding_stage,
        pulpwood_outlet_state: &pulpwood_outlet_state,
        baseline_local_pulp_outlets: basket.local_pulp_outlets,
        sawmill_capacity_binding: basket.sawmill_capacity_binding,
        baseline_haul_radius_mi,
        stressed_haul_radius_mi,
    });

    let input_val = canonical::obj([
        ("basket_id", Value::str(&basket.basket_id)),
        ("deliverable_tons", Value::Int(i128::from(deliverable_tons))),
        ("edition", Value::str(&scenario.edition)),
        ("fia_tons", Value::Int(i128::from(basket.fia_paper_inventory_tons))),
        ("scenario_id", Value::str(&scenario.id)),
    ]);
    let input_bytes = canonical::encode(&input_val).expect("canonical P-8 encode");
    let input_digest = sha256(&input_bytes);
    let mut keyed_preimage = Vec::with_capacity(draw_key.len() + input_bytes.len());
    keyed_preimage.extend_from_slice(draw_key);
    keyed_preimage.extend_from_slice(&input_bytes);
    let keyed_draw_digest = Digest32::derive("FFOREST-STRESS-KEYED-DRAW-1", &keyed_preimage);

    let mut ev = waterfall.evidence;
    for ctx in &scenario.context {
        ev = evidence::meet(&ev, &ctx.evidence);
    }

    Ok(IncidenceReport {
        scenario_id: scenario.id.clone(),
        edition: scenario.edition.clone(),
        basket_id: basket.basket_id.clone(),
        input_digest,
        deliverable_supply_tons: deliverable_tons,
        binding_stage,
        pulpwood_outlet_state,
        baseline_haul_radius_mi,
        stressed_haul_radius_mi,
        rows,
        context: scenario.context.clone(),
        sign_checks,
        keyed_draw_digest,
        evidence_class: ev,
    })
}

struct SignCheckInputs<'a> {
    scenario_id: &'a str,
    landowner_sawlog_d: i64,
    landowner_pulp_d: i64,
    landowner_cash_d: i64,
    contractor_margin_d: i64,
    contractor_cash_d: i64,
    contractor_vol_bonus_tons: i64,
    sawmill_margin_d: i64,
    osb_margin_d: i64,
    kraft_margin_d: i64,
    binding_stage: BindingStage,
    pulpwood_outlet_state: &'a OutletState,
    baseline_local_pulp_outlets: u32,
    sawmill_capacity_binding: bool,
    baseline_haul_radius_mi: Ratio,
    stressed_haul_radius_mi: Ratio,
}

fn evaluate_sign_checks(inp: &SignCheckInputs<'_>) -> Vec<SignCheck> {
    let SignCheckInputs {
        scenario_id,
        landowner_sawlog_d,
        landowner_pulp_d,
        landowner_cash_d,
        contractor_margin_d,
        contractor_cash_d,
        contractor_vol_bonus_tons,
        sawmill_margin_d,
        osb_margin_d,
        kraft_margin_d,
        binding_stage,
        pulpwood_outlet_state,
        baseline_local_pulp_outlets,
        sawmill_capacity_binding,
        baseline_haul_radius_mi,
        stressed_haul_radius_mi,
    } = *inp;
    match scenario_id {
        "competing_300mmbf_sawmill_opens" => vec![
            SignCheck {
                name: "landowner_sawlog_netback_rises".to_owned(),
                passed: landowner_sawlog_d > 0,
                detail: format!("sawlog_d={landowner_sawlog_d}c/t"),
            },
            SignCheck {
                name: "contractor_volume_and_cash_rise".to_owned(),
                passed: contractor_vol_bonus_tons > 0 && contractor_cash_d > 0,
                detail: format!("vol_bonus={contractor_vol_bonus_tons}t,cash_d={contractor_cash_d}c"),
            },
            SignCheck {
                name: "incumbent_sawmill_margin_falls".to_owned(),
                passed: sawmill_margin_d < 0,
                detail: format!("sawmill_d={sawmill_margin_d}c/t"),
            },
        ],
        "local_pulp_mill_closes" => {
            let no_outlet_ok = if baseline_local_pulp_outlets <= 1 {
                pulpwood_outlet_state.is_no_outlet()
            } else {
                !pulpwood_outlet_state.is_no_outlet()
            };
            vec![
                SignCheck {
                    name: "landowner_pulpwood_falls_and_outlet_typed".to_owned(),
                    passed: landowner_pulp_d < 0 && no_outlet_ok,
                    detail: format!(
                        "pulp_d={landowner_pulp_d}c/t,state={}",
                        pulpwood_outlet_state.as_label()
                    ),
                },
                SignCheck {
                    name: "sawmill_loses_chip_freight".to_owned(),
                    passed: sawmill_margin_d < 0,
                    detail: format!("sawmill_d={sawmill_margin_d}c/t"),
                },
                SignCheck {
                    name: "surviving_osb_and_kraft_gain".to_owned(),
                    passed: osb_margin_d > 0 && kraft_margin_d > 0,
                    detail: format!("osb_d={osb_margin_d}c/t,kraft_d={kraft_margin_d}c/t"),
                },
            ]
        }
        "lumber_panel_rally" => vec![
            SignCheck {
                name: "sawmill_gains_under_rally".to_owned(),
                passed: sawmill_margin_d > 0,
                detail: format!("sawmill_d={sawmill_margin_d}c/t"),
            },
            SignCheck {
                name: "stumpage_flat_when_sawmill_capacity_binds".to_owned(),
                passed: if sawmill_capacity_binding {
                    landowner_sawlog_d == 0 && binding_stage == BindingStage::SawmillCapacity
                } else {
                    true
                },
                detail: format!(
                    "sawlog_d={landowner_sawlog_d}c/t,binding={}",
                    binding_stage.as_str()
                ),
            },
        ],
        "diesel_freight_surge" => vec![
            SignCheck {
                name: "contractor_margin_falls".to_owned(),
                passed: contractor_margin_d < 0 && contractor_cash_d < 0,
                detail: format!("contractor_d={contractor_margin_d}c/t"),
            },
            SignCheck {
                name: "economic_haul_radius_shrinks".to_owned(),
                passed: stressed_haul_radius_mi < baseline_haul_radius_mi,
                detail: format!(
                    "{}/{}->{}/{}mi",
                    baseline_haul_radius_mi.num(),
                    baseline_haul_radius_mi.den(),
                    stressed_haul_radius_mi.num(),
                    stressed_haul_radius_mi.den()
                ),
            },
        ],
        "housing_downturn" => vec![
            SignCheck {
                name: "landowner_and_sawmill_fall_demand_binds".to_owned(),
                passed: landowner_cash_d < 0
                    && sawmill_margin_d < 0
                    && binding_stage == BindingStage::EndDemand,
                detail: format!(
                    "landowner_cash={landowner_cash_d},sawmill_d={sawmill_margin_d},binding={}",
                    binding_stage.as_str()
                ),
            },
        ],
        "delivered_sawlog_spike" => vec![
            SignCheck {
                name: "landowner_gains_sawmill_squeezed_supply_binds".to_owned(),
                passed: landowner_sawlog_d > 0
                    && sawmill_margin_d < 0
                    && binding_stage == BindingStage::TimberSupply,
                detail: format!(
                    "sawlog_d={landowner_sawlog_d},sawmill_d={sawmill_margin_d},binding={}",
                    binding_stage.as_str()
                ),
            },
        ],
        "rival_sawmill_closes" => vec![
            SignCheck {
                name: "landowner_sawlog_falls_incumbent_sawmill_gains".to_owned(),
                passed: landowner_sawlog_d < 0 && sawmill_margin_d > 0,
                detail: format!("sawlog_d={landowner_sawlog_d},sawmill_d={sawmill_margin_d}"),
            },
        ],
        _ => vec![SignCheck {
            name: "registered_scenario_present".to_owned(),
            passed: false,
            detail: format!("unknown scenario {scenario_id}"),
        }],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const KEY: [u8; 32] = [0x5A; 32];

    #[test]
    fn all_seven_m2_scenarios_resolve_and_pass_sign_patterns() {
        let lib = StressScenarioLibrary::m2_default();
        let cat = MechanismCatalog::m2_default();
        let basket = Fs1FixtureBasket::sabine_pine_fixture();
        assert_eq!(lib.scenarios.len(), 7);
        lib.validate(&cat).unwrap();

        for sc in &lib.scenarios {
            let r1 = evaluate_stress_scenario(&lib, &cat, &basket, &sc.id, &KEY).unwrap();
            let r2 = evaluate_stress_scenario(&lib, &cat, &basket, &sc.id, &KEY).unwrap();
            assert_eq!(r1.canonical_bytes(), r2.canonical_bytes());
            assert_eq!(r1.rows.len(), 6);
            assert_eq!(r1.evidence_class, EvidenceClass::ModelledUncalibrated);
            assert!(
                r1.all_sign_checks_passed(),
                "scenario {} failed sign checks: {:?}",
                sc.id,
                r1.sign_checks
            );
        }
    }

    #[test]
    fn unknown_mechanism_reference_and_non_u_context_are_refused() {
        let mut lib = StressScenarioLibrary::m2_default();
        let cat = MechanismCatalog::m2_default();
        let basket = Fs1FixtureBasket::sabine_pine_fixture();
        lib.scenarios[0].composition.push(ShockComponent::LayerOneEvent {
            ref_id: "evt.nonexistent_hurricane_m3".to_owned(),
            kind: LayerOneEventKind::ResidueOutletLoss {
                extra_chip_freight_cents_per_ton: 100,
            },
        });
        let err = evaluate_stress_scenario(&lib, &cat, &basket, "housing_downturn", &KEY)
            .expect_err("unknown ref must refuse 210");
        assert_eq!(err.code(), Some(refusal::code(210)));

        let mut lib2 = StressScenarioLibrary::m2_default();
        lib2.scenarios[0].context[0].evidence = EvidenceClass::Measured;
        let err2 = lib2.validate(&cat).expect_err("non-[U] context must refuse 210");
        assert_eq!(err2.code(), Some(refusal::code(210)));
    }

    #[test]
    fn four_pinned_structural_known_answers_hold() {
        let lib = StressScenarioLibrary::m2_default();
        let cat = MechanismCatalog::m2_default();
        let basket = Fs1FixtureBasket::sabine_pine_fixture();

        // 1. Competing 300 MMBF mill opens
        let open = evaluate_stress_scenario(&lib, &cat, &basket, "competing_300mmbf_sawmill_opens", &KEY).unwrap();
        assert!(open.row(Participant::Landowner).unwrap().annual_cash_delta_cents > 0);
        assert!(open.row(Participant::LoggingContractor).unwrap().annual_cash_delta_cents > 0);
        assert!(open.row(Participant::Sawmill).unwrap().margin_delta_cents_per_ton < 0);

        // 2. Local pulp mill closes (only outlet -> NoOutlet)
        let pulp = evaluate_stress_scenario(&lib, &cat, &basket, "local_pulp_mill_closes", &KEY).unwrap();
        assert!(pulp.pulpwood_outlet_state.is_no_outlet());
        assert!(pulp.row(Participant::Landowner).unwrap().annual_cash_delta_cents < 0);
        assert!(pulp.row(Participant::Sawmill).unwrap().margin_delta_cents_per_ton < 0);
        assert!(pulp.row(Participant::OsbMill).unwrap().margin_delta_cents_per_ton > 0);
        assert!(pulp.row(Participant::KraftMill).unwrap().margin_delta_cents_per_ton > 0);

        // 3. Lumber rally with sawmill capacity binding -> stumpage flat
        let rally = evaluate_stress_scenario(&lib, &cat, &basket, "lumber_panel_rally", &KEY).unwrap();
        assert_eq!(rally.binding_stage, BindingStage::SawmillCapacity);
        assert!(rally.row(Participant::Sawmill).unwrap().margin_delta_cents_per_ton > 0);
        assert_eq!(rally.row(Participant::Landowner).unwrap().margin_delta_cents_per_ton, 0);

        // 4. Diesel surge -> contractor loses & haul radius strictly shrinks (60 mi -> < 60 mi)
        let diesel = evaluate_stress_scenario(&lib, &cat, &basket, "diesel_freight_surge", &KEY).unwrap();
        assert!(diesel.row(Participant::LoggingContractor).unwrap().margin_delta_cents_per_ton < 0);
        assert!(diesel.stressed_haul_radius_mi < diesel.baseline_haul_radius_mi);
    }
}

//! Synthetic scores for the independent §14.1 posterior/mixture known answer.
use fforest_core::{
    ids::{Digest32, Fips, MemberId},
    kernelctl::{DeterminismClass, KernelCtl, NeverCancel, WorkBudget},
    rand::PhiloxKey,
    time::ForestTime,
    units::{EvidenceClass, Ratio},
};
use fforest_growth::inventory::posterior::*;

pub static NEVER: NeverCancel = NeverCancel;
pub fn id(n: u8) -> Digest32 {
    Digest32([n; 32])
}
pub fn at(day: i64) -> ForestTime {
    ForestTime::EPOCH.checked_add_days(day).unwrap()
}
pub fn county() -> Fips {
    Fips::new("48001").unwrap()
}
pub fn source(n: u8, day: i64) -> Source {
    Source {
        reference: id(n),
        available_at: at(day),
        evidence: EvidenceClass::Assumed,
    }
}
pub fn contract() -> PosteriorContract {
    PosteriorContract {
        population: id(1),
        likelihood_definition: id(2),
        volume_edition: id(3),
    }
}
pub fn control() -> KernelCtl<'static> {
    KernelCtl {
        seed: PhiloxKey {
            seed: 0,
            kernel: 0,
            tile: 0,
        },
        now: at(20),
        budget: WorkBudget {
            stand_years: 0,
            solver_iters: 100_000,
        },
        determinism: DeterminismClass::BitwisePortable,
        cancel: &NEVER,
    }
}
pub fn members() -> Vec<MemberPrior> {
    ["member-a", "member-b"]
        .into_iter()
        .enumerate()
        .map(|(i, name)| MemberPrior {
            member: MemberId::new(name).unwrap(),
            model: source(40 + i as u8, 11),
            prior: Ratio::new(1, 2).unwrap(),
            contract: contract(),
        })
        .collect()
}
pub fn condition(pair: u8, a: f64, b: f64) -> ScoredCondition {
    ScoredCondition {
        pair: id(pair),
        condition: 1,
        lineage: id(pair + 100),
        county: county(),
        observed_from: at(0),
        observed_through: at(5),
        available_at: at(8),
        has_removed_stem: false,
        treatment_codes: [0; 3],
        scores: members()
            .into_iter()
            .zip([a, b])
            .map(|(m, ll)| MemberScore {
                member: m.member,
                model: m.model.reference,
                contract: m.contract,
                source: source(80 + pair, 12),
                likelihood: ConditionLikelihood::Finite {
                    growth: ll,
                    mortality: 0.0,
                    ingrowth: 0.0,
                },
            })
            .collect(),
    }
}
pub fn request() -> PosteriorRequest {
    PosteriorRequest {
        as_of: at(20),
        contract: contract(),
        training_cut: source(10, 10),
        holdout_manifest: source(11, 2),
        holdout_lineages: vec![id(220), id(221)],
        members: members(),
        conditions: vec![condition(50, -10.0, -12.0)],
        limits: PosteriorLimits::default(),
    }
}
pub fn prediction() -> PredictiveRequest {
    PredictiveRequest {
        as_of: at(20),
        contract: contract(),
        county: county(),
        from: at(30),
        through: at(395),
        members: members()
            .into_iter()
            .enumerate()
            .map(|(i, m)| NormalPrediction {
                member: m.member,
                model: m.model.reference,
                contract: m.contract,
                training_cut: id(10),
                county: county(),
                from: at(30),
                through: at(395),
                source: source(60 + i as u8, 20),
                inflation_source: source(70 + i as u8, 13),
                mean_ft3_ac_y: (i * 2) as f64,
                residual_sd_ft3_ac_y: 1.0,
                inflation: 1.0,
            })
            .collect(),
    }
}

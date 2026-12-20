//! Quarantine-only adapter. No companion file and no locations or keys
//! are made available to the pure growth kernel.
use super::{
    DaymetCountyTable, FiaCompileOutput, FiaCompileSpec, FiaPairRow, PlotBasis, Refusal,
    StatePanel, Visit, compile_inner,
};
use fforest_core::data_contract::fia_baseline::{
    Baseline, PreviousCondition, PreviousVisit, Publication,
};

/// Keep the labelled compile result with the in-memory inputs. Only the
/// existing three S0 objects have registered interchange formats.
pub struct MfiaPanel {
    pub corpus: FiaCompileOutput,
    pub baselines: Vec<Baseline>,
    pub publications: Vec<Publication>,
}

pub(super) fn bind(
    row: &FiaPairRow,
    old: &Visit,
    new: &Visit,
    initial_basis: Vec<Option<PlotBasis>>,
) -> Result<Baseline, Refusal> {
    Baseline::bind(
        row,
        PreviousVisit {
            year: old.year,
            eco: old.eco_unit.clone(),
            conditions: old
                .conditions
                .iter()
                .map(|c| PreviousCondition {
                    row: c.row.clone(),
                    sampled: c.sampled.clone(),
                })
                .collect(),
            previous_by_current: new
                .conditions
                .iter()
                .map(|c| (c.row.cond_id, c.previous_id))
                .collect(),
            initial_basis,
        },
    )
}

/// Preserve inputs while condition ancestry and sampled shares are
/// available. Never derive the previous forest type from current COND.
pub fn prepare_mfia(
    panels: &[StatePanel],
    weather: &DaymetCountyTable,
    spec: &FiaCompileSpec,
    ingest_secret: &[u8; 32],
) -> Result<MfiaPanel, Refusal> {
    let mut inputs = Vec::new();
    let corpus = compile_inner(panels, weather, spec, ingest_secret, Some(&mut inputs))?;
    let dates: Vec<_> = corpus
        .selections
        .iter()
        .filter(|s| !s.holdout)
        .map(|s| Publication {
            state: s.state,
            kind: s.kind,
            id: s.id,
            published: s.published,
        })
        .collect();
    Ok(MfiaPanel {
        corpus,
        baselines: inputs,
        publications: dates,
    })
}

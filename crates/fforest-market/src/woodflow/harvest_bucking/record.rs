//! Local canonical bridge identities; these are not FMT-LOT-1 or belief codecs.

use super::*;
use fforest_core::ids::WorldKind;
use fforest_growth::{
    harvest::{HarvestPrescription, ResidualTarget, WasteDisposition},
    state::TreeOrigin,
};

pub(super) fn check_context(context: &StepContext) -> Result<(), HaulError> {
    let bounded = |text: &str| -> Result<(), HaulError> {
        if text.len() > 1024 {
            Err(error(
                242,
                "harvest.bucking.context",
                "context label exceeds 1024 bytes",
            ))
        } else {
            Ok(())
        }
    };
    bounded(context.list.stand.as_str())?;
    bounded(context.calendar.region().as_str())?;
    match &context.world {
        WorldKind::Sim { truth, .. } => {
            if truth.sealed_classes().len() > 256 {
                return Err(error(
                    242,
                    "harvest.bucking.context",
                    "Sim commitment class roster exceeds 256 rows",
                ));
            }
            bounded(truth.sealer().as_str())?;
            for class in truth.sealed_classes() {
                bounded(class.id())?;
            }
        }
        WorldKind::Shadow { tenant } | WorldKind::Real { tenant } => bounded(tenant.as_str())?,
        WorldKind::Replay { .. } => {}
    }
    Ok(())
}

fn context(context: &StepContext) -> Value {
    obj([
        ("world", context.world.to_value()),
        ("landbase", context.landbase.to_value()),
        ("calendar", context.calendar.to_value()),
        ("from", context.from.to_value()),
        ("stand", context.list.stand.to_value()),
        ("realization", context.list.realization.to_value()),
        ("particle", context.list.particle.to_value()),
    ])
}

fn proof(value: &ProductEvidence) -> Value {
    obj([
        ("source", value.source.digest.to_value()),
        ("class", value.class.to_value()),
    ])
}

fn tree(row: TreeRecord) -> Value {
    obj([
        ("record", row.rec_id.to_value()),
        ("species", row.species.to_value()),
        (
            "origin",
            Value::str(match row.origin.origin() {
                TreeOrigin::Planted => "Planted",
                TreeOrigin::Natural => "Natural",
                TreeOrigin::Ingrowth => "Ingrowth",
            }),
        ),
        ("cohort", row.origin.cohort().to_value()),
        ("dbh_in_f32_bits", row.dbh_in.to_bits().to_value()),
        ("ht_ft_f32_bits", row.ht_ft.to_bits().to_value()),
        ("tpa_f32_bits", row.tpa.to_bits().to_value()),
        ("crown_ratio_percent", row.cr_pct.to_value()),
        ("defect", row.defect.to_value()),
        ("damage", row.damage.to_value()),
    ])
}

pub(super) fn binding(
    harvest: &HarvestReport,
    batch: &HarvestProfileBatch,
    area: Value,
    feet_to_m: Ratio,
    inches_to_ft: Ratio,
) -> Result<(Digest32, Vec<u8>), HaulError> {
    let prescription = match harvest.prescription {
        HarvestPrescription::FromBelow { target } => {
            let (label, value) = match target {
                ResidualTarget::TreesPerAcre(value) => ("TreesPerAcre", value),
                ResidualTarget::BasalAreaFt2Ac(value) => ("BasalAreaFt2Ac", value),
            };
            obj([("FromBelow", obj([(label, value.to_value())]))])
        }
        HarvestPrescription::Proportional { removal_permille } => {
            obj([("Proportional", removal_permille.to_value())])
        }
        HarvestPrescription::FinalHarvest { retention_permille } => {
            obj([("FinalHarvest", retention_permille.to_value())])
        }
    };
    let bytes = canonical::encode(&obj([
        ("context", context(&harvest.context)),
        ("opening", Digest32(harvest.opening.0).to_value()),
        ("closing", Digest32(harvest.closing.0).to_value()),
        ("harvest_source", harvest.source.to_value()),
        ("prescription", prescription),
        (
            "waste_disposition",
            Value::str(match harvest.waste {
                WasteDisposition::LeaveOnSite => "LeaveOnSite",
                WasteDisposition::LopAndScatter => "LopAndScatter",
                WasteDisposition::PileAndBurn => "PileAndBurn",
                WasteDisposition::BiomassChip => "BiomassChip",
            }),
        ),
        ("area", area),
        ("stand_evidence", proof(&batch.evidence)),
        ("ft_to_m", feet_to_m.to_value()),
        ("in_to_ft", inches_to_ft.to_value()),
        (
            "profile_grid",
            Value::str("integer-mm; height Floor, source f32 exact"),
        ),
    ]))?;
    Ok((
        Digest32::derive("FFOREST-HARVEST-PROFILE-BINDING-1", &bytes),
        bytes,
    ))
}

pub(super) fn profile(
    profile: &HarvestStemProfile,
    residual_tpa: f32,
    removed_tpa: &WideFrac,
    represented_stems: Ratio,
) -> Value {
    // Public entry bounds station counts and species names before construction.
    obj([
        ("opening_record", tree(profile.opening)),
        ("residual_tpa_f32_bits", residual_tpa.to_bits().to_value()),
        (
            "removed_tpa_exact",
            canonical::hex_bytes(&removed_tpa.to_bytes()),
        ),
        ("represented_stems", represented_stems.to_value()),
        ("species", profile.species.to_value()),
        ("profile_evidence", proof(&profile.evidence)),
        (
            "stations",
            Value::Array(
                profile
                    .stations
                    .iter()
                    .map(|station| {
                        obj([
                            ("height_mm", station.height_mm.to_value()),
                            (
                                "diameter_inside_bark_mm",
                                station.diameter_inside_bark_mm.to_value(),
                            ),
                        ])
                    })
                    .collect(),
            ),
        ),
    ])
}

pub(super) fn result(inputs: Digest32, bucking: &BuckingReport) -> Result<Digest32, HaulError> {
    let bytes = canonical::encode(&obj([
        ("inputs", inputs.to_value()),
        ("bucking_inputs", bucking.inputs().to_value()),
        (
            "selected",
            Value::Array(
                bucking
                    .stems()
                    .iter()
                    .map(|result| {
                        let selected = result.optimal();
                        obj([
                            ("stem", selected.stem().to_value()),
                            ("draw", selected.draw().to_value()),
                            (
                                "arcs",
                                Value::Array(
                                    selected
                                        .arcs()
                                        .iter()
                                        .map(|arc| arc.source().to_value())
                                        .collect(),
                                ),
                            ),
                            (
                                "value",
                                canonical::hex_bytes(&selected.value().fraction().to_bytes()),
                            ),
                            ("evidence", selected.evidence().to_value()),
                        ])
                    })
                    .collect(),
            ),
        ),
    ]))?;
    Ok(Digest32::derive("FFOREST-HARVEST-BUCKING-RESULT-1", &bytes))
}

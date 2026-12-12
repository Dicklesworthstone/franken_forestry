//! Resolve a CLI baseline from the information available at the registered cut.
use super::baselines::Basis;
use super::{
    FcstRegistry, inputs,
    resolve::SnapshotPayload,
    snapshot_import::{ImportedSnapshot, list_imported_snapshots, snapshot_witness_before},
};
use crate::cas::CasStore;
use fforest_claim::claim::representation::Representation;
use fforest_core::canonical::{Canonical, obj};
use fforest_core::data_contract::{RowState, admits_measured_outcome};
use fforest_core::ids::{BaselineId, InstitutionId, Principal};
use fforest_core::refusal::{REF_218, REF_224, Refusal};
use fforest_core::time::{CivilDate, ForestTime};
use fforest_core::units::{DistSpec, ExactQty};
use fforest_verify::forecast::{
    ForecastRecord, Question, decode_v2_for_question, order_release, scoring_choice,
};

fn missing() -> Refusal {
    Refusal::at(REF_224, "forecast.224/no_unambiguous_eligible_input").expect("224")
}
fn corrupt() -> Refusal {
    Refusal::at(REF_218, "forecast.baseline.publisher_bytes").expect("218")
}

fn previous_year(t: ForestTime) -> Option<ForestTime> {
    let (d, us) = t.to_civil();
    ForestTime::from_civil(CivilDate::new(d.year() - 1, d.month(), d.day()).ok()?, us)
}

struct Observation<'a> {
    snapshot: &'a ImportedSnapshot,
    end: ForestTime,
    start: ForestTime,
    qty: ExactQty,
    product: String,
}

pub(super) fn select(
    reg: &FcstRegistry,
    cas: &CasStore,
    q: &Question,
    candidate: &ForecastRecord,
    token: &str,
    cut: ForestTime,
    before: u64,
) -> Result<(ForecastRecord, Option<Basis>), Refusal> {
    let reference = token
        .strip_prefix("reference:")
        .map(|id| InstitutionId::new(id).map_err(|_| missing()))
        .transpose()?;
    let seasonal = matches!(token, "seasonal" | "seasonal-naive");
    if !seasonal && token != "persistence" && reference.is_none() {
        return Err(missing());
    }
    let spec = reg
        .resolver_by_stream(candidate.resolver.as_str())
        .ok_or_else(missing)?;
    if spec.source_key != q.source.as_str()
        || spec.stream_id != q.series.as_str()
        || spec.outcome_vintage_rule != candidate.vintage
        || spec.region_domain != candidate.segment.region.as_str()
    {
        return Err(missing());
    }
    let imports = list_imported_snapshots(reg)?;
    let members =
        inputs::resolve(reg.base(), candidate.info_set, &imports, before)?.ok_or_else(missing)?;
    let mut observations = Vec::new();
    let mut law = None;
    for imp in members {
        let snap = &imp.snapshot;
        if snap.source() != &q.source {
            continue;
        }
        if snap.published().hi > cut || snap.fetched() > cut || imp.record.at.hi > cut {
            continue;
        }
        if snapshot_witness_before(reg, imp.id, imp.record.seq, before, cut)?.is_none() {
            continue;
        }
        let bytes = cas
            .get(imp.blob_root, 64 * 1024 * 1024)
            .map_err(|_| corrupt())?;
        if fforest_core::sha256::sha256(&bytes) != snap.sha256() {
            return Err(corrupt());
        }
        if let Some(inst) = &reference {
            let Ok(record) = decode_v2_for_question(&bytes, q) else {
                continue;
            };
            if matches!(&record.author, Principal::Reference { institution, series }
                if institution == inst && series == &q.series)
                && record.world == candidate.world
                && record.scoring == candidate.scoring
                && record.estimand == candidate.estimand
                && record.resolver == candidate.resolver
                && record.support == candidate.support
                && record.vintage == candidate.vintage
                && record.lane == candidate.lane
                && record.segment.horizon == candidate.segment.horizon
                && record.segment.region == candidate.segment.region
            {
                if law.is_some() {
                    return Err(missing());
                }
                law = Some((record, imp.id));
            }
            continue;
        }
        let Ok(payload) = SnapshotPayload::from_p8(&bytes) else {
            continue;
        };
        for row in payload.rows {
            if row.series != q.series || row.valid.end() > cut || row.valid.end() > q.target.start()
            {
                continue;
            }
            if row.product.source_key != spec.source_key
                || row.product.measurand != candidate.estimand
                || !matches!(row.origin, Principal::Human { ref role, .. }
                    if role.as_str() == super::snapshot_import::MIRROR_ROLE)
                || admits_measured_outcome(&row.product).is_err()
            {
                return Err(missing());
            }
            if row.row_state != RowState::Emitted {
                continue;
            }
            let Some(qty) = row.value else { continue };
            observations.push(Observation {
                snapshot: imp,
                start: row.valid.start(),
                end: row.valid.end(),
                qty,
                product: row.product.product_id,
            });
        }
    }
    let mut rec = candidate.clone();
    rec.baselines.clear();
    if let Some(institution) = reference {
        let (published, id) = law.ok_or_else(missing)?;
        rec.author = Principal::Reference {
            institution,
            series: q.series.clone(),
        };
        rec.dist = published.dist;
        rec.status_p = published.status_p;
        // Bind the exact publication even if two institutions issued the same law.
        rec.segment.procedure = id.0;
        return Ok((rec, None));
    }
    let first = observations.first().ok_or_else(missing)?;
    if observations
        .iter()
        .any(|v| v.qty.unit != first.qty.unit || v.product != first.product)
    {
        return Err(missing());
    }
    let end = if seasonal {
        previous_year(q.target.end()).ok_or_else(missing)?
    } else {
        observations
            .iter()
            .map(|v| v.end)
            .max()
            .ok_or_else(missing)?
    };
    observations.retain(|v| {
        v.end == end && (!seasonal || Some(v.start) == previous_year(q.target.start()))
    });
    observations.sort_by_key(|v| v.snapshot.snapshot.published().lo);
    let first = observations.first().ok_or_else(missing)?;
    if observations.iter().any(|v| {
        v.start != first.start || v.snapshot.snapshot.release() != first.snapshot.snapshot.release()
    }) || observations
        .windows(2)
        .any(|w| w[0].snapshot.snapshot.published().hi >= w[1].snapshot.snapshot.published().lo)
    {
        return Err(missing());
    }
    let versions = observations
        .iter()
        .map(|v| v.snapshot.to_view())
        .collect::<Vec<_>>();
    let (chosen, _) = scoring_choice(candidate.vintage, &order_release(&versions[0], &versions))?;
    let selected = observations
        .iter()
        .find(|v| v.snapshot.id == chosen)
        .ok_or_else(missing)?;
    let kind = if seasonal {
        "seasonal-naive"
    } else {
        "persistence"
    };
    let basis = Basis::new(obj([
        ("cadence", spec.cadence.to_value()),
        (
            "carry_rule",
            fforest_core::canonical::Value::str(if seasonal {
                "seasonal-naive.one_season_earlier"
            } else {
                "persistence.last_eligible"
            }),
        ),
        ("info_set", candidate.info_set.to_value()),
        ("kind", fforest_core::canonical::Value::str(kind)),
        ("product", selected.product.to_value()),
        ("release", selected.snapshot.snapshot.release().to_value()),
        (
            "revisions",
            versions.iter().map(|v| v.id).collect::<Vec<_>>().to_value(),
        ),
        (
            "season_lag_cuts",
            (spec.cadence.periods_per_year() as u64).to_value(),
        ),
        ("series", q.series.to_value()),
        ("snapshot", chosen.to_value()),
        ("source", q.source.to_value()),
        ("unit_basis", spec.unit_basis.to_value()),
        (
            "vintage",
            selected.snapshot.snapshot.vintage().tag.to_value(),
        ),
    ]))?;
    rec.dist = Representation::Closed(DistSpec::Dirac {
        at: selected.qty,
        basis: basis.root,
    });
    rec.author = Principal::Baseline {
        id: BaselineId(kind.into()),
    };
    Ok((rec, Some(basis)))
}

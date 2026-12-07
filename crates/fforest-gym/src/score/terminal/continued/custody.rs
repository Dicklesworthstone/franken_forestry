//! Order actual child harvest ingresses at H after the exact source custody.

use super::*;
use crate::score::episode::{MAX_EPISODE_CUTS, MAX_EPISODE_INPUT_BYTES};
use fforest_market::woodflow::{CustodyState, HarvestCustodyReport};

/// The constructor-private report already binds its immutable next state by
/// this closing digest. Read that bounded record instead of repeatedly
/// serializing a potentially large cumulative custody history for each cut.
fn closing(report: &HarvestCustodyReport) -> Result<Digest32, TerminalError> {
    let record = canonical::decode(report.p8_bytes()).map_err(|_| {
        invalid(
            218,
            "continued.custody.ingress",
            "invalid opaque harvest ingress record",
        )
    })?;
    if record.get("method").and_then(Value::as_str) != Some("harvest-custody-report-v1")
        || record.get("opening") != Some(&report.opening().to_value())
        || record.get("ingress") != Some(&report.ingress().to_value())
    {
        return Err(invalid(
            218,
            "continued.custody.ingress",
            "opaque harvest ingress record and its immutable identities differ",
        ));
    }
    let value = record.get("closing").ok_or_else(|| {
        invalid(
            218,
            "continued.custody.ingress",
            "missing immutable closing custody",
        )
    })?;
    Digest32::from_value(value).map_err(|_| {
        invalid(
            218,
            "continued.custody.ingress",
            "invalid closing custody identity",
        )
    })
}

/// `source_digest` comes from the source operating report recomputed in this
/// evaluation, so it identifies exactly `source`. Ordinary tail admission
/// subsequently ties every declared ingress to an actual immutable child cut.
pub(super) fn check_extension<T: Clone>(
    source: &CustodyState,
    source_digest: Digest32,
    tail: &OperatingCashRequest<'_, T>,
    meter: &mut WorkMeter<'_>,
    work_limit: u64,
) -> Result<(), TerminalError> {
    if tail.harvests.len() > MAX_EPISODE_CUTS {
        return Err(invalid(
            624,
            "continued.custody.chain",
            "tail harvest roster exceeds its bound",
        ));
    }
    let bytes = tail
        .harvests
        .iter()
        .try_fold(0usize, |total, harvest| {
            total.checked_add(harvest.ingress.p8_bytes().len())
        })
        .filter(|bytes| *bytes <= MAX_EPISODE_INPUT_BYTES)
        .ok_or_else(|| {
            invalid(
                624,
                "continued.custody.chain",
                "opaque ingress records exceed the byte ceiling",
            )
        })?;
    // Reserve all candidate comparisons and immutable-record decoding before
    // constructing the chain. Each public opaque report has bounded shape.
    meter.step_solver_iters((tail.harvests.len() + bytes.div_ceil(64)) as u64)?;
    let mut by_opening = BTreeMap::new();
    let mut occurrences = BTreeSet::new();
    let mut closings = BTreeSet::new();
    for harvest in tail.harvests {
        meter.checkpoint()?;
        let cut_at = harvest.bucking.harvest().context.from;
        if cut_at < source.at()
            || harvest.ingress.state().at() != cut_at
            || harvest.ingress.bucking() != harvest.bucking.digest()
        {
            return Err(invalid(
                214,
                "continued.custody.cut",
                "declared tail cut and its ingress disagree or predate the handoff",
            ));
        }
        if cut_at > source.at() {
            continue;
        }
        let receipt = harvest
            .ingress
            .state()
            .harvest_receipts()
            .get(&harvest.ingress.occurrence())
            .ok_or_else(|| {
                invalid(
                    218,
                    "continued.custody.ingress",
                    "H ingress omitted its retained receipt",
                )
            })?;
        if receipt.cut_at() != source.at()
            || receipt.digest() != harvest.ingress.ingress()
            || receipt.bucking() != harvest.bucking.digest()
        {
            return Err(invalid(
                214,
                "continued.custody.ingress",
                "H ingress must retain the exact same-time child harvest receipt",
            ));
        }
        let closing = closing(harvest.ingress)?;
        if closing == harvest.ingress.opening()
            || !occurrences.insert(harvest.ingress.occurrence())
            || !closings.insert(closing)
            || by_opening
                .insert(harvest.ingress.opening(), (harvest.ingress, closing))
                .is_some()
        {
            return Err(invalid(
                218,
                "continued.custody.chain",
                "H ingresses must form one unique unbranched physical chain",
            ));
        }
    }
    let mut anchor = source;
    let mut anchor_digest = source_digest;
    for _ in 0..by_opening.len() {
        meter.checkpoint()?;
        let (ingress, closing) = by_opening.remove(&anchor_digest).ok_or_else(|| {
            invalid(
                218,
                "continued.custody.chain",
                "every H ingress must follow the exact checked source custody or prior H ingress",
            )
        })?;
        anchor = ingress.state();
        anchor_digest = closing;
    }
    // Appended delivery, disposal or other ordinary custody events still need
    // strict post-H times. Undeclared extra H harvests fail this same check.
    let used = tail
        .custody
        .check_replay_extension(anchor, work_limit.min(meter.remaining().solver_iters))
        .map_err(EpisodeCashError::from)?;
    meter.step_solver_iters(used)?;
    Ok(())
}

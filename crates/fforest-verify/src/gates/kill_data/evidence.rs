//! Evidence retained when a KILL-DATA-01 fallback is selected.
//! The decision can be evaluated on its own or as part of a checked wedge.
use super::{
    Digest32, KILL_DATA_01_ID, Kd01Evaluation, Kd01Input, PriceSourcePolicy, Refusal, Sha256,
    TtptIssue, TtptIssueStatus, build_blocked_by_data_assessment, r218,
};
use fforest_core::canonical::{Canonical, Value, obj};
use fforest_core::refusal::REF_252;

/// Verify that serialized gate outputs carry counts only and zero plot/coordinate tokens
/// (`INV-DATA-2`, `FFOREST-REF-252`, exit 7).
pub fn check_counts_only_hygiene(serialized: &[u8]) -> Result<(), Refusal> {
    let text = std::str::from_utf8(serialized)
        .map_err(|_| r218("gates.wedge01.hygiene.utf8"))?
        .to_ascii_lowercase();
    for forbidden in [
        "\"plt_cn\"",
        "\"prev_plt_cn\"",
        "\"prev_tre_cn\"",
        "\"cn\"",
        "\"lat\"",
        "\"lon\"",
        "\"latitude\"",
        "\"longitude\"",
    ] {
        if text.contains(forbidden) {
            return Err(
                Refusal::at(REF_252, "gates.wedge01.hygiene.plot_or_coord_leaked")
                    .expect("built-in refusal 252"),
            );
        }
    }
    Ok(())
}

impl TtptIssue {
    // Only the wedge has checked issue pins. A direct drill has the counts
    // and any mirrored suspension, and must never invent an observation SHA.
    pub(in crate::gates) fn evidence(&self, checked: Option<Sha256>) -> Value {
        let mut row = vec![("issue_id", self.issue_id.to_value())];
        match &self.status {
            TtptIssueStatus::Pending268 => {
                row.push(("status", Value::str("Pending268")));
            }
            TtptIssueStatus::Observed { share, archived } => {
                row.extend([
                    ("status", Value::str("Observed")),
                    ("archived", Value::Bool(*archived)),
                    ("redacted_qty", share.redacted_qty.to_value()),
                    ("emitted_qty", share.emitted_qty.to_value()),
                    ("not_observable_qty", share.not_observable_qty.to_value()),
                    ("denominator", share.denominator().to_value()),
                ]);
                if let Some(digest) = checked {
                    row.push(("sha256", digest.to_value()));
                }
            }
            TtptIssueStatus::Suspended { notice_snapshot } => {
                row.extend([
                    ("status", Value::str("Suspended")),
                    (
                        "notice_release",
                        Value::str(notice_snapshot.release().as_str()),
                    ),
                    ("notice_snapshot", notice_snapshot.id().to_value()),
                    ("sha256", notice_snapshot.sha256().to_value()),
                ]);
            }
        }
        obj(row)
    }
}

impl Kd01Evaluation {
    /// Attach the exact measurements only after the wedge has passed its
    /// checks. The measurements do not contain the assessment digest.
    pub(in crate::gates) fn with_assessment(
        mut self,
        input: &Kd01Input,
        synthetic: bool,
        wedge_measurements: Option<Digest32>,
    ) -> Result<Self, Refusal> {
        if !self.fired {
            return Ok(self);
        }
        let fallback = &self.fallback;
        let calendar = input.ttpt_issues.iter().map(|x| x.evidence(None)).collect();
        let support = obj(input.query_log.fields().into_iter().chain([
            ("kill", Value::str(KILL_DATA_01_ID)),
            ("la_only_failed", Value::Bool(fallback.east_tx_only)),
            ("milestone", Value::str(input.milestone.as_str())),
            ("synthetic", Value::Bool(synthetic)),
            ("ttpt_evidence", Value::Array(calendar)),
            ("ttpt_failed", Value::Bool(self.ttpt_failed)),
            ("ttpt_suspended", Value::Bool(self.ttpt_suspended)),
            (
                "ttpt_two_consecutive_over_half",
                Value::Bool(self.ttpt_two_consecutive_over_half),
            ),
            ("tx_fia_failed", Value::Bool(self.tx_fia_failed)),
            ("wedge_measurements", wedge_measurements.to_value()),
        ]));
        let (replay, indeterminate) = match &fallback.price_policy {
            PriceSourcePolicy::LiveTtpt { .. } => (None, false),
            PriceSourcePolicy::FrozenTtptReplay {
                snapshot_id,
                current_prices_indeterminate,
                ..
            } => (Some(*snapshot_id), *current_prices_indeterminate),
        };
        let disposition = obj([
            ("active_fia_states", fallback.active_fia_states.to_value()),
            ("calibration_class", fallback.calibration_class.to_value()),
            ("current_prices_indeterminate", Value::Bool(indeterminate)),
            ("east_tx_only", Value::Bool(fallback.east_tx_only)),
            ("frozen_ttpt_snapshot", replay.to_value()),
            ("kill", Value::str(KILL_DATA_01_ID)),
            ("ldaf_swap", Value::Bool(false)),
            ("pooled_gulf_south", Value::Bool(fallback.pooled_gulf_south)),
            ("provenance_sources", fallback.provenance_sources.to_value()),
            ("synthetic", Value::Bool(synthetic)),
            ("ttpt_frozen_replay", Value::Bool(self.ttpt_failed)),
        ]);
        let artifact =
            build_blocked_by_data_assessment(KILL_DATA_01_ID, support, disposition, synthetic)?;
        check_counts_only_hygiene(&artifact.support_p8)?;
        check_counts_only_hygiene(&artifact.disposition_p8)?;
        self.assessment = Some(artifact);
        Ok(self)
    }
}

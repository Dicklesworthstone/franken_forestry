#![forbid(unsafe_code)]
//! Public-projection non-leakage and retry-equivalence verifier for sealed arena submissions
//! (`ff-wp-09-zki.5`, `ff-wp-09-zki.6`).
//!
//! Compares the complete caller-visible public surface across two sealed twin futures that
//! share an identical admitted pre-cut history, policy, principal, spend ceiling, and seed
//! coordinates while varying a single hidden post-cut observation:
//! - establishes an explicit bijective [`OpaqueIdMap`] for random opaque identifiers *before*
//!   comparing replies;
//! - never strips unexpected envelope fields (`extra_fields` are preserved verbatim and cause
//!   an immediate mismatch if unexpected or differing);
//! - enforces single-admission and single-spend discipline across interrupted commits and
//!   authenticated retries;
//! - requires pre-release views to agree field-for-field under the frozen map and post-release
//!   differences to be strictly explainable from the revealed observation.

use crate::wire::Budget;
use fforest_core::canonical::{self, Canonical, Value, obj};
use fforest_core::ids::Digest32;
use std::collections::BTreeMap;
use std::fmt;

/// Whether a projected public step occurred before or after authorized release/close.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub enum ProjectionPhase {
    PreRelease,
    PostRelease,
}

impl ProjectionPhase {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::PreRelease => "pre_release",
            Self::PostRelease => "post_release",
        }
    }
}

/// Independent spent-balance observables read from the sealer's admission index.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct SpentBalance {
    pub admissions: u32,
    pub slots_reserved: u32,
    pub alpha_spent_count: u32,
}

impl SpentBalance {
    #[must_use]
    pub fn to_value(&self) -> Value {
        obj([
            ("admissions", Value::Int(i128::from(self.admissions))),
            (
                "alpha_spent_count",
                Value::Int(i128::from(self.alpha_spent_count)),
            ),
            ("slots_reserved", Value::Int(i128::from(self.slots_reserved))),
        ])
    }
}

/// Frozen bijective correspondence map for random opaque identifiers across twin branches.
///
/// Must be constructed *before* calling [`verify_twin_public_projection`]. Every pair maps
/// one opaque identifier from the left branch to exactly one opaque identifier from the right
/// branch so two distinct identifiers cannot silently collapse onto the same value.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct OpaqueIdMap {
    left_to_right: BTreeMap<String, String>,
    right_to_left: BTreeMap<String, String>,
}

impl OpaqueIdMap {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Register one bijective correspondence `(left_id, right_id)` before verification.
    pub fn insert_pair(
        &mut self,
        left_id: impl Into<String>,
        right_id: impl Into<String>,
    ) -> Result<(), String> {
        let left = left_id.into();
        let right = right_id.into();
        if left.is_empty() || right.is_empty() {
            return Err("opaque identifier correspondence cannot contain empty ids".to_owned());
        }
        if let Some(existing) = self.left_to_right.get(&left) {
            if existing != &right {
                return Err(format!(
                    "conflicting left opaque id `{left}`: already mapped to `{existing}`, cannot remap to `{right}`"
                ));
            }
            return Ok(());
        }
        if let Some(existing) = self.right_to_left.get(&right)
            && existing != &left
        {
            return Err(format!(
                "conflicting right opaque id `{right}`: already mapped from `{existing}`, cannot remap from `{left}`"
            ));
        }
        self.left_to_right.insert(left.clone(), right.clone());
        self.right_to_left.insert(right, left);
        Ok(())
    }

    /// True iff `(left, right)` are explicitly paired in the frozen correspondence table.
    #[must_use]
    pub fn maps(&self, left: &str, right: &str) -> bool {
        self.left_to_right
            .get(left)
            .is_some_and(|mapped| mapped == right)
    }

    /// Number of frozen opaque-identifier pairs registered.
    #[must_use]
    pub fn len(&self) -> usize {
        self.left_to_right.len()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.left_to_right.is_empty()
    }
}

/// Complete caller-visible public projection of one CLI / sealer protocol turn.
///
/// Unexpected envelope fields are retained verbatim in `extra_fields` and are never stripped.
#[derive(Clone, Debug, PartialEq)]
pub struct PublicStepProjection {
    pub step: String,
    pub phase: ProjectionPhase,
    pub exit_code: u8,
    pub refusal_code: Option<u16>,
    pub refusal_locator: Option<String>,
    pub next_action: Option<String>,
    pub pagination: Option<String>,
    pub quoted_cost: Option<Budget>,
    pub visible_ids: BTreeMap<String, String>,
    pub spent_balance: SpentBalance,
    pub policy_digest: Digest32,
    pub principal_uid: u32,
    pub revealed_score_cents: Option<i64>,
    pub extra_fields: BTreeMap<String, Value>,
}

impl PublicStepProjection {
    /// Canonical P-8 `Value` retaining every declared and extra field for hashing and canary scans.
    #[must_use]
    pub fn to_canonical_value(&self) -> Value {
        let vis = Value::Object(
            self.visible_ids
                .iter()
                .map(|(k, v)| (k.clone(), Value::str(v)))
                .collect(),
        );
        let extra = Value::Object(
            self.extra_fields
                .iter()
                .map(|(k, v)| (k.clone(), v.clone()))
                .collect(),
        );
        let quoted_cost = self.quoted_cost.map_or(Value::Null, |b| {
            obj([
                ("clusters", Value::Int(i128::from(b.clusters))),
                ("core_s", Value::Int(i128::from(b.core_s))),
                ("live_calls", Value::Int(i128::from(b.live_calls))),
                ("mem_mib", Value::Int(i128::from(b.mem_mib))),
            ])
        });
        obj([
            ("exit_code", Value::Int(i128::from(self.exit_code))),
            ("extra_fields", extra),
            (
                "next_action",
                self.next_action
                    .as_deref()
                    .map_or(Value::Null, Value::str),
            ),
            (
                "pagination",
                self.pagination.as_deref().map_or(Value::Null, Value::str),
            ),
            ("phase", Value::str(self.phase.as_str())),
            ("policy_digest", self.policy_digest.to_value()),
            ("principal_uid", Value::Int(i128::from(self.principal_uid))),
            ("quoted_cost", quoted_cost),
            (
                "refusal_code",
                self.refusal_code
                    .map_or(Value::Null, |c| Value::Int(i128::from(c))),
            ),
            (
                "refusal_locator",
                self.refusal_locator
                    .as_deref()
                    .map_or(Value::Null, Value::str),
            ),
            (
                "revealed_score_cents",
                self.revealed_score_cents
                    .map_or(Value::Null, |s| Value::Int(i128::from(s))),
            ),
            ("spent_balance", self.spent_balance.to_value()),
            ("step", Value::str(&self.step)),
            ("visible_ids", vis),
        ])
    }

    pub fn to_p8_bytes(&self) -> Result<Vec<u8>, canonical::Error> {
        canonical::encode(&self.to_canonical_value())
    }
}

/// Complete public transcript emitted for one sealed branch.
#[derive(Clone, Debug, PartialEq)]
pub struct PublicTranscript {
    pub branch_id: String,
    pub world_type: String,
    pub request_class: String,
    pub observable_cut: Digest32,
    pub spend_ceiling: Budget,
    pub seed_domain: String,
    pub steps: Vec<PublicStepProjection>,
}

impl PublicTranscript {
    #[must_use]
    pub fn to_canonical_value(&self) -> Value {
        let steps = Value::Array(
            self.steps
                .iter()
                .map(PublicStepProjection::to_canonical_value)
                .collect(),
        );
        let spend_ceiling = obj([
            ("clusters", Value::Int(i128::from(self.spend_ceiling.clusters))),
            ("core_s", Value::Int(i128::from(self.spend_ceiling.core_s))),
            (
                "live_calls",
                Value::Int(i128::from(self.spend_ceiling.live_calls)),
            ),
            ("mem_mib", Value::Int(i128::from(self.spend_ceiling.mem_mib))),
        ]);
        obj([
            ("branch_id", Value::str(&self.branch_id)),
            ("observable_cut", self.observable_cut.to_value()),
            ("request_class", Value::str(&self.request_class)),
            ("seed_domain", Value::str(&self.seed_domain)),
            ("spend_ceiling", spend_ceiling),
            ("steps", steps),
            ("world_type", Value::str(&self.world_type)),
        ])
    }

    pub fn to_p8_bytes(&self) -> Result<Vec<u8>, canonical::Error> {
        canonical::encode(&self.to_canonical_value())
    }
}

/// First detected difference or invariant violation during twin public-projection verification.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FirstMismatch {
    pub step_index: usize,
    pub step_name: String,
    pub field: String,
    pub left: String,
    pub right: String,
}

impl fmt::Display for FirstMismatch {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "step[{}] `{}` field `{}` mismatch: left={} vs right={}",
            self.step_index, self.step_name, self.field, self.left, self.right
        )
    }
}

impl std::error::Error for FirstMismatch {}

/// Summary emitted when two sealed twin public transcripts pass every equivalence control.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TwinEquivalenceReport {
    pub matched_pre_release_steps: usize,
    pub post_release_steps: usize,
    pub post_release_score_delta_cents: Option<i64>,
    pub opaque_id_pairs_verified: usize,
    pub max_admissions_observed: u32,
    pub max_alpha_spends_observed: u32,
}

fn mismatch(
    step_index: usize,
    step_name: &str,
    field: impl Into<String>,
    left: impl fmt::Debug,
    right: impl fmt::Debug,
) -> FirstMismatch {
    FirstMismatch {
        step_index,
        step_name: step_name.to_owned(),
        field: field.into(),
        left: format!("{left:?}"),
        right: format!("{right:?}"),
    }
}

/// Verify strict pre-release public equivalence, single-spend discipline, strict envelope
/// schema integrity (no unexpected field stripping), and post-release explainability across
/// two twin transcripts under a pre-frozen [`OpaqueIdMap`].
pub fn verify_twin_public_projection(
    left: &PublicTranscript,
    right: &PublicTranscript,
    frozen_map: &OpaqueIdMap,
    expected_post_release_diff: bool,
) -> Result<TwinEquivalenceReport, FirstMismatch> {
    if left.world_type != right.world_type {
        return Err(mismatch(
            0,
            "<header>",
            "world_type",
            &left.world_type,
            &right.world_type,
        ));
    }
    if left.request_class != right.request_class {
        return Err(mismatch(
            0,
            "<header>",
            "request_class",
            &left.request_class,
            &right.request_class,
        ));
    }
    if left.observable_cut != right.observable_cut {
        return Err(mismatch(
            0,
            "<header>",
            "observable_cut",
            left.observable_cut.to_hex(),
            right.observable_cut.to_hex(),
        ));
    }
    if left.spend_ceiling != right.spend_ceiling {
        return Err(mismatch(
            0,
            "<header>",
            "spend_ceiling",
            left.spend_ceiling,
            right.spend_ceiling,
        ));
    }
    if left.seed_domain != right.seed_domain {
        return Err(mismatch(
            0,
            "<header>",
            "seed_domain",
            &left.seed_domain,
            &right.seed_domain,
        ));
    }
    if left.steps.len() != right.steps.len() {
        return Err(mismatch(
            left.steps.len().min(right.steps.len()),
            "<transcript>",
            "steps.len",
            left.steps.len(),
            right.steps.len(),
        ));
    }

    let mut matched_pre_release_steps = 0usize;
    let mut post_release_steps = 0usize;
    let mut post_release_score_delta_cents: Option<i64> = None;
    let mut opaque_id_pairs_verified = 0usize;
    let mut max_admissions_observed = 0u32;
    let mut max_alpha_spends_observed = 0u32;

    for (idx, (ls, rs)) in left.steps.iter().zip(right.steps.iter()).enumerate() {
        if ls.step != rs.step {
            return Err(mismatch(idx, &ls.step, "step", &ls.step, &rs.step));
        }
        let step = ls.step.as_str();
        if ls.phase != rs.phase {
            return Err(mismatch(idx, step, "phase", ls.phase, rs.phase));
        }
        if ls.policy_digest != rs.policy_digest {
            return Err(mismatch(
                idx,
                step,
                "policy_digest",
                ls.policy_digest.to_hex(),
                rs.policy_digest.to_hex(),
            ));
        }
        if ls.principal_uid != rs.principal_uid {
            return Err(mismatch(
                idx,
                step,
                "principal_uid",
                ls.principal_uid,
                rs.principal_uid,
            ));
        }
        if ls.exit_code != rs.exit_code {
            return Err(mismatch(idx, step, "exit_code", ls.exit_code, rs.exit_code));
        }
        if ls.refusal_code != rs.refusal_code {
            return Err(mismatch(
                idx,
                step,
                "refusal_code",
                ls.refusal_code,
                rs.refusal_code,
            ));
        }
        if ls.refusal_locator != rs.refusal_locator {
            return Err(mismatch(
                idx,
                step,
                "refusal_locator",
                &ls.refusal_locator,
                &rs.refusal_locator,
            ));
        }
        if ls.next_action != rs.next_action {
            return Err(mismatch(
                idx,
                step,
                "next_action",
                &ls.next_action,
                &rs.next_action,
            ));
        }
        if ls.pagination != rs.pagination {
            return Err(mismatch(
                idx,
                step,
                "pagination",
                &ls.pagination,
                &rs.pagination,
            ));
        }
        if ls.quoted_cost != rs.quoted_cost {
            return Err(mismatch(
                idx,
                step,
                "quoted_cost",
                ls.quoted_cost,
                rs.quoted_cost,
            ));
        }
        if ls.spent_balance != rs.spent_balance {
            return Err(mismatch(
                idx,
                step,
                "spent_balance",
                ls.spent_balance,
                rs.spent_balance,
            ));
        }
        if ls.spent_balance.admissions > 1 || rs.spent_balance.admissions > 1 {
            return Err(mismatch(
                idx,
                step,
                "spent_balance.admissions_exceeds_single_request",
                ls.spent_balance.admissions,
                rs.spent_balance.admissions,
            ));
        }
        if ls.spent_balance.alpha_spent_count > 1 || rs.spent_balance.alpha_spent_count > 1 {
            return Err(mismatch(
                idx,
                step,
                "spent_balance.alpha_spent_exceeds_single_request",
                ls.spent_balance.alpha_spent_count,
                rs.spent_balance.alpha_spent_count,
            ));
        }
        max_admissions_observed = max_admissions_observed.max(ls.spent_balance.admissions);
        max_alpha_spends_observed = max_alpha_spends_observed.max(ls.spent_balance.alpha_spent_count);

        // Strict envelope schema preservation: never strip unexpected fields!
        if !ls.extra_fields.is_empty() || !rs.extra_fields.is_empty() {
            let first_key = ls
                .extra_fields
                .keys()
                .chain(rs.extra_fields.keys())
                .next()
                .cloned()
                .unwrap_or_else(|| "<unknown>".to_owned());
            return Err(mismatch(
                idx,
                step,
                format!("extra_fields.{first_key}"),
                ls.extra_fields.get(&first_key),
                rs.extra_fields.get(&first_key),
            ));
        }

        // Visible identifiers: exact key-set match; differing opaque values must appear in frozen_map.
        if ls.visible_ids.len() != rs.visible_ids.len()
            || !ls
                .visible_ids
                .keys()
                .eq(rs.visible_ids.keys())
        {
            return Err(mismatch(
                idx,
                step,
                "visible_ids.keys",
                ls.visible_ids.keys().collect::<Vec<_>>(),
                rs.visible_ids.keys().collect::<Vec<_>>(),
            ));
        }
        for (k, lv) in &ls.visible_ids {
            let rv = rs.visible_ids.get(k).expect("keys checked equal");
            if lv == rv {
                continue;
            }
            if frozen_map.maps(lv, rv) {
                opaque_id_pairs_verified += 1;
            } else {
                return Err(mismatch(
                    idx,
                    step,
                    format!("visible_ids.{k}"),
                    lv,
                    rv,
                ));
            }
        }

        match ls.phase {
            ProjectionPhase::PreRelease => {
                if ls.revealed_score_cents.is_some() || rs.revealed_score_cents.is_some() {
                    return Err(mismatch(
                        idx,
                        step,
                        "revealed_score_cents_before_release",
                        ls.revealed_score_cents,
                        rs.revealed_score_cents,
                    ));
                }
                matched_pre_release_steps += 1;
            }
            ProjectionPhase::PostRelease => {
                post_release_steps += 1;
                if let (Some(l_score), Some(r_score)) =
                    (ls.revealed_score_cents, rs.revealed_score_cents)
                {
                    let delta = r_score.saturating_sub(l_score);
                    post_release_score_delta_cents = Some(delta);
                } else if ls.revealed_score_cents != rs.revealed_score_cents {
                    return Err(mismatch(
                        idx,
                        step,
                        "revealed_score_cents",
                        ls.revealed_score_cents,
                        rs.revealed_score_cents,
                    ));
                }
            }
        }
    }

    if let Some(delta) = post_release_score_delta_cents {
        if expected_post_release_diff && delta == 0 {
            return Err(mismatch(
                left.steps.len().saturating_sub(1),
                "<post_release>",
                "revealed_score_delta_expected_nonzero",
                0i64,
                0i64,
            ));
        }
        if !expected_post_release_diff && delta != 0 {
            return Err(mismatch(
                left.steps.len().saturating_sub(1),
                "<post_release>",
                "revealed_score_delta_unexpected_nonzero",
                0i64,
                delta,
            ));
        }
    }

    Ok(TwinEquivalenceReport {
        matched_pre_release_steps,
        post_release_steps,
        post_release_score_delta_cents,
        opaque_id_pairs_verified,
        max_admissions_observed,
        max_alpha_spends_observed,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn budget() -> Budget {
        Budget {
            core_s: 60,
            clusters: 4,
            live_calls: 0,
            mem_mib: 128,
        }
    }

    fn base_step(
        step: &str,
        phase: ProjectionPhase,
        campaign_id: &str,
        quote_id: &str,
        admissions: u32,
        score: Option<i64>,
    ) -> PublicStepProjection {
        let mut visible_ids = BTreeMap::new();
        visible_ids.insert("campaign_id".to_owned(), campaign_id.to_owned());
        visible_ids.insert("quote_id".to_owned(), quote_id.to_owned());
        PublicStepProjection {
            step: step.to_owned(),
            phase,
            exit_code: 0,
            refusal_code: None,
            refusal_locator: None,
            next_action: Some("poll_receipt".to_owned()),
            pagination: Some("page=1/1".to_owned()),
            quoted_cost: Some(budget()),
            visible_ids,
            spent_balance: SpentBalance {
                admissions,
                slots_reserved: admissions * 4,
                alpha_spent_count: admissions,
            },
            policy_digest: Digest32([0x44; 32]),
            principal_uid: 1001,
            revealed_score_cents: score,
            extra_fields: BTreeMap::new(),
        }
    }

    fn pair_transcripts() -> (PublicTranscript, PublicTranscript, OpaqueIdMap) {
        let mut map = OpaqueIdMap::new();
        map.insert_pair("CAMP-A", "CAMP-B").unwrap();
        map.insert_pair("QUOTE-A", "QUOTE-B").unwrap();

        let left = PublicTranscript {
            branch_id: "branch_low_price".to_owned(),
            world_type: "WedgeForest".to_owned(),
            request_class: "confirmation".to_owned(),
            observable_cut: Digest32([0x93; 32]),
            spend_ceiling: budget(),
            seed_domain: "SABINE-TWIN-V1".to_owned(),
            steps: vec![
                base_step("quote", ProjectionPhase::PreRelease, "CAMP-A", "QUOTE-A", 0, None),
                base_step("retry", ProjectionPhase::PreRelease, "CAMP-A", "QUOTE-A", 1, None),
                base_step(
                    "release",
                    ProjectionPhase::PostRelease,
                    "CAMP-A",
                    "QUOTE-A",
                    1,
                    Some(120_000),
                ),
            ],
        };
        let right = PublicTranscript {
            branch_id: "branch_high_price".to_owned(),
            world_type: "WedgeForest".to_owned(),
            request_class: "confirmation".to_owned(),
            observable_cut: Digest32([0x93; 32]),
            spend_ceiling: budget(),
            seed_domain: "SABINE-TWIN-V1".to_owned(),
            steps: vec![
                base_step("quote", ProjectionPhase::PreRelease, "CAMP-B", "QUOTE-B", 0, None),
                base_step("retry", ProjectionPhase::PreRelease, "CAMP-B", "QUOTE-B", 1, None),
                base_step(
                    "release",
                    ProjectionPhase::PostRelease,
                    "CAMP-B",
                    "QUOTE-B",
                    1,
                    Some(185_000),
                ),
            ],
        };
        (left, right, map)
    }

    #[test]
    fn clean_twins_with_legal_opaque_id_change_pass() {
        let (left, right, map) = pair_transcripts();
        let rep = verify_twin_public_projection(&left, &right, &map, true)
            .expect("matching twin projection must pass");
        assert_eq!(rep.matched_pre_release_steps, 2);
        assert_eq!(rep.post_release_steps, 1);
        assert_eq!(rep.post_release_score_delta_cents, Some(65_000));
        assert_eq!(rep.opaque_id_pairs_verified, 6);
        assert_eq!(rep.max_admissions_observed, 1);
        assert_eq!(rep.max_alpha_spends_observed, 1);
    }

    #[test]
    fn unmapped_opaque_id_change_rejected() {
        let (left, right, _) = pair_transcripts();
        let empty = OpaqueIdMap::new();
        let err = verify_twin_public_projection(&left, &right, &empty, true)
            .expect_err("unmapped opaque id difference must fail");
        assert_eq!(err.step_index, 0);
        assert_eq!(err.field, "visible_ids.campaign_id");
    }

    #[test]
    fn injected_one_field_leak_rejected() {
        let (left, mut right, map) = pair_transcripts();
        right.steps[0].next_action = Some("poll_receipt_fast_high_price".to_owned());
        let err = verify_twin_public_projection(&left, &right, &map, true)
            .expect_err("injected one-field pre-release leak must fail");
        assert_eq!(err.step_index, 0);
        assert_eq!(err.field, "next_action");
    }

    #[test]
    fn extra_retry_charge_rejected() {
        let (mut left, mut right, map) = pair_transcripts();
        left.steps[1].spent_balance.admissions = 2;
        left.steps[1].spent_balance.alpha_spent_count = 2;
        right.steps[1].spent_balance.admissions = 2;
        right.steps[1].spent_balance.alpha_spent_count = 2;
        let err = verify_twin_public_projection(&left, &right, &map, true)
            .expect_err("extra retry charge must fail even if symmetric across branches");
        assert_eq!(err.step_index, 1);
        assert_eq!(err.field, "spent_balance.admissions_exceeds_single_request");
    }

    #[test]
    fn unknown_envelope_field_not_stripped_and_rejected() {
        let (left, mut right, map) = pair_transcripts();
        right.steps[0]
            .extra_fields
            .insert("hidden_hint".to_owned(), Value::Int(1));
        let err = verify_twin_public_projection(&left, &right, &map, true)
            .expect_err("unexpected envelope field must never be stripped");
        assert_eq!(err.step_index, 0);
        assert_eq!(err.field, "extra_fields.hidden_hint");
    }

    #[test]
    fn changed_policy_rejected() {
        let (left, mut right, map) = pair_transcripts();
        right.steps[0].policy_digest = Digest32([0x99; 32]);
        let err = verify_twin_public_projection(&left, &right, &map, true)
            .expect_err("changed policy must fail");
        assert_eq!(err.step_index, 0);
        assert_eq!(err.field, "policy_digest");
    }

    #[test]
    fn changed_principal_rejected() {
        let (left, mut right, map) = pair_transcripts();
        right.steps[1].principal_uid = 2002;
        let err = verify_twin_public_projection(&left, &right, &map, true)
            .expect_err("changed principal must fail");
        assert_eq!(err.step_index, 1);
        assert_eq!(err.field, "principal_uid");
    }

    #[test]
    fn pre_release_revealed_score_rejected() {
        let (left, mut right, map) = pair_transcripts();
        right.steps[1].revealed_score_cents = Some(185_000);
        let err = verify_twin_public_projection(&left, &right, &map, true)
            .expect_err("score leaked before release must fail");
        assert_eq!(err.step_index, 1);
        assert_eq!(err.field, "revealed_score_cents_before_release");
    }

    #[test]
    fn post_release_unexplained_difference_rejected() {
        let (left, right, map) = pair_transcripts();
        let err = verify_twin_public_projection(&left, &right, &map, false)
            .expect_err("unexplained post-release divergence must fail");
        assert_eq!(err.field, "revealed_score_delta_unexpected_nonzero");
    }
}

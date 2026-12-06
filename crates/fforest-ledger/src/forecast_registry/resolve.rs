//! §10.3 ADR-FCST-03 `Resolution` (`FMT-RESOLVE-1`) S1 commit path from mirrored
//! first-publication snapshots (BD-281; P5B `FFOREST-REF-256`, `258`, `270`; `227` retired;
//! B3D-WP-08-43/-44/-45, B3D-WP-13-08).
//!
//! Resolution inputs come solely from mirrored ingest snapshots: [`resolve`] takes no
//! outcome-value parameter, making the §10.9 rule structural at compile time:
//!
//! ```compile_fail
//! use fforest_ledger::forecast_registry::resolve::resolve;
//! use fforest_ledger::forecast_registry::FcstRegistry;
//! use fforest_ledger::ledger::ExpectedHead;
//! use fforest_verify::forecast::Question;
//! fn try_supply_outcome(reg: &mut FcstRegistry, q: &Question, expected: ExpectedHead) {
//!     let _ = resolve(reg, q, expected, 42.0);
//! }
//! ```

use super::snapshot_import::{ImportedSnapshot, first_publication, list_imported_snapshots};
use super::{FcstRegistry, decode_registration_body, map_store_err_to_refusal};
use crate::cas::CasStore;
use crate::ledger::store::CommitPoint;
use crate::ledger::{ExpectedHead, LedgerRecord, RecordKind, record_digest};
use fforest_claim::claim::state::AbsenceClass;
use fforest_claim::claim::codec::{DecodedClaim, decode_with_table, encode_v2 as encode_claim_v2};
use fforest_claim::claim::provenance::ProvenanceNode;
use fforest_claim::claim::representation::{CodeClass, CodeClassTable, Representation};
use fforest_claim::claim::support::{Additivity, ExtBy};
use fforest_claim::claim::{Claim, ClaimDraft, EpistemicStatus, TransformCap};
use fforest_claim::measurand::MeasurandFamily;
use fforest_core::authz::Label;
use fforest_core::canonical::{self, Canonical, Error as CanonicalError, Value, obj, require_fields};
use fforest_core::data_contract::{OutcomeProductRecord, RowState, admits_measured_outcome};
use fforest_core::ids::{
    CELL_CLAIM, CELL_FCST, CodeClassId, CodeId, Digest32, Principal, QuestionId, RoleId,
    SeriesId, SnapshotId, SubjectRef, TypedId, VerbId,
};
use fforest_core::kernelctl::DeterminismClass;
use fforest_core::refusal::{
    REF_211, REF_218, REF_256, REF_270, Refusal, StaleRef,
};
use fforest_core::time::{RecordRef, TemporalStamp, TimeInterval};
use fforest_core::units::{DistSpec, EvidenceClass, ExactQty, MeasUnit, QtySpec, ValidityBox};
use fforest_verify::forecast::{
    ForecastRecord, Question, Resolution, ResolutionKind, decode_resolution,
    encode_resolution, order_release, question_id, resolution_id, scoring_choice,
    unpinned_snapshot_refusal, void_for_status,
};
use fforest_verify::scores::{AuctionStatus, ScoringRule};
use std::collections::{BTreeMap, BTreeSet};
use std::io;

/// Canonical code-class vocabulary for auction status outcome claims (`Void` withdrawal or `AwardPriced`).
pub const AUCTION_STATUS_CLASS: &str = "auction-status";

pub fn auction_status_table() -> CodeClassTable {
    let mut codes = BTreeSet::new();
    for code in ["AwardPriced", "AwardUnpriced", "NoAward", "Withdrawn"] {
        codes.insert(CodeId(code.into()));
    }
    CodeClassTable::new(vec![(CodeClassId(AUCTION_STATUS_CLASS.into()), codes)])
        .expect("static auction status vocabulary")
}

fn auction_status_str(st: AuctionStatus) -> &'static str {
    match st {
        AuctionStatus::AwardPriced => "AwardPriced",
        AuctionStatus::AwardUnpriced => "AwardUnpriced",
        AuctionStatus::NoAward => "NoAward",
        AuctionStatus::Withdrawn => "Withdrawn",
    }
}

/// One series row inside a mirrored `FMT-SNAP-1` snapshot's publisher payload blob (P-8 JSON).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SnapshotOutcomeRow {
    pub series: SeriesId,
    pub valid: TimeInterval,
    pub product: OutcomeProductRecord,
    pub row_state: RowState,
    pub value: Option<ExactQty>,
    pub auction_status: Option<AuctionStatus>,
    pub auction_price: Option<ExactQty>,
    /// Origin principal recorded by the mirror adapter (`Principal::Agent` always refuses `256`).
    pub origin: Principal,
}

impl Canonical for SnapshotOutcomeRow {
    fn to_value(&self) -> Value {
        obj([
            ("auction_price", self.auction_price.to_value()),
            ("auction_status", self.auction_status.to_value()),
            ("origin", self.origin.to_value()),
            ("product", self.product.to_value()),
            ("row_state", self.row_state.to_value()),
            ("series", self.series.to_value()),
            ("valid", self.valid.to_value()),
            ("value", self.value.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        require_fields(
            value,
            &[
                "auction_price",
                "auction_status",
                "origin",
                "product",
                "row_state",
                "series",
                "valid",
                "value",
            ],
        )?;
        Ok(Self {
            series: SeriesId::from_value(value.get("series").expect("checked"))?,
            valid: TimeInterval::from_value(value.get("valid").expect("checked"))?,
            product: OutcomeProductRecord::from_value(value.get("product").expect("checked"))?,
            row_state: RowState::from_value(value.get("row_state").expect("checked"))?,
            value: Option::<ExactQty>::from_value(value.get("value").expect("checked"))?,
            auction_status: Option::<AuctionStatus>::from_value(
                value.get("auction_status").expect("checked"),
            )?,
            auction_price: Option::<ExactQty>::from_value(
                value.get("auction_price").expect("checked"),
            )?,
            origin: Principal::from_value(value.get("origin").expect("checked"))?,
        })
    }
}

/// Structured P-8 publisher payload carried in a mirrored snapshot's `publisher_blob`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SnapshotPayload {
    pub rows: Vec<SnapshotOutcomeRow>,
}

impl SnapshotPayload {
    pub fn p8_bytes(&self) -> Result<Vec<u8>, Refusal> {
        canonical::encode(&self.to_value())
            .map_err(|_| Refusal::at(REF_218, "resolve.payload.encode").expect("218"))
    }

    pub fn from_p8(bytes: &[u8]) -> Result<Self, Refusal> {
        let val = canonical::decode(bytes)
            .map_err(|_| Refusal::at(REF_218, "resolve.payload.decode").expect("218"))?;
        Self::from_value(&val)
            .map_err(|_| Refusal::at(REF_218, "resolve.payload.schema").expect("218"))
    }
}

impl Canonical for SnapshotPayload {
    fn to_value(&self) -> Value {
        obj([(
            "rows",
            Value::Array(self.rows.iter().map(|r| r.to_value()).collect()),
        )])
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        require_fields(value, &["rows"])?;
        let arr = value
            .get("rows")
            .and_then(Value::as_array)
            .ok_or_else(|| CanonicalError::new(0, "SnapshotPayload.rows must be an array"))?;
        let mut rows = Vec::with_capacity(arr.len());
        for item in arr {
            rows.push(SnapshotOutcomeRow::from_value(item)?);
        }
        Ok(Self { rows })
    }
}

/// Successful resolution summary returned by [`resolve`] (BD-281).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ResolveReport {
    pub scored: Resolution,
    pub restated: Vec<Resolution>,
    pub record: Digest32,
}

/// Resolve `question` strictly from mirrored `SnapshotImport` records in `CELL-FCST` under the
/// registered forecast's frozen `OutcomeVintageRule` (BD-281).
///
/// - Takes NO outcome-value parameter (§10.9).
/// - Unpinned / absent snapshot -> `FFOREST-REF-258` (exit 6) with mirror-role `requires_input`.
/// - Non-observation `EvidenceMethod` or `Principal::Agent` / non-mirrored provenance -> `256` (exit 3).
/// - Commits outcome `ClaimCommit` (and `AwardPriced` `conditional` claim) to `CELL-CLAIM`
///   through `TransformCap::leaf` before appending `RecordKind::Resolution` to `CELL-FCST`.
/// - Later restatements after the scored snapshot commit their `Restated(k)` record without
///   altering the scored resolution and return `FFOREST-REF-270` (exit 6) carrying
///   `stale_refs: [scored -> restated]` and mirror-role `requires_input`.
/// - Idempotent by `(question, snapshot, kind)`; stale `expected` refuses `238` (exit 6).
pub fn resolve(
    reg: &mut FcstRegistry,
    question: &Question,
    expected: ExpectedHead,
) -> Result<ResolveReport, Refusal> {
    resolve_observed(reg, question, expected, |_| Ok(()))
}

/// Same as [`resolve`], exposing `observe_fcst` on the `CELL-FCST` append for atomic
/// `CELL-CLAIM` + `CELL-FCST` failure testing (`outcome_claim_committed_before_resolution`).
pub fn resolve_observed(
    reg: &mut FcstRegistry,
    question: &Question,
    expected: ExpectedHead,
    observe_fcst: impl FnMut(CommitPoint) -> io::Result<()>,
) -> Result<ResolveReport, Refusal> {
    let qid = question_id(question);
    let fcst_journal = reg.open_fcst_journal()?;
    let fcst_head = fcst_journal
        .head()
        .map_err(map_store_err_to_refusal)?
        .ok_or_else(|| Refusal::at(REF_218, "resolve.fcst.no_genesis").expect("218"))?;

    // Check existing committed resolutions first for idempotency / restatement detection.
    let existing_resolutions = load_question_resolutions(reg, qid)?;

    // 1. Find the governing forecast record for `qid` (uses its frozen `vintage` and `resolver`).
    let forecast = find_governing_forecast(reg, qid)?
        .ok_or_else(|| unpinned_snapshot_refusal("resolve.no_forecast_for_question"))?;

    // 2. B3D-WP-13-08: select resolvers.toml row by ForecastRecord.resolver (stream_id)
    //    and require question.source == row.source_key.
    let Some(resolver_spec) = reg.resolver_by_stream(forecast.resolver.as_str()) else {
        return Err(unpinned_snapshot_refusal("resolve.unregistered_resolver"));
    };
    if question.source.as_str() != resolver_spec.source_key {
        return Err(unpinned_snapshot_refusal("resolve.source_key_mismatch"));
    }

    // 3. Find BD-278's `first_publication(question)` in CELL-FCST.
    let Some(first_imp) = first_publication(reg, question)? else {
        return Err(unpinned_snapshot_refusal("resolve.missing_first_publication"));
    };
    let all_imports = list_imported_snapshots(reg)?;
    let same_release: Vec<ImportedSnapshot> = all_imports
        .into_iter()
        .filter(|s| {
            s.snapshot.source() == first_imp.snapshot.source()
                && s.snapshot.release() == first_imp.snapshot.release()
        })
        .collect();
    let by_id: BTreeMap<SnapshotId, ImportedSnapshot> = same_release
        .iter()
        .cloned()
        .map(|s| (s.id, s))
        .collect();

    let views: Vec<_> = same_release.iter().map(ImportedSnapshot::to_view).collect();
    let ordered = order_release(&first_imp.to_view(), &views);
    let (scored_snap_id, scored_kind) = scoring_choice(forecast.vintage, &ordered)?;

    // Determine whether scored resolution is already committed and whether any new restatement
    // after the scored snapshot arrived.
    let scored_existing = existing_resolutions
        .iter()
        .find(|(r, _)| r.snapshot == scored_snap_id && r.kind == scored_kind)
        .cloned();

    // Any distinct snapshot in `ordered` whose kind is `Restated(k)` and whose SnapshotId differs
    // from `scored_snap_id` (and was not already committed) triggers commit + 270!
    let mut pending_restatements: Vec<(SnapshotId, ResolutionKind)> = Vec::new();
    for (sv, kind) in &ordered {
        if sv.id == scored_snap_id {
            continue;
        }
        if matches!(kind, ResolutionKind::Restated(_))
            && !existing_resolutions
                .iter()
                .any(|(r, _)| r.snapshot == sv.id && r.kind == *kind)
        {
            // Only flag revisions that came AFTER the scored snapshot (or conflict with bound rule).
            if sv.published.lo >= by_id[&scored_snap_id].snapshot.published().lo {
                pending_restatements.push((sv.id, *kind));
            }
        }
    }

    // Idempotent re-run when scored resolution is already committed and there are no new restatements.
    if let Some((scored_res, scored_rec_digest)) = scored_existing.clone()
        && pending_restatements.is_empty()
    {
        let restated: Vec<Resolution> = existing_resolutions
            .iter()
            .filter(|(r, _)| matches!(r.kind, ResolutionKind::Restated(_)))
            .map(|(r, _)| r.clone())
            .collect();
        return Ok(ResolveReport {
            scored: scored_res,
            restated,
            record: scored_rec_digest,
        });
    }

    // Fence check BEFORE mutating CELL-CLAIM so a stale ExpectedHead leaves BOTH cells untouched (238)!
    if fcst_head.expected() != expected {
        return Err(
            Refusal::at(fforest_core::refusal::REF_238, "resolve.expected_head")
                .expect("owned refusal 238"),
        );
    }

    // Prepare claims + Resolution records to commit.
    let mut claim_commits: Vec<Claim> = Vec::new();
    let mut resolutions_to_append: Vec<Resolution> = Vec::new();

    if scored_existing.is_none() {
        let imp = by_id
            .get(&scored_snap_id)
            .ok_or_else(|| unpinned_snapshot_refusal("resolve.scored_snapshot_missing"))?;
        let (res, claims) = build_resolution_and_claims(
            reg,
            question,
            &forecast,
            &first_imp,
            imp,
            scored_kind,
        )?;
        claim_commits.extend(claims);
        resolutions_to_append.push(res);
    }

    let mut conflict_refusal: Option<Refusal> = None;
    for &(restated_snap_id, restated_kind) in &pending_restatements {
        let imp = by_id
            .get(&restated_snap_id)
            .ok_or_else(|| unpinned_snapshot_refusal("resolve.restated_snapshot_missing"))?;
        let (res, claims) = build_resolution_and_claims(
            reg,
            question,
            &forecast,
            &first_imp,
            imp,
            restated_kind,
        )?;
        claim_commits.extend(claims);
        resolutions_to_append.push(res);

        // Build FFOREST-REF-270 carrying stale_refs [scored -> restated] and mirror-role requires_input.
        if conflict_refusal.is_none() {
            let stale = StaleRef {
                id: TypedId(format!("SNAP-{}", scored_snap_id.0.to_hex())),
                expected: scored_snap_id.0,
                current: restated_snap_id.0,
            };
            conflict_refusal = Some(
                Refusal::builder_at(REF_270, "forecast.270/revision")
                    .expect("owned refusal 270")
                    .stale(stale)
                    .expect("distinct stale digests")
                    .role_required(
                        RoleId("fforest-mirror".into()),
                        VerbId("data resolver snapshot".into()),
                    )
                    .expect("valid mirror role requirement")
                    .build()
                    .expect("valid 270 refusal"),
            );
        }
    }

    // Commit outcome claims to CELL-CLAIM BEFORE appending Resolution records to CELL-FCST
    // (append-only, crash-idempotent: if a prior resolve committed CELL-CLAIM and crashed
    // before CELL-FCST committed, reuse the already-committed ClaimCommit record).
    let claim_record_digests =
        stage_and_commit_claims(reg, &claim_commits, &mut resolutions_to_append)?;

    let last_fcst_digest = append_resolutions_to_fcst(
        reg,
        expected,
        &resolutions_to_append,
        &claim_record_digests,
        observe_fcst,
    )?;

    if let Some(ref_270) = conflict_refusal {
        return Err(ref_270);
    }

    let scored_res = scored_existing
        .map(|(r, _)| r)
        .unwrap_or_else(|| resolutions_to_append[0].clone());
    let restated: Vec<Resolution> = existing_resolutions
        .into_iter()
        .map(|(r, _)| r)
        .chain(resolutions_to_append.into_iter().skip(1))
        .filter(|r| matches!(r.kind, ResolutionKind::Restated(_)))
        .collect();

    Ok(ResolveReport {
        scored: scored_res,
        restated,
        record: last_fcst_digest,
    })
}

/// Validate a supplied outcome claim's origin and provenance against a mirrored snapshot
/// (returns `FFOREST-REF-256` on `Principal::Agent` or missing snapshot provenance, BD-281/BD-287).
pub fn verify_outcome_claim_origin(
    claim: &Claim,
    snapshot_id: SnapshotId,
) -> Result<(), Refusal> {
    if matches!(claim.origin, Principal::Agent { .. }) {
        return Err(Refusal::at(REF_256, "resolve.agent_origin").expect("owned refusal 256"));
    }
    if claim.provenance.transform() != snapshot_id.0 {
        return Err(
            Refusal::at(REF_256, "resolve.unmirrored_provenance").expect("owned refusal 256"),
        );
    }
    Ok(())
}

fn build_resolution_and_claims(
    reg: &FcstRegistry,
    question: &Question,
    forecast: &ForecastRecord,
    first_imp: &ImportedSnapshot,
    selected_imp: &ImportedSnapshot,
    nominal_kind: ResolutionKind,
) -> Result<(Resolution, Vec<Claim>), Refusal> {
    let cas = CasStore::open(reg.base())
        .map_err(|_| Refusal::at(REF_218, "resolve.cas_open").expect("218"))?;
    let blob = cas
        .get(selected_imp.blob_root, 64 * 1024 * 1024)
        .map_err(|_| unpinned_snapshot_refusal("resolve.missing_snapshot_blob"))?;
    let payload = SnapshotPayload::from_p8(&blob)?;
    let Some(row) = payload
        .rows
        .iter()
        .find(|r| r.series == question.series && r.valid == question.target)
    else {
        return Err(unpinned_snapshot_refusal("resolve.missing_series_row"));
    };

    // Step 6: G-DATA-OBS check (256) on origin, source_key, and OutcomeProductRecord.
    if matches!(row.origin, Principal::Agent { .. }) {
        return Err(Refusal::at(REF_256, "resolve.agent_supplied_outcome").expect("256"));
    }
    if row.product.source_key != question.source.as_str() {
        return Err(Refusal::at(REF_256, "resolve.source_key_mismatch").expect("256"));
    }
    admits_measured_outcome(&row.product)?;

    let qid = question_id(question);
    let next_claim_seq = reg
        .open_claim_journal()?
        .head()
        .map_err(map_store_err_to_refusal)?
        .map_or(1, |h| h.seq() + 1);

    // Step 9: TemporalStamp.available ALWAYS stays First's `published` bounds (never expected_lag_days!).
    let make_stamp = |seq: u64| TemporalStamp {
        valid: question.target_window(),
        collected: None,
        available: first_imp.snapshot.published(),
        recorded: RecordRef {
            cell: CELL_CLAIM,
            seq,
            at: reg.ledger_clock(),
        },
        vintage: Some(selected_imp.snapshot.vintage().clone()),
    };

    let provenance = ProvenanceNode::from_edges(vec![], selected_imp.id.0, vec![], vec![])
        .map_err(|_| Refusal::at(REF_218, "resolve.provenance").expect("218"))?;
    let (prov_node, prov_spill) = provenance.into_parts();

    // Step 8: Void handling (`RowState::NotObservable` or out-of-set `Withdrawn`, NEVER numeric 0!).
    if row.row_state == RowState::NotObservable {
        let refusal_repr = Representation::Refused(
            Refusal::at(REF_211, "resolve.not_observable").expect("owned refusal 211"),
        );
        let claim = Claim::new(
            ClaimDraft {
                world: forecast.world.clone(),
                subject: SubjectRef(qid.0),
                measurand: forecast.estimand.clone(),
                family: MeasurandFamily::World,
                qty: QtySpec {
                    unit: MeasUnit(21),
                    bases: forecast.estimand.bases.clone(),
                    scale: None,
                },
                support: forecast.support.clone(),
                additivity: Additivity::Extensive { by: ExtBy::Count },
                repr: refusal_repr,
                epistemic: EpistemicStatus::KnownUnknown,
                absence: Some(AbsenceClass::A0),
                uu: None,
                validity: ValidityBox::new(vec![]).expect("empty validity box"),
                provenance: prov_node,
                provenance_spill: prov_spill,
                confidentiality: Label::public(),
                origin: selected_imp.snapshot.mirror().clone(),
                forecast: None,
                time: make_stamp(next_claim_seq),
                determinism: DeterminismClass::Exact,
                supersedes: None,
            },
            &[],
            TransformCap::leaf(selected_imp.id.0, EvidenceClass::Measured, false),
        )?;
        let res = Resolution {
            question: qid,
            snapshot: selected_imp.id,
            outcome: claim.id,
            conditional: None,
            kind: ResolutionKind::Void,
        };
        return Ok((res, vec![claim]));
    }

    if let ScoringRule::AuctionOutcome { statuses, .. } = &forecast.scoring {
        let status = row
            .auction_status
            .ok_or_else(|| unpinned_snapshot_refusal("resolve.missing_auction_status"))?;
        let table = auction_status_table();
        let code_class = CodeClass::new(
            CodeClassId(AUCTION_STATUS_CLASS.into()),
            CodeId(auction_status_str(status).into()),
            &table,
        )
        .map_err(|_| Refusal::at(REF_218, "resolve.auction_status_class").expect("218"))?;

        let status_claim = Claim::new(
            ClaimDraft {
                world: forecast.world.clone(),
                subject: SubjectRef(qid.0),
                measurand: forecast.estimand.clone(),
                family: MeasurandFamily::World,
                qty: QtySpec {
                    unit: MeasUnit(21),
                    bases: forecast.estimand.bases.clone(),
                    scale: None,
                },
                support: forecast.support.clone(),
                additivity: Additivity::Extensive { by: ExtBy::Count },
                repr: Representation::Category(code_class),
                epistemic: EpistemicStatus::KnownKnown,
                absence: None,
                uu: None,
                validity: ValidityBox::new(vec![]).expect("empty validity box"),
                provenance: prov_node.clone(),
                provenance_spill: prov_spill.clone(),
                confidentiality: Label::public(),
                origin: selected_imp.snapshot.mirror().clone(),
                forecast: None,
                time: make_stamp(next_claim_seq),
                determinism: DeterminismClass::Exact,
                supersedes: None,
            },
            &[],
            TransformCap::leaf(selected_imp.id.0, EvidenceClass::Measured, false),
        )?;

        if void_for_status(status, statuses) {
            let res = Resolution {
                question: qid,
                snapshot: selected_imp.id,
                outcome: status_claim.id,
                conditional: None,
                kind: ResolutionKind::Void,
            };
            return Ok((res, vec![status_claim]));
        }

        let mut claims = vec![status_claim.clone()];
        let conditional = if status == AuctionStatus::AwardPriced {
            let price_qty = row
                .auction_price
                .ok_or_else(|| unpinned_snapshot_refusal("resolve.missing_award_price"))?;
            let price_claim = Claim::new(
                ClaimDraft {
                    world: forecast.world.clone(),
                    subject: SubjectRef(qid.0),
                    measurand: forecast.estimand.clone(),
                    family: MeasurandFamily::World,
                    qty: QtySpec {
                        unit: price_qty.unit,
                        bases: forecast.estimand.bases.clone(),
                        scale: Some(price_qty.scale),
                    },
                    support: forecast.support.clone(),
                    additivity: Additivity::Extensive { by: ExtBy::Money },
                    repr: Representation::Closed(DistSpec::Dirac {
                        at: price_qty,
                        basis: selected_imp.blob_root,
                    }),
                    epistemic: EpistemicStatus::KnownKnown,
                    absence: None,
                    uu: None,
                    validity: ValidityBox::new(vec![]).expect("empty validity box"),
                    provenance: prov_node,
                    provenance_spill: prov_spill,
                    confidentiality: Label::public(),
                    origin: selected_imp.snapshot.mirror().clone(),
                    forecast: None,
                    time: make_stamp(next_claim_seq + 1),
                    determinism: DeterminismClass::Exact,
                    supersedes: None,
                },
                &[],
                TransformCap::leaf(selected_imp.id.0, EvidenceClass::Measured, false),
            )?;
            let cid = price_claim.id;
            claims.push(price_claim);
            Some(cid)
        } else {
            None
        };

        let res = Resolution {
            question: qid,
            snapshot: selected_imp.id,
            outcome: status_claim.id,
            conditional,
            kind: nominal_kind,
        };
        return Ok((res, claims));
    }

    // Standard scalar/binary measured outcome claim.
    let qty = row
        .value
        .ok_or_else(|| unpinned_snapshot_refusal("resolve.missing_outcome_value"))?;
    let outcome_claim = Claim::new(
        ClaimDraft {
            world: forecast.world.clone(),
            subject: SubjectRef(qid.0),
            measurand: forecast.estimand.clone(),
            family: MeasurandFamily::World,
            qty: QtySpec {
                unit: qty.unit,
                bases: forecast.estimand.bases.clone(),
                scale: Some(qty.scale),
            },
            support: forecast.support.clone(),
            additivity: Additivity::Extensive { by: ExtBy::Count },
            repr: Representation::Closed(DistSpec::Dirac {
                at: qty,
                basis: selected_imp.blob_root,
            }),
            epistemic: EpistemicStatus::KnownKnown,
            absence: None,
            uu: None,
            validity: ValidityBox::new(vec![]).expect("empty validity box"),
            provenance: prov_node,
            provenance_spill: prov_spill,
            confidentiality: Label::public(),
            origin: selected_imp.snapshot.mirror().clone(),
            forecast: None,
            time: make_stamp(next_claim_seq),
            determinism: DeterminismClass::Exact,
            supersedes: None,
        },
        &[],
        TransformCap::leaf(selected_imp.id.0, EvidenceClass::Measured, false),
    )?;

    let res = Resolution {
        question: qid,
        snapshot: selected_imp.id,
        outcome: outcome_claim.id,
        conditional: None,
        kind: nominal_kind,
    };
    Ok((res, vec![outcome_claim]))
}

fn stage_and_commit_claims(
    reg: &mut FcstRegistry,
    claims: &[Claim],
    resolutions: &mut [Resolution],
) -> Result<Vec<Digest32>, Refusal> {
    if claims.is_empty() {
        return Ok(Vec::new());
    }

    let mut claim_journal = reg.open_claim_journal()?;
    let head = match claim_journal.head().map_err(map_store_err_to_refusal)? {
        Some(h) => h,
        None => claim_journal.genesis().map_err(map_store_err_to_refusal)?,
    };
    let existing_recs = claim_journal.records().map_err(map_store_err_to_refusal)?;
    let anchor = claim_journal.anchor().map_err(map_store_err_to_refusal)?;
    let mut cas = CasStore::open(reg.base())
        .map_err(|_| Refusal::at(REF_218, "resolve.claim.cas_open").expect("218"))?;
    let table = auction_status_table();

    let mut existing_claims: Vec<(Claim, Digest32)> = Vec::new();
    for rec in &existing_recs {
        if rec.kind != RecordKind::ClaimCommit {
            continue;
        }
        let Ok(raw) = cas.get(rec.body, 16 * 1024 * 1024) else {
            continue;
        };
        if let Ok(DecodedClaim::V2(c)) = decode_with_table(&raw, &table)
            && let Ok(dig) = record_digest(rec)
        {
            existing_claims.push((c, dig));
        }
    }

    let mut records = Vec::new();
    let mut digests = Vec::with_capacity(claims.len());
    let mut prev = head.digest();
    let mut seq = head.seq();
    for claim in claims {
        if let Some((existing, existing_dig)) = existing_claims.iter().find(|(c, _)| {
            c.subject == claim.subject
                && c.provenance.transform() == claim.provenance.transform()
                && c.measurand == claim.measurand
                && c.repr == claim.repr
                && c.time.available == claim.time.available
                && c.time.vintage == claim.time.vintage
        }) {
            let old_id = claim.id;
            let reused_id = existing.id;
            if old_id != reused_id {
                for res in resolutions.iter_mut() {
                    if res.outcome == old_id {
                        res.outcome = reused_id;
                    }
                    if res.conditional == Some(old_id) {
                        res.conditional = Some(reused_id);
                    }
                }
            }
            digests.push(*existing_dig);
            continue;
        }

        let bytes = encode_claim_v2(claim)?;
        let obj = cas
            .put_bytes(&bytes)
            .map_err(|_| Refusal::at(REF_218, "resolve.claim.cas_put").expect("218"))?;
        seq += 1;
        let rec = LedgerRecord {
            cell: CELL_CLAIM,
            epoch: head.epoch(),
            seq,
            prev,
            body: obj.root,
            cites: Vec::new(),
            kind: RecordKind::ClaimCommit,
            author: Some(claim.origin.clone()),
            recorded: reg.ledger_clock(),
        };
        let dig = record_digest(&rec)
            .map_err(|_| Refusal::at(REF_218, "resolve.claim.rec_digest").expect("218"))?;
        prev = dig;
        digests.push(dig);
        records.push(rec);
    }

    if !records.is_empty() {
        claim_journal
            .append(head.expected(), &anchor, &records, |_| Ok(()))
            .map_err(map_store_err_to_refusal)?;
    }
    Ok(digests)
}

fn append_resolutions_to_fcst(
    reg: &mut FcstRegistry,
    expected: ExpectedHead,
    resolutions: &[Resolution],
    claim_record_digests: &[Digest32],
    observe_fcst: impl FnMut(CommitPoint) -> io::Result<()>,
) -> Result<Digest32, Refusal> {
    let mut fcst_journal = reg.open_fcst_journal()?;
    let anchor = fcst_journal.anchor().map_err(map_store_err_to_refusal)?;
    let mut cas = CasStore::open(reg.base())
        .map_err(|_| Refusal::at(REF_218, "resolve.fcst.cas_open").expect("218"))?;

    let mut records = Vec::with_capacity(resolutions.len());
    let mut prev = expected.digest;
    let mut cites = claim_record_digests.to_vec();
    cites.sort();
    cites.dedup();
    let mut last_dig = expected.digest;

    for (seq, res) in (expected.seq + 1..).zip(resolutions.iter()) {
        let bytes = encode_resolution(res)?;
        let obj = cas
            .put_bytes(&bytes)
            .map_err(|_| Refusal::at(REF_218, "resolve.fcst.cas_put").expect("218"))?;
        let rec = LedgerRecord {
            cell: CELL_FCST,
            epoch: expected.epoch,
            seq,
            prev,
            body: obj.root,
            cites: cites.clone(),
            kind: RecordKind::Resolution,
            author: None,
            recorded: reg.ledger_clock(),
        };
        let dig = record_digest(&rec)
            .map_err(|_| Refusal::at(REF_218, "resolve.fcst.rec_digest").expect("218"))?;
        prev = dig;
        last_dig = dig;
        records.push(rec);
    }

    fcst_journal
        .append_observed(expected, &anchor, &records, |_| Ok(()), observe_fcst)
        .map_err(map_store_err_to_refusal)?;
    Ok(last_dig)
}

fn find_governing_forecast(
    reg: &FcstRegistry,
    qid: QuestionId,
) -> Result<Option<ForecastRecord>, Refusal> {
    let journal = reg.open_fcst_journal()?;
    let records = journal.records().map_err(map_store_err_to_refusal)?;
    let cas = CasStore::open(reg.base())
        .map_err(|_| Refusal::at(REF_218, "resolve.find_fcst.cas").expect("218"))?;
    for rec in records {
        if rec.kind != RecordKind::Registration {
            continue;
        }
        let Ok(bytes) = cas.get(rec.body, 16 * 1024 * 1024) else {
            continue;
        };
        if let Ok((_, fcst, _)) = decode_registration_body(&bytes)
            && fcst.question == qid
        {
            return Ok(Some(fcst));
        }
    }
    Ok(None)
}

pub(crate) fn load_question_resolutions(
    reg: &FcstRegistry,
    qid: QuestionId,
) -> Result<Vec<(Resolution, Digest32)>, Refusal> {
    let journal = reg.open_fcst_journal()?;
    let records = journal.records().map_err(map_store_err_to_refusal)?;
    let cas = CasStore::open(reg.base())
        .map_err(|_| Refusal::at(REF_218, "resolve.load.cas").expect("218"))?;
    let mut out = Vec::new();
    for rec in records {
        if rec.kind != RecordKind::Resolution {
            continue;
        }
        let Ok(bytes) = cas.get(rec.body, 16 * 1024 * 1024) else {
            continue;
        };
        if let Ok(res) = decode_resolution(&bytes)
            && res.question == qid
        {
            let dig = record_digest(&rec)
                .map_err(|_| Refusal::at(REF_218, "resolve.load.digest").expect("218"))?;
            let _ = resolution_id(&res);
            out.push((res, dig));
        }
    }
    Ok(out)
}

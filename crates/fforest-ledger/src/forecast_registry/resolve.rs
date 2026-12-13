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

use super::snapshot_import::{
    ImportedSnapshot, MIRROR_ROLE, first_publication_in, list_imported_snapshots,
};
use super::{FcstRegistry, RegistryRecordRef, decode_registration_body, map_store_err_to_refusal};
use crate::cas::CasStore;
use crate::ledger::store::CommitPoint;
use crate::ledger::{CommittedHead, ExpectedHead, LedgerRecord, RecordKind, record_digest};
use fforest_claim::claim::codec::encode_v2 as encode_claim_v2;
use fforest_claim::claim::provenance::ProvenanceNode;
use fforest_claim::claim::representation::{CodeClass, CodeClassTable, Representation};
use fforest_claim::claim::state::AbsenceClass;
use fforest_claim::claim::support::{Additivity, ExtBy};
use fforest_claim::claim::{Claim, ClaimDraft, EpistemicStatus, TransformCap};
use fforest_claim::measurand::MeasurandFamily;
use fforest_core::authz::Label;
use fforest_core::canonical::{
    self, Canonical, Error as CanonicalError, Value, obj, require_fields,
};
use fforest_core::data_contract::{OutcomeProductRecord, RowState, admits_measured_outcome};
use fforest_core::ids::{
    CELL_CLAIM, CELL_FCST, ClaimId, CodeClassId, CodeId, Digest32, Principal, QuestionId, RoleId,
    SeriesId, SnapshotId, SubjectRef, TypedId, VerbId,
};
use fforest_core::kernelctl::DeterminismClass;
use fforest_core::refusal::{REF_211, REF_218, REF_256, REF_270, Refusal, StaleRef};
use fforest_core::time::{RecordRef, TemporalStamp, TimeInterval};
use fforest_core::units::{DistSpec, EvidenceClass, ExactQty, MeasUnit, QtySpec, ValidityBox};
use fforest_verify::forecast::{
    ForecastRecord, Question, Resolution, ResolutionKind, decode_resolution, encode_resolution,
    order_release, question_id, scoring_choice, unpinned_snapshot_refusal, void_for_status,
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
    /// The row must also come from a mirror, even when the envelope is valid.
    pub origin: Principal,
}

fn require_mirror(origin: &Principal) -> Result<(), Refusal> {
    match origin {
        Principal::Human { role, .. } if role.as_str() == MIRROR_ROLE => Ok(()),
        _ => Err(Refusal::at(REF_256, "resolve.non_mirror_origin").expect("256")),
    }
}

impl SnapshotOutcomeRow {
    /// INV-DATA-4 applies both to historical baseline inputs and to outcomes.
    /// A matching series and date alone do not establish what was measured.
    pub(super) fn require_observation(
        &self,
        source: &str,
        forecast: &ForecastRecord,
    ) -> Result<(), Refusal> {
        require_mirror(&self.origin)?;
        if self.product.source_key != source {
            return Err(Refusal::at(REF_256, "resolve.source_key_mismatch").expect("256"));
        }
        if self.product.measurand != forecast.estimand {
            return Err(Refusal::at(REF_256, "resolve.measurand_mismatch").expect("256"));
        }
        admits_measured_outcome(&self.product)
    }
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
    /// In journal order, including later issues that settled as Void.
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
/// - Idempotent by (question, snapshot), including Void. A stale head refuses 238.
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
    let forecast = find_governing_forecast(reg, question_id(question))?
        .ok_or_else(|| unpinned_snapshot_refusal("resolve.no_forecast_for_question"))?;
    let plan = prepare_resolution(reg, question, &forecast, expected)?;
    plan.commit(reg, observe_fcst)
}

/// Shared by preview, confirmed resolution and direct callers. Preparing a
/// resolution reads both journals without provisioning either cell.
pub(super) struct ResolutionPlan {
    expected: ExpectedHead,
    pub(super) snapshot: SnapshotId,
    saved: Option<(Resolution, Digest32)>,
    restated: Vec<Resolution>,
    claims: ClaimBatch,
    pending: Vec<Resolution>,
    conflict: Option<Refusal>,
}

impl ResolutionPlan {
    pub(super) fn commit(
        self,
        reg: &mut FcstRegistry,
        observe_fcst: impl FnMut(CommitPoint) -> io::Result<()>,
    ) -> Result<ResolveReport, Refusal> {
        if self.pending.is_empty() {
            let (scored, record) = self.saved.ok_or_else(|| corrupt("resolve.missing_score"))?;
            return Ok(ResolveReport {
                scored,
                record,
                restated: self.restated,
            });
        }
        // Recheck before writing the first cell. The second append also
        // fences its head, so an interruption can only leave reusable claims.
        if reg.expected_head()? != self.expected {
            return Err(changed_head());
        }
        let claim_digests = self.claims.commit(reg)?;
        let record = append_resolutions_to_fcst(
            reg,
            self.expected,
            &self.pending,
            &claim_digests,
            observe_fcst,
        )?;
        if let Some(conflict) = self.conflict {
            return Err(conflict);
        }
        // Every additional revision was committed with a 270 above.
        Ok(ResolveReport {
            scored: self.pending[0].clone(),
            restated: self.restated,
            record,
        })
    }
}

fn corrupt(location: &str) -> Refusal {
    Refusal::at(REF_218, location).expect("218")
}

fn changed_head() -> Refusal {
    Refusal::at(fforest_core::refusal::REF_238, "resolve.expected_head").expect("238")
}

pub(super) fn prepare_resolution(
    reg: &FcstRegistry,
    question: &Question,
    forecast: &ForecastRecord,
    expected: ExpectedHead,
) -> Result<ResolutionPlan, Refusal> {
    let qid = question_id(question);
    if forecast.question != qid || forecast.window != question.target_window() {
        return Err(corrupt("resolve.question_mismatch"));
    }
    super::inputs::already_retained(reg.base(), "questions", qid.0, &question.p8_bytes())?;
    let existing_resolutions = load_question_resolutions(reg, qid)?;

    // 2. B3D-WP-13-08: select resolvers.toml row by ForecastRecord.resolver (stream_id)
    //    and require question.source == row.source_key.
    let Some(resolver_spec) = reg.resolver_by_stream(forecast.resolver.as_str()) else {
        return Err(unpinned_snapshot_refusal("resolve.unregistered_resolver"));
    };
    if question.source.as_str() != resolver_spec.source_key {
        return Err(unpinned_snapshot_refusal("resolve.source_key_mismatch"));
    }

    // A transaction writes its score before any restatements. Reconstruct
    // that choice from the imports visible then, even for a Void or a
    // final-at-horizon score. Publication time is not import order.
    let imports = list_imported_snapshots(reg)?;
    let cut = existing_resolutions
        .first()
        .map_or(imports.len(), |(_, record)| {
            imports.partition_point(|s| s.record.seq < record.seq)
        });
    let (original, later) = imports.split_at(cut);
    let Some(first_imp) = first_publication_in(reg, question, original)? else {
        if !existing_resolutions.is_empty() {
            return Err(corrupt("resolve.missing_bound_publication"));
        }
        return Err(unpinned_snapshot_refusal(
            "resolve.missing_first_publication",
        ));
    };
    let same_release = |s: &&ImportedSnapshot| {
        s.snapshot.source() == first_imp.snapshot.source()
            && s.snapshot.release() == first_imp.snapshot.release()
    };
    let by_id: BTreeMap<_, _> = imports
        .iter()
        .filter(same_release)
        .map(|s| (s.id, s))
        .collect();
    let views: Vec<_> = original
        .iter()
        .filter(same_release)
        .map(ImportedSnapshot::to_view)
        .collect();
    let ordered = order_release(&first_imp.to_view(), &views);
    let (scored_snap_id, scored_kind) = scoring_choice(forecast.vintage, &ordered)?;

    let saved = existing_resolutions
        .first()
        .map(|(r, record)| (r.clone(), record.digest));
    let mut restated = Vec::new();
    let mut claims = ClaimBatch::load(reg)?;
    let mut pending = Vec::new();
    let mut conflict = None;

    // Validate the selected release on retries too. A cached result cannot
    // substitute for missing publisher bytes or a lost ClaimCommit.
    let scored = by_id.get(&scored_snap_id).ok_or_else(changed_head)?;
    let resolution = build_resolution(
        reg,
        question,
        forecast,
        first_imp,
        scored,
        scored_kind,
        &mut claims,
    )?;
    if let Some((ref previous, _)) = saved {
        if &resolution != previous || !claims.pending.is_empty() {
            return Err(corrupt("resolve.saved_claim_mismatch"));
        }
    } else {
        pending.push(resolution);
    }

    let revisions = if saved.is_none() {
        ordered
            .into_iter()
            .filter(|(sv, kind)| {
                sv.id != scored_snap_id
                    && matches!(kind, ResolutionKind::Restated(_))
                    && sv.published.lo >= scored.snapshot.published().lo
            })
            .map(|(sv, kind)| (sv.id, kind))
            .collect::<Vec<_>>()
    } else {
        // Never renumber earlier revisions. Equal publisher bytes in a
        // different envelope cannot create another claim. Count the full
        // original release, including vintages preceding a horizon score.
        let mut seen: BTreeSet<_> = ordered.iter().map(|(sv, _)| sv.sha256).collect();
        // A withdrawal or unavailable observation is Void even when it
        // arrived as a revision. Its position in the journal still matters.
        for (r, _) in existing_resolutions.iter().skip(1) {
            let imp = by_id
                .get(&r.snapshot)
                .ok_or_else(|| corrupt("resolve.missing_revision"))?;
            if r.kind == ResolutionKind::First {
                return Err(corrupt("resolve.multiple_scores"));
            }
            let checked =
                build_resolution(reg, question, forecast, first_imp, imp, r.kind, &mut claims)?;
            if &checked != r || !claims.pending.is_empty() {
                return Err(corrupt("resolve.revision_claim_mismatch"));
            }
            restated.push(checked);
            seen.insert(imp.snapshot.sha256());
        }
        let mut arrivals: Vec<_> = later.iter().filter(same_release).collect();
        arrivals.sort_by_key(|s| (s.snapshot.published().lo, s.id));
        let mut revisions = Vec::new();
        for s in arrivals {
            if seen.insert(s.snapshot.sha256()) {
                let k =
                    u32::try_from(seen.len() - 1).map_err(|_| corrupt("resolve.revision_count"))?;
                revisions.push((s.id, ResolutionKind::Restated(k)));
            }
        }
        revisions
    };
    for (id, kind) in revisions {
        pending.push(build_resolution(
            reg,
            question,
            forecast,
            first_imp,
            by_id.get(&id).ok_or_else(changed_head)?,
            kind,
            &mut claims,
        )?);
        if conflict.is_none() {
            let stale = StaleRef {
                id: TypedId(format!("SNAP-{}", scored_snap_id.0.to_hex())),
                expected: scored_snap_id.0,
                current: id.0,
            };
            conflict = Some(
                Refusal::builder_at(REF_270, "forecast.270/revision")
                    .expect("owned refusal 270")
                    .stale(stale)
                    .expect("distinct stale digests")
                    .role_required(
                        RoleId(MIRROR_ROLE.into()),
                        VerbId("data resolver snapshot".into()),
                    )
                    .expect("valid mirror role requirement")
                    .build()
                    .expect("valid 270 refusal"),
            );
        }
    }
    if reg.expected_head()? != expected {
        return Err(changed_head());
    }
    Ok(ResolutionPlan {
        expected,
        snapshot: scored_snap_id,
        saved,
        restated,
        claims,
        pending,
        conflict,
    })
}

/// Validate a supplied outcome claim's origin and provenance against a mirrored snapshot
/// (returns `FFOREST-REF-256` on a non-mirror origin or missing snapshot provenance, BD-281/BD-287).
pub fn verify_outcome_claim_origin(claim: &Claim, snapshot_id: SnapshotId) -> Result<(), Refusal> {
    require_mirror(&claim.origin)?;
    if claim.provenance.transform() != snapshot_id.0 {
        return Err(
            Refusal::at(REF_256, "resolve.unmirrored_provenance").expect("owned refusal 256")
        );
    }
    Ok(())
}

fn build_resolution(
    reg: &FcstRegistry,
    question: &Question,
    forecast: &ForecastRecord,
    first_imp: &ImportedSnapshot,
    selected_imp: &ImportedSnapshot,
    nominal_kind: ResolutionKind,
    claims: &mut ClaimBatch,
) -> Result<Resolution, Refusal> {
    let cas = CasStore::open(reg.base())
        .map_err(|_| Refusal::at(REF_218, "resolve.cas_open").expect("218"))?;
    let blob = selected_imp.publisher_bytes(&cas, 64 * 1024 * 1024)?;
    let payload = SnapshotPayload::from_p8(&blob)?;
    let mut matches = payload
        .rows
        .iter()
        .filter(|r| r.series == question.series && r.valid == question.target);
    let Some(row) = matches.next() else {
        return Err(unpinned_snapshot_refusal("resolve.missing_series_row"));
    };
    if matches.next().is_some() {
        return Err(corrupt("resolve.ambiguous_series_row"));
    }

    row.require_observation(question.source.as_str(), forecast)?;

    let qid = question_id(question);
    if row.row_state == RowState::Redacted {
        return Err(unpinned_snapshot_refusal("resolve.redacted_row"));
    }

    let (provenance, spill) = ProvenanceNode::from_edges(vec![], selected_imp.id.0, vec![], vec![])
        .map_err(|_| corrupt("resolve.provenance"))?
        .into_parts();
    // The selected vintage can change, but availability is always the
    // first publication. Each new claim gets its own CELL-CLAIM position.
    let mut add = |repr, qty: Option<ExactQty>, by| {
        let absent = row.row_state == RowState::NotObservable;
        claims.add(ClaimDraft {
            world: forecast.world.clone(),
            subject: SubjectRef(qid.0),
            measurand: forecast.estimand.clone(),
            family: MeasurandFamily::World,
            qty: QtySpec {
                unit: qty.map_or(MeasUnit(21), |v| v.unit),
                bases: forecast.estimand.bases.clone(),
                scale: qty.map(|v| v.scale),
            },
            support: forecast.support.clone(),
            additivity: Additivity::Extensive { by },
            repr,
            epistemic: if absent {
                EpistemicStatus::KnownUnknown
            } else {
                EpistemicStatus::KnownKnown
            },
            absence: absent.then_some(AbsenceClass::A0),
            uu: None,
            validity: ValidityBox::new(vec![]).expect("empty validity box"),
            provenance: provenance.clone(),
            provenance_spill: spill.clone(),
            confidentiality: Label::public(),
            origin: selected_imp.snapshot.mirror().clone(),
            forecast: None,
            time: TemporalStamp {
                valid: question.target_window(),
                collected: None,
                available: first_imp.snapshot.published(),
                recorded: RecordRef {
                    cell: CELL_CLAIM,
                    seq: claims.next_seq(),
                    at: reg.ledger_clock(),
                },
                vintage: Some(selected_imp.snapshot.vintage().clone()),
            },
            determinism: DeterminismClass::Exact,
            supersedes: None,
        })
    };
    let measured = |at| {
        Representation::Closed(DistSpec::Dirac {
            at,
            basis: selected_imp.blob_root,
        })
    };

    let (outcome, conditional, kind) = if row.row_state == RowState::NotObservable {
        let refused =
            Representation::Refused(Refusal::at(REF_211, "resolve.not_observable").expect("211"));
        (
            add(refused, None, ExtBy::Count)?,
            None,
            ResolutionKind::Void,
        )
    } else if let ScoringRule::AuctionOutcome { statuses, .. } = &forecast.scoring {
        let status = row
            .auction_status
            .ok_or_else(|| unpinned_snapshot_refusal("resolve.missing_auction_status"))?;
        let code = CodeClass::new(
            CodeClassId(AUCTION_STATUS_CLASS.into()),
            CodeId(auction_status_str(status).into()),
            &auction_status_table(),
        )
        .map_err(|_| corrupt("resolve.auction_status_class"))?;
        let status_id = add(Representation::Category(code), None, ExtBy::Count)?;
        let kind = if void_for_status(status, statuses) {
            ResolutionKind::Void
        } else {
            nominal_kind
        };
        let price = if status == AuctionStatus::AwardPriced {
            let qty = row
                .auction_price
                .ok_or_else(|| unpinned_snapshot_refusal("resolve.missing_award_price"))?;
            Some(add(measured(qty), Some(qty), ExtBy::Money)?)
        } else {
            None
        };
        (status_id, price, kind)
    } else {
        let qty = row
            .value
            .ok_or_else(|| unpinned_snapshot_refusal("resolve.missing_outcome_value"))?;
        (
            add(measured(qty), Some(qty), ExtBy::Count)?,
            None,
            nominal_kind,
        )
    };
    Ok(Resolution {
        question: qid,
        snapshot: selected_imp.id,
        outcome,
        conditional,
        kind,
    })
}

/// Claim ids include the recording stamp. Allocate a position only when
/// a new claim will actually be appended. An earlier interrupted attempt
/// may already have committed part or all of the requested evidence.
struct ClaimBatch {
    head: ExpectedHead,
    existing: Vec<LedgerRecord>,
    cas: CasStore,
    pending: Vec<Claim>,
    digests: BTreeMap<ClaimId, Digest32>,
}

impl ClaimBatch {
    fn load(reg: &FcstRegistry) -> Result<Self, Refusal> {
        let journal = reg.open_claim_journal()?;
        let head = journal
            .head()
            .map_err(map_store_err_to_refusal)?
            .unwrap_or_else(|| CommittedHead::genesis(CELL_CLAIM))
            .expected();
        let existing = if head.seq == 0 {
            Vec::new()
        } else {
            journal
                .records_through(head.seq, head.digest)
                .map_err(map_store_err_to_refusal)?
        };
        let cas = CasStore::open(reg.base()).map_err(|_| corrupt("resolve.claim.cas_open"))?;
        Ok(Self {
            head,
            existing,
            cas,
            pending: Vec::new(),
            digests: BTreeMap::new(),
        })
    }

    fn next_seq(&self) -> u64 {
        self.head.seq + self.pending.len() as u64 + 1
    }

    fn add(&mut self, draft: ClaimDraft) -> Result<ClaimId, Refusal> {
        let snapshot = draft.provenance.transform();
        let make = |draft| {
            Claim::new(
                draft,
                &[],
                TransformCap::leaf(snapshot, EvidenceClass::Measured, false),
            )
        };
        // Rebuild with the actual journal stamp. Only the exact body can
        // be reused, even if another claim has the same measured value.
        // No unrelated claim payloads or code tables need to be loaded.
        for record in &self.existing {
            if record.kind != RecordKind::ClaimCommit
                || record.author.as_ref() != Some(&draft.origin)
            {
                continue;
            }
            let mut prior = draft.clone();
            prior.time.recorded = RecordRef {
                cell: CELL_CLAIM,
                seq: record.seq,
                at: record.recorded,
            };
            let claim = make(prior)?;
            let bytes = encode_claim_v2(&claim)?;
            let root =
                fforest_core::cas::root(&bytes).map_err(|_| corrupt("resolve.claim.root"))?;
            if root == record.body {
                self.cas
                    .verify_tree(root, bytes.len() as u64)
                    .map_err(|_| corrupt("resolve.claim.body"))?;
                let digest = record_digest(record).map_err(|_| corrupt("resolve.claim.digest"))?;
                self.digests.insert(claim.id, digest);
                return Ok(claim.id);
            }
        }
        let claim = make(draft)?;
        let id = claim.id;
        self.pending.push(claim);
        Ok(id)
    }

    fn commit(mut self, reg: &FcstRegistry) -> Result<BTreeMap<ClaimId, Digest32>, Refusal> {
        if self.pending.is_empty() {
            return Ok(self.digests);
        }
        let mut journal = reg.open_claim_journal()?;
        let head = match journal.head().map_err(map_store_err_to_refusal)? {
            Some(h) => h,
            None => journal.genesis().map_err(map_store_err_to_refusal)?,
        };
        if head.expected() != self.head {
            return Err(changed_head());
        }
        let anchor = journal.anchor().map_err(map_store_err_to_refusal)?;
        let mut records = Vec::with_capacity(self.pending.len());
        let mut prev = head.digest();
        for claim in self.pending {
            let bytes = encode_claim_v2(&claim)?;
            let obj = self
                .cas
                .put_bytes(&bytes)
                .map_err(|_| corrupt("resolve.claim.cas_put"))?;
            let rec = LedgerRecord {
                cell: CELL_CLAIM,
                epoch: head.epoch(),
                seq: claim.time.recorded.seq,
                prev,
                body: obj.root,
                cites: Vec::new(),
                kind: RecordKind::ClaimCommit,
                author: Some(claim.origin),
                recorded: claim.time.recorded.at,
            };
            prev = record_digest(&rec).map_err(|_| corrupt("resolve.claim.rec_digest"))?;
            self.digests.insert(claim.id, prev);
            records.push(rec);
        }
        journal
            .append(self.head, &anchor, &records, |_| Ok(()))
            .map_err(map_store_err_to_refusal)?;
        Ok(self.digests)
    }
}

fn append_resolutions_to_fcst(
    reg: &mut FcstRegistry,
    expected: ExpectedHead,
    resolutions: &[Resolution],
    claim_record_digests: &BTreeMap<ClaimId, Digest32>,
    observe_fcst: impl FnMut(CommitPoint) -> io::Result<()>,
) -> Result<Digest32, Refusal> {
    let mut fcst_journal = reg.open_fcst_journal()?;
    let anchor = fcst_journal.anchor().map_err(map_store_err_to_refusal)?;
    let mut cas = CasStore::open(reg.base())
        .map_err(|_| Refusal::at(REF_218, "resolve.fcst.cas_open").expect("218"))?;

    let mut records = Vec::with_capacity(resolutions.len());
    let mut prev = expected.digest;
    let mut last_dig = expected.digest;

    for (seq, res) in (expected.seq + 1..).zip(resolutions.iter()) {
        let mut cites = std::iter::once(res.outcome)
            .chain(res.conditional)
            .map(|id| {
                claim_record_digests
                    .get(&id)
                    .copied()
                    .ok_or_else(|| corrupt("resolve.missing_claim"))
            })
            .collect::<Result<Vec<_>, _>>()?;
        cites.sort();
        cites.dedup();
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
            cites,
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

pub(super) fn find_governing_forecast(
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
        let bytes = cas
            .get(rec.body, 16 * 1024 * 1024)
            .map_err(|_| corrupt("resolve.find_fcst.body"))?;
        let (_, fcst, _) = decode_registration_body(&bytes)?;
        if fcst.question == qid {
            return Ok(Some(fcst));
        }
    }
    Ok(None)
}

/// A resolution whose body is unavailable could belong to any question.
/// Never turn loss of evidence into a newly due slot or a second append.
pub(super) fn load_resolutions(
    records: &[LedgerRecord],
    cas: &CasStore,
) -> Result<Vec<(Resolution, RegistryRecordRef)>, Refusal> {
    let mut out = Vec::new();
    for rec in records {
        if rec.kind == RecordKind::Resolution {
            let bytes = cas
                .get(rec.body, 16 * 1024 * 1024)
                .map_err(|_| corrupt("resolve.load.body"))?;
            let digest = record_digest(rec).map_err(|_| corrupt("resolve.load.digest"))?;
            out.push((
                decode_resolution(&bytes)?,
                RegistryRecordRef {
                    cell: rec.cell,
                    seq: rec.seq,
                    at: rec.recorded,
                    digest,
                },
            ));
        }
    }
    Ok(out)
}

pub(crate) fn load_question_resolutions(
    reg: &FcstRegistry,
    qid: QuestionId,
) -> Result<Vec<(Resolution, RegistryRecordRef)>, Refusal> {
    let records = reg
        .open_fcst_journal()?
        .records()
        .map_err(map_store_err_to_refusal)?;
    let cas = CasStore::open(reg.base()).map_err(|_| corrupt("resolve.load.cas"))?;
    let mut resolutions = load_resolutions(&records, &cas)?;
    resolutions.retain(|(res, _)| res.question == qid);
    Ok(resolutions)
}

//! §10.9 S1 `forecast_registry::verbs` — the four M0 canonical P-8 JSON leaf functions
//! (`register`, `due`, `resolve`, `ledger`) for `fforest forecast *` (BD-289;
//! B3D-WP-08-20/-32/-34/-37/-40/-58/-64/-66/-68, B3D-FINAL2-08).
//!
//! Every leaf takes typed arguments (and caller `Principal` where required) and returns canonical
//! P-8 JSON bytes (zero serde) or a typed `Refusal`.

use super::baselines::{Basis, carry_basis, check_same_tx_baselines};
use super::eligibility::{Eligibility, InfoSetSnapshots, batch_eligibility};
use super::resolve::{self as res_mod, SnapshotPayload, load_question_resolutions};
use super::snapshot_import::first_publication;
use super::{FcstRegistry, RegistrationBatch, decode_registration_body, map_store_err_to_refusal};
use crate::cas::CasStore;
use crate::ledger::RecordKind;
use crate::witness;
use fforest_claim::claim::representation::{CodeClassTable, Representation};
use fforest_core::canonical::{self, Canonical, Value, obj};
use fforest_core::data_contract::{ResolverSourceSpec, admits_measured_outcome};
use fforest_core::ids::{
    BaselineId, CELL_FCST, Digest32, ForecastId, InputManifestDigest, InstitutionId, LaneId,
    Principal, QuestionId, SeriesId,
};
use fforest_core::refusal::{
    REF_110, REF_218, REF_221, REF_222, REF_224, REF_235, REF_239, REF_256, Refusal,
};
use fforest_core::time::{Days, ForestTime};
use fforest_core::units::{DistSpec, ExactQty, Ratio};
use fforest_verify::forecast::{
    ForecastRecord, Question, RegistrationRule, ResolutionKind, encode_v2, forecast_id,
    is_baseline_author, order_release, question_id, require_predictive_law,
    require_predictive_law_for_record, scoring_choice, unpinned_snapshot_refusal,
};
use fforest_verify::scores::AuctionStatus;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

const MICROS_PER_DAY: i64 = 86_400_000_000;
/// Domain tag for deterministic `forecast resolve` confirmation digests (B3D-WP-08-68).
pub const FORMAT_RESOLVE_PLAN: &str = "FMT-RESOLVE-1/plan";

fn ref_110(where_: &str) -> Refusal {
    Refusal::at(REF_110, where_).expect("owned refusal 110")
}

fn ref_218(where_: &str) -> Refusal {
    Refusal::at(REF_218, where_).expect("owned refusal 218")
}

fn ref_224(reason: &str) -> Refusal {
    Refusal::at(REF_224, format!("forecast.224/{reason}")).expect("owned refusal 224")
}

fn ref_239(reason: &str) -> Refusal {
    Refusal::at(REF_239, format!("forecast.239/{reason}")).expect("owned refusal 239")
}

// ------------------------------------------------------------------------------------------------ Input Parsing Helpers

/// Parsed `--question <q>` input: either a 64-lowercase-hex `QuestionId` or a canonical P-8
/// `Question` JSON object.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum QuestionArg {
    Id(QuestionId),
    Spec(Question),
}

/// Parse `--question <q>` accepting either a 64-lowercase-hex `QuestionId` or a P-8 `Question`
/// JSON object `{"series":...,"source":...,"target":{"end":...,"start":...}}`.
pub fn parse_question_arg(raw: &str) -> Result<QuestionArg, Refusal> {
    let trimmed = raw.trim();
    if trimmed.starts_with('{') {
        let q = Question::from_p8(trimmed.as_bytes()).map_err(|_| ref_110("forecast.question"))?;
        return Ok(QuestionArg::Spec(q));
    }
    let dig = Digest32::from_hex_full(trimmed).map_err(|_| ref_110("forecast.question"))?;
    Ok(QuestionArg::Id(QuestionId(dig)))
}

/// Return the [`QuestionId`] for a parsed [`QuestionArg`].
pub fn question_id_of(arg: &QuestionArg) -> QuestionId {
    match arg {
        QuestionArg::Id(id) => *id,
        QuestionArg::Spec(q) => question_id(q),
    }
}

/// Resolve a parsed [`QuestionArg`] to its full `Question` spec (using `known` when supplied by id).
pub fn resolve_question_arg(
    arg: &QuestionArg,
    known: &BTreeMap<QuestionId, Question>,
) -> Result<Question, Refusal> {
    match arg {
        QuestionArg::Spec(q) => Ok(q.clone()),
        QuestionArg::Id(id) => {
            let q = known
                .get(id)
                .ok_or_else(|| ref_110("forecast.question.unknown_id"))?;
            if question_id(q) != *id {
                return Err(ref_218("forecast.question.digest"));
            }
            Ok(q.clone())
        }
    }
}

/// Resolve the [`SeriesId`] for a parsed [`QuestionArg`] (falls back to `"series"` if unknown by id
/// so `--baseline reference:<id>` still parses cleanly before study lookup refuses `221`).
pub fn series_for_question_arg(
    arg: &QuestionArg,
    known: &BTreeMap<QuestionId, Question>,
) -> SeriesId {
    resolve_question_arg(arg, known).map_or_else(|_| SeriesId("series".into()), |q| q.series)
}

/// Parse `--dist <f>` as a canonical §10.6 `Representation`. Bare numbers, bare projections,
/// zero-scale continuous distributions, or malformed shapes refuse `FFOREST-REF-239` (exit 3).
pub fn parse_dist_arg(raw: &str) -> Result<(Representation, Digest32), Refusal> {
    let trimmed = raw.trim();
    let val = canonical::decode(trimmed.as_bytes())
        .map_err(|_| ref_239("invalid_dist_json"))?;
    // Any bare scalar (number, string, bool, null) is rejected with 239.
    if !matches!(val, Value::Object(_)) {
        return Err(ref_239("bare_number"));
    }
    let dist = Representation::from_canonical_value(&val, &CodeClassTable::default())
        .map_err(|_| ref_239("invalid_representation"))?;
    require_predictive_law(&dist)?;
    let canon = canonical::encode(&val).map_err(|_| ref_239("dist_encode"))?;
    let dig = Digest32::derive("FMT-FCST-2/dist", &canon);
    Ok((dist, dig))
}

/// Parse `--rule strict|availability`.
pub fn parse_rule_arg(raw: &str) -> Result<RegistrationRule, Refusal> {
    match raw {
        "strict" | "Strict" => Ok(RegistrationRule::Strict),
        "availability" | "Availability" => Ok(RegistrationRule::Availability),
        _ => Err(ref_110("forecast.rule")),
    }
}

/// Parsed `--baseline persistence|seasonal|reference:<id>` specification (B3D-WP-08-37).
#[derive(Clone, Debug, PartialEq)]
pub enum BaselineSpec {
    /// Resolve against committed inputs only after principal, study and law checks.
    FromInputs(String),
    /// Persistence baseline (`BaselineId("persistence")`): Dirac at last eligible observation.
    Persistence { last_eligible: ExactQty },
    /// Seasonal-naive baseline (CLI token `seasonal` -> `BaselineId("seasonal-naive")`):
    /// Dirac at the value one season earlier (`cadence.periods_per_year()`).
    Seasonal { one_season_earlier: ExactQty },
    /// Registered institutional reference baseline (`Principal::Reference`).
    Reference {
        institution: InstitutionId,
        series: SeriesId,
        dist: Box<Representation>,
    },
    /// Caller-supplied explicit baseline record (validated by BD-279 `check_same_tx_baselines`
    /// so mismatched question/scoring/info_set refuses `224`).
    Explicit(Box<ForecastRecord>),
}

/// Parse CLI `--baseline` token (`persistence`, `seasonal`, or `reference:<id>`).
///
/// Explicit study/fixture quantities only. CLI callers use FromInputs.
/// A reference token never supplies a law by itself.
pub fn parse_baseline_token(
    raw: &str,
    default_qty: ExactQty,
    _series: &SeriesId,
) -> Result<BaselineSpec, Refusal> {
    if raw == "persistence" {
        return Ok(BaselineSpec::Persistence {
            last_eligible: default_qty,
        });
    }
    if raw == "seasonal" || raw == "seasonal-naive" {
        return Ok(BaselineSpec::Seasonal {
            one_season_earlier: default_qty,
        });
    }
    if let Some(ref_id) = raw.strip_prefix("reference:") {
        if ref_id.is_empty() {
            return Err(ref_224("empty_reference_id"));
        }
        InstitutionId::new(ref_id).map_err(|_| ref_110("forecast.baseline.reference"))?;
        return Ok(BaselineSpec::FromInputs(raw.into()));
    }
    Err(ref_224("unknown_baseline_token"))
}

// ------------------------------------------------------------------------------------------------ Advisory Store Sidecars for CLI Wiring

/// Load the legacy question list. Use [`registered_questions`] for a journal-backed read.
pub fn load_store_questions(base: &Path) -> Result<BTreeMap<QuestionId, Question>, Refusal> {
    let path = base.join("forecast_questions.p8.json");
    if !path.is_file() {
        return Ok(BTreeMap::new());
    }
    let bytes = fs::read(&path).map_err(|_| ref_218("forecast.store.read_questions"))?;
    let val = canonical::decode(&bytes).map_err(|_| ref_218("forecast.store.decode_questions"))?;
    let arr = val
        .as_array()
        .ok_or_else(|| ref_218("forecast.store.questions_not_array"))?;
    let mut out = BTreeMap::new();
    for item in arr {
        let q = Question::from_value(item).map_err(|_| ref_218("forecast.store.question_item"))?;
        out.insert(question_id(&q), q);
    }
    Ok(out)
}

/// Recover committed questions by content identity. The legacy aggregate
/// is advisory. Corrupt canonical preimages are never masked by that cache.
pub fn registered_questions(reg: &FcstRegistry) -> Result<BTreeMap<QuestionId, Question>, Refusal> {
    let cached = load_store_questions(reg.base());
    let cache_failed = cached.is_err();
    let mut known = cached.unwrap_or_default();
    let committed = reg
        .build_index()?
        .query(|states| {
            states
                .get(&CELL_FCST)
                .map(|s| s.by_question.keys().copied().collect::<Vec<_>>())
                .unwrap_or_default()
        })
        .value;
    for id in committed {
        if let Some(q) = super::inputs::retained_question(reg.base(), id)? {
            known.insert(id, q);
        } else if cache_failed {
            return Err(ref_218("forecast.question.missing_preimage"));
        }
    }
    Ok(known)
}

/// Save advisory `Question` metadata into `<store>/forecast_questions.p8.json` (sorted by `QuestionId`).
pub fn save_store_questions(
    base: &Path,
    questions: &BTreeMap<QuestionId, Question>,
) -> Result<(), Refusal> {
    fs::create_dir_all(base).map_err(|_| ref_218("forecast.store.mkdir"))?;
    let arr = Value::Array(questions.values().map(|q| q.to_value()).collect());
    let bytes = canonical::encode(&arr).map_err(|_| ref_218("forecast.store.encode_questions"))?;
    fs::write(base.join("forecast_questions.p8.json"), bytes)
        .map_err(|_| ref_218("forecast.store.write_questions"))
}

/// Load `ResolverSourceSpec` rows from `<store>/resolvers.p8.json` if present (used by CLI & probes).
pub fn load_store_resolvers(base: &Path) -> Result<Vec<ResolverSourceSpec>, Refusal> {
    let path = base.join("resolvers.p8.json");
    if !path.is_file() {
        return Ok(Vec::new());
    }
    let bytes = fs::read(&path).map_err(|_| ref_218("forecast.store.read_resolvers"))?;
    let val = canonical::decode(&bytes).map_err(|_| ref_218("forecast.store.decode_resolvers"))?;
    let arr = val
        .as_array()
        .ok_or_else(|| ref_218("forecast.store.resolvers_not_array"))?;
    let mut out = Vec::with_capacity(arr.len());
    for item in arr {
        let spec = ResolverSourceSpec::from_value(item)
            .map_err(|_| ref_218("forecast.store.resolver_item"))?;
        out.push(spec);
    }
    Ok(out)
}

/// Save `ResolverSourceSpec` rows to `<store>/resolvers.p8.json` (sorted by `stream_id`).
pub fn save_store_resolvers(base: &Path, specs: &[ResolverSourceSpec]) -> Result<(), Refusal> {
    fs::create_dir_all(base).map_err(|_| ref_218("forecast.store.mkdir"))?;
    let mut sorted = specs.to_vec();
    sorted.sort_by(|a, b| a.stream_id.cmp(&b.stream_id));
    let arr = Value::Array(sorted.iter().map(|s| s.to_value()).collect());
    let bytes = canonical::encode(&arr).map_err(|_| ref_218("forecast.store.encode_resolvers"))?;
    fs::write(base.join("resolvers.p8.json"), bytes)
        .map_err(|_| ref_218("forecast.store.write_resolvers"))
}

// ------------------------------------------------------------------------------------------------ Request DTOs

/// Commit a canonical P-8 `FMT-STUDY-1` `StudyRecord` JSON blob as `author` (`Principal::Human`
/// required; refuses `330` otherwise, `223` on conflicting duplicate `StudyId`).
pub fn commit_study_json(
    reg: &mut FcstRegistry,
    study_p8_bytes: &[u8],
    author: Principal,
) -> Result<(fforest_core::ids::StudyId, Digest32), Refusal> {
    let study = fforest_verify::forecast::decode_study(study_p8_bytes)?;
    let expected = reg.expected_head()?;
    reg.commit_study(&study, author, expected)
}

/// Request payload for `fforest forecast register` (`verbs::register`).
#[derive(Clone, Debug)]
pub struct RegisterRequest {
    pub question: QuestionArg,
    pub dist_json: String,
    pub rule: RegistrationRule,
    pub baseline: Option<BaselineSpec>,
    pub lead: Option<Days>,
    pub procedure: Digest32,
    pub info_set: InputManifestDigest,
    pub status_p: Option<Vec<(AuctionStatus, Ratio)>>,
    pub dry_run: bool,
    /// Optional metadata for registration by ID. Missing entries are looked
    /// up in the committed registry and the legacy question list.
    pub known_questions: BTreeMap<QuestionId, Question>,
}

/// Request payload for `fforest forecast due` (`verbs::due`).
#[derive(Clone, Debug)]
pub struct DueRequest {
    pub now: ForestTime,
    pub lane: Option<LaneId>,
    /// Optional cross-check only. Auction dates must be proven by a witnessed lot notice.
    pub auction_lot_dates: BTreeMap<QuestionId, ForestTime>,
    pub info_sets: InfoSetSnapshots,
}

/// Request payload for `fforest forecast resolve` (`verbs::resolve`).
#[derive(Clone, Debug)]
pub struct ResolveRequest {
    pub question: Question,
    pub dry_run: bool,
    pub confirm: Option<Digest32>,
}

/// Request payload for `fforest forecast ledger` (`verbs::ledger`).
#[derive(Clone, Debug, Default)]
pub struct LedgerRequest {
    pub lane: Option<LaneId>,
    pub question: Option<QuestionId>,
    pub known_questions: BTreeMap<QuestionId, Question>,
    pub info_sets: InfoSetSnapshots,
}

// ------------------------------------------------------------------------------------------------ 1. forecast register

/// Execute `fforest forecast register` (BD-289 §10.9, B3D-WP-08-58/-66, B3D-FINAL2-08).
///
/// Strict guard order:
/// `235 (MissingPrincipal)` → `221 (no open study, fix_hint names fforest forecast lanes)` →
/// `239 (predictive law / bare number / zero-scale / status_p)` → `224 (same-tx baseline)` →
/// `222 (G-FCST-1 strict/availability timing)` → idempotent commit (`238` stale head).
pub fn register(
    reg: &mut FcstRegistry,
    req: &RegisterRequest,
    caller: Option<Principal>,
) -> Result<Vec<u8>, Refusal> {
    // 1. 235 MissingPrincipal
    let Some(author) = caller else {
        return Err(Refusal::at(REF_235, "forecast.register.missing_principal").expect("235"));
    };

    let qid = question_id_of(&req.question);

    // A concurrent import, registration or study change invalidates this selection.
    let Some(head) = reg
        .open_fcst_journal()?
        .head()
        .map_err(map_store_err_to_refusal)?
    else {
        return Err(Refusal::at(REF_221, "forecast.221/unrostered").expect("221"));
    };
    let expected = head.expected();
    // 2. 221 UnregisteredForecast (check open study first, honoring optional --lead).
    let studies_for_q = reg.studies_for(qid, None)?.value;
    if studies_for_q.is_empty() {
        return Err(Refusal::at(REF_221, "forecast.221/unrostered").expect("221"));
    }
    let (study_id, study) = match req.lead {
        Some(h) => {
            let mut at_h: Vec<_> = studies_for_q
                .into_iter()
                .filter(|(_, s)| s.horizon == h)
                .collect();
            if at_h.is_empty() {
                return Err(Refusal::at(REF_221, format!("forecast.221/lead={}", h.0)).expect("221"));
            }
            at_h.remove(0)
        }
        None => {
            if studies_for_q.len() > 1 {
                let pairs: Vec<String> = studies_for_q
                    .iter()
                    .map(|(sid, s)| format!("{}={}d", &sid.0.to_hex()[..12], s.horizon.0))
                    .collect();
                return Err(
                    Refusal::at(REF_221, format!("forecast.221/ambiguous/{}", pairs.join(",")))
                        .expect("221"),
                );
            }
            studies_for_q.into_iter().next().expect("nonempty")
        }
    };

    // A retained file alone may belong to an interrupted first registration.
    // Only the journal or an explicit catalogue can supply an ID lookup.
    let question = match &req.question {
        QuestionArg::Id(id) if !req.known_questions.contains_key(id) => registered_questions(reg)?
            .remove(id)
            .ok_or_else(|| ref_110("forecast.register.unknown_question_metadata"))?,
        _ => resolve_question_arg(&req.question, &req.known_questions)?,
    };

    // 3. 239 predictive law (bare number / zero-scale / invalid shape)
    let (dist, dist_digest) = parse_dist_arg(&req.dist_json)?;

    // Fill all study-owned fields via BD-277's `fill_from_study` (B3D-WP-08-66, B3D-FINAL2-08).
    let mut candidate = reg.fill_from_study(
        &question,
        dist,
        req.rule,
        Vec::new(),
        author.clone(),
        req.procedure,
        req.info_set,
        req.lead,
    )?;
    candidate.status_p = req.status_p.clone();

    let mut cas = CasStore::open(reg.base())
        .map_err(|_| ref_218("forecast.register.cas_open"))?;
    require_predictive_law_for_record(&candidate, |dig| {
        cas.verify_tree(dig, 64 * 1024 * 1024).is_ok()
    })?;

    // 4. 224 same-transaction baseline (INV-FCST-4, B3D-WP-08-37)
    let mut batch_records: Vec<ForecastRecord> = Vec::new();
    let mut baseline_ids: Vec<ForecastId> = Vec::new();

    let mut pending = None;
    if !is_baseline_author(&author) {
        let Some(ref bspec) = req.baseline else {
            return Err(ref_224("missing_baseline"));
        };
        let (baseline_record, basis) = match bspec {
            BaselineSpec::FromInputs(token) => {
                let cut = study
                    .roster
                    .iter()
                    .filter(|(_, id)| *id == qid)
                    .map(|(t, _)| *t)
                    .min()
                    .ok_or_else(|| ref_224("no_cut"))?
                    .min(reg.ledger_clock().lo);
                super::selection::select(
                    reg,
                    &cas,
                    &question,
                    &candidate,
                    token,
                    cut,
                    expected.seq.saturating_add(1),
                )?
            }
            _ => build_baseline_record(reg, &question, &candidate, bspec)?,
        };
        pending = basis;
        require_predictive_law_for_record(&baseline_record, |dig| {
            pending.as_ref().is_some_and(|b| b.root == dig)
                || cas.verify_tree(dig, 64 * 1024 * 1024).is_ok()
        })?;
        let base_bytes = encode_v2(&baseline_record)?;
        let base_fid = forecast_id(&base_bytes);
        candidate.baselines = vec![base_fid];
        baseline_ids.push(base_fid);
        batch_records.push(baseline_record);
    }

    let cand_bytes = encode_v2(&candidate)?;
    let cand_fid = forecast_id(&cand_bytes);
    batch_records.push(candidate.clone());

    // Verify BD-279 same-tx baseline pairing before dry-run/commit.
    let mut id_refs: Vec<(ForecastId, &ForecastRecord)> = Vec::with_capacity(batch_records.len());
    for rec in &batch_records {
        let b = encode_v2(rec)?;
        id_refs.push((forecast_id(&b), rec));
    }
    check_same_tx_baselines(&id_refs)?;

    // 5. 222 G-FCST-1 timing check (strict vs valid.lo; availability vs first_publication)
    let recorded = reg.ledger_clock();
    if candidate.rule == RegistrationRule::Strict && recorded.hi >= *candidate.window.lo() {
        return Err(Refusal::at(REF_222, "forecast.register.strict_after_valid_start").expect("222"));
    }
    if let Some(first_pub) = first_publication(reg, &question)?
        && !fforest_verify::forecast::counts(
            candidate.rule,
            candidate.window,
            first_pub.snapshot.published(),
            recorded,
        )
    {
        return Err(Refusal::at(REF_222, "forecast.register.after_first_publication").expect("222"));
    }

    if reg.expected_head()? != expected {
        return Err(Refusal::at(
            fforest_core::refusal::REF_238,
            "forecast.register.changed_head",
        )
        .expect("238"));
    }
    if req.dry_run {
        super::inputs::already_retained(reg.base(), "questions", qid.0, &question.p8_bytes())?;
        let journal = reg.open_fcst_journal()?;
        let anchor = journal.anchor().map_err(map_store_err_to_refusal)?;
        let manifest = witness::head_manifest(&anchor);
        let val = obj([
            ("anchor", anchor.to_value()),
            ("baselines", baseline_ids.to_value()),
            ("dist_digest", dist_digest.to_value()),
            ("dry_run", Value::Bool(true)),
            ("id", cand_fid.to_value()),
            ("lane", study.lane.to_value()),
            ("manifest", manifest.to_value()),
            ("question", qid.to_value()),
            ("rule", candidate.rule.to_value()),
            ("study", study_id.to_value()),
        ]);
        return canonical::encode(&val).map_err(|_| ref_218("forecast.register.encode"));
    }

    reg.open_fcst_journal()?
        .check_write_admission()
        .map_err(map_store_err_to_refusal)?;
    super::inputs::retain(reg.base(), "questions", qid.0, &question.p8_bytes())?;
    if let Some(basis) = pending {
        basis.store(&mut cas)?;
    }
    let mut questions = BTreeMap::new();
    questions.insert(qid, question);
    let _committed = reg.register(
        RegistrationBatch {
            records: batch_records,
            questions,
        },
        expected,
    )?;

    let journal = reg.open_fcst_journal()?;
    let anchor = journal.anchor().map_err(map_store_err_to_refusal)?;
    let manifest = witness::head_manifest(&anchor);
    let val = obj([
        ("anchor", anchor.to_value()),
        ("baselines", baseline_ids.to_value()),
        ("dist_digest", dist_digest.to_value()),
        ("dry_run", Value::Bool(false)),
        ("id", cand_fid.to_value()),
        ("lane", study.lane.to_value()),
        ("manifest", manifest.to_value()),
        ("question", qid.to_value()),
        ("rule", candidate.rule.to_value()),
        ("study", study_id.to_value()),
    ]);
    canonical::encode(&val).map_err(|_| ref_218("forecast.register.encode"))
}

fn build_baseline_record(
    reg: &FcstRegistry,
    question: &Question,
    candidate: &ForecastRecord,
    spec: &BaselineSpec,
) -> Result<(ForecastRecord, Option<Basis>), Refusal> {
    let mut rec = candidate.clone();
    rec.baselines.clear();
    let (at, kind, cadence, rule) = match spec {
        BaselineSpec::Explicit(r) => return Ok(((**r).clone(), None)),
        BaselineSpec::Persistence { last_eligible } => (
            *last_eligible,
            "persistence",
            None,
            "persistence.last_eligible",
        ),
        BaselineSpec::Seasonal { one_season_earlier } => {
            let c = reg
                .resolver_by_stream(candidate.resolver.as_str())
                .ok_or_else(|| ref_224("cadence"))?
                .cadence;
            (
                *one_season_earlier,
                "seasonal-naive",
                Some(c),
                "seasonal-naive.one_season_earlier",
            )
        }
        BaselineSpec::Reference {
            institution,
            series,
            dist,
        } => {
            if *series != question.series {
                return Err(ref_224("reference_series"));
            }
            rec.dist = (**dist).clone();
            rec.author = Principal::Reference {
                institution: institution.clone(),
                series: series.clone(),
            };
            return Ok((rec, None));
        }
        BaselineSpec::FromInputs(_) => return Err(ref_224("unresolved_token")),
    };
    let basis = carry_basis(&question.source, cadence, rule)?;
    rec.author = Principal::Baseline {
        id: BaselineId(kind.into()),
    };
    rec.dist = Representation::Closed(DistSpec::Dirac {
        at,
        basis: basis.root,
    });
    Ok((rec, Some(basis)))
}

// ------------------------------------------------------------------------------------------------ 2. forecast due

// Lot notices belong to the frozen information set. Neither an auction outcome
// nor the target end can supply a missing issue date.
fn lot_date(
    reg: &FcstRegistry,
    cas: &CasStore,
    fcst: &ForecastRecord,
    seq: u64,
    at: ForestTime,
    source: &str,
) -> Result<Option<ForestTime>, Refusal> {
    let imports = super::snapshot_import::list_imported_snapshots(reg)?;
    let Some(inputs) = super::inputs::resolve(reg.base(), fcst.info_set, &imports, seq)? else {
        return Ok(None);
    };
    let mut date = None;
    for imp in inputs {
        let snap = &imp.snapshot;
        if snap.source().as_str() != source || snap.published().hi > at || snap.fetched() > at {
            continue;
        }
        let bytes = cas
            .get(imp.blob_root, 16 * 1024 * 1024)
            .map_err(|_| ref_218("forecast.due.lot_blob"))?;
        if fforest_core::sha256::sha256(&bytes) != snap.sha256() {
            return Err(ref_218("forecast.due.lot_digest"));
        }
        let Ok(v) = canonical::decode(&bytes) else {
            continue;
        };
        if v.get("question") != Some(&fcst.question.to_value())
            || v.get("series") != Some(&fcst.resolver.to_value())
        {
            continue;
        }
        let Some(t) = v.get("lot_date") else { continue };
        let lot = ForestTime::from_value(t).map_err(|_| ref_218("forecast.due.lot_date"))?;
        if super::snapshot_import::snapshot_witness_before(reg, imp.id, imp.record.seq, seq, at)?
            .is_none()
        {
            continue;
        }
        if date.is_some_and(|d| d != lot) {
            return Ok(None);
        }
        date = Some(lot);
    }
    Ok(date)
}

fn schedule(base: Option<ForestTime>, lag: (u32, u32), now: ForestTime) -> (Value, Value) {
    let Some(base) = base else {
        return (Value::Null, Value::Null);
    };
    let plus = |days: u32| {
        ForestTime::from_micros(
            base.as_micros()
                .saturating_add(i64::from(days).saturating_mul(MICROS_PER_DAY)),
        )
    };
    let hi = plus(lag.1);
    (
        obj([("hi", hi.to_value()), ("lo", plus(lag.0).to_value())]),
        Value::Bool(now > hi),
    )
}

/// Execute `fforest forecast due` (BD-289 §10.9, B3D-WP-08-64).
///
/// Lists registered, unresolved forecasts with `target.end <= now`. Every slot carries
/// `expected_available = [base + lag.0 d, base + lag.1 d]` (never fills any `available` field!),
/// `overdue = now > expected_available.hi`, witness bounds, and states the exact `anchor`.
pub fn due(reg: &FcstRegistry, req: &DueRequest) -> Result<Vec<u8>, Refusal> {
    let journal = reg.open_fcst_journal()?;
    let anchor = journal.anchor().map_err(map_store_err_to_refusal)?;
    let records = journal.records().map_err(map_store_err_to_refusal)?;
    let cas = CasStore::open(reg.base())
        .map_err(|_| ref_218("forecast.due.cas_open"))?;

    // Collect questions that already have a scored resolution.
    let mut resolved_questions: BTreeSet<QuestionId> = BTreeSet::new();
    for rec in &records {
        if rec.kind == RecordKind::Resolution
            && let Ok(bytes) = cas.get(rec.body, 16 * 1024 * 1024)
            && let Ok(res) = fforest_verify::forecast::decode_resolution(&bytes)
            && matches!(res.kind, ResolutionKind::First | ResolutionKind::Void)
        {
            resolved_questions.insert(res.question);
        }
    }

    let mut slots: Vec<Value> = Vec::new();
    for rec in &records {
        if rec.kind != RecordKind::Registration {
            continue;
        }
        let bytes = cas
            .get(rec.body, 16 * 1024 * 1024)
            .map_err(|_| ref_218("forecast.due.cas_body"))?;
        let (fid, fcst, _) = decode_registration_body(&bytes)?;
        if let Some(ref lane_filter) = req.lane
            && &fcst.lane != lane_filter
        {
            continue;
        }
        if resolved_questions.contains(&fcst.question) {
            continue;
        }
        let target_end = *fcst.window.hi();
        if target_end > req.now {
            continue;
        }

        let resolver_spec = reg
            .resolver_by_stream(fcst.resolver.as_str())
            .ok_or_else(|| ref_218("forecast.due.missing_resolver_row"))?;
        let lag_base = if matches!(
            fcst.scoring,
            fforest_verify::scores::ScoringRule::AuctionOutcome { .. }
        ) {
            lot_date(
                reg,
                &cas,
                &fcst,
                rec.seq,
                rec.recorded.hi,
                &resolver_spec.source_key,
            )?
            .filter(|d| {
                req.auction_lot_dates
                    .get(&fcst.question)
                    .is_none_or(|other| other == d)
            })
        } else {
            Some(target_end)
        };
        let (expected, overdue) = schedule(lag_base, resolver_spec.expected_lag_days, req.now);

        let elig = batch_eligibility(reg, &[rec.seq], None, &req.info_sets)?;
        let witness_bounds_val = match elig.witness_bounds {
            Some(tb) => tb.to_value(),
            None => Value::Null,
        };
        let witness_val = match elig.witness {
            Some(w) => w.to_value(),
            None => Value::Null,
        };

        slots.push(obj([
            ("expected_available", expected),
            ("forecast_id", fid.to_value()),
            ("lane", fcst.lane.to_value()),
            ("overdue", overdue),
            ("question", fcst.question.to_value()),
            ("rule", fcst.rule.to_value()),
            ("target", fcst.window.to_value()),
            ("witness", witness_val),
            ("witness_bounds", witness_bounds_val),
        ]));
    }

    if journal.anchor().map_err(map_store_err_to_refusal)? != anchor {
        return Err(ref_218("forecast.read.changed_anchor"));
    }
    let val = obj([
        ("anchor", anchor.to_value()),
        ("now", req.now.to_value()),
        ("slots", Value::Array(slots)),
    ]);
    canonical::encode(&val).map_err(|_| ref_218("forecast.due.encode"))
}

// ------------------------------------------------------------------------------------------------ 3. forecast resolve

/// Compute the deterministic confirmation digest for `forecast resolve --confirm <digest>`.
pub fn resolve_confirm_digest(
    question: &Question,
    expected_head_digest: Digest32,
    scored_snapshot: Digest32,
) -> Digest32 {
    let val = obj([
        ("expected_head", expected_head_digest.to_value()),
        ("question", question_id(question).to_value()),
        ("snapshot", scored_snapshot.to_value()),
    ]);
    let bytes = canonical::encode(&val).expect("resolve plan P-8 is infallible");
    Digest32::derive(FORMAT_RESOLVE_PLAN, &bytes)
}

/// Execute `fforest forecast resolve` (BD-289 §10.9, BD-281, B3D-WP-08-68).
///
/// Strictly resolves from mirrored `FMT-SNAP-1` snapshots in `CELL-FCST` (never accepts an
/// outcome value parameter!). Supports `--dry-run` (returning `confirm_digest` without mutating)
/// and requires `--confirm <digest>` on commit.
pub fn resolve(reg: &mut FcstRegistry, req: &ResolveRequest) -> Result<Vec<u8>, Refusal> {
    let expected = reg.expected_head()?;
    let qid = question_id(&req.question);

    // Pre-inspect mirrored snapshots for dry-run / confirm-digest calculation (still strictly
    // enforcing 258 unpinned/missing and 256 mirror-only before returning any plan digest).
    let imports = super::snapshot_import::list_imported_snapshots(reg)?;
    let matching: Vec<_> = imports
        .iter()
        .filter(|imp| imp.snapshot.source() == &req.question.source)
        .collect();
    if matching.is_empty() {
        return Err(unpinned_snapshot_refusal("forecast.resolve.no_snapshot"));
    }

    let governing_vintage = reg
        .build_index()?
        .query(|m| {
            m.get(&CELL_FCST).and_then(|s| {
                s.registrations
                    .iter()
                    .find(|r| r.record.question == qid)
                    .map(|r| r.record.vintage)
            })
        })
        .value
        .ok_or_else(|| Refusal::at(REF_221, "forecast.221/unrostered").expect("221"))?;

    let first_pub = first_publication(reg, &req.question)?
        .ok_or_else(|| unpinned_snapshot_refusal("forecast.resolve.no_snapshot"))?;
    let views: Vec<_> = matching.iter().map(|imp| imp.to_view()).collect();
    let ordered = order_release(&first_pub.to_view(), &views);
    let (scored_snap_id, _kind) = scoring_choice(governing_vintage, &ordered)?;
    let chosen_imp = matching
        .iter()
        .find(|imp| imp.id == scored_snap_id)
        .expect("chosen snapshot present");

    // Pre-check 256 (mirror-only / G-DATA-OBS) on dry-run too so dry-run never produces a confirm
    // digest for an Agent-supplied or model-prior payload!
    let cas = CasStore::open(reg.base()).map_err(|_| ref_218("forecast.resolve.cas_open"))?;
    let raw_blob = cas
        .get(chosen_imp.blob_root, 16 * 1024 * 1024)
        .map_err(|_| ref_218("forecast.resolve.cas_blob"))?;
    let payload = SnapshotPayload::from_p8(&raw_blob)?;
    if let Some(row) = payload
        .rows
        .iter()
        .find(|r| r.series == req.question.series && r.valid == req.question.target)
    {
        if matches!(row.origin, Principal::Agent { .. }) {
            return Err(Refusal::at(REF_256, "forecast.resolve.agent_origin_forbidden").expect("256"));
        }
        admits_measured_outcome(&row.product)?;
    }

    let confirm_digest = resolve_confirm_digest(&req.question, expected.digest, chosen_imp.id.0);

    if req.dry_run {
        let journal = reg.open_fcst_journal()?;
        let anchor = journal.anchor().map_err(map_store_err_to_refusal)?;
        let val = obj([
            ("anchor", anchor.to_value()),
            ("confirm_digest", confirm_digest.to_value()),
            ("dry_run", Value::Bool(true)),
            ("question", qid.to_value()),
            ("snapshot", chosen_imp.id.to_value()),
        ]);
        return canonical::encode(&val).map_err(|_| ref_218("forecast.resolve.encode"));
    }

    let Some(provided) = req.confirm else {
        return Err(ref_110("forecast.resolve.missing_confirm"));
    };
    if provided != confirm_digest {
        return Err(ref_218("forecast.resolve.confirm_digest_mismatch"));
    }

    let report = res_mod::resolve(reg, &req.question, expected)?;
    let journal = reg.open_fcst_journal()?;
    let anchor = journal.anchor().map_err(map_store_err_to_refusal)?;
    let val = obj([
        ("anchor", anchor.to_value()),
        ("confirm_digest", confirm_digest.to_value()),
        ("dry_run", Value::Bool(false)),
        ("question", qid.to_value()),
        ("record", report.record.to_value()),
        ("resolution", report.scored.to_value()),
        (
            "restated",
            Value::Array(report.restated.iter().map(|r| r.to_value()).collect()),
        ),
    ]);
    canonical::encode(&val).map_err(|_| ref_218("forecast.resolve.encode"))
}

// ------------------------------------------------------------------------------------------------ 4. forecast ledger

/// Execute `fforest forecast ledger` (BD-289 §10.9, BD-277, BD-282).
///
/// Returns registered records with their witness receipt and read-time computed `eligibility`
/// joined at query time (never stored) and states the exact committed `anchor`.
pub fn ledger(reg: &FcstRegistry, req: &LedgerRequest) -> Result<Vec<u8>, Refusal> {
    let journal = reg.open_fcst_journal()?;
    let anchor = journal.anchor().map_err(map_store_err_to_refusal)?;
    let records = journal.records().map_err(map_store_err_to_refusal)?;
    let cas = CasStore::open(reg.base())
        .map_err(|_| ref_218("forecast.ledger.cas_open"))?;

    let known = registered_questions(reg)?;
    let mut rows: Vec<Value> = Vec::new();
    for rec in &records {
        if rec.kind != RecordKind::Registration {
            continue;
        }
        let bytes = cas
            .get(rec.body, 16 * 1024 * 1024)
            .map_err(|_| ref_218("forecast.ledger.cas_body"))?;
        let (fid, fcst, _) = decode_registration_body(&bytes)?;
        if let Some(ref lane_filter) = req.lane
            && &fcst.lane != lane_filter
        {
            continue;
        }
        if let Some(qid_filter) = req.question
            && fcst.question != qid_filter
        {
            continue;
        }

        // Compute read-time earliest_available_lo from known question + first_publication or strict valid.lo.
        let question = known
            .get(&fcst.question)
            .or_else(|| req.known_questions.get(&fcst.question));
        if question
            .is_some_and(|q| question_id(q) != fcst.question || q.target_window() != fcst.window)
        {
            return Err(ref_218("forecast.ledger.question_mismatch"));
        }
        let first_pub = match question {
            Some(q) => first_publication(reg, q)?,
            None => None,
        };
        let earliest_lo = match fcst.rule {
            _ if question.is_none() => None,
            RegistrationRule::Strict => Some(match &first_pub {
                Some(fp) => (*fcst.window.lo()).min(fp.snapshot.published().lo),
                None => *fcst.window.lo(),
            }),
            RegistrationRule::Availability => first_pub.as_ref().map(|fp| fp.snapshot.published().lo),
        };

        let report = batch_eligibility(reg, &[rec.seq], earliest_lo, &req.info_sets)?;
        let (elig_status, elig_refusal) = match &report.eligibility {
            Eligibility::Eligible => ("eligible", Value::Null),
            Eligibility::Exempt => ("exempt", Value::Null),
            Eligibility::Ineligible(r) => ("ineligible", Value::Str(r.code().to_string())),
        };

        let resolutions = load_question_resolutions(reg, fcst.question)?;
        let resolved = resolutions
            .iter()
            .any(|(r, _)| matches!(r.kind, ResolutionKind::First | ResolutionKind::Void));

        rows.push(obj([
            ("author", fcst.author.to_value()),
            ("baselines", fcst.baselines.to_value()),
            ("eligibility", Value::str(elig_status)),
            ("eligibility_refusal", elig_refusal),
            ("id", fid.to_value()),
            ("info_set", fcst.info_set.to_value()),
            ("lane", fcst.lane.to_value()),
            ("question", fcst.question.to_value()),
            ("resolved", Value::Bool(resolved)),
            ("rule", fcst.rule.to_value()),
            ("seq", rec.seq.to_value()),
            ("window", fcst.window.to_value()),
            (
                "witness",
                report.witness.map_or(Value::Null, |w| w.to_value()),
            ),
            (
                "witness_bounds",
                report
                    .witness_bounds
                    .map_or(Value::Null, |tb| tb.to_value()),
            ),
            ("world", fcst.world.to_value()),
        ]));
    }

    if journal.anchor().map_err(map_store_err_to_refusal)? != anchor {
        return Err(ref_218("forecast.read.changed_anchor"));
    }
    let val = obj([
        ("anchor", anchor.to_value()),
        ("records", Value::Array(rows)),
    ]);
    canonical::encode(&val).map_err(|_| ref_218("forecast.ledger.encode"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::forecast_registry::baselines::build_persistence_dirac;
    use crate::forecast_registry::resolve::SnapshotOutcomeRow;
    use crate::forecast_registry::snapshot_import::{
        LocalGitReceiveSubmitter, MIRROR_ROLE, StagedSnapshotBundle, import_snapshot,
    };
    use crate::ledger::store::{StorageModel, StoreOptions};
    use crate::witness::{
        GitReceiveToken, WitnessKeyRow, WitnessKeys, WitnessKind, WitnessReceipt,
        prepare_witness_record, synthetic_keypair,
    };
    use fforest_claim::claim::support::{SpatialSupport, Support, TemporalSupport};
    use fforest_core::data_contract::{
        Cadence, EvidenceMethod, OutcomeVintageRule, OutcomeProductRecord, ResolverSourceSpec, RowState,
    };
    use fforest_core::ids::{
        MethodEditionId, ModelId, PersonId, RegionId, ReleaseId, ResolverId, RoleId, SemVer,
        SessionId, SourceId,
    };
    use fforest_core::time::{TimeBounds, TimeEvidence, TimeInterval, TimeSource, VintageRef};
    use fforest_core::units::{BasisSet, FamilyKind, MeasUnit, MeasurandId, QuantityKind};
    use fforest_core::refusal::REF_258;
    use fforest_core::registry;
    use fforest_core::sha256::sha256;
    use fforest_core::snapshot::Snapshot;
    use fforest_verify::forecast::{
        StudyPurpose, StudyRecord, TestRegime, UpdateDesign, public_real_world,
    };
    use fforest_verify::scores::{LossSpan, PriceNorm, ScoringRule, SlotWeights, Span, StatusSet};
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicU64, Ordering};

    static DIR_SEQ: AtomicU64 = AtomicU64::new(1);

    struct ScratchDir(PathBuf);
    impl ScratchDir {
        fn new(tag: &str) -> Self {
            let n = DIR_SEQ.fetch_add(1, Ordering::Relaxed);
            let root = Path::new(env!("CARGO_MANIFEST_DIR"))
                .ancestors()
                .nth(2)
                .unwrap()
                .join("target")
                .join("fforest-verbs-tests")
                .join(format!("{tag}-{}-{n}", std::process::id()));
            let _ = fs::remove_dir_all(&root);
            fs::create_dir_all(&root).unwrap();
            Self(root)
        }
    }
    impl Drop for ScratchDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    const WITNESS_SEED: [u8; 32] = [0x33; 32];
    const COMMIT_HEX: &str = "0123456789abcdef0123456789abcdef01234567";

    fn t(days: i64) -> ForestTime {
        ForestTime::from_micros((1_767_225_600 + days * 86_400) * 1_000_000)
    }

    fn bounds_mirror(at: ForestTime) -> TimeBounds {
        TimeBounds::new(
            at,
            at,
            TimeEvidence {
                source: TimeSource::Mirror,
                receipt: None,
            },
        )
        .unwrap()
    }

    fn bounds_witness(at: ForestTime) -> TimeBounds {
        TimeBounds::new(
            at,
            at,
            TimeEvidence {
                source: TimeSource::Witness,
                receipt: None,
            },
        )
        .unwrap()
    }

    fn human_owner() -> Principal {
        Principal::Human {
            person: PersonId("owner".into()),
            role: RoleId("owner".into()),
        }
    }

    fn mirror_principal() -> Principal {
        Principal::Human {
            person: PersonId("mirror".into()),
            role: RoleId(MIRROR_ROLE.into()),
        }
    }

    fn agent_caller() -> Principal {
        Principal::Agent {
            program: "fforest-agent".into(),
            model: "test".into(),
            version: "1".into(),
            session: SessionId("sess-1".into()),
        }
    }

    fn model_caller() -> Principal {
        Principal::Model {
            id: ModelId("forecaster".into()),
            version: SemVer {
                major: 1,
                minor: 0,
                patch: 0,
            },
        }
    }

    fn write_opts() -> StoreOptions {
        StoreOptions {
            storage_model: StorageModel::RecordedExt4LinuxX86_64 {
                evidence: Digest32([0xee; 32]),
            },
            ..StoreOptions::default()
        }
    }

    fn witness_keys() -> WitnessKeys {
        let (pubkey, key_id) = synthetic_keypair(&WITNESS_SEED);
        WitnessKeys::from_rows(vec![WitnessKeyRow {
            remote: "origin".into(),
            ed25519_pub: pubkey,
            key_id,
            added_by: human_owner(),
        }])
        .unwrap()
    }

    fn sample_measurand() -> MeasurandId {
        MeasurandId::new(
            QuantityKind::Price,
            MethodEditionId::new("ttpt-v1").unwrap(),
            BasisSet::new(),
        )
        .unwrap()
    }

    fn ttpt_q() -> Question {
        Question {
            source: SourceId("tx.tfs.ttpt".into()),
            series: SeriesId("tx.ttpt.pine_saw".into()),
            target: TimeInterval::new(t(30), t(90)).unwrap(),
        }
    }

    fn auction_q() -> Question {
        Question {
            source: SourceId("bc.bcts".into()),
            series: SeriesId("bc.bcts.auction".into()),
            target: TimeInterval::new(t(30), t(45)).unwrap(),
        }
    }

    fn setup_registry(base: &Path) -> (FcstRegistry, Question, Question) {
        let mut reg = FcstRegistry::open(base, public_real_world(), write_opts()).unwrap();
        reg.set_witness_config("origin", witness_keys());
        reg.set_ledger_clock(bounds_mirror(t(10)));
        reg.register_resolver(ResolverSourceSpec {
            source_key: "tx.tfs.ttpt".into(),
            stream_id: "tx.ttpt.pine_saw".into(),
            region_domain: "tx-east".into(),
            cluster_unit: "release_epoch".into(),
            unit_basis: "USD/green_short_ton".into(),
            outcome_vintage_rule: OutcomeVintageRule::FirstPublicationHashed,
            expected_lag_days: (46, 72),
            cadence: Cadence::Bimonthly,
            prior_rho: None,
        })
        .unwrap();
        reg.register_resolver(ResolverSourceSpec {
            source_key: "bc.bcts".into(),
            stream_id: "bc.bcts.auction".into(),
            region_domain: "bc-coast".into(),
            cluster_unit: "business_area_quarter".into(),
            unit_basis: "CAD/m3".into(),
            outcome_vintage_rule: OutcomeVintageRule::FirstPublicationHashed,
            expected_lag_days: (3, 14),
            cadence: Cadence::Monthly,
            prior_rho: None,
        })
        .unwrap();

        let q1 = ttpt_q();
        let q2 = auction_q();
        let s1 = StudyRecord {
            version: 1,
            lane: LaneId("ttpt.pine_saw".into()),
            calendar: vec![t(10), t(40)],
            roster: vec![(t(10), question_id(&q1))],
            design: UpdateDesign::QuarterMerge,
            estimand: sample_measurand(),
            support: Support {
                landbase: None,
                space: SpatialSupport::Region(RegionId("tx-east".into())),
                time: TemporalSupport::Span(q1.target_window()),
                cluster: None,
            },
            family: FamilyKind::World,
            region: RegionId("tx-east".into()),
            horizon: Days(30),
            resolver: ResolverId("tx.ttpt.pine_saw".into()),
            vintage: OutcomeVintageRule::FirstPublicationHashed,
            scoring: ScoringRule::Crps {
                span: Span::Constant(LossSpan::from_ratio(Ratio::new(100, 1).unwrap()).unwrap()),
                weights: SlotWeights::Equal,
            },
            domain: None,
            regime: TestRegime::AnytimeValid,
            clusters: vec![("release_epoch".into(), 1)],
            hindcast_weight: Ratio::ZERO,
            tolerances: vec![],
            power: None,
            purpose: StudyPurpose::Calibration,
        };
        let s2 = StudyRecord {
            version: 1,
            lane: LaneId("bcts.auction".into()),
            calendar: vec![t(10), t(40)],
            roster: vec![(t(10), question_id(&q2))],
            design: UpdateDesign::QuarterMerge,
            estimand: sample_measurand(),
            support: Support {
                landbase: None,
                space: SpatialSupport::Region(RegionId("bc-coast".into())),
                time: TemporalSupport::Span(q2.target_window()),
                cluster: None,
            },
            family: FamilyKind::World,
            region: RegionId("bc-coast".into()),
            horizon: Days(30),
            resolver: ResolverId("bc.bcts.auction".into()),
            vintage: OutcomeVintageRule::FirstPublicationHashed,
            scoring: ScoringRule::AuctionOutcome {
                statuses: StatusSet::new(vec![
                    AuctionStatus::AwardPriced,
                    AuctionStatus::NoAward,
                    AuctionStatus::Withdrawn,
                ])
                .unwrap(),
                norm: PriceNorm::UpsetRate,
                w: Ratio::new(1, 2).unwrap(),
                span: Span::Constant(LossSpan::from_ratio(Ratio::new(100, 1).unwrap()).unwrap()),
                weights: SlotWeights::Equal,
            },
            domain: None,
            regime: TestRegime::AnytimeValid,
            clusters: vec![("business_area_quarter".into(), 1)],
            hindcast_weight: Ratio::ZERO,
            tolerances: vec![],
            power: None,
            purpose: StudyPurpose::Calibration,
        };
        let h1 = reg.expected_head().unwrap();
        reg.commit_study(&s1, human_owner(), h1).unwrap();
        let h2 = reg.expected_head().unwrap();
        reg.commit_study(&s2, human_owner(), h2).unwrap();
        (reg, q1, q2)
    }

    fn base_req(q: &Question) -> RegisterRequest {
        let mut known = BTreeMap::new();
        known.insert(question_id(q), q.clone());
        RegisterRequest {
            question: QuestionArg::Spec(q.clone()),
            dist_json: r#"{"Closed":{"Normal":{"mu":32,"sd":2}}}"#.into(),
            rule: RegistrationRule::Strict,
            baseline: Some(BaselineSpec::Persistence {
                last_eligible: ExactQty::new(30, 0, MeasUnit(1)),
            }),
            lead: None,
            procedure: Digest32([0x44; 32]),
            info_set: InputManifestDigest(Digest32([0x11; 32])),
            status_p: None,
            dry_run: false,
            known_questions: known,
        }
    }

    #[test]
    fn register_question_json_and_id() {
        let dir = ScratchDir::new("q-json-id");
        let (mut reg, q1, _) = setup_registry(&dir.0);
        let q_json = String::from_utf8(q1.p8_bytes()).unwrap();
        let q_hex = question_id(&q1).0.to_hex();
        let p_json = parse_question_arg(&q_json).unwrap();
        let p_id = parse_question_arg(&q_hex).unwrap();
        assert_eq!(p_json, QuestionArg::Spec(q1.clone()));
        assert_eq!(p_id, QuestionArg::Id(question_id(&q1)));
        assert_eq!(
            question_id(&q1).0,
            Digest32::derive("FMT-FCST-2/question", &q1.p8_bytes())
        );

        let mut req1 = base_req(&q1);
        req1.question = p_json;
        let out1 = register(&mut reg, &req1, Some(agent_caller())).unwrap();

        let mut req2 = base_req(&q1);
        req2.question = p_id;
        let out2 = register(&mut reg, &req2, Some(agent_caller())).unwrap();
        let v1 = canonical::decode(&out1).unwrap();
        let v2 = canonical::decode(&out2).unwrap();
        assert_eq!(v1.get("id"), v2.get("id"));
        assert_eq!(v1.get("question"), v2.get("question"));
    }

    #[test]
    fn register_question_rejects_miskeyed_metadata_before_writing() {
        let dir = ScratchDir::new("q-wrong-key");
        let (mut reg, q1, q2) = setup_registry(&dir.0);
        // Both questions are rostered. With the wrong lookup, a valid price
        // forecast could otherwise be appended for an auction request.
        let id = question_id(&q2);
        let mut req = base_req(&q2);
        req.question = QuestionArg::Id(id);
        req.known_questions.insert(id, q1.clone());
        let head = reg.expected_head().unwrap();
        for dry_run in [false, true] {
            req.dry_run = dry_run;
            let result = register(&mut reg, &req, Some(agent_caller()));
            assert_eq!(reg.expected_head().unwrap(), head);
            let saved = super::super::inputs::read(reg.base(), "questions", id.0).unwrap();
            assert!(saved.is_none());
            assert_eq!(result.unwrap_err().code(), REF_218);
        }
        let err = resolve_question_arg(&req.question, &req.known_questions).unwrap_err();
        assert_eq!(err.code(), REF_218);
        register(&mut reg, &base_req(&q1), Some(agent_caller())).unwrap();
    }

    #[test]
    fn register_question_by_id_recovers_only_committed_metadata() {
        let dir = ScratchDir::new("q-recovery");
        let (mut reg, q1, _) = setup_registry(&dir.0);
        let id = question_id(&q1);
        let mut req = base_req(&q1);
        req.question = QuestionArg::Id(id);
        req.known_questions.clear();
        // An interrupted write can leave a valid file before the first append.
        super::super::inputs::retain(reg.base(), "questions", id.0, &q1.p8_bytes()).unwrap();
        let err = register(&mut reg, &req, Some(agent_caller())).unwrap_err();
        assert_eq!(err.code(), REF_110);
        let first = register(&mut reg, &base_req(&q1), Some(agent_caller())).unwrap();
        let head = reg.expected_head().unwrap();
        let retry = register(&mut reg, &req, Some(agent_caller())).unwrap();
        assert_eq!(retry, first);
        assert_eq!(reg.expected_head().unwrap(), head);
    }

    #[test]
    fn register_bare_number_239() {
        let dir = ScratchDir::new("bare-239");
        let (mut reg, q1, _) = setup_registry(&dir.0);
        let mut req = base_req(&q1);
        req.dist_json = "42".into();
        let err = register(&mut reg, &req, Some(agent_caller())).unwrap_err();
        assert_eq!(err.code(), REF_239);
        assert_eq!(err.exit().0, 3);
    }

    #[test]
    fn register_zero_scale_239() {
        let dir = ScratchDir::new("zero-scale-239");
        let (mut reg, q1, _) = setup_registry(&dir.0);
        let mut req = base_req(&q1);
        req.dist_json = r#"{"Closed":{"Normal":{"mu":32,"sd":0}}}"#.into();
        let err = register(&mut reg, &req, Some(agent_caller())).unwrap_err();
        assert_eq!(err.code(), REF_239);
        assert_eq!(err.exit().0, 3);
    }

    #[test]
    fn register_dirac_with_basis_ok() {
        let dir = ScratchDir::new("dirac-ok");
        let (mut reg, q1, _) = setup_registry(&dir.0);
        let mut cas = CasStore::open(reg.base()).unwrap();
        let dirac = build_persistence_dirac(
            &mut cas,
            ExactQty::new(31, 0, MeasUnit(1)),
            &q1.source,
            "stated_premise",
        )
        .unwrap();
        let mut req = base_req(&q1);
        req.dist_json = String::from_utf8(
            canonical::encode(&Representation::Closed(dirac).to_canonical_value().unwrap())
                .unwrap(),
        )
        .unwrap();
        let bytes = register(&mut reg, &req, Some(agent_caller())).unwrap();
        let val = canonical::decode(&bytes).unwrap();
        assert_eq!(val.get("lane").and_then(Value::as_str), Some("ttpt.pine_saw"));
    }

    #[test]
    fn register_late_222() {
        let dir = ScratchDir::new("late-222");
        let (mut reg, q1, _) = setup_registry(&dir.0);
        // Case A: Strict rule at target.start() (= t(30)) refuses 222.
        reg.set_ledger_clock(bounds_mirror(t(30)));
        let err = register(&mut reg, &base_req(&q1), Some(agent_caller())).unwrap_err();
        assert_eq!(err.code(), REF_222);
        assert_eq!(err.exit().0, 3);

        // Case B: Availability rule at first_publication.published.lo refuses 222.
        let blob = b"published-outcome";
        let snap = Snapshot::new(
            q1.source.clone(),
            VintageRef {
                source: q1.source.clone(),
                tag: "2026-03".into(),
            },
            ReleaseId("2026-03".into()),
            bounds_mirror(t(95)),
            sha256(blob),
            t(95),
            sha256(b"terms-v1"),
            mirror_principal(),
        )
        .unwrap();
        let snap_id = snap.id();
        let bundle = StagedSnapshotBundle {
            snapshot_bytes: snap.p8_bytes(),
            publisher_blob: blob.to_vec(),
            mirror_receipt: None,
        };
        let submitter = LocalGitReceiveSubmitter {
            seed: WITNESS_SEED,
            commit_id: COMMIT_HEX.into(),
            refname: "refs/heads/snap".into(),
            received: t(95),
        };
        let h = reg.expected_head().unwrap();
        import_snapshot(&mut reg, &bundle, snap_id, h, &submitter).unwrap();
        reg.set_ledger_clock(bounds_mirror(t(95)));
        let mut req_avail = base_req(&q1);
        req_avail.rule = RegistrationRule::Availability;
        let err2 = register(&mut reg, &req_avail, Some(agent_caller())).unwrap_err();
        assert_eq!(err2.code(), REF_222);
        assert_eq!(err2.exit().0, 3);
    }

    #[test]
    fn register_no_baseline_224() {
        let dir = ScratchDir::new("no-base-224");
        let (mut reg, q1, _) = setup_registry(&dir.0);
        let mut req = base_req(&q1);
        req.baseline = None;
        let err = register(&mut reg, &req, Some(agent_caller())).unwrap_err();
        assert_eq!(err.code(), REF_224);
        assert_eq!(err.exit().0, 3);
    }

    #[test]
    fn register_returns_id_and_lane() {
        let dir = ScratchDir::new("id-lane");
        let (mut reg, q1, _) = setup_registry(&dir.0);
        let bytes = register(&mut reg, &base_req(&q1), Some(agent_caller())).unwrap();
        let val = canonical::decode(&bytes).unwrap();
        assert!(val.get("id").and_then(Value::as_str).is_some_and(|s| s.len() == 64));
        assert_eq!(val.get("lane").and_then(Value::as_str), Some("ttpt.pine_saw"));
    }

    #[test]
    fn register_idempotent() {
        let dir = ScratchDir::new("idemp");
        let (mut reg, q1, _) = setup_registry(&dir.0);
        let req = base_req(&q1);
        let b1 = register(&mut reg, &req, Some(agent_caller())).unwrap();
        let h1 = reg.expected_head().unwrap();
        let b2 = register(&mut reg, &req, Some(agent_caller())).unwrap();
        let h2 = reg.expected_head().unwrap();
        assert_eq!(h1, h2);
        let v1 = canonical::decode(&b1).unwrap();
        let v2 = canonical::decode(&b2).unwrap();
        assert_eq!(v1.get("id"), v2.get("id"));

        // Different body on same (study, question, procedure) is stored, but first stays scored.
        let mut req_diff = req.clone();
        req_diff.dist_json = r#"{"Closed":{"Normal":{"mu":35,"sd":3}}}"#.into();
        let b3 = register(&mut reg, &req_diff, Some(agent_caller())).unwrap();
        let v3 = canonical::decode(&b3).unwrap();
        assert_ne!(v1.get("id"), v3.get("id"));
        let sid = reg.studies_for(question_id(&q1), None).unwrap().value[0].0;
        let scored = reg
            .scored_candidate(sid, question_id(&q1), req.procedure)
            .unwrap()
            .value
            .unwrap();
        assert_eq!(Some(scored.0.to_hex().as_str()), v1.get("id").and_then(Value::as_str));
    }

    #[test]
    fn register_no_study_221() {
        let dir = ScratchDir::new("no-study-221");
        let (mut reg, _, _) = setup_registry(&dir.0);
        let unrostered = Question {
            source: SourceId("unknown.src".into()),
            series: SeriesId("unknown.series".into()),
            target: TimeInterval::new(t(30), t(60)).unwrap(),
        };
        let err = register(&mut reg, &base_req(&unrostered), Some(agent_caller())).unwrap_err();
        assert_eq!(err.code(), REF_221);
        assert_eq!(err.exit().0, 3);
        assert!(err.fix_hint().contains("fforest forecast lanes"), "{}", err.fix_hint());
    }

    #[test]
    fn register_fills_from_study() {
        let dir = ScratchDir::new("fills-study");
        let (mut reg, q1, _) = setup_registry(&dir.0);
        register(&mut reg, &base_req(&q1), Some(agent_caller())).unwrap();
        let idx = reg.build_index().unwrap();
        let regs = idx.query(|m| m.get(&CELL_FCST).unwrap().registrations.clone()).value;
        let cand = regs.iter().find(|r| !is_baseline_author(&r.record.author)).unwrap();
        assert_eq!(cand.record.lane, LaneId("ttpt.pine_saw".into()));
        assert_eq!(cand.record.resolver, ResolverId("tx.ttpt.pine_saw".into()));
        assert_eq!(cand.record.window, q1.target_window());
        assert_eq!(cand.record.segment.horizon, Days(30));
    }

    #[test]
    fn register_auction_status_p_239() {
        let dir = ScratchDir::new("auc-239");
        let (mut reg, _, q2) = setup_registry(&dir.0);
        // 1. Missing status_p (live register on auction study) -> 239.
        let req_missing = base_req(&q2);
        let err1 = register(&mut reg, &req_missing, Some(agent_caller())).unwrap_err();
        assert_eq!(err1.code(), REF_239);
        assert_eq!(err1.exit().0, 3);

        // 2. Extra status -> 239.
        let mut req_extra = base_req(&q2);
        req_extra.status_p = Some(vec![
            (AuctionStatus::AwardPriced, Ratio::new(1, 4).unwrap()),
            (AuctionStatus::AwardUnpriced, Ratio::new(1, 4).unwrap()),
            (AuctionStatus::NoAward, Ratio::new(1, 4).unwrap()),
            (AuctionStatus::Withdrawn, Ratio::new(1, 4).unwrap()),
        ]);
        assert_eq!(
            register(&mut reg, &req_extra, Some(agent_caller())).unwrap_err().code(),
            REF_239
        );

        // 3. Sum != 1 -> 239.
        let mut req_sum = base_req(&q2);
        req_sum.status_p = Some(vec![
            (AuctionStatus::AwardPriced, Ratio::new(5, 10).unwrap()),
            (AuctionStatus::NoAward, Ratio::new(2, 10).unwrap()),
            (AuctionStatus::Withdrawn, Ratio::new(1, 10).unwrap()),
        ]);
        assert_eq!(
            register(&mut reg, &req_sum, Some(agent_caller())).unwrap_err().code(),
            REF_239
        );
    }

    #[test]
    fn register_public_tenant() {
        let dir = ScratchDir::new("public-tenant");
        let (mut reg, q1, _) = setup_registry(&dir.0);
        register(&mut reg, &base_req(&q1), Some(agent_caller())).unwrap();
        let idx = reg.build_index().unwrap();
        let regs = idx.query(|m| m.get(&CELL_FCST).unwrap().registrations.clone()).value;
        assert!(regs.iter().all(|r| r.record.world == public_real_world()));
    }

    #[test]
    fn baseline_recognition() {
        let dir = ScratchDir::new("base-rec");
        let (mut reg, q1, _) = setup_registry(&dir.0);
        // Baseline and Reference authors need no baseline of their own.
        let mut req_base = base_req(&q1);
        req_base.baseline = None;
        assert!(
            register(
                &mut reg,
                &req_base,
                Some(Principal::Baseline {
                    id: BaselineId("persistence".into())
                })
            )
            .is_ok()
        );
        assert!(
            register(
                &mut reg,
                &req_base,
                Some(Principal::Reference {
                    institution: InstitutionId("tfs".into()),
                    series: SeriesId("ttpt".into())
                })
            )
            .is_ok()
        );

        // `seasonal` maps to `seasonal-naive`, a Dirac at one season earlier.
        let mut req_seas = base_req(&q1);
        req_seas.baseline = Some(
            parse_baseline_token("seasonal", ExactQty::new(29, 0, MeasUnit(1)), &q1.series)
                .unwrap(),
        );
        register(&mut reg, &req_seas, Some(model_caller())).unwrap();
        let idx = reg.build_index().unwrap();
        let regs = idx.query(|m| m.get(&CELL_FCST).unwrap().registrations.clone()).value;
        assert!(regs.iter().any(|r| {
            r.record.author
                == Principal::Baseline {
                    id: BaselineId("seasonal-naive".into()),
                }
                && matches!(r.record.dist, Representation::Closed(DistSpec::Dirac { .. }))
        }));
    }

    #[test]
    fn baseline_other_question_224() {
        let dir = ScratchDir::new("other-q-224");
        let (mut reg, q1, q2) = setup_registry(&dir.0);
        let mut cas = CasStore::open(reg.base()).unwrap();
        let dirac = build_persistence_dirac(
            &mut cas,
            ExactQty::new(30, 0, MeasUnit(1)),
            &q1.source,
            "c",
        )
        .unwrap();
        // Build a baseline on q2 (wrong question) with the same info_set -> 224!
        let mut wrong_base = reg
            .fill_from_study(
                &q1,
                Representation::Closed(dirac.clone()),
                RegistrationRule::Strict,
                vec![],
                Principal::Baseline {
                    id: BaselineId("persistence".into()),
                },
                Digest32([0x44; 32]),
                InputManifestDigest(Digest32([0x11; 32])),
                None,
            )
            .unwrap();
        wrong_base.question = question_id(&q2);
        let mut req = base_req(&q1);
        req.baseline = Some(BaselineSpec::Explicit(Box::new(wrong_base)));
        let err = register(&mut reg, &req, Some(agent_caller())).unwrap_err();
        assert_eq!(err.code(), REF_224);
        assert_eq!(err.exit().0, 3);

        // Wrong scoring rule on the same question & info_set -> 224!
        let mut wrong_rule_base = reg
            .fill_from_study(
                &q1,
                Representation::Closed(dirac),
                RegistrationRule::Strict,
                vec![],
                Principal::Baseline {
                    id: BaselineId("persistence".into()),
                },
                Digest32([0x44; 32]),
                InputManifestDigest(Digest32([0x11; 32])),
                None,
            )
            .unwrap();
        wrong_rule_base.scoring = ScoringRule::LogDiagnostic;
        let mut req2 = base_req(&q1);
        req2.baseline = Some(BaselineSpec::Explicit(Box::new(wrong_rule_base)));
        let err2 = register(&mut reg, &req2, Some(agent_caller())).unwrap_err();
        assert_eq!(err2.code(), REF_224);
        assert_eq!(err2.exit().0, 3);
    }

    #[test]
    fn register_witness_plain_head() {
        let dir = ScratchDir::new("plain-head");
        let (mut reg, q1, _) = setup_registry(&dir.0);
        let bytes = register(&mut reg, &base_req(&q1), Some(agent_caller())).unwrap();
        let val = canonical::decode(&bytes).unwrap();
        let journal = reg.open_fcst_journal().unwrap();
        let anchor = journal.anchor().unwrap();
        let expected_manifest = witness::head_manifest(&anchor);
        assert_eq!(
            val.get("manifest").and_then(Value::as_str),
            Some(expected_manifest.to_hex().as_str())
        );
    }

    #[test]
    fn due_overdue_rules() {
        let dir = ScratchDir::new("due-rules");
        let (mut reg, q1, _) = setup_registry(&dir.0);
        register(&mut reg, &base_req(&q1), Some(agent_caller())).unwrap();

        // Before target.end (= t(90)): not due yet.
        let before = due(
            &reg,
            &DueRequest {
                now: t(89),
                lane: None,
                auction_lot_dates: BTreeMap::new(),
                info_sets: InfoSetSnapshots::default(),
            },
        )
        .unwrap();
        let v_before = canonical::decode(&before).unwrap();
        assert!(v_before.get("slots").unwrap().as_array().unwrap().is_empty());

        // At t(100): due (90 <= 100), expected_available = [90+46, 90+72] = [136, 162], NOT overdue.
        let at_due = due(
            &reg,
            &DueRequest {
                now: t(100),
                lane: None,
                auction_lot_dates: BTreeMap::new(),
                info_sets: InfoSetSnapshots::default(),
            },
        )
        .unwrap();
        let text_due = String::from_utf8(at_due.clone()).unwrap();
        assert!(!text_due.contains("\"available\""));
        let v_due = canonical::decode(&at_due).unwrap();
        let slots = v_due.get("slots").unwrap().as_array().unwrap();
        assert_eq!(slots.len(), 2);
        assert_eq!(slots[0].get("overdue"), Some(&Value::Bool(false)));
        let ea = slots[0].get("expected_available").unwrap();
        assert_eq!(ea.get("lo"), Some(&t(136).to_value()));
        assert_eq!(ea.get("hi"), Some(&t(162).to_value()));

        // Past upper bound (t(163) > t(162)): overdue == true.
        let at_overdue = due(
            &reg,
            &DueRequest {
                now: t(163),
                lane: None,
                auction_lot_dates: BTreeMap::new(),
                info_sets: InfoSetSnapshots::default(),
            },
        )
        .unwrap();
        let v_over = canonical::decode(&at_overdue).unwrap();
        assert_eq!(
            v_over.get("slots").unwrap().as_array().unwrap()[0].get("overdue"),
            Some(&Value::Bool(true))
        );
    }

    #[test]
    fn verbs_return_p8_bytes() {
        let dir = ScratchDir::new("p8-bytes");
        let (mut reg, q1, _) = setup_registry(&dir.0);
        let b_reg = register(&mut reg, &base_req(&q1), Some(agent_caller())).unwrap();
        assert_eq!(canonical::encode(&canonical::decode(&b_reg).unwrap()).unwrap(), b_reg);

        let b_due = due(
            &reg,
            &DueRequest {
                now: t(100),
                lane: None,
                auction_lot_dates: BTreeMap::new(),
                info_sets: InfoSetSnapshots::default(),
            },
        )
        .unwrap();
        assert_eq!(canonical::encode(&canonical::decode(&b_due).unwrap()).unwrap(), b_due);

        let b_led = ledger(&reg, &LedgerRequest::default()).unwrap();
        assert_eq!(canonical::encode(&canonical::decode(&b_led).unwrap()).unwrap(), b_led);
    }

    #[test]
    fn resolve_mirror_only() {
        let dir = ScratchDir::new("resolve-mirror");
        let (mut reg, q1, _) = setup_registry(&dir.0);
        register(&mut reg, &base_req(&q1), Some(agent_caller())).unwrap();

        // 1. Unpinned / absent snapshot -> 258 (exit 6).
        let err_unpinned = resolve(
            &mut reg,
            &ResolveRequest {
                question: q1.clone(),
                dry_run: true,
                confirm: None,
            },
        )
        .unwrap_err();
        assert_eq!(err_unpinned.code(), REF_258);
        assert_eq!(err_unpinned.exit().0, 6);

        // 2. Agent-originated outcome row inside a snapshot -> 256 (exit 3).
        let bad_payload = SnapshotPayload {
            rows: vec![SnapshotOutcomeRow {
                series: q1.series.clone(),
                valid: q1.target,
                product: OutcomeProductRecord {
                    product_id: "ttpt-pine-saw".into(),
                    source_key: q1.source.as_str().into(),
                    method: EvidenceMethod::AdministrativeReport,
                    measurand: sample_measurand(),
                    evalid: None,
                },
                row_state: RowState::Emitted,
                value: Some(ExactQty::new(33, 0, MeasUnit(1))),
                auction_status: None,
                auction_price: None,
                origin: agent_caller(),
            }],
        };
        let blob = bad_payload.p8_bytes().unwrap();
        let snap = Snapshot::new(
            q1.source.clone(),
            VintageRef {
                source: q1.source.clone(),
                tag: "2026-04".into(),
            },
            ReleaseId("2026-04".into()),
            bounds_mirror(t(100)),
            sha256(&blob),
            t(100),
            sha256(b"terms-v1"),
            mirror_principal(),
        )
        .unwrap();
        let snap_id = snap.id();
        let bundle = StagedSnapshotBundle {
            snapshot_bytes: snap.p8_bytes(),
            publisher_blob: blob,
            mirror_receipt: None,
        };
        let submitter = LocalGitReceiveSubmitter {
            seed: WITNESS_SEED,
            commit_id: COMMIT_HEX.into(),
            refname: "refs/heads/snap".into(),
            received: t(100),
        };
        let h = reg.expected_head().unwrap();
        import_snapshot(&mut reg, &bundle, snap_id, h, &submitter).unwrap();

        let err_agent = resolve(
            &mut reg,
            &ResolveRequest {
                question: q1,
                dry_run: true,
                confirm: None,
            },
        )
        .unwrap_err();
        assert_eq!(err_agent.code(), REF_256);
        assert_eq!(err_agent.exit().0, 3);
    }

    #[test]
    fn ledger_joins_witness_at_read() {
        let dir = ScratchDir::new("ledger-join");
        let (mut reg, q1, _) = setup_registry(&dir.0);
        let mut req = base_req(&q1);
        req.info_set = InputManifestDigest(super::super::bootchain::info_set_digest(&[]).unwrap());
        register(&mut reg, &req, Some(agent_caller())).unwrap();

        // Before witnessing: eligibility is ineligible (225), witness is null.
        let b1 = ledger(&reg, &LedgerRequest::default()).unwrap();
        let v1 = canonical::decode(&b1).unwrap();
        let r1 = &v1.get("records").unwrap().as_array().unwrap()[0];
        assert_eq!(r1.get("eligibility").and_then(Value::as_str), Some("ineligible"));
        assert_eq!(r1.get("witness"), Some(&Value::Null));

        // Commit a valid GitReceive WitnessReceipt at t(15) < target.start (t(30)).
        let mut journal = reg.open_fcst_journal().unwrap();
        let head = journal.head().unwrap().unwrap();
        let anchor = journal.anchor().unwrap();
        let manifest = witness::head_manifest(&anchor);
        let tok = GitReceiveToken::sign_with_seed(
            &WITNESS_SEED,
            manifest,
            COMMIT_HEX,
            "refs/heads/fcst",
            t(15),
        )
        .unwrap();
        let receipt = WitnessReceipt {
            head: anchor.clone(),
            manifest,
            witness: WitnessKind::GitReceive,
            token: tok.encode().unwrap(),
            at: bounds_witness(t(15)),
        };
        let mut cas = CasStore::open(reg.base()).unwrap();
        let (_, wrec) = prepare_witness_record(
            &mut cas,
            &receipt,
            CELL_FCST,
            head.epoch(),
            head.seq() + 1,
            head.digest(),
        )
        .unwrap();
        journal
            .append(head.expected(), &anchor, &[wrec], |_| Ok(()))
            .unwrap();

        // After witnessing: ledger read joins the witness receipt and computes eligible!
        let b2 = ledger(&reg, &LedgerRequest::default()).unwrap();
        let v2 = canonical::decode(&b2).unwrap();
        let r2 = &v2.get("records").unwrap().as_array().unwrap()[0];
        assert_eq!(r2.get("eligibility").and_then(Value::as_str), Some("eligible"));
        assert!(r2.get("witness").and_then(Value::as_str).is_some());
    }

    #[test]
    fn verbs_rows_m0_valid() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .ancestors()
            .nth(2)
            .unwrap();
        let raw = fs::read(root.join("registries/verbs.toml")).unwrap();
        let doc = registry::parse("registries/verbs.toml", &raw).unwrap();
        let verbs = doc
            .root
            .get("verb")
            .and_then(|v| match v {
                registry::Value::Array(a) => Some(a),
                _ => None,
            })
            .unwrap();

        let find = |name: &str| {
            verbs
                .iter()
                .find_map(|v| match v {
                    registry::Value::Table(t) => {
                        if matches!(t.get("name"), Some(registry::Value::Str(s)) if s == name) {
                            Some(t)
                        } else {
                            None
                        }
                    }
                    _ => None,
                })
                .unwrap_or_else(|| panic!("missing verb row `{name}`"))
        };

        for (name, kind, lat, timeout, pag, dry, confirm, mcp_cluster) in [
            ("forecast due", "read", "fast_sync", 10, true, "n/a", false, "forecast.read"),
            ("forecast ledger", "read", "fast_sync", 10, true, "n/a", false, "forecast.read"),
            ("forecast register", "commit", "bounded_sync", 30, false, "available", false, "forecast.act"),
            ("forecast resolve", "commit", "bounded_sync", 30, false, "available", true, "forecast.act"),
        ] {
            let row = find(name);
            assert_eq!(row.get("cluster"), Some(&registry::Value::Str("forecast".into())), "{name}");
            assert_eq!(row.get("milestone"), Some(&registry::Value::Str("M0".into())), "{name}");
            assert_eq!(row.get("kind"), Some(&registry::Value::Str(kind.into())), "{name}");
            assert_eq!(row.get("action_class"), Some(&registry::Value::Str(String::new())), "{name}");
            assert_eq!(row.get("latency_class"), Some(&registry::Value::Str(lat.into())), "{name}");
            assert_eq!(row.get("default_timeout_s"), Some(&registry::Value::Int(timeout)), "{name}");
            assert_eq!(row.get("pagination_supported"), Some(&registry::Value::Bool(pag)), "{name}");
            assert_eq!(row.get("dry_run"), Some(&registry::Value::Str(dry.into())), "{name}");
            assert_eq!(row.get("confirm_digest_required"), Some(&registry::Value::Bool(confirm)), "{name}");
            let Some(registry::Value::Table(mcp)) = row.get("mcp") else {
                panic!("{name}: missing [verb.mcp]");
            };
            assert_eq!(mcp.get("cluster"), Some(&registry::Value::Str(mcp_cluster.into())), "{name}");
        }

        // Verify `forecast register` carries --question, --dist, --rule, --baseline, --lead with grant_flag = false.
        let reg_row = find("forecast register");
        let Some(registry::Value::Array(args)) = reg_row.get("arg") else {
            panic!("forecast register missing [[verb.arg]]");
        };
        let mut arg_names = Vec::new();
        for a in args {
            let registry::Value::Table(t) = a else {
                panic!("arg not table");
            };
            assert_eq!(t.get("grant_flag"), Some(&registry::Value::Bool(false)));
            if let Some(registry::Value::Str(s)) = t.get("name") {
                arg_names.push(s.as_str());
            }
        }
        for req_arg in ["--question", "--dist", "--rule", "--baseline", "--lead"] {
            assert!(arg_names.contains(&req_arg), "missing {req_arg} in {arg_names:?}");
        }
    }
}

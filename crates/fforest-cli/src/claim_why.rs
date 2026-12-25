#![forbid(unsafe_code)]
//! §29.8 `fforest claim why <claim>` and `fforest claim trace <claim>` shared lazy provenance
//! DAG walker, NL-2 weakest-input analyzer, confidentiality-redacted trace emitter, cheapest-move
//! `next_actions` selector, and budgeted cursor pagination (`BD-311`, Layer U; `B3D-WP-09-02`,
//! `B3D-WP-09-34`, `B3D-WP-09-35`, `B3D-FINAL-29`).

use crate::envelope::{
    AnchorView, CeilingId, ClaimTrace, ClaimWhy, Cursor, CursorBody, CursorStore, Data, Envelope,
    Epistemic, Omitted, Page, TraceNode, WhyStep, WorldView,
};
use crate::next_actions::{
    ActionSuggestion, Clearance, NextActionRegistry, render_next_actions,
};
use fforest_claim::claim::assess::ClaimAssessment;
use fforest_claim::claim::evidence::{EdgeKind, meet as nl2_meet};
use fforest_claim::claim::state::KnowledgeState;
use fforest_claim::claim::{Claim, ClaimCard};
use fforest_core::canonical::{self, Canonical, Value};
use fforest_core::ids::{
    BuildDigest, ClaimId, Digest32, SchemaId, SectionId, VerbId, WorldKind,
};
use fforest_core::lift::hash::hash_bytes;
use fforest_core::refusal::{
    Arg, CommandRef, ExitCode, Milestone, REF_110, REF_114, REF_216, REF_218, Refusal,
    RefusalCode, VerbKind,
};
use fforest_core::units::{Color, EvidenceClass};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

#[derive(Clone, Debug, Eq, PartialEq)]
struct ClaimExplainRefusalInner {
    code: RefusalCode,
    exit: ExitCode,
    what: String,
    where_: String,
    fix_cmd: Option<CommandRef>,
    fix_hint: String,
}

/// Structured refusal returned by `claim why` and `claim trace`, preserving per-instance
/// teaching details (`wrong_kind_110`, `absent_claim_refuses_110`) alongside catalogue refusals.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ClaimExplainRefusal {
    inner: Box<ClaimExplainRefusalInner>,
}

impl ClaimExplainRefusal {
    pub fn usage(
        where_: impl Into<String>,
        what: impl Into<String>,
        fix_cmd: Option<CommandRef>,
        fix_hint: impl Into<String>,
    ) -> Self {
        Self {
            inner: Box::new(ClaimExplainRefusalInner {
                code: REF_110,
                exit: ExitCode(2),
                what: what.into(),
                where_: where_.into(),
                fix_cmd,
                fix_hint: fix_hint.into(),
            }),
        }
    }

    pub fn code(&self) -> RefusalCode {
        self.inner.code
    }

    pub fn exit(&self) -> ExitCode {
        self.inner.exit
    }

    pub fn what(&self) -> &str {
        &self.inner.what
    }

    pub fn where_(&self) -> &str {
        &self.inner.where_
    }

    pub fn fix_cmd(&self) -> Option<&CommandRef> {
        self.inner.fix_cmd.as_ref()
    }

    pub fn fix_hint(&self) -> &str {
        &self.inner.fix_hint
    }
}

impl From<Refusal> for ClaimExplainRefusal {
    fn from(r: Refusal) -> Self {
        Self {
            inner: Box::new(ClaimExplainRefusalInner {
                code: r.code(),
                exit: r.exit(),
                what: r.what().to_owned(),
                where_: r.where_().as_str().to_owned(),
                fix_cmd: r.fix_cmd().cloned(),
                fix_hint: r.fix_hint().to_owned(),
            }),
        }
    }
}

impl fmt::Display for ClaimExplainRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} (exit {}) at {}: {}",
            self.inner.code, self.inner.exit.0, self.inner.where_, self.inner.what
        )
    }
}

impl std::error::Error for ClaimExplainRefusal {}

/// Fixed NL-2 explanation string carried in `ClaimWhy.class_rule`.
pub const CLASS_RULE_TEXT: &str =
    "NL-2: meet of Value and Selection input evidence classes with the transform TransformCap (Audit edges excluded)";

/// Fixed NL-1 explanation string carried in `ClaimWhy.color_rule`.
pub const COLOR_RULE_TEXT: &str =
    "NL-1: Verified > Validated > Estimated; composition never ranks above the weaker operand";

/// Latency rank for cheapest-move ordering (`B3D-WP-09-35`): `fast_sync` < `bounded_sync` < `async_job`.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum LatencyRank {
    FastSync = 0,
    BoundedSync = 1,
    AsyncJob = 2,
}

/// Candidate producing verb for cheapest-move selection (`B3D-WP-09-35`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ProducerCandidate {
    pub verb: &'static str,
    pub latency: LatencyRank,
    pub suggestion: ActionSuggestion,
}

/// Decided `FMT-VERBS-1` metadata for `claim why` and `claim trace` (`B3D-WP-09-02`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ClaimExplainRowSpec {
    pub name: &'static str,
    pub milestone: Milestone,
    pub cluster: &'static str,
    pub kind: VerbKind,
    pub pagination_supported: bool,
    pub arg_name: &'static str,
    pub arg_id_kind: &'static str,
    pub id_discovery_claim: &'static str,
    pub mcp_profile: &'static str,
}

/// Canonical `B3D-WP-09-02` row specification for `claim why`.
pub const CLAIM_WHY_ROW: ClaimExplainRowSpec = ClaimExplainRowSpec {
    name: "claim why",
    milestone: Milestone::M1,
    cluster: "claim",
    kind: VerbKind::Explain,
    pagination_supported: false,
    arg_name: "<claim>",
    arg_id_kind: "ClaimId",
    id_discovery_claim: "brief stand",
    mcp_profile: "core",
};

/// Canonical `B3D-WP-09-02` row specification for `claim trace`.
pub const CLAIM_TRACE_ROW: ClaimExplainRowSpec = ClaimExplainRowSpec {
    name: "claim trace",
    milestone: Milestone::M1,
    cluster: "claim",
    kind: VerbKind::Explain,
    pagination_supported: true,
    arg_name: "<claim>",
    arg_id_kind: "ClaimId",
    id_discovery_claim: "brief stand",
    mcp_profile: "core",
};

/// One stored claim paired with its dated assessment and optional producer metadata.
#[derive(Clone, Debug)]
pub struct StoredClaimNode {
    pub claim: Claim,
    pub assessment: ClaimAssessment,
    pub producers: Vec<ProducerCandidate>,
}

/// Lazy `CELL-CLAIM` + `FMT-CAS-1` store trait consumed by `walk_provenance_dag`.
pub trait ClaimDagStore {
    fn get_claim(&self, id: ClaimId) -> Option<&StoredClaimNode>;
    fn get_cas_bytes(&self, root: Digest32) -> Option<Vec<u8>>;
    fn resolve_prefix(&self, hex_prefix: &str) -> Vec<ClaimId>;
}

/// In-memory `CELL-CLAIM` + CAS fixture store backing unit, property, and E2E tests.
#[derive(Clone, Debug, Default)]
pub struct MemClaimDagStore {
    pub claims: BTreeMap<ClaimId, StoredClaimNode>,
    pub cas: BTreeMap<Digest32, Vec<u8>>,
}

impl MemClaimDagStore {
    pub fn insert_claim(&mut self, node: StoredClaimNode, spill: Option<Vec<u8>>) {
        if let (Some(root), Some(bytes)) = (node.claim.provenance.cas_edges(), spill) {
            self.cas.insert(root, bytes);
        }
        self.claims.insert(node.claim.id, node);
    }
}

impl ClaimDagStore for MemClaimDagStore {
    fn get_claim(&self, id: ClaimId) -> Option<&StoredClaimNode> {
        self.claims.get(&id)
    }

    fn get_cas_bytes(&self, root: Digest32) -> Option<Vec<u8>> {
        self.cas.get(&root).cloned()
    }

    fn resolve_prefix(&self, hex_prefix: &str) -> Vec<ClaimId> {
        self.claims
            .keys()
            .copied()
            .filter(|id| id.0.to_hex().starts_with(hex_prefix))
            .collect()
    }
}

fn prefix_kind_name(prefix: &str) -> &'static str {
    match prefix {
        "C" | "CLM" => "ClaimId",
        "FC" => "ForecastId",
        "LB" => "LandbaseId",
        "STD" => "StandId",
        "PLN" => "PlanDigest",
        "OCC" => "OccurrenceId",
        "JOB" => "JobId",
        "EFF" => "EffectDigest",
        _ => "UnknownId",
    }
}

/// Parse `<claim>` CLI argument (`C-<hex>=12..64`, `B3D-WP-01a-05`, `B3D-FINAL-29`).
///
/// - Wrong ID prefix (e.g. `FC-...`) refuses `FFOREST-REF-110` (exit 2) naming both the supplied
///   kind (`ForecastId`) and expected `ClaimId`.
/// - Well-formed `C-` ID absent from `CELL-CLAIM` refuses `FFOREST-REF-110` (exit 2) naming the
///   ID with `fix_cmd = fforest brief stand`.
pub fn resolve_claim_id_arg<S: ClaimDagStore>(
    raw: &str,
    store: &S,
) -> Result<ClaimId, ClaimExplainRefusal> {
    let Some((prefix, hex)) = raw.split_once('-') else {
        return Err(ClaimExplainRefusal::usage(
            "claim.id",
            format!("malformed claim id `{raw}`; expected ClaimId `C-<hex>`"),
            None,
            "Supply a ClaimId prefixed with `C-` and at least 12 hex digits.",
        ));
    };
    if prefix != "C" {
        let got_kind = prefix_kind_name(prefix);
        return Err(ClaimExplainRefusal::usage(
            "claim.id",
            format!(
                "wrong id kind `{got_kind}` for `{raw}`; expected `ClaimId` (prefix `C-`)"
            ),
            None,
            "Expected ClaimId (`C-<hex>`); use `fforest brief stand` to discover claim IDs.",
        ));
    }
    if hex.len() < 12 || hex.len() > 64 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(ClaimExplainRefusal::usage(
            "claim.id",
            format!(
                "invalid ClaimId digest prefix `{raw}`; require unique >= 12 hex digits"
            ),
            None,
            "Provide at least 12 lowercase hex characters after `C-`.",
        ));
    }
    let lower = hex.to_ascii_lowercase();
    let matches = store.resolve_prefix(&lower);
    match matches.len() {
        1 => Ok(matches[0]),
        0 => {
            // B3D-FINAL-29: well-formed absent ClaimId -> 110/2 naming the id with fix_cmd `brief stand`.
            let fix = CommandRef {
                verb: VerbId(CLAIM_WHY_ROW.id_discovery_claim.to_owned()),
                argv: Vec::new(),
            };
            Err(ClaimExplainRefusal::usage(
                "claim.id",
                format!("claim `{raw}` not found in CELL-CLAIM at this anchor"),
                Some(fix),
                "Discover available claim IDs with `fforest brief stand`.",
            ))
        }
        _ => Err(ClaimExplainRefusal::usage(
            "claim.id",
            format!("ambiguous ClaimId prefix `{raw}` matches multiple claims"),
            None,
            "Provide a longer hex prefix to disambiguate the ClaimId.",
        )),
    }
}

/// One node visited during the shared depth-first provenance DAG walk.
#[derive(Clone, Debug, PartialEq)]
pub struct WalkedNode {
    pub trace: TraceNode,
    pub class_edges: Vec<ClaimId>,
    pub producers: Vec<ProducerCandidate>,
}

/// Complete output of the shared provenance DAG walk consumed by BOTH `claim why` and `claim trace`.
#[derive(Clone, Debug, PartialEq)]
pub struct ProvenanceWalk {
    pub root_id: ClaimId,
    pub root_card: ClaimCard,
    pub root_uu: Vec<fforest_claim::uu::UuTerm>,
    pub nodes: Vec<WalkedNode>,
}

/// Shared lazy depth-first provenance DAG walk (`BD-311`, `why_and_trace_share_walk`).
///
/// - Enforces root read guards: world mismatch refuses `114` (exit 3); unreadable root refuses
///   `216` (exit 3).
/// - Visits each `ClaimId` once in deterministic stored edge order (expanding `cas_edges` from
///   CAS when >64 inputs).
/// - Redacts any unreadable ancestor (`redacted: true`, id & class only, no parents walked).
pub fn walk_provenance_dag<S: ClaimDagStore>(
    root_id: ClaimId,
    caller_world: &WorldKind,
    clearance: &Clearance,
    store: &S,
) -> Result<ProvenanceWalk, ClaimExplainRefusal> {
    let Some(root_rec) = store.get_claim(root_id) else {
        let raw = format!("C-{}", root_id.0.to_hex());
        let fix = CommandRef {
            verb: VerbId(CLAIM_WHY_ROW.id_discovery_claim.to_owned()),
            argv: Vec::new(),
        };
        return Err(ClaimExplainRefusal::usage(
            "claim.id",
            format!("claim `{raw}` not found in CELL-CLAIM at this anchor"),
            Some(fix),
            "Discover available claim IDs with `fforest brief stand`.",
        ));
    };

    // Root read guards (BD-051): 114 world mismatch, 216 redacted root.
    if &root_rec.claim.world != caller_world {
        return Err(Refusal::at(REF_114, "claim.why.world").expect("114").into());
    }
    if !clearance.can_read(&root_rec.claim.confidentiality) {
        return Err(Refusal::at(REF_216, "claim.why.clearance").expect("216").into());
    }

    let root_card = ClaimCard::render(&root_rec.claim, &root_rec.assessment);
    let root_uu = root_rec.claim.uu.clone().into_iter().collect();

    let mut visited = BTreeSet::new();
    let mut nodes = Vec::new();
    dfs_visit(root_id, clearance, store, &mut visited, &mut nodes)?;

    Ok(ProvenanceWalk {
        root_id,
        root_card,
        root_uu,
        nodes,
    })
}

fn dfs_visit<S: ClaimDagStore>(
    id: ClaimId,
    clearance: &Clearance,
    store: &S,
    visited: &mut BTreeSet<ClaimId>,
    out: &mut Vec<WalkedNode>,
) -> Result<(), ClaimExplainRefusal> {
    if !visited.insert(id) {
        return Ok(());
    }
    let Some(rec) = store.get_claim(id) else {
        return Ok(());
    };

    // B3D-WP-09-35: unreadable ancestor -> redacted node (id and class only); parents NOT walked!
    if !clearance.can_read(&rec.claim.confidentiality) {
        out.push(WalkedNode {
            trace: TraceNode {
                id,
                class: rec.claim.evidence().clone(),
                color: None,
                state: None,
                parents: Vec::new(),
                redacted: true,
            },
            class_edges: Vec::new(),
            producers: Vec::new(),
        });
        return Ok(());
    }

    let spill_bytes = match rec.claim.provenance.cas_edges() {
        Some(cas_root) => {
            let bytes = store
                .get_cas_bytes(cas_root)
                .ok_or_else(|| Refusal::at(REF_218, "claim.why.cas_edges_missing").expect("218"))?;
            Some(bytes)
        }
        None => None,
    };
    let resolved = rec
        .claim
        .provenance
        .resolve(spill_bytes.as_deref())
        .map_err(|_| Refusal::at(REF_218, "claim.why.provenance_resolve").expect("218"))?;

    let parents: Vec<ClaimId> = resolved.edges().iter().map(|e| e.input).collect();
    let class_edges: Vec<ClaimId> = resolved
        .edges()
        .iter()
        .filter(|e| e.kind != EdgeKind::Audit)
        .map(|e| e.input)
        .collect();

    let color: Option<Color> = Some(rec.assessment.color().clone());
    let state: Option<KnowledgeState> = Some(rec.assessment.state());

    out.push(WalkedNode {
        trace: TraceNode {
            id,
            class: rec.claim.evidence().clone(),
            color,
            state,
            parents: parents.clone(),
            redacted: false,
        },
        class_edges,
        producers: rec.producers.clone(),
    });

    for parent_id in parents {
        dfs_visit(parent_id, clearance, store, visited, out)?;
    }
    Ok(())
}

/// Numeric rank of an [`EvidenceClass`] in the NL-2 partial order (lower = weaker).
pub fn nl2_rank(class: &EvidenceClass) -> u8 {
    match class {
        EvidenceClass::Assertion => 0,
        EvidenceClass::Assumed => 1,
        EvidenceClass::ModelledUncalibrated
        | EvidenceClass::Transferred { .. }
        | EvidenceClass::Elicited => 2,
        EvidenceClass::ModelledCalibrated => 3,
        EvidenceClass::Derived => 4,
        EvidenceClass::Measured => 5,
    }
}

/// Find the weakest Value/Selection ancestor path `[root, ..., weakest]` and its class (`BD-311`).
///
/// Audit edges are strictly ignored so removing or adding an Audit edge never changes the
/// weakest input or explained class (`audit_edge_does_not_set_class`).
pub fn find_weakest_step(walk: &ProvenanceWalk) -> (WhyStep, Vec<ProducerCandidate>) {
    let by_id: BTreeMap<ClaimId, &WalkedNode> =
        walk.nodes.iter().map(|n| (n.trace.id, n)).collect();

    // Compute NL-2 meet over all reachable Value/Selection nodes to guarantee soundness.
    let mut best_path: Vec<ClaimId> = vec![walk.root_id];
    let mut best_class: EvidenceClass = walk.root_card.class().clone();
    let mut best_producers: Vec<ProducerCandidate> = by_id
        .get(&walk.root_id)
        .map(|n| n.producers.clone())
        .unwrap_or_default();

    let mut stack: Vec<(ClaimId, Vec<ClaimId>)> = vec![(walk.root_id, vec![walk.root_id])];
    let mut seen_paths = BTreeSet::new();
    while let Some((cur, path)) = stack.pop() {
        if !seen_paths.insert(cur) {
            continue;
        }
        let Some(node) = by_id.get(&cur) else {
            continue;
        };
        let cur_rank = nl2_rank(&node.trace.class);
        let best_rank = nl2_rank(&best_class);
        // Prefer strictly weaker rank, or deeper input achieving the same lowest rank.
        if cur_rank < best_rank
            || (cur_rank == best_rank
                && (path.len() > best_path.len()
                    || (path.len() == best_path.len() && cur.0.0 < best_path.last().unwrap().0.0)))
        {
            best_class = node.trace.class.clone();
            best_path = path.clone();
            best_producers = node.producers.clone();
        }
        // Push in reverse stored order so DFS pops earliest stored edge first.
        for &parent in node.class_edges.iter().rev() {
            if !path.contains(&parent) {
                let mut next_path = path.clone();
                next_path.push(parent);
                stack.push((parent, next_path));
            }
        }
    }

    // Verify NL-2 meet across all Value/Selection reachable nodes (handles distinct braced classes
    // meeting at ModelledUncalibrated).
    let mut nl2_overall = walk.root_card.class().clone();
    for id in &seen_paths {
        if let Some(n) = by_id.get(id) {
            nl2_overall = nl2_meet(&nl2_overall, &n.trace.class);
        }
    }
    if nl2_rank(&nl2_overall) < nl2_rank(&best_class) {
        best_class = nl2_overall;
    }

    let weakest_id = *best_path.last().unwrap_or(&walk.root_id);
    (
        WhyStep {
            id: weakest_id,
            class: best_class,
            path: best_path,
        },
        best_producers,
    )
}

/// Select the cheapest move among `producers`: lowest [`LatencyRank`], then canonical verb name
/// (`B3D-WP-09-35`), and render ONLY via `BD-305`'s registry-template renderer (`ADR-SURF-04`).
pub fn select_cheapest_next_actions(
    mut producers: Vec<ProducerCandidate>,
    reg: &NextActionRegistry,
    clearance: &Clearance,
) -> Vec<crate::envelope::NextAction> {
    producers.sort_by(|a, b| a.latency.cmp(&b.latency).then_with(|| a.verb.cmp(b.verb)));
    for cand in producers {
        let rendered = render_next_actions(&[cand.suggestion], reg, clearance, false);
        if !rendered.is_empty() {
            return rendered;
        }
    }
    Vec::new()
}

/// Execute `fforest claim why <claim>` and emit an `FMT-ENV-1` envelope (`Data::Why(ClaimWhy)`).
pub fn execute_claim_why<S: ClaimDagStore>(
    raw_id: &str,
    world: &WorldKind,
    anchor: AnchorView,
    clearance: &Clearance,
    reg: &NextActionRegistry,
    store: &S,
) -> Result<Envelope, ClaimExplainRefusal> {
    let root_id = resolve_claim_id_arg(raw_id, store)?;
    let walk = walk_provenance_dag(root_id, world, clearance, store)?;
    let (weakest, producers) = find_weakest_step(&walk);
    let next_actions = select_cheapest_next_actions(producers, reg, clearance);

    let payload = ClaimWhy {
        root: walk.root_card,
        weakest,
        class_rule: CLASS_RULE_TEXT.to_owned(),
        color_rule: COLOR_RULE_TEXT.to_owned(),
        uu: walk.root_uu,
    };

    let mut env = Envelope::ok(
        VerbId(CLAIM_WHY_ROW.name.to_owned()),
        SchemaId(CLAIM_WHY_ROW.name.to_owned()),
        WorldView::from_kind(world),
        anchor,
        Data::Why(Box::new(payload)),
        Epistemic::empty_data(CeilingId::new("M1").expect("M1")),
    );
    env.next_actions = next_actions;
    Ok(env)
}

/// Request options for `fforest claim trace <claim>`.
#[derive(Clone, Debug)]
pub struct ClaimTraceRequest {
    pub raw_id: String,
    pub world: WorldKind,
    pub anchor: AnchorView,
    pub build: BuildDigest,
    pub view_digest: Digest32,
    pub budget_bytes: u32,
    pub resume_cursor: Option<Cursor>,
}

/// Execute `fforest claim trace <claim>` with deterministic DFS order and `--budget-bytes`
/// clipping + cursor pagination (`Data::Trace(ClaimTrace)`, `B3D-WP-09-35`).
pub fn execute_claim_trace<S: ClaimDagStore>(
    req: &ClaimTraceRequest,
    clearance: &Clearance,
    store: &S,
    cursors: &mut CursorStore,
) -> Result<Envelope, ClaimExplainRefusal> {
    let root_id = resolve_claim_id_arg(&req.raw_id, store)?;
    let walk = walk_provenance_dag(root_id, &req.world, clearance, store)?;
    let query_digest =
        Digest32(hash_bytes(format!("claim trace {}", root_id.0.to_hex()).as_bytes()).0);

    let mut start_idx = 0usize;
    if let Some(cursor) = req.resume_cursor {
        let body = cursors
            .resume(
                true,
                cursor,
                query_digest,
                req.anchor.data_hash,
                req.build,
                req.view_digest,
            )
            .map_err(|code| {
                ClaimExplainRefusal::from(
                    Refusal::at(code, "claim.trace.cursor").expect("cursor refusal"),
                )
            })?;
        if let Some(pos) = walk
            .nodes
            .iter()
            .position(|n| n.trace.id.0.to_hex() == body.last_key)
        {
            start_idx = pos + 1;
        } else {
            return Err(Refusal::at(REF_110, "claim.trace.cursor_key").expect("110").into());
        }
    }

    let total = walk.nodes.len() as u64;
    let mut emitted = Vec::new();
    let mut bytes_used = 0u32;
    let mut omitted_bytes = 0u32;

    for node in walk.nodes.iter().skip(start_idx) {
        let est = canonical::encode(&Value::Array(vec![
            node.trace.id.0.to_value(),
            Value::Bool(node.trace.redacted),
            Value::Int(node.trace.parents.len() as i128),
        ]))
        .map_or(128, |b| b.len() as u32)
            .saturating_add(96);
        if emitted.is_empty() || bytes_used.saturating_add(est) <= req.budget_bytes {
            emitted.push(node.trace.clone());
            bytes_used = bytes_used.saturating_add(est);
        } else {
            omitted_bytes = omitted_bytes.saturating_add(est);
        }
    }

    let truncated = start_idx + emitted.len() < walk.nodes.len();
    let next_cursor = if truncated {
        let last_key = emitted
            .last()
            .map(|n| n.id.0.to_hex())
            .unwrap_or_default();
        let cur = cursors
            .store(CursorBody {
                query_digest,
                anchor: req.anchor.data_hash,
                build: req.build,
                view: req.view_digest,
                last_key,
            })
            .map_err(|_| Refusal::at(REF_218, "claim.trace.cursor_store").expect("218"))?;
        Some(cur)
    } else {
        None
    };

    let omitted = if truncated {
        vec![Omitted {
            name: SectionId("trace_nodes".to_owned()),
            bytes: omitted_bytes,
            drilldown: CommandRef {
                verb: VerbId(CLAIM_TRACE_ROW.name.to_owned()),
                argv: vec![
                    Arg::new(format!("C-{}", root_id.0.to_hex())).expect("arg"),
                    Arg::new("--cursor".to_owned()).expect("arg"),
                    Arg::new(
                        next_cursor
                            .map(|c| c.0.to_hex())
                            .unwrap_or_default(),
                    )
                    .expect("arg"),
                ],
            },
        }]
    } else {
        Vec::new()
    };

    let mut env = Envelope::ok(
        VerbId(CLAIM_TRACE_ROW.name.to_owned()),
        SchemaId(CLAIM_TRACE_ROW.name.to_owned()),
        WorldView::from_kind(&req.world),
        req.anchor.clone(),
        Data::Trace(ClaimTrace {
            root: root_id,
            nodes: emitted.clone(),
        }),
        Epistemic::empty_data(CeilingId::new("M1").expect("M1")),
    );
    env.pagination = Some(Page {
        total,
        returned: emitted.len() as u32,
        truncated,
        next_cursor,
        budget_bytes: req.budget_bytes,
        bytes_used,
        omitted,
    });
    Ok(env)
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use crate::next_actions::{NextActionVerbRow, TypedValue, TypedValueBinding};
    use fforest_claim::claim::assess::{
        AssessAt, AssessEvidence, StateFacts, assess,
    };
    use fforest_claim::claim::codec::{
        DecodedClaim, decode as decode_claim, encode_absence_class, encode_provenance_node,
        encode_uu_term, encode_v2, encode_validity_box,
    };
    use fforest_claim::claim::representation::Representation;
    use fforest_claim::claim::support::{SpatialSupport, Support, TemporalSupport};
    use fforest_claim::claim::{
        Additivity, ClaimDraft, EpistemicStatus, ProvenanceEdge, ProvenanceNode, TransformCap,
    };
    use fforest_claim::measurand::MeasurandFamily;
    use fforest_claim::uu::UuTerm;
    use fforest_core::authz::{Label, LabelTier};
    use fforest_core::data_contract::{LicenceTier, RowState};
    use fforest_core::ids::{
        Anchor, AoaId, CELL_CLAIM, DocRef, FamilyDigest, HostId, LandbaseId, MethodEditionId,
        PolicyDigest, RegionId, Sha256, SubjectRef, TenantId, TruthCommitment, Url, WorldId,
    };
    use fforest_core::kernelctl::DeterminismClass;
    use fforest_core::refusal::ArgName;
    use fforest_core::time::{
        ForestTime, RecordRef, TemporalStamp, TimeBounds, TimeEvidence, TimeSource,
    };
    use fforest_core::units::{
        BasisSet, DistSpec, ExactQty, FlipBound, FlipMargin, Interval, MeasUnit, MeasurandId,
        QtySpec, QuantityKind, Ratio, ValidityBox,
    };

    fn sim_world() -> WorldKind {
        WorldKind::Sim {
            world: WorldId(Digest32([0x51; 32])),
            truth: TruthCommitment::new(
                FamilyDigest(Digest32([0x52; 32])),
                Digest32([0x53; 32]),
                vec![],
                HostId("sealer-1".to_owned()),
            )
            .expect("truth"),
        }
    }

    fn ts(secs: i64) -> ForestTime {
        ForestTime::from_micros(secs * 1_000_000)
    }

    struct ClaimNodeSpec<'a> {
        seed: u8,
        edges: Vec<ProvenanceEdge>,
        inputs: &'a [&'a Claim],
        class: EvidenceClass,
        docs: Vec<DocRef>,
        label: Label,
        uu: Option<UuTerm>,
        producers: Vec<ProducerCandidate>,
    }

    fn make_claim_node(spec: ClaimNodeSpec<'_>) -> (StoredClaimNode, Option<Vec<u8>>) {
        let ClaimNodeSpec {
            seed,
            edges,
            inputs,
            class,
            docs,
            label,
            uu,
            producers,
        } = spec;
        let transform = Digest32::derive("bd311/transform", &[seed]);
        let (provenance, spill) = ProvenanceNode::from_edges(edges, transform, vec![], docs)
            .expect("prov")
            .into_parts();
        let tb = TimeBounds::new(
            ts(1_767_225_600),
            ts(1_767_225_600),
            TimeEvidence {
                source: TimeSource::Mirror,
                receipt: None,
            },
        )
        .expect("tb");
        let draft = ClaimDraft {
            world: sim_world(),
            subject: SubjectRef(Digest32([seed; 32])),
            measurand: MeasurandId::new(
                QuantityKind::Volume,
                MethodEditionId::new("pine.sawtimber.stumpage").expect("m"),
                BasisSet::new(),
            )
            .expect("meas"),
            family: MeasurandFamily::World,
            qty: QtySpec {
                unit: MeasUnit(0),
                bases: BasisSet::new(),
                scale: Some(2),
            },
            support: Support {
                landbase: Some(LandbaseId(Digest32([1; 32]))),
                space: SpatialSupport::Region(RegionId::new("tx-east").expect("r")),
                time: TemporalSupport::Span(Interval::new(ts(100), ts(200)).expect("iv")),
                cluster: None,
            },
            additivity: Additivity::NonAdditive { rule: None },
            repr: Representation::Closed(DistSpec::Bernoulli {
                p: Ratio::new(7, 10).expect("p"),
            }),
            epistemic: EpistemicStatus::KnownKnown,
            absence: None,
            uu,
            validity: ValidityBox::new(vec![]).expect("vb"),
            provenance,
            provenance_spill: spill.clone(),
            confidentiality: label,
            origin: fforest_core::ids::Principal::Human {
                person: fforest_core::ids::PersonId::new("alice").expect("p"),
                role: fforest_core::ids::RoleId::new("owner").expect("r"),
            },
            forecast: None,
            time: TemporalStamp {
                valid: Interval::new(ts(100), ts(200)).expect("iv"),
                collected: None,
                available: tb,
                recorded: RecordRef {
                    cell: CELL_CLAIM,
                    seq: u64::from(seed) + 1,
                    at: tb,
                },
                vintage: None,
            },
            determinism: DeterminismClass::Exact,
            supersedes: None,
        };
        let mut target = class;
        let by_id: BTreeMap<ClaimId, &Claim> = inputs.iter().map(|c| (c.id, *c)).collect();
        let resolved = draft
            .provenance
            .resolve(draft.provenance_spill.as_deref())
            .expect("resolve prov");
        for edge in resolved.edges() {
            if edge.kind != EdgeKind::Audit {
                let inp = by_id.get(&edge.input).expect("input present");
                target = nl2_meet(&target, inp.evidence());
            }
        }
        let base = Claim::new(draft, inputs, TransformCap::assertion(transform)).expect("claim");
        let claim = if target == EvidenceClass::Assertion {
            base
        } else {
            let mut bytes = encode_v2(&base).expect("encode_v2");
            let mut needle = vec![0u8, 7u8, 0u8];
            match base.absence {
                None => needle.push(0),
                Some(a) => {
                    needle.push(1);
                    needle.extend_from_slice(&encode_absence_class(a));
                }
            }
            match &base.uu {
                None => needle.push(0),
                Some(u) => {
                    needle.push(1);
                    needle.extend_from_slice(&encode_uu_term(u).expect("uu"));
                }
            }
            needle.extend_from_slice(&encode_validity_box(&base.validity).expect("vb"));
            needle.extend_from_slice(&encode_provenance_node(&base.provenance).expect("prov"));
            let pos = bytes
                .windows(needle.len())
                .position(|w| w == needle.as_slice())
                .expect("locate evidence tag in FMT-CLAIM-2");
            let mut replacement = Vec::new();
            match &target {
                EvidenceClass::Measured => replacement.push(0),
                EvidenceClass::Derived => replacement.push(1),
                EvidenceClass::ModelledCalibrated => replacement.push(2),
                EvidenceClass::ModelledUncalibrated => replacement.push(3),
                EvidenceClass::Transferred { aoa } => {
                    replacement.push(4);
                    replacement.extend_from_slice(&aoa.0.0);
                }
                EvidenceClass::Elicited => replacement.push(5),
                EvidenceClass::Assumed => replacement.push(6),
                EvidenceClass::Assertion => replacement.push(7),
            }
            bytes.splice(pos + 1..pos + 2, replacement);
            match decode_claim(&bytes).expect("decode stored FMT-CLAIM-2") {
                DecodedClaim::V2(c) => {
                    assert_eq!(c.evidence(), &target);
                    c
                }
                DecodedClaim::V1(_) => unreachable!("v2 claim"),
            }
        };
        let anchor = Anchor::new(vec![(CELL_CLAIM, 1, Digest32([0x99; 32]))]).expect("anchor");
        let facts = StateFacts {
            rows: RowState::Emitted,
            applicable: true,
            expires: None,
            landbase: None,
            source_revised: false,
            conflicted: false,
            straddles: false,
        };
        let assessment = assess(
            &claim,
            AssessAt {
                as_of: ts(1_767_225_700),
                anchor,
                policy: PolicyDigest(Digest32([0xee; 32])),
            },
            &[],
            &AssessEvidence {
                calibration: &[],
                acts: &[],
                facts: &facts,
            },
        )
        .expect("assess");
        (
            StoredClaimNode {
                claim,
                assessment,
                producers,
            },
            spill,
        )
    }

    fn build_three_level_fixture(
        c1_label: Label,
        include_audit: bool,
    ) -> (MemClaimDagStore, [ClaimId; 6]) {
        let mut store = MemClaimDagStore::default();
        let doc_t1 = DocRef::Stored {
            cas: Digest32([0xa1; 32]),
            locator: Url::parse("urn:fforest:scale-ticket:001").expect("url"),
            licence: LicenceTier::T1PublicDomain,
        };
        let doc_ref = DocRef::ReferenceOnly {
            sha256: Sha256([0xc1; 32]),
            locator: Url::parse("urn:fforest:treemap:aoa").expect("url"),
            licence: LicenceTier::T1PublicDomain,
        };

        // L0 leaves: C0a (Measured), C0b (Assumed), C0c (Transferred)
        let (c0a, sp0a) = make_claim_node(ClaimNodeSpec {
            seed: 1,
            edges: vec![],
            inputs: &[],
            class: EvidenceClass::Measured,
            docs: vec![doc_t1],
            label: Label::public(),
            uu: None,
            producers: vec![],
        });
        let (c0b, sp0b) = make_claim_node(ClaimNodeSpec {
            seed: 2,
            edges: vec![],
            inputs: &[],
            class: EvidenceClass::Assumed,
            docs: vec![],
            label: Label::public(),
            uu: None,
            producers: vec![],
        });
        let (c0c, sp0c) = make_claim_node(ClaimNodeSpec {
            seed: 3,
            edges: vec![],
            inputs: &[],
            class: EvidenceClass::Transferred {
                aoa: AoaId(Digest32([0xaa; 32])),
            },
            docs: vec![doc_ref],
            label: Label::public(),
            uu: None,
            producers: vec![],
        });

        // L1: C1 = derive(C0a Value, C0b Value) -> Assumed
        let (c1, sp1) = make_claim_node(ClaimNodeSpec {
            seed: 4,
            edges: vec![
                ProvenanceEdge {
                    input: c0a.claim.id,
                    kind: EdgeKind::Value,
                },
                ProvenanceEdge {
                    input: c0b.claim.id,
                    kind: EdgeKind::Value,
                },
            ],
            inputs: &[&c0a.claim, &c0b.claim],
            class: EvidenceClass::Derived,
            docs: vec![],
            label: c1_label,
            uu: None,
            producers: vec![],
        });

        // L2: C2 = derive(C1 Value, C0c Selection, [optional C0a Audit])
        let mut c2_edges = vec![
            ProvenanceEdge {
                input: c1.claim.id,
                kind: EdgeKind::Value,
            },
            ProvenanceEdge {
                input: c0c.claim.id,
                kind: EdgeKind::Selection,
            },
        ];
        let mut c2_inputs = vec![&c1.claim, &c0c.claim];
        if include_audit {
            c2_edges.push(ProvenanceEdge {
                input: c0a.claim.id,
                kind: EdgeKind::Audit,
            });
            c2_inputs.push(&c0a.claim);
        }
        let (c2, sp2) = make_claim_node(ClaimNodeSpec {
            seed: 5,
            edges: c2_edges,
            inputs: &c2_inputs,
            class: EvidenceClass::Derived,
            docs: vec![],
            label: Label::public(),
            uu: None,
            producers: vec![],
        });

        // L3 root: C3 = derive(C2 Value) with FlipMargin UU term
        let fm = FlipMargin::new(
            Digest32([0x71; 32]),
            ExactQty::new(20, 2, MeasUnit(0)),
            FlipBound::Unbounded,
        );
        let (c3, sp3) = make_claim_node(ClaimNodeSpec {
            seed: 6,
            edges: vec![ProvenanceEdge {
                input: c2.claim.id,
                kind: EdgeKind::Value,
            }],
            inputs: &[&c2.claim],
            class: EvidenceClass::Derived,
            docs: vec![],
            label: Label::public(),
            uu: Some(UuTerm::FlipMargin(fm)),
            producers: vec![],
        });

        let ids = [
            c0a.claim.id,
            c0b.claim.id,
            c0c.claim.id,
            c1.claim.id,
            c2.claim.id,
            c3.claim.id,
        ];
        store.insert_claim(c0a, sp0a);
        store.insert_claim(c0b, sp0b);
        store.insert_claim(c0c, sp0c);
        store.insert_claim(c1, sp1);
        store.insert_claim(c2, sp2);
        store.insert_claim(c3, sp3);
        (store, ids)
    }

    fn build_wide_fixture() -> (MemClaimDagStore, ClaimId, Vec<ClaimId>) {
        let mut store = MemClaimDagStore::default();
        let mut leaves = Vec::new();
        for i in 0u8..65 {
            let (leaf, sp) = make_claim_node(ClaimNodeSpec {
                seed: 100 + i,
                edges: vec![],
                inputs: &[],
                class: EvidenceClass::Measured,
                docs: vec![],
                label: Label::public(),
                uu: None,
                producers: vec![],
            });
            let id = leaf.claim.id;
            store.insert_claim(leaf, sp);
            leaves.push(id);
        }
        let edges: Vec<ProvenanceEdge> = leaves
            .iter()
            .map(|&id| ProvenanceEdge {
                input: id,
                kind: EdgeKind::Value,
            })
            .collect();
        let leaf_refs: Vec<&Claim> = leaves
            .iter()
            .map(|id| &store.get_claim(*id).expect("leaf").claim)
            .collect();
        let (root, spill) = make_claim_node(ClaimNodeSpec {
            seed: 200,
            edges,
            inputs: &leaf_refs,
            class: EvidenceClass::Derived,
            docs: vec![],
            label: Label::public(),
            uu: None,
            producers: vec![],
        });
        assert!(root.claim.provenance.cas_edges().is_some(), "65 inputs must spill to CAS");
        let root_id = root.claim.id;
        store.insert_claim(root, spill);
        (store, root_id, leaves)
    }

    fn sample_anchor() -> AnchorView {
        let cells = Anchor::new(vec![(CELL_CLAIM, 6, Digest32([0x44; 32]))]).expect("anchor");
        AnchorView {
            as_of: ts(1_767_225_700),
            build: BuildDigest(Digest32([0xbb; 32])),
            cells,
            data_hash: Digest32([0x44; 32]),
            freshness: "current".to_owned(),
            stale_parents: vec![],
        }
    }

    #[test]
    fn three_level_why_golden() {
        let (store, [_, c0b, _, c1, c2, c3]) = build_three_level_fixture(Label::public(), true);
        let reg = NextActionRegistry::new(vec![], Milestone::M1);
        let raw = format!("C-{}", c3.0.to_hex());
        let env1 = execute_claim_why(
            &raw,
            &sim_world(),
            sample_anchor(),
            &Clearance::public(),
            &reg,
            &store,
        )
        .expect("why");
        let env2 = execute_claim_why(
            &raw,
            &sim_world(),
            sample_anchor(),
            &Clearance::public(),
            &reg,
            &store,
        )
        .expect("why 2");
        assert_eq!(env1.to_json_line().expect("json"), env2.to_json_line().expect("json"));

        let Data::Why(ref why) = env1.data else {
            panic!("expected Data::Why");
        };
        assert_eq!(why.weakest.id, c0b);
        assert_eq!(why.weakest.class, EvidenceClass::Assumed);
        assert_eq!(why.weakest.path, vec![c3, c2, c1, c0b]);
        assert!(why.class_rule.contains("NL-2"));
        assert!(why.color_rule.contains("NL-1"));
        assert_eq!(why.uu.len(), 1);
    }

    #[test]
    fn three_level_trace_golden() {
        let (store, [c0a, c0b, c0c, c1, c2, c3]) = build_three_level_fixture(Label::public(), true);
        let mut cursors = CursorStore::default();
        let req = ClaimTraceRequest {
            raw_id: format!("C-{}", c3.0.to_hex()),
            world: sim_world(),
            anchor: sample_anchor(),
            build: BuildDigest(Digest32([0xbb; 32])),
            view_digest: Digest32([0x11; 32]),
            budget_bytes: 32_768,
            resume_cursor: None,
        };
        let env = execute_claim_trace(&req, &Clearance::public(), &store, &mut cursors)
            .expect("trace");
        let Data::Trace(ref tr) = env.data else {
            panic!("expected Data::Trace");
        };
        assert_eq!(tr.root, c3);
        let ids: Vec<ClaimId> = tr.nodes.iter().map(|n| n.id).collect();
        // Every node visited once (C0a appears once despite Value + Audit paths).
        assert_eq!(ids.len(), 6);
        let uniq: BTreeSet<ClaimId> = ids.iter().copied().collect();
        assert_eq!(uniq.len(), 6);
        for want in [c3, c2, c1, c0a, c0b, c0c] {
            assert!(uniq.contains(&want));
        }
    }

    #[test]
    fn redacted_ancestor_id_and_class_only() {
        let mut restricted = Label::public();
        restricted.tier = LabelTier::Venture;
        restricted.tenants.insert(TenantId::new("secret-co").expect("t"));

        let (store, [c0a, c0b, _, c1, _, c3]) = build_three_level_fixture(restricted, false);
        let walk = walk_provenance_dag(c3, &sim_world(), &Clearance::public(), &store)
            .expect("walk");
        let c1_node = walk
            .nodes
            .iter()
            .find(|n| n.trace.id == c1)
            .expect("c1 present");
        assert!(c1_node.trace.redacted);
        assert!(c1_node.trace.color.is_none());
        assert!(c1_node.trace.state.is_none());
        assert!(c1_node.trace.parents.is_empty());
        // Neither C0a nor C0b was walked through redacted C1!
        assert!(!walk.nodes.iter().any(|n| n.trace.id == c0a));
        assert!(!walk.nodes.iter().any(|n| n.trace.id == c0b));
    }

    #[test]
    fn cheapest_move_order() {
        let reg = NextActionRegistry::new(
            vec![
                NextActionVerbRow {
                    name: VerbId("b x".to_owned()),
                    milestone: Milestone::M1,
                    kind: VerbKind::Read,
                    runs_as: vec![],
                    next_action: "fforest b x <id>".to_owned(),
                    args: vec![ArgName("<id>".to_owned())],
                    has_dry_run: false,
                    pagination_supported: false,
                },
                NextActionVerbRow {
                    name: VerbId("z y".to_owned()),
                    milestone: Milestone::M1,
                    kind: VerbKind::Read,
                    runs_as: vec![],
                    next_action: "fforest z y <id>".to_owned(),
                    args: vec![ArgName("<id>".to_owned())],
                    has_dry_run: false,
                    pagination_supported: false,
                },
                NextActionVerbRow {
                    name: VerbId("a y".to_owned()),
                    milestone: Milestone::M1,
                    kind: VerbKind::Read,
                    runs_as: vec![],
                    next_action: "fforest a y <id>".to_owned(),
                    args: vec![ArgName("<id>".to_owned())],
                    has_dry_run: false,
                    pagination_supported: false,
                },
            ],
            Milestone::M1,
        );
        let mk = |v: &'static str, lat: LatencyRank| ProducerCandidate {
            verb: v,
            latency: lat,
            suggestion: ActionSuggestion {
                verb: v,
                why: "improve weakest input",
                values: vec![TypedValueBinding {
                    placeholder: "id",
                    value: TypedValue::Claim(ClaimId(Digest32([1; 32]))),
                    label: Label::public(),
                }],
            },
        };

        // fast_sync `z y` beats bounded_sync `b x`.
        let pick1 = select_cheapest_next_actions(
            vec![mk("b x", LatencyRank::BoundedSync), mk("z y", LatencyRank::FastSync)],
            &reg,
            &Clearance::public(),
        );
        assert_eq!(pick1[0].cmd.verb.as_str(), "z y");

        // Two fast_sync rows tie-break by canonical name (`a y` < `z y`).
        let pick2 = select_cheapest_next_actions(
            vec![mk("z y", LatencyRank::FastSync), mk("a y", LatencyRank::FastSync)],
            &reg,
            &Clearance::public(),
        );
        assert_eq!(pick2[0].cmd.verb.as_str(), "a y");
    }

    #[test]
    fn trace_clips_with_cursor() {
        let (store, root_id, _) = build_wide_fixture();
        let mut cursors = CursorStore::default();
        let req1 = ClaimTraceRequest {
            raw_id: format!("C-{}", root_id.0.to_hex()),
            world: sim_world(),
            anchor: sample_anchor(),
            build: BuildDigest(Digest32([0xbb; 32])),
            view_digest: Digest32([0x11; 32]),
            budget_bytes: 1024,
            resume_cursor: None,
        };
        let env1 = execute_claim_trace(&req1, &Clearance::public(), &store, &mut cursors)
            .expect("page 1");
        let page1 = env1.pagination.expect("page1");
        assert!(page1.truncated);
        let cursor = page1.next_cursor.expect("cursor");

        // Resuming returns subsequent nodes.
        let mut req2 = req1.clone();
        req2.resume_cursor = Some(cursor);
        let env2 = execute_claim_trace(&req2, &Clearance::public(), &store, &mut cursors)
            .expect("page 2");
        let Data::Trace(ref tr1) = env1.data else { panic!("trace1"); };
        let Data::Trace(ref tr2) = env2.data else { panic!("trace2"); };
        assert!(!tr2.nodes.is_empty());
        assert_ne!(tr1.nodes[0].id, tr2.nodes[0].id);

        // Cursor from another anchor refuses 110!
        let mut bad_req = req2;
        bad_req.anchor.data_hash = Digest32([0x99; 32]);
        let err = execute_claim_trace(&bad_req, &Clearance::public(), &store, &mut cursors)
            .expect_err("wrong anchor 110");
        assert_eq!(err.code(), REF_110);
    }

    #[test]
    fn rows_values_decided() {
        const {
            assert!(!CLAIM_WHY_ROW.pagination_supported);
            assert!(CLAIM_TRACE_ROW.pagination_supported);
        }
        assert_eq!(CLAIM_WHY_ROW.name, "claim why");
        assert_eq!(CLAIM_WHY_ROW.milestone, Milestone::M1);
        assert_eq!(CLAIM_WHY_ROW.kind, VerbKind::Explain);
        assert_eq!(CLAIM_WHY_ROW.arg_name, "<claim>");
        assert_eq!(CLAIM_WHY_ROW.arg_id_kind, "ClaimId");
        assert_eq!(CLAIM_WHY_ROW.id_discovery_claim, "brief stand");

        assert_eq!(CLAIM_TRACE_ROW.name, "claim trace");
        assert_eq!(CLAIM_TRACE_ROW.milestone, Milestone::M1);
        assert_eq!(CLAIM_TRACE_ROW.kind, VerbKind::Explain);
        assert_eq!(CLAIM_TRACE_ROW.arg_name, "<claim>");
        assert_eq!(CLAIM_TRACE_ROW.arg_id_kind, "ClaimId");
        assert_eq!(CLAIM_TRACE_ROW.id_discovery_claim, "brief stand");
    }

    #[test]
    fn audit_edge_does_not_set_class() {
        let (store_with, [_, _, _, _, _, c3_a]) = build_three_level_fixture(Label::public(), true);
        let (store_without, [_, _, _, _, _, c3_b]) =
            build_three_level_fixture(Label::public(), false);
        let w_a = walk_provenance_dag(c3_a, &sim_world(), &Clearance::public(), &store_with)
            .expect("walk a");
        let w_b = walk_provenance_dag(c3_b, &sim_world(), &Clearance::public(), &store_without)
            .expect("walk b");
        let (step_a, _) = find_weakest_step(&w_a);
        let (step_b, _) = find_weakest_step(&w_b);
        assert_eq!(step_a.class, step_b.class);
        assert_eq!(step_a.class, EvidenceClass::Assumed);
    }

    #[test]
    fn cas_edges_expanded() {
        let (store, root_id, leaves) = build_wide_fixture();
        let walk = walk_provenance_dag(root_id, &sim_world(), &Clearance::public(), &store)
            .expect("walk wide");
        assert_eq!(walk.nodes.len(), 66); // root + all 65 CAS-spilled inputs
        let visited_ids: BTreeSet<ClaimId> = walk.nodes.iter().map(|n| n.trace.id).collect();
        for leaf in leaves {
            assert!(visited_ids.contains(&leaf));
        }
    }

    #[test]
    fn shared_ancestor_once() {
        // Diamond DAG: root -> (left, right), both -> shared_leaf.
        let mut store = MemClaimDagStore::default();
        let (shared, s0) = make_claim_node(ClaimNodeSpec {
            seed: 10,
            edges: vec![],
            inputs: &[],
            class: EvidenceClass::Measured,
            docs: vec![],
            label: Label::public(),
            uu: None,
            producers: vec![],
        });
        let (left, s1) = make_claim_node(ClaimNodeSpec {
            seed: 11,
            edges: vec![ProvenanceEdge {
                input: shared.claim.id,
                kind: EdgeKind::Value,
            }],
            inputs: &[&shared.claim],
            class: EvidenceClass::Derived,
            docs: vec![],
            label: Label::public(),
            uu: None,
            producers: vec![],
        });
        let (right, s2) = make_claim_node(ClaimNodeSpec {
            seed: 12,
            edges: vec![ProvenanceEdge {
                input: shared.claim.id,
                kind: EdgeKind::Value,
            }],
            inputs: &[&shared.claim],
            class: EvidenceClass::Derived,
            docs: vec![],
            label: Label::public(),
            uu: None,
            producers: vec![],
        });
        let (root, s3) = make_claim_node(ClaimNodeSpec {
            seed: 13,
            edges: vec![
                ProvenanceEdge {
                    input: left.claim.id,
                    kind: EdgeKind::Value,
                },
                ProvenanceEdge {
                    input: right.claim.id,
                    kind: EdgeKind::Value,
                },
            ],
            inputs: &[&left.claim, &right.claim],
            class: EvidenceClass::Derived,
            docs: vec![],
            label: Label::public(),
            uu: None,
            producers: vec![],
        });
        let shared_id = shared.claim.id;
        let root_id = root.claim.id;
        store.insert_claim(shared, s0);
        store.insert_claim(left, s1);
        store.insert_claim(right, s2);
        store.insert_claim(root, s3);

        let walk = walk_provenance_dag(root_id, &sim_world(), &Clearance::public(), &store)
            .expect("diamond");
        assert_eq!(walk.nodes.len(), 4);
        assert_eq!(
            walk.nodes.iter().filter(|n| n.trace.id == shared_id).count(),
            1
        );
    }

    #[test]
    fn wrong_kind_110() {
        let store = MemClaimDagStore::default();
        let err = resolve_claim_id_arg(
            "FC-1111111111111111111111111111111111111111111111111111111111111111",
            &store,
        )
        .expect_err("wrong kind refuses 110");
        assert_eq!(err.code(), REF_110);
        assert_eq!(err.exit().0, 2);
        assert!(err.what().contains("ForecastId"));
        assert!(err.what().contains("ClaimId"));
    }

    #[test]
    fn absent_claim_refuses_110() {
        let store = MemClaimDagStore::default();
        let absent = "C-aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
        let err = resolve_claim_id_arg(absent, &store).expect_err("absent refuses 110");
        assert_eq!(err.code(), REF_110);
        assert_eq!(err.exit().0, 2);
        assert!(err.what().contains(absent));
        assert_eq!(
            err.fix_cmd().map(|c| c.verb.as_str()),
            Some("brief stand")
        );
    }

    #[test]
    fn why_and_trace_share_walk() {
        let (store, [_, _, _, _, _, c3]) = build_three_level_fixture(Label::public(), true);
        let raw = format!("C-{}", c3.0.to_hex());
        let walk = walk_provenance_dag(c3, &sim_world(), &Clearance::public(), &store)
            .expect("walk");
        let reg = NextActionRegistry::new(vec![], Milestone::M1);
        let why_env = execute_claim_why(
            &raw,
            &sim_world(),
            sample_anchor(),
            &Clearance::public(),
            &reg,
            &store,
        )
        .expect("why");
        let mut cursors = CursorStore::default();
        let trace_env = execute_claim_trace(
            &ClaimTraceRequest {
                raw_id: raw,
                world: sim_world(),
                anchor: sample_anchor(),
                build: BuildDigest(Digest32([0xbb; 32])),
                view_digest: Digest32([1; 32]),
                budget_bytes: 32_768,
                resume_cursor: None,
            },
            &Clearance::public(),
            &store,
            &mut cursors,
        )
        .expect("trace");

        let Data::Why(ref why) = why_env.data else { panic!("why"); };
        let Data::Trace(ref tr) = trace_env.data else { panic!("trace"); };
        let trace_ids: BTreeSet<ClaimId> = tr.nodes.iter().map(|n| n.id).collect();
        let walk_ids: BTreeSet<ClaimId> = walk.nodes.iter().map(|n| n.trace.id).collect();
        assert_eq!(trace_ids, walk_ids);
        for p in &why.weakest.path {
            assert!(trace_ids.contains(p));
        }
    }

    #[test]
    fn prop_walk_determinism_and_weakest_soundness() {
        let classes = [
            EvidenceClass::Measured,
            EvidenceClass::Derived,
            EvidenceClass::ModelledCalibrated,
            EvidenceClass::ModelledUncalibrated,
            EvidenceClass::Assumed,
            EvidenceClass::Assertion,
        ];
        let mut state: u64 = 0xBD31_1001_2026_1224;
        let next = |s: &mut u64| -> usize {
            *s ^= *s << 13;
            *s ^= *s >> 7;
            *s ^= *s << 17;
            (*s as usize) % classes.len()
        };

        // 100 seeded random DAGs verified for determinism + NL-2 meet soundness (fast in debug).
        for run in 0..100u8 {
            let mut store = MemClaimDagStore::default();
            let c_a = classes[next(&mut state)].clone();
            let c_b = classes[next(&mut state)].clone();
            let (l0, sp0) = make_claim_node(ClaimNodeSpec {
                seed: run.wrapping_mul(3),
                edges: vec![],
                inputs: &[],
                class: c_a.clone(),
                docs: vec![],
                label: Label::public(),
                uu: None,
                producers: vec![],
            });
            let (l1, sp1) = make_claim_node(ClaimNodeSpec {
                seed: run.wrapping_mul(3).wrapping_add(1),
                edges: vec![],
                inputs: &[],
                class: c_b.clone(),
                docs: vec![],
                label: Label::public(),
                uu: None,
                producers: vec![],
            });
            let (root, spr) = make_claim_node(ClaimNodeSpec {
                seed: run.wrapping_mul(3).wrapping_add(2),
                edges: vec![
                    ProvenanceEdge {
                        input: l0.claim.id,
                        kind: EdgeKind::Value,
                    },
                    ProvenanceEdge {
                        input: l1.claim.id,
                        kind: EdgeKind::Selection,
                    },
                ],
                inputs: &[&l0.claim, &l1.claim],
                class: EvidenceClass::Derived,
                docs: vec![],
                label: Label::public(),
                uu: None,
                producers: vec![],
            });
            let rid = root.claim.id;
            store.insert_claim(l0, sp0);
            store.insert_claim(l1, sp1);
            store.insert_claim(root, spr);

            let w1 = walk_provenance_dag(rid, &sim_world(), &Clearance::public(), &store)
                .expect("w1");
            let w2 = walk_provenance_dag(rid, &sim_world(), &Clearance::public(), &store)
                .expect("w2");
            assert_eq!(w1.nodes, w2.nodes);
            let (step, _) = find_weakest_step(&w1);
            let expected_meet = nl2_meet(&nl2_meet(&c_a, &c_b), &EvidenceClass::Derived);
            assert_eq!(step.class, expected_meet);
        }
    }
}

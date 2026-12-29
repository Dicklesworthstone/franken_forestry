#![forbid(unsafe_code)]
//! §29.8 `fforest brief stand|tract|basket|portfolio|plan|sale <id>` deterministic byte-budgeted
//! briefs (`FMT-BRIEF-1`, `BD-310`, Layer U; `ADR-SURF-05`, `OPEN-SURF-2`, `INV-SURF-7`,
//! `B3D-WP-09-02`, `B3D-WP-09-03`, `B3D-WP-09-30`, `B3D-WP-09-31`, `B3D-WP-09-32`,
//! `B3D-WP-09-33`, `B3D-WP-09-34`, `B3D-FINAL-28`).
//!
//! Pure U-layer brief assembler, sorter, greedy byte-budget clipper, CAS store, and re-authorized
//! `--since <digest>` delta engine (`BitwisePortable`, zero `HashMap` iteration).

use crate::envelope::{
    AnchorView, Brief, BriefDelta, BriefItem, CeilingGuard, CeilingId, CeilingKey, Data, Envelope,
    Epistemic, NextAction, Omitted, Page, Requires, Section, SectionDelta, Warning,
    check_ceiling_keys,
};
use crate::next_actions::Clearance;
use crate::world::{BindingInputs, WorldRefusal, check_verb_world_access};
use fforest_claim::uu::UuTerm;
use fforest_core::authz::Label;
use fforest_core::canonical::{self, Canonical, Value, obj};
use fforest_core::ids::{
    Anchor, BuildId, CodeId, Digest32, Principal, SchemaId, SectionId, TypedId, VerbId,
};
use fforest_core::refusal::{
    Arg, CommandRef, ExitCode, Milestone, REF_110, REF_322, REF_492, Refusal, RefusalCode,
    VerbKind,
};
use fforest_core::units::ExactQty;
use std::collections::BTreeMap;
use std::fmt;

/// Default canonical-JSON byte budget for `brief` (§29.8: 32,768 B).
pub const DEFAULT_BRIEF_BUDGET_BYTES: u32 = 32_768;

/// Domain-separation context for `FMT-BRIEF-1` Brief CAS digests (`B3D-WP-09-30 (1)`).
pub const BRIEF_DIGEST_DOMAIN: &str = "FMT-BRIEF-1/brief";

/// Domain-separation context for `FMT-BRIEF-1` authorized view digests (`B3D-WP-09-30 (2)`).
pub const BRIEF_VIEW_DOMAIN: &str = "FMT-BRIEF-1/view";

/// Domain-separation context for per-item delta digests (`B3D-WP-09-32`).
pub const BRIEF_ITEM_DOMAIN: &str = "FMT-BRIEF-1/item";

/// Fixed warning code emitted when `--since <digest>` falls back to a full brief (`B3D-WP-09-32`).
pub const WARN_BRIEF_BASE_UNAVAILABLE: &str = "brief_base_unavailable";

/// Exact §29.8 fixed class order (`B3D-WP-09-30 (3)`).
pub const BRIEF_SECTION_IDS: [&str; 5] = [
    "claims",
    "obligations",
    "market",
    "decisions",
    "next_actions",
];

/// Subject kind for the six M1 `brief` leaves (`brief company` is locked M4 → 322/2).
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum BriefSubjectKind {
    Stand,
    Tract,
    Basket,
    Portfolio,
    Plan,
    Sale,
}

impl BriefSubjectKind {
    pub const ALL: [Self; 6] = [
        Self::Stand,
        Self::Tract,
        Self::Basket,
        Self::Portfolio,
        Self::Plan,
        Self::Sale,
    ];

    pub const fn verb_name(self) -> &'static str {
        match self {
            Self::Stand => "brief stand",
            Self::Tract => "brief tract",
            Self::Basket => "brief basket",
            Self::Portfolio => "brief portfolio",
            Self::Plan => "brief plan",
            Self::Sale => "brief sale",
        }
    }

    pub const fn arg_name(self) -> &'static str {
        match self {
            Self::Stand => "<stand>",
            Self::Tract => "<tract>",
            Self::Basket => "<basket>",
            Self::Portfolio => "<portfolio>",
            Self::Plan => "<plan>",
            Self::Sale => "<sale>",
        }
    }

    pub const fn expected_id_kind(self) -> &'static str {
        match self {
            Self::Stand => "StandId",
            Self::Tract => "TractId",
            Self::Basket => "BasketId",
            Self::Portfolio => "PortfolioId",
            Self::Plan => "PlanDigest",
            Self::Sale => "SaleId",
        }
    }

    pub fn parse_leaf(leaf: &str) -> Result<Self, BriefRefusal> {
        match leaf {
            "stand" => Ok(Self::Stand),
            "tract" => Ok(Self::Tract),
            "basket" => Ok(Self::Basket),
            "portfolio" => Ok(Self::Portfolio),
            "plan" => Ok(Self::Plan),
            "sale" => Ok(Self::Sale),
            "company" => Err(BriefRefusal::locked_322("brief company")),
            other => Err(BriefRefusal::usage(
                "brief.leaf",
                format!("unknown brief leaf `{other}`; expected stand|tract|basket|portfolio|plan|sale"),
                None,
                "Use one of: brief stand, brief tract, brief basket, brief portfolio, brief plan, brief sale.",
            )),
        }
    }
}

/// Decided `FMT-VERBS-1` metadata for the six M1 `brief` rows (`B3D-WP-09-02`, `B3D-WP-09-33`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BriefRowSpec {
    pub name: &'static str,
    pub cluster: &'static str,
    pub milestone: Milestone,
    pub kind: VerbKind,
    pub worlds: &'static [&'static str],
    pub runs_as: &'static [&'static str],
    pub latency_class: &'static str,
    pub default_timeout_s: u32,
    pub pagination_supported: bool,
    pub output_schema: &'static str,
    pub refusals: &'static [&'static str],
    pub exits: &'static [u8],
    pub mcp_profile: &'static str,
    pub subject_arg: &'static str,
    pub subject_id_kind: Option<&'static str>,
    pub has_landbase_discovery: bool,
}

/// Canonical `B3D-WP-09-02` / `B3D-WP-09-33` row definitions for the six M1 `brief` leaves.
pub const BRIEF_ROWS: [BriefRowSpec; 6] = [
    BriefRowSpec {
        name: "brief stand",
        cluster: "brief",
        milestone: Milestone::M1,
        kind: VerbKind::Read,
        worlds: &["sim", "replay", "shadow", "real"],
        runs_as: &[],
        latency_class: "bounded_sync",
        default_timeout_s: 30,
        pagination_supported: false,
        output_schema: "FMT-BRIEF-1",
        refusals: &["FFOREST-REF-110", "FFOREST-REF-308", "FFOREST-REF-492"],
        exits: &[0, 2, 3, 7],
        mcp_profile: "core",
        subject_arg: "<stand>",
        subject_id_kind: Some("StandId"),
        has_landbase_discovery: true,
    },
    BriefRowSpec {
        name: "brief tract",
        cluster: "brief",
        milestone: Milestone::M1,
        kind: VerbKind::Read,
        worlds: &["sim", "replay", "shadow", "real"],
        runs_as: &[],
        latency_class: "bounded_sync",
        default_timeout_s: 30,
        pagination_supported: false,
        output_schema: "FMT-BRIEF-1",
        refusals: &["FFOREST-REF-110", "FFOREST-REF-308", "FFOREST-REF-492"],
        exits: &[0, 2, 3, 7],
        mcp_profile: "core",
        subject_arg: "<tract>",
        subject_id_kind: Some("TractId"),
        has_landbase_discovery: true,
    },
    BriefRowSpec {
        name: "brief basket",
        cluster: "brief",
        milestone: Milestone::M1,
        kind: VerbKind::Read,
        worlds: &["sim", "replay", "shadow", "real"],
        runs_as: &[],
        latency_class: "bounded_sync",
        default_timeout_s: 30,
        pagination_supported: false,
        output_schema: "FMT-BRIEF-1",
        refusals: &["FFOREST-REF-110", "FFOREST-REF-308", "FFOREST-REF-492"],
        exits: &[0, 2, 3, 7],
        mcp_profile: "core",
        subject_arg: "<basket>",
        subject_id_kind: Some("BasketId"),
        has_landbase_discovery: true,
    },
    BriefRowSpec {
        name: "brief portfolio",
        cluster: "brief",
        milestone: Milestone::M1,
        kind: VerbKind::Read,
        worlds: &["sim", "replay", "shadow", "real"],
        runs_as: &[],
        latency_class: "bounded_sync",
        default_timeout_s: 30,
        pagination_supported: false,
        output_schema: "FMT-BRIEF-1",
        refusals: &["FFOREST-REF-110", "FFOREST-REF-308", "FFOREST-REF-492"],
        exits: &[0, 2, 3, 7],
        mcp_profile: "core",
        subject_arg: "<portfolio>",
        subject_id_kind: None,
        has_landbase_discovery: false,
    },
    BriefRowSpec {
        name: "brief plan",
        cluster: "brief",
        milestone: Milestone::M1,
        kind: VerbKind::Read,
        worlds: &["sim", "replay", "shadow", "real"],
        runs_as: &[],
        latency_class: "bounded_sync",
        default_timeout_s: 30,
        pagination_supported: false,
        output_schema: "FMT-BRIEF-1",
        refusals: &["FFOREST-REF-110", "FFOREST-REF-308", "FFOREST-REF-492"],
        exits: &[0, 2, 3, 7],
        mcp_profile: "core",
        subject_arg: "<plan>",
        subject_id_kind: None,
        has_landbase_discovery: false,
    },
    BriefRowSpec {
        name: "brief sale",
        cluster: "brief",
        milestone: Milestone::M1,
        kind: VerbKind::Read,
        worlds: &["sim", "replay", "shadow", "real"],
        runs_as: &[],
        latency_class: "bounded_sync",
        default_timeout_s: 30,
        pagination_supported: false,
        output_schema: "FMT-BRIEF-1",
        refusals: &["FFOREST-REF-110", "FFOREST-REF-308", "FFOREST-REF-492"],
        exits: &[0, 2, 3, 7],
        mcp_profile: "core",
        subject_arg: "<sale>",
        subject_id_kind: None,
        has_landbase_discovery: false,
    },
];

#[derive(Clone, Debug, Eq, PartialEq)]
struct BriefRefusalInner {
    code: RefusalCode,
    exit: ExitCode,
    what: String,
    where_: String,
    fix_cmd: Option<CommandRef>,
    fix_hint: String,
}

/// Structured refusal for `brief` operations (`110`/2, `308`/7, `322`/2, `492`/3).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BriefRefusal {
    inner: Box<BriefRefusalInner>,
}

impl BriefRefusal {
    pub fn usage(
        where_: impl Into<String>,
        what: impl Into<String>,
        fix_cmd: Option<CommandRef>,
        fix_hint: impl Into<String>,
    ) -> Self {
        Self {
            inner: Box::new(BriefRefusalInner {
                code: REF_110,
                exit: ExitCode(2),
                what: what.into(),
                where_: where_.into(),
                fix_cmd,
                fix_hint: fix_hint.into(),
            }),
        }
    }

    pub fn locked_322(verb: &str) -> Self {
        Self {
            inner: Box::new(BriefRefusalInner {
                code: REF_322,
                exit: ExitCode(2),
                what: format!("locked verb `{verb}` is above the active milestone ceiling"),
                where_: "brief.locked".to_owned(),
                fix_cmd: Some(CommandRef {
                    verb: VerbId("capabilities".to_owned()),
                    argv: vec![Arg::new("--json".to_owned()).expect("arg")],
                }),
                fix_hint: "Inspect available verbs at the active milestone with `fforest capabilities --json`."
                    .to_owned(),
            }),
        }
    }

    pub fn ceiling_492(slug: &str) -> Self {
        Self {
            inner: Box::new(BriefRefusalInner {
                code: REF_492,
                exit: ExitCode(3),
                what: format!("claim `{slug}` exceeds the active claim ceiling"),
                where_: "brief.ceiling".to_owned(),
                fix_cmd: Some(CommandRef {
                    verb: VerbId("robot-docs".to_owned()),
                    argv: vec![Arg::new("ceiling".to_owned()).expect("arg")],
                }),
                fix_hint: "Inspect active claim ceilings with `fforest robot-docs ceiling`."
                    .to_owned(),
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

impl From<WorldRefusal> for BriefRefusal {
    fn from(w: WorldRefusal) -> Self {
        Self {
            inner: Box::new(BriefRefusalInner {
                code: w.code(),
                exit: w.exit(),
                what: w.what().to_owned(),
                where_: w.where_().to_owned(),
                fix_cmd: w.fix_cmd().cloned(),
                fix_hint: w.fix_hint().to_owned(),
            }),
        }
    }
}

impl From<Refusal> for BriefRefusal {
    fn from(r: Refusal) -> Self {
        Self {
            inner: Box::new(BriefRefusalInner {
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

impl fmt::Display for BriefRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} (exit {}) at {}: {}",
            self.inner.code, self.inner.exit.0, self.inner.where_, self.inner.what
        )
    }
}

fn milestone_str(m: Milestone) -> &'static str {
    match m {
        Milestone::M0 => "M0",
        Milestone::M1 => "M1",
        Milestone::M2 => "M2",
        Milestone::M3 => "M3",
        Milestone::M4 => "M4",
    }
}

impl std::error::Error for BriefRefusal {}

/// Compute `Brief.view = derive_key("FMT-BRIEF-1/view")` over P-8
/// `[principal, world, scope, sorted clearance labels]` (`B3D-WP-09-30 (2)`).
pub fn compute_view_digest(
    principal: &Principal,
    world_spec: &str,
    scope: &str,
    clearance_labels: &[String],
) -> Digest32 {
    let mut sorted: Vec<String> = clearance_labels.to_vec();
    sorted.sort();
    sorted.dedup();
    let val = Value::Array(vec![
        principal.to_value(),
        Value::str(world_spec),
        Value::str(scope),
        Value::Array(sorted.into_iter().map(Value::Str).collect()),
    ]);
    let bytes = canonical::encode(&val).expect("view P-8");
    Digest32::derive(BRIEF_VIEW_DOMAIN, &bytes)
}

/// Detect a registered prefixed ID token (e.g. `C-<12+ hex>`, `FC-...`, `PLAN-...`, `LB-...`,
/// `OCC-...`, `JOB-...`) so wrong-kind arguments refuse `110`/2 naming both kinds (`§12.4`).
fn detect_prefixed_kind(raw: &str) -> Option<&'static str> {
    let (prefix, rest) = raw.split_once('-')?;
    if rest.is_empty() {
        return None;
    }
    let hex_body = rest.len() >= 12 && rest.bytes().all(|b| b.is_ascii_hexdigit());
    match prefix {
        "C" | "CLM" if hex_body => Some("ClaimId"),
        "FC" if hex_body => Some("ForecastId"),
        "LB" if hex_body => Some("LandbaseId"),
        "PLAN" | "PLN" if hex_body => Some("PlanDigest"),
        "OCC" if hex_body => Some("OccurrenceId"),
        "JOB" if rest.len() == 16 && rest.bytes().all(|b| b.is_ascii_hexdigit()) => Some("JobId"),
        _ => None,
    }
}

/// Validate `<id>` for a given [`BriefSubjectKind`] (`BD-310` Assembly step 1).
pub fn parse_subject_id(kind: BriefSubjectKind, raw: &str) -> Result<TypedId, BriefRefusal> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(BriefRefusal::usage(
            "brief.subject",
            format!("missing subject id; expected {}", kind.expected_id_kind()),
            None,
            format!("Provide a valid {}.", kind.expected_id_kind()),
        ));
    }
    let detected = detect_prefixed_kind(trimmed);
    match kind {
        BriefSubjectKind::Plan => {
            if let Some(other) = detected
                && other != "PlanDigest"
            {
                return Err(BriefRefusal::usage(
                    "brief.subject",
                    format!(
                        "wrong id kind `{other}` for `{trimmed}`; expected `PlanDigest` (prefix `PLAN-`)"
                    ),
                    None,
                    "Provide a `PlanDigest` (`PLAN-<hex>`).",
                ));
            }
            if detected != Some("PlanDigest") {
                return Err(BriefRefusal::usage(
                    "brief.subject",
                    format!("malformed PlanDigest `{trimmed}`; expected `PLAN-<12+ hex>`"),
                    None,
                    "Provide a `PlanDigest` (`PLAN-<hex>`).",
                ));
            }
            TypedId::new(trimmed).map_err(|_| {
                BriefRefusal::usage(
                    "brief.subject",
                    format!("invalid PlanDigest `{trimmed}`"),
                    None,
                    "Provide a valid `PlanDigest`.",
                )
            })
        }
        BriefSubjectKind::Stand
        | BriefSubjectKind::Tract
        | BriefSubjectKind::Basket
        | BriefSubjectKind::Portfolio
        | BriefSubjectKind::Sale => {
            if let Some(other) = detected {
                let expected = kind.expected_id_kind();
                return Err(BriefRefusal::usage(
                    "brief.subject",
                    format!(
                        "wrong id kind `{other}` for `{trimmed}`; expected `{expected}`"
                    ),
                    None,
                    format!("Supply a `{expected}` identifier (no discovery key registered at M1)."),
                ));
            }
            TypedId::new(trimmed).map_err(|_| {
                BriefRefusal::usage(
                    "brief.subject",
                    format!("invalid {} `{trimmed}`", kind.expected_id_kind()),
                    None,
                    format!("Provide a valid {}.", kind.expected_id_kind()),
                )
            })
        }
    }
}

/// Validate extra CLI flags passed to `brief` (`OPEN-SURF-2`, `B3D-WP-09-31 (3)`, `B3D-WP-09-02`):
/// - `--budget-tokens` refuses `110`/2 with `fix_hint` naming `--budget-bytes`.
/// - `--cursor` / `--limit` / `--count` refuse `110`/2 (non-paginated rows).
pub fn check_brief_flags(argv: &[&str]) -> Result<(), BriefRefusal> {
    for &tok in argv {
        if tok == "--budget-tokens" || tok.starts_with("--budget-tokens=") {
            return Err(BriefRefusal::usage(
                "brief.flag.budget_tokens",
                "unknown flag `--budget-tokens`: no tokenizer is registered at M1 (OPEN-SURF-2)",
                None,
                "Use `--budget-bytes N` (canonical-JSON bytes; default 32,768).",
            ));
        }
        if tok == "--cursor"
            || tok.starts_with("--cursor=")
            || tok == "--limit"
            || tok.starts_with("--limit=")
            || tok == "--count"
        {
            return Err(BriefRefusal::usage(
                "brief.flag.pagination",
                format!("unknown flag `{tok}`: brief verbs are not paginated"),
                None,
                "Use `--budget-bytes N` and `--since <digest>` instead of pagination flags.",
            ));
        }
    }
    Ok(())
}

/// Canonical P-8 Value encoding of one [`BriefItem`], used for byte-budget accounting, sorting,
/// and per-item delta digests (`FMT-BRIEF-1/item`).
pub fn brief_item_to_value(item: &BriefItem) -> Value {
    match item {
        BriefItem::Card(card) => {
            let v = canonical::decode(&card.p8_bytes()).expect("valid ClaimCard P-8");
            obj([("card", v)])
        }
        BriefItem::Stale(s) => obj([(
            "stale",
            obj([
                ("current", s.current.to_value()),
                ("expected", s.expected.to_value()),
                ("id", Value::str(s.id.as_str())),
            ]),
        )]),
        BriefItem::Ref(cmd) => obj([("ref", command_ref_to_value(cmd))]),
        BriefItem::Action(act) => obj([(
            "action",
            obj([
                ("cmd", command_ref_to_value(&act.cmd)),
                ("destructive", Value::Bool(act.destructive)),
                ("requires", Value::str(act.requires.as_str())),
                (
                    "requires_input",
                    Value::Array(
                        act.requires_input
                            .iter()
                            .map(|n| Value::str(format!("{n:?}")))
                            .collect(),
                    ),
                ),
                ("why", Value::str(&act.why)),
            ]),
        )]),
    }
}

fn command_ref_to_value(cmd: &CommandRef) -> Value {
    obj([
        (
            "argv",
            Value::Array(cmd.argv.iter().map(|a| Value::str(a.as_str())).collect()),
        ),
        ("verb", Value::str(cmd.verb.as_str())),
    ])
}

/// Canonical P-8 bytes of one [`BriefItem`].
pub fn brief_item_p8_bytes(item: &BriefItem) -> Vec<u8> {
    canonical::encode(&brief_item_to_value(item)).expect("BriefItem P-8")
}

/// Per-item digest `derive_key("FMT-BRIEF-1/item")` over the item's P-8 bytes (`B3D-WP-09-32`).
pub fn brief_item_digest(item: &BriefItem) -> Digest32 {
    Digest32::derive(BRIEF_ITEM_DOMAIN, &brief_item_p8_bytes(item))
}

/// Canonical P-8 bytes of a [`Brief`] (`B3D-WP-09-30 (1)`, `B3D-WP-09-31 (2)`).
pub fn brief_to_p8_bytes(brief: &Brief) -> Vec<u8> {
    let sections_val = Value::Array(
        brief
            .sections
            .iter()
            .map(|sec| {
                obj([
                    ("id", Value::str(sec.id.as_str())),
                    (
                        "items",
                        Value::Array(sec.items.iter().map(brief_item_to_value).collect()),
                    ),
                ])
            })
            .collect(),
    );
    let omitted_val = Value::Array(
        brief
            .omitted
            .iter()
            .map(|o| {
                obj([
                    ("bytes", Value::Int(i128::from(o.bytes))),
                    ("drilldown", command_ref_to_value(&o.drilldown)),
                    ("name", Value::str(o.name.as_str())),
                ])
            })
            .collect(),
    );
    let anchor_val = obj([
        ("as_of", Value::Int(i128::from(brief.anchor.as_of.as_micros()))),
        ("build", brief.anchor.build.0.to_value()),
        ("cells", brief.anchor.cells.to_value()),
        ("data_hash", brief.anchor.data_hash.to_value()),
        ("freshness", Value::str(&brief.anchor.freshness)),
    ]);
    let val = obj([
        ("anchor", anchor_val),
        ("build", brief.build.0.to_value()),
        ("omitted", omitted_val),
        ("sections", sections_val),
        ("subject", Value::str(brief.subject.as_str())),
        ("view", brief.view.to_value()),
    ]);
    canonical::encode(&val).expect("Brief P-8")
}

/// `BriefItem::Ref` emitted for a class with no producer at the build's milestone (`B3D-FINAL-28`).
pub fn unproduced_class_notice_item() -> BriefItem {
    BriefItem::Ref(CommandRef {
        verb: VerbId("robot-docs".to_owned()),
        argv: vec![Arg::new("ceiling".to_owned()).expect("arg")],
    })
}

/// Candidate item paired with its confidentiality [`Label`], optional multi-decision flip margins
/// (`B3D-WP-09-31 (1)`), and optional ceiling key (`B3D-WP-09-72`).
#[derive(Clone, Debug, PartialEq)]
pub struct CandidateBriefItem {
    pub item: BriefItem,
    pub label: Label,
    /// Additional decision flip margins when a card participates in multiple decisions.
    pub extra_margins: Vec<ExactQty>,
    pub ceiling_key: Option<CeilingKey>,
}

/// Candidate inputs per section for assembling a brief (`None` means no producer at M1 →
/// `B3D-FINAL-28` single `BriefItem::Ref(fforest robot-docs ceiling)`).
#[derive(Clone, Debug, Default)]
pub struct BriefCandidates {
    pub sections: BTreeMap<String, Option<Vec<CandidateBriefItem>>>,
}

impl BriefCandidates {
    /// Set a produced section (even if empty).
    pub fn set_produced(&mut self, section: &str, items: Vec<CandidateBriefItem>) {
        self.sections.insert(section.to_owned(), Some(items));
    }

    /// Explicitly mark a section as unproduced at the active milestone (`B3D-FINAL-28`).
    pub fn set_unproduced(&mut self, section: &str) {
        self.sections.insert(section.to_owned(), None);
    }
}

// ---------------------------------------------------------------------------
// order submodule
// ---------------------------------------------------------------------------
pub mod order {
    use super::*;
    use std::cmp::Ordering;

    /// Exact comparison of `|a|` vs `|b|` for two `ExactQty` values (scaling to the larger
    /// decimal scale with exact integer arithmetic).
    pub fn cmp_abs_exact_qty(a: ExactQty, b: ExactQty) -> Ordering {
        let a_abs = a.mantissa.unsigned_abs();
        let b_abs = b.mantissa.unsigned_abs();
        if a.scale == b.scale {
            return a_abs.cmp(&b_abs);
        }
        let diff = a.scale.abs_diff(b.scale);
        let pow10 = 10u128.checked_pow(u32::from(diff));
        match (a.scale < b.scale, pow10) {
            (true, Some(p)) => match a_abs.checked_mul(p) {
                Some(lhs) => lhs.cmp(&b_abs),
                None => Ordering::Greater,
            },
            (false, Some(p)) => match b_abs.checked_mul(p) {
                Some(rhs) => a_abs.cmp(&rhs),
                None => Ordering::Less,
            },
            (true, None) => {
                if a_abs == 0 {
                    0u128.cmp(&b_abs)
                } else {
                    Ordering::Greater
                }
            }
            (false, None) => {
                if b_abs == 0 {
                    a_abs.cmp(&0u128)
                } else {
                    Ordering::Less
                }
            }
        }
    }

    /// Minimum `|FlipMargin.margin|` across a candidate item's primary `ClaimCard.uu` and any
    /// additional decision margins (`B3D-WP-09-31 (1)`).
    pub fn min_abs_margin(item: &CandidateBriefItem) -> Option<ExactQty> {
        let mut best: Option<ExactQty> = None;
        let mut consider = |q: ExactQty| {
            best = match best {
                None => Some(q),
                Some(cur) if cmp_abs_exact_qty(q, cur) == Ordering::Less => Some(q),
                Some(cur) => Some(cur),
            };
        };
        if let BriefItem::Card(ref card) = item.item
            && let Some(UuTerm::FlipMargin(fm)) = card.uu()
        {
            consider(fm.margin());
        }
        for &m in &item.extra_margins {
            consider(m);
        }
        best
    }

    /// Sort key tiebreaker: canonical ClaimId hex bytes for `Card`, or canonical P-8 bytes for
    /// non-card items (`B3D-WP-09-31 (1)`).
    fn canonical_tie_bytes(item: &BriefItem) -> Vec<u8> {
        match item {
            BriefItem::Card(card) => format!("C-{}", card.id().0.to_hex()).into_bytes(),
            other => brief_item_p8_bytes(other),
        }
    }

    /// Deterministically sort items within a section:
    /// `|FlipMargin.margin|` ascending (minimum over decisions; no FlipMargin last), ties broken
    /// on canonical id / P-8 bytes (`B3D-WP-09-31 (1)`).
    pub fn sort_section_items(items: &mut [CandidateBriefItem]) {
        items.sort_by(|a, b| {
            let ma = min_abs_margin(a);
            let mb = min_abs_margin(b);
            match (ma, mb) {
                (Some(qa), Some(qb)) => cmp_abs_exact_qty(qa, qb),
                (Some(_), None) => Ordering::Less,
                (None, Some(_)) => Ordering::Greater,
                (None, None) => Ordering::Equal,
            }
            .then_with(|| canonical_tie_bytes(&a.item).cmp(&canonical_tie_bytes(&b.item)))
        });
    }

    #[cfg(test)]
    pub mod tests {
        use super::*;
        use crate::brief::tests::make_card;
        use fforest_core::units::MeasUnit;

        #[test]
        fn flip_margin_then_id() {
            let c_neg3 = make_card(0x03, Some(ExactQty::new(-3, 0, MeasUnit(0))));
            let c_pos1 = make_card(0x02, Some(ExactQty::new(1, 0, MeasUnit(0))));
            let c_neg1 = make_card(0x01, Some(ExactQty::new(-1, 0, MeasUnit(0))));
            let c_pos5 = make_card(0x05, Some(ExactQty::new(5, 0, MeasUnit(0))));
            let c_none = make_card(0x00, None);

            let mut items = vec![c_none.clone(), c_pos5.clone(), c_neg3.clone(), c_pos1.clone(), c_neg1.clone()];
            sort_section_items(&mut items);

            let ids: Vec<Digest32> = items
                .iter()
                .map(|c| match &c.item {
                    BriefItem::Card(card) => card.id().0,
                    _ => unreachable!(),
                })
                .collect();
            // |1| tie broken by canonical id bytes: compare c_neg1 vs c_pos1 ids
            let id_neg1 = match &c_neg1.item {
                BriefItem::Card(c) => c.id().0,
                _ => unreachable!(),
            };
            let id_pos1 = match &c_pos1.item {
                BriefItem::Card(c) => c.id().0,
                _ => unreachable!(),
            };
            let (first_one, second_one) = if id_neg1.to_hex() <= id_pos1.to_hex() {
                (id_neg1, id_pos1)
            } else {
                (id_pos1, id_neg1)
            };
            let id_neg3 = match &c_neg3.item {
                BriefItem::Card(c) => c.id().0,
                _ => unreachable!(),
            };
            let id_pos5 = match &c_pos5.item {
                BriefItem::Card(c) => c.id().0,
                _ => unreachable!(),
            };
            let id_none = match &c_none.item {
                BriefItem::Card(c) => c.id().0,
                _ => unreachable!(),
            };
            assert_eq!(ids, vec![first_one, second_one, id_neg3, id_pos5, id_none]);
        }

        #[test]
        fn min_margin_over_decisions() {
            let mut multi = make_card(0x10, Some(ExactQty::new(-4, 0, MeasUnit(0))));
            multi.extra_margins.push(ExactQty::new(2, 0, MeasUnit(0)));
            let single3 = make_card(0x11, Some(ExactQty::new(3, 0, MeasUnit(0))));
            let single1 = make_card(0x12, Some(ExactQty::new(1, 0, MeasUnit(0))));

            let mut items = vec![single3.clone(), multi.clone(), single1.clone()];
            sort_section_items(&mut items);
            assert_eq!(min_abs_margin(&items[0]).map(|q| q.mantissa), Some(1));
            assert_eq!(min_abs_margin(&items[1]).map(|q| q.mantissa), Some(2));
            assert_eq!(min_abs_margin(&items[2]).map(|q| q.mantissa), Some(3));
        }
    }
}

// ---------------------------------------------------------------------------
// budget submodule
// ---------------------------------------------------------------------------
pub mod budget {
    use super::*;

    /// Drilldown command for a clipped brief class (`B3D-WP-09-03`).
    pub fn drilldown_for_section(subject: &TypedId, section: &str) -> CommandRef {
        match section {
            "claims" => CommandRef {
                verb: VerbId("claim list".to_owned()),
                argv: vec![
                    Arg::new("--subject".to_owned()).expect("arg"),
                    Arg::new(subject.as_str().to_owned()).expect("arg"),
                ],
            },
            _ => CommandRef {
                verb: VerbId("robot-docs".to_owned()),
                argv: vec![Arg::new(section.to_owned()).expect("arg")],
            },
        }
    }

    /// Output of greedy canonical-byte budget filling across the five brief sections.
    #[derive(Clone, Debug, PartialEq)]
    pub struct BudgetedBrief {
        pub brief: Brief,
        pub page: Page,
        pub drilldown_actions: Vec<NextAction>,
    }

    /// Greedily fill the five sections in fixed order within `budget_bytes` canonical-JSON bytes
    /// of the WHOLE `Brief` (including `omitted`), obeying §29.8 / `B3D-WP-09-31 (2)`:
    /// - The FIRST item that does not fit closes its class; every remaining item in that class
    ///   is clipped (even if a later smaller item would fit).
    /// - Later classes still attempt to fill.
    /// - Each clipped class is appended to `omitted` with `bytes` = exact canonical byte length
    ///   of its clipped items and a drilldown `CommandRef`, plus one drilldown `NextAction`.
    /// - `Page.bytes_used` equals the exact canonical byte length of the emitted `Brief`.
    pub fn fill_brief_budget(
        subject: TypedId,
        anchor: AnchorView,
        build: BuildId,
        view: Digest32,
        ordered_sections: Vec<(SectionId, Vec<BriefItem>)>,
        budget_bytes: u32,
    ) -> BudgetedBrief {
        let total: u64 = ordered_sections.iter().map(|(_, v)| v.len() as u64).sum();
        let mut built_sections: Vec<Section> = ordered_sections
            .iter()
            .map(|(id, _)| Section {
                id: id.clone(),
                items: Vec::new(),
            })
            .collect();
        let mut omitted: Vec<Omitted> = Vec::new();
        let mut drilldown_actions: Vec<NextAction> = Vec::new();

        for (sec_idx, (sec_id, candidates)) in ordered_sections.into_iter().enumerate() {
            let mut clipped_start: Option<usize> = None;
            for (item_idx, item) in candidates.iter().enumerate() {
                built_sections[sec_idx].items.push(item.clone());
                let candidate_brief = Brief {
                    subject: subject.clone(),
                    anchor: anchor.clone(),
                    build,
                    view,
                    sections: built_sections.clone(),
                    omitted: omitted.clone(),
                };
                let candidate_bytes = brief_to_p8_bytes(&candidate_brief).len() as u32;
                if candidate_bytes <= budget_bytes {
                    continue;
                }
                // First misfit closes this class!
                built_sections[sec_idx].items.pop();
                clipped_start = Some(item_idx);
                break;
            }

            if let Some(start) = clipped_start {
                let clipped_slice = &candidates[start..];
                let clipped_val = Value::Array(
                    clipped_slice.iter().map(brief_item_to_value).collect(),
                );
                let clipped_bytes = canonical::encode(&clipped_val)
                    .expect("clipped P-8")
                    .len() as u32;
                let drilldown = drilldown_for_section(&subject, sec_id.as_str());

                // If adding the Omitted record itself pushes above budget, pop the last kept
                // item in this section (if any) so whole-brief bytes stay <= budget whenever possible.
                let mut current_start = start;
                let mut current_clipped_bytes = clipped_bytes;
                loop {
                    let mut test_omitted = omitted.clone();
                    test_omitted.push(Omitted {
                        name: sec_id.clone(),
                        bytes: current_clipped_bytes,
                        drilldown: drilldown.clone(),
                    });
                    let test_brief = Brief {
                        subject: subject.clone(),
                        anchor: anchor.clone(),
                        build,
                        view,
                        sections: built_sections.clone(),
                        omitted: test_omitted,
                    };
                    if (brief_to_p8_bytes(&test_brief).len() as u32) <= budget_bytes
                        || built_sections[sec_idx].items.is_empty()
                    {
                        break;
                    }
                    built_sections[sec_idx].items.pop();
                    current_start = current_start.saturating_sub(1);
                    let new_slice = &candidates[current_start..];
                    let new_val = Value::Array(
                        new_slice.iter().map(brief_item_to_value).collect(),
                    );
                    current_clipped_bytes = canonical::encode(&new_val)
                        .expect("clipped P-8")
                        .len() as u32;
                }

                omitted.push(Omitted {
                    name: sec_id.clone(),
                    bytes: current_clipped_bytes,
                    drilldown: drilldown.clone(),
                });
                drilldown_actions.push(NextAction {
                    cmd: drilldown,
                    why: format!("drill down into clipped brief section `{}`", sec_id.as_str()),
                    requires: Requires::None,
                    destructive: false,
                    requires_input: Vec::new(),
                });
            }
        }

        let brief = Brief {
            subject,
            anchor,
            build,
            view,
            sections: built_sections,
            omitted: omitted.clone(),
        };
        let bytes_used = brief_to_p8_bytes(&brief).len() as u32;
        let returned: u32 = brief.sections.iter().map(|s| s.items.len() as u32).sum();
        let truncated = !omitted.is_empty();
        let page = Page {
            total,
            returned,
            truncated,
            next_cursor: None,
            budget_bytes,
            bytes_used,
            omitted,
        };
        BudgetedBrief {
            brief,
            page,
            drilldown_actions,
        }
    }

    #[cfg(test)]
    pub mod tests {
        use super::*;
        use crate::brief::tests::{make_ref_item, sample_anchor};

        fn section_vec(
            s0: Vec<BriefItem>,
            s1: Vec<BriefItem>,
            s2: Vec<BriefItem>,
        ) -> Vec<(SectionId, Vec<BriefItem>)> {
            vec![
                (SectionId("claims".to_owned()), s0),
                (SectionId("obligations".to_owned()), s1),
                (SectionId("market".to_owned()), s2),
                (SectionId("decisions".to_owned()), vec![]),
                (SectionId("next_actions".to_owned()), vec![]),
            ]
        }

        #[test]
        fn first_misfit_closes_class() {
            // Class 1 has 4 items: 2 small, 1 HUGE (3rd), 1 tiny (4th).
            // Budget chosen so items 1 & 2 fit, item 3 misfits (closing class 1 so item 4 is
            // clipped too even though item 4 is tiny), and class 2's tiny item still fills!
            let tiny1 = make_ref_item("claim list", "a");
            let tiny2 = make_ref_item("claim list", "b");
            let huge3 = make_ref_item("claim list", &"x".repeat(400));
            let tiny4 = make_ref_item("claim list", "c");
            let sec2_tiny = make_ref_item("market show", "m");

            // Measure exact size of empty brief + 2 tiny items + omitted + sec2_tiny.
            let probe = fill_brief_budget(
                TypedId::new("STAND-1").expect("id"),
                sample_anchor(),
                BuildId(Digest32([0xbb; 32])),
                Digest32([0x11; 32]),
                section_vec(vec![tiny1.clone(), tiny2.clone()], vec![sec2_tiny.clone()], vec![]),
                32_768,
            );
            let budget = probe.page.bytes_used + 220;

            let res = fill_brief_budget(
                TypedId::new("STAND-1").expect("id"),
                sample_anchor(),
                BuildId(Digest32([0xbb; 32])),
                Digest32([0x11; 32]),
                section_vec(
                    vec![tiny1.clone(), tiny2.clone(), huge3.clone(), tiny4.clone()],
                    vec![sec2_tiny.clone()],
                    vec![],
                ),
                budget,
            );

            assert_eq!(res.brief.sections[0].items, vec![tiny1, tiny2]);
            assert_eq!(res.brief.sections[1].items, vec![sec2_tiny]);
            assert_eq!(res.brief.omitted.len(), 1);
            assert_eq!(res.brief.omitted[0].name.as_str(), "claims");
            let expected_clipped = canonical::encode(&Value::Array(vec![
                brief_item_to_value(&huge3),
                brief_item_to_value(&tiny4),
            ]))
            .expect("p8")
            .len() as u32;
            assert_eq!(res.brief.omitted[0].bytes, expected_clipped);
        }

        #[test]
        fn later_classes_fill() {
            let huge_s2 = make_ref_item("obligations list", &"z".repeat(600));
            let small_s3 = make_ref_item("market show", "ok");
            let base = fill_brief_budget(
                TypedId::new("STAND-1").expect("id"),
                sample_anchor(),
                BuildId(Digest32([0xbb; 32])),
                Digest32([0x11; 32]),
                section_vec(vec![], vec![], vec![small_s3.clone()]),
                32_768,
            );
            let budget = base.page.bytes_used + 200;
            let res = fill_brief_budget(
                TypedId::new("STAND-1").expect("id"),
                sample_anchor(),
                BuildId(Digest32([0xbb; 32])),
                Digest32([0x11; 32]),
                section_vec(vec![], vec![huge_s2], vec![small_s3.clone()]),
                budget,
            );
            assert!(res.brief.sections[1].items.is_empty());
            assert_eq!(res.brief.sections[2].items, vec![small_s3]);
            assert_eq!(res.brief.omitted.len(), 1);
            assert_eq!(res.brief.omitted[0].name.as_str(), "obligations");
        }

        #[test]
        fn pagination_set_on_clip() {
            let small = make_ref_item("claim list", "a");
            let unclipped = fill_brief_budget(
                TypedId::new("STAND-1").expect("id"),
                sample_anchor(),
                BuildId(Digest32([0xbb; 32])),
                Digest32([0x11; 32]),
                section_vec(vec![small.clone()], vec![], vec![]),
                32_768,
            );
            assert!(!unclipped.page.truncated);
            assert!(unclipped.brief.omitted.is_empty());

            let huge = make_ref_item("claim list", &"q".repeat(900));
            let clipped = fill_brief_budget(
                TypedId::new("STAND-1").expect("id"),
                sample_anchor(),
                BuildId(Digest32([0xbb; 32])),
                Digest32([0x11; 32]),
                section_vec(vec![small, huge], vec![], vec![]),
                unclipped.page.bytes_used + 200,
            );
            assert!(clipped.page.truncated);
            assert!(clipped.page.bytes_used <= clipped.page.budget_bytes);
            assert!(!clipped.drilldown_actions.is_empty());
        }

        #[test]
        fn budget_counts_whole_brief() {
            let small = make_ref_item("claim list", "a");
            let huge = make_ref_item("claim list", &"w".repeat(800));
            let base = fill_brief_budget(
                TypedId::new("STAND-1").expect("id"),
                sample_anchor(),
                BuildId(Digest32([0xbb; 32])),
                Digest32([0x11; 32]),
                section_vec(vec![small.clone()], vec![], vec![]),
                32_768,
            );
            let res = fill_brief_budget(
                TypedId::new("STAND-1").expect("id"),
                sample_anchor(),
                BuildId(Digest32([0xbb; 32])),
                Digest32([0x11; 32]),
                section_vec(vec![small, huge.clone()], vec![], vec![]),
                base.page.bytes_used + 200,
            );
            assert_eq!(res.page.bytes_used, brief_to_p8_bytes(&res.brief).len() as u32);
            let expected_clip =
                canonical::encode(&Value::Array(vec![brief_item_to_value(&huge)]))
                    .expect("p8")
                    .len() as u32;
            assert_eq!(res.brief.omitted[0].bytes, expected_clip);
        }

        #[test]
        fn clip_page_shape() {
            let huge1 = make_ref_item("claim list", &"a".repeat(700));
            let huge2 = make_ref_item("market show", &"b".repeat(700));
            let base = fill_brief_budget(
                TypedId::new("STAND-1").expect("id"),
                sample_anchor(),
                BuildId(Digest32([0xbb; 32])),
                Digest32([0x11; 32]),
                section_vec(vec![], vec![], vec![]),
                32_768,
            );
            let res = fill_brief_budget(
                TypedId::new("STAND-1").expect("id"),
                sample_anchor(),
                BuildId(Digest32([0xbb; 32])),
                Digest32([0x11; 32]),
                section_vec(vec![huge1], vec![], vec![huge2]),
                base.page.bytes_used + 350,
            );
            assert!(res.page.truncated);
            assert_eq!(res.page.next_cursor, None);
            assert_eq!(res.page.omitted.len(), 2);
            assert_eq!(res.drilldown_actions.len(), 2);
        }

        #[test]
        fn token_budget_refuses_110() {
            let err = check_brief_flags(&["--budget-tokens", "1000"])
                .expect_err("token budget must refuse 110");
            assert_eq!(err.code(), REF_110);
            assert_eq!(err.exit().0, 2);
            assert!(err.fix_hint().contains("--budget-bytes"));
        }
    }
}

// ---------------------------------------------------------------------------
// store submodule
// ---------------------------------------------------------------------------
pub mod store {
    use super::*;

    /// Stored `FMT-BRIEF-1` CAS entry retaining both canonical bytes and authorization labels so
    /// `--since` can re-authorize every base item on read (`INV-SURF-7`, `ADR-SURF-05`).
    #[derive(Clone, Debug, PartialEq)]
    pub struct StoredBriefEntry {
        pub digest: Digest32,
        pub p8_bytes: Vec<u8>,
        pub brief: Brief,
        pub item_labels: BTreeMap<Digest32, Label>,
    }

    /// Content-addressed brief store keyed by `derive_key("FMT-BRIEF-1/brief")` (`B3D-WP-09-30`).
    #[derive(Clone, Debug, Default)]
    pub struct BriefCasStore {
        entries: BTreeMap<Digest32, StoredBriefEntry>,
    }

    impl BriefCasStore {
        pub fn new() -> Self {
            Self::default()
        }

        /// Store a `Brief` by `derive_key("FMT-BRIEF-1/brief")` over its P-8 bytes.
        pub fn put(
            &mut self,
            brief: &Brief,
            item_labels: BTreeMap<Digest32, Label>,
        ) -> (Digest32, Vec<u8>) {
            let p8_bytes = brief_to_p8_bytes(brief);
            let digest = Digest32::derive(BRIEF_DIGEST_DOMAIN, &p8_bytes);
            self.entries.insert(
                digest,
                StoredBriefEntry {
                    digest,
                    p8_bytes: p8_bytes.clone(),
                    brief: brief.clone(),
                    item_labels,
                },
            );
            (digest, p8_bytes)
        }

        pub fn get(&self, digest: Digest32) -> Option<&StoredBriefEntry> {
            self.entries.get(&digest)
        }
    }

    #[cfg(test)]
    pub mod tests {
        use super::*;
        use crate::brief::tests::sample_anchor;

        #[test]
        fn brief_digest_context() {
            let brief = Brief {
                subject: TypedId::new("STAND-1").expect("id"),
                anchor: sample_anchor(),
                build: BuildId(Digest32([0xbb; 32])),
                view: Digest32([0x11; 32]),
                sections: BRIEF_SECTION_IDS
                    .iter()
                    .map(|s| Section {
                        id: SectionId((*s).to_owned()),
                        items: Vec::new(),
                    })
                    .collect(),
                omitted: Vec::new(),
            };
            let mut cas = BriefCasStore::new();
            let (digest, bytes) = cas.put(&brief, BTreeMap::new());
            assert_eq!(digest, Digest32::derive("FMT-BRIEF-1/brief", &bytes));
        }

        #[test]
        fn cas_round_trip() {
            let brief = Brief {
                subject: TypedId::new("STAND-2").expect("id"),
                anchor: sample_anchor(),
                build: BuildId(Digest32([0xbb; 32])),
                view: Digest32([0x22; 32]),
                sections: BRIEF_SECTION_IDS
                    .iter()
                    .map(|s| Section {
                        id: SectionId((*s).to_owned()),
                        items: vec![unproduced_class_notice_item()],
                    })
                    .collect(),
                omitted: Vec::new(),
            };
            let mut cas = BriefCasStore::new();
            let (digest, bytes) = cas.put(&brief, BTreeMap::new());
            let loaded = cas.get(digest).expect("loaded");
            assert_eq!(loaded.digest, digest);
            assert_eq!(loaded.p8_bytes, bytes);
            assert_eq!(loaded.brief, brief);
        }
    }
}

// ---------------------------------------------------------------------------
// delta submodule
// ---------------------------------------------------------------------------
pub mod delta {
    use super::store::BriefCasStore;
    use super::*;

    /// Per-cell ancestry check (`B3D-WP-09-32`): for every `(cell, base_seq, base_dig)` row in
    /// `base`, `current` has a row for `cell` with `cur_seq >= base_seq`, and if `cur_seq ==
    /// base_seq` then `cur_dig == base_dig`.
    pub fn anchor_is_lineage_ancestor(base: &Anchor, current: &Anchor) -> bool {
        let cur_map: BTreeMap<_, _> = current
            .rows()
            .iter()
            .map(|&(c, seq, dig)| (c, (seq, dig)))
            .collect();
        for &(cell, b_seq, b_dig) in base.rows() {
            let Some(&(c_seq, c_dig)) = cur_map.get(&cell) else {
                return false;
            };
            if c_seq < b_seq {
                return false;
            }
            if c_seq == b_seq && c_dig != b_dig {
                return false;
            }
        }
        true
    }

    /// Outcome of attempting `--since <base_digest>` (`B3D-WP-09-32`): either a verified
    /// `BriefDelta`, or fallback to the full current `Brief` with `brief_base_unavailable`.
    #[derive(Clone, Debug, PartialEq)]
    pub enum SinceOutcome {
        Delta(BriefDelta),
        FallbackFull(Warning),
    }

    /// Compute a re-authorized `--since <base_digest>` delta against `store` (`B3D-WP-09-32`).
    ///
    /// Falls back to full brief + `Warning("brief_base_unavailable")` (never a refusal, never a
    /// partial delta) if:
    /// - `base_digest` is unknown in `store`;
    /// - subject, build, view, or per-cell anchor lineage differs;
    /// - ANY item in the stored base is no longer readable under `caller_clearance` (preventing
    ///   revoked items from leaking via `removed` digests or diffs).
    pub fn compute_since_delta(
        base_digest: Digest32,
        current_digest: Digest32,
        current: &Brief,
        caller_clearance: &Clearance,
        store: &BriefCasStore,
    ) -> SinceOutcome {
        let fallback = || {
            SinceOutcome::FallbackFull(Warning {
                code: CodeId(WARN_BRIEF_BASE_UNAVAILABLE.to_owned()),
                message: "base brief digest unavailable, incompatible, or no longer authorized; returning full brief".to_owned(),
            })
        };

        let Some(base_entry) = store.get(base_digest) else {
            return fallback();
        };
        let base = &base_entry.brief;
        if base.subject != current.subject
            || base.build != current.build
            || base.view != current.view
            || !anchor_is_lineage_ancestor(&base.anchor.cells, &current.anchor.cells)
        {
            return fallback();
        }
        // Re-authorize every item in the base brief (INV-SURF-7, ADR-SURF-05).
        for label in base_entry.item_labels.values() {
            if !caller_clearance.can_read(label) {
                return fallback();
            }
        }

        let mut sections = Vec::with_capacity(BRIEF_SECTION_IDS.len());
        for &sec_name in &BRIEF_SECTION_IDS {
            let base_items: Vec<&BriefItem> = base
                .sections
                .iter()
                .find(|s| s.id.as_str() == sec_name)
                .map(|s| s.items.iter().collect())
                .unwrap_or_default();
            let cur_items: Vec<&BriefItem> = current
                .sections
                .iter()
                .find(|s| s.id.as_str() == sec_name)
                .map(|s| s.items.iter().collect())
                .unwrap_or_default();

            let base_map: BTreeMap<Digest32, &BriefItem> = base_items
                .into_iter()
                .map(|it| (brief_item_digest(it), it))
                .collect();
            let cur_map: BTreeMap<Digest32, &BriefItem> = cur_items
                .into_iter()
                .map(|it| (brief_item_digest(it), it))
                .collect();

            let mut added = Vec::new();
            for (&dig, &item) in &cur_map {
                if !base_map.contains_key(&dig) {
                    added.push(item.clone());
                }
            }
            let mut removed = Vec::new();
            for &dig in base_map.keys() {
                if !cur_map.contains_key(&dig) {
                    removed.push(dig);
                }
            }
            sections.push(SectionDelta {
                id: SectionId(sec_name.to_owned()),
                added,
                removed,
            });
        }

        SinceOutcome::Delta(BriefDelta {
            base: base_digest,
            current: current_digest,
            sections,
            omitted: current.omitted.clone(),
        })
    }

    #[cfg(test)]
    pub mod tests {
        use super::*;
        use crate::brief::tests::{make_ref_item, sample_anchor, sample_anchor_at};
        use fforest_core::authz::LabelTier;
        use fforest_core::ids::TenantId;

        fn mk_brief(anchor: AnchorView, build: BuildId, view: Digest32, items: Vec<BriefItem>) -> Brief {
            Brief {
                subject: TypedId::new("STAND-1").expect("id"),
                anchor,
                build,
                view,
                sections: BRIEF_SECTION_IDS
                    .iter()
                    .enumerate()
                    .map(|(i, &s)| Section {
                        id: SectionId(s.to_owned()),
                        items: if i == 0 { items.clone() } else { Vec::new() },
                    })
                    .collect(),
                omitted: Vec::new(),
            }
        }

        #[test]
        fn since_same_base_diffs() {
            let item_kept = make_ref_item("claim list", "kept");
            let item_old = make_ref_item("claim list", "old");
            let item_new = make_ref_item("claim list", "new");
            let b = BuildId(Digest32([0xbb; 32]));
            let v = Digest32([0x11; 32]);

            let base_brief = mk_brief(
                sample_anchor_at(1, Digest32([0x10; 32])),
                b,
                v,
                vec![item_kept.clone(), item_old.clone()],
            );
            let cur_brief = mk_brief(
                sample_anchor_at(2, Digest32([0x20; 32])),
                b,
                v,
                vec![item_kept, item_new.clone()],
            );
            let mut cas = BriefCasStore::new();
            let (base_dig, _) = cas.put(&base_brief, BTreeMap::new());
            let (cur_dig, _) = cas.put(&cur_brief, BTreeMap::new());

            let out = compute_since_delta(base_dig, cur_dig, &cur_brief, &Clearance::public(), &cas);
            let SinceOutcome::Delta(delta) = out else {
                panic!("expected Delta");
            };
            assert_eq!(delta.base, base_dig);
            assert_eq!(delta.current, cur_dig);
            assert_eq!(delta.sections[0].added, vec![item_new]);
            assert_eq!(delta.sections[0].removed, vec![brief_item_digest(&item_old)]);
        }

        #[test]
        fn lineage_per_cell_ancestry() {
            let b = BuildId(Digest32([0xbb; 32]));
            let v = Digest32([0x11; 32]);
            // Base seq=5 > Current seq=2 -> NOT ancestor -> fallback!
            let base_brief = mk_brief(sample_anchor_at(5, Digest32([0x50; 32])), b, v, vec![]);
            let cur_brief = mk_brief(sample_anchor_at(2, Digest32([0x20; 32])), b, v, vec![]);
            let mut cas = BriefCasStore::new();
            let (base_dig, _) = cas.put(&base_brief, BTreeMap::new());
            let (cur_dig, _) = cas.put(&cur_brief, BTreeMap::new());
            let out = compute_since_delta(base_dig, cur_dig, &cur_brief, &Clearance::public(), &cas);
            assert!(matches!(out, SinceOutcome::FallbackFull(w) if w.code.as_str() == WARN_BRIEF_BASE_UNAVAILABLE));
        }

        #[test]
        fn since_unknown_base_full_with_warning() {
            let cur_brief = mk_brief(sample_anchor(), BuildId(Digest32([0xbb; 32])), Digest32([0x11; 32]), vec![]);
            let cas = BriefCasStore::new();
            let out = compute_since_delta(
                Digest32([0xfe; 32]),
                Digest32([0x01; 32]),
                &cur_brief,
                &Clearance::public(),
                &cas,
            );
            assert!(matches!(out, SinceOutcome::FallbackFull(w) if w.code.as_str() == WARN_BRIEF_BASE_UNAVAILABLE));
        }

        #[test]
        fn since_unauthorized_base_full_with_warning() {
            let secret_item = make_ref_item("claim list", "secret");
            let mut secret_label = Label::public();
            secret_label.tier = LabelTier::Venture;
            secret_label
                .tenants
                .insert(TenantId::new("secret-co").expect("tenant"));
            let mut labels = BTreeMap::new();
            labels.insert(brief_item_digest(&secret_item), secret_label);

            let b = BuildId(Digest32([0xbb; 32]));
            let v = Digest32([0x11; 32]);
            let base_brief = mk_brief(sample_anchor(), b, v, vec![secret_item]);
            let cur_brief = mk_brief(sample_anchor(), b, v, vec![]);
            let mut cas = BriefCasStore::new();
            let (base_dig, _) = cas.put(&base_brief, labels);
            let (cur_dig, _) = cas.put(&cur_brief, BTreeMap::new());

            let out = compute_since_delta(base_dig, cur_dig, &cur_brief, &Clearance::public(), &cas);
            assert!(matches!(out, SinceOutcome::FallbackFull(w) if w.code.as_str() == WARN_BRIEF_BASE_UNAVAILABLE));
        }

        #[test]
        fn since_other_build_or_view_full() {
            let b1 = BuildId(Digest32([0x01; 32]));
            let b2 = BuildId(Digest32([0x02; 32]));
            let v1 = Digest32([0x11; 32]);
            let v2 = Digest32([0x22; 32]);

            let base_brief = mk_brief(sample_anchor(), b1, v1, vec![]);
            let mut cas = BriefCasStore::new();
            let (base_dig, _) = cas.put(&base_brief, BTreeMap::new());

            let other_build = mk_brief(sample_anchor(), b2, v1, vec![]);
            let out_b = compute_since_delta(base_dig, Digest32([9; 32]), &other_build, &Clearance::public(), &cas);
            assert!(matches!(out_b, SinceOutcome::FallbackFull(w) if w.code.as_str() == WARN_BRIEF_BASE_UNAVAILABLE));

            let other_view = mk_brief(sample_anchor(), b1, v2, vec![]);
            let out_v = compute_since_delta(base_dig, Digest32([9; 32]), &other_view, &Clearance::public(), &cas);
            assert!(matches!(out_v, SinceOutcome::FallbackFull(w) if w.code.as_str() == WARN_BRIEF_BASE_UNAVAILABLE));
        }
    }
}

// ---------------------------------------------------------------------------
// assemble submodule
// ---------------------------------------------------------------------------
pub mod assemble {
    use super::budget::fill_brief_budget;
    use super::delta::{SinceOutcome, compute_since_delta};
    use super::order::sort_section_items;
    use super::store::BriefCasStore;
    use super::*;
    use crate::envelope::ViewKind;

    /// Full execution request for `fforest brief <leaf> <id>`.
    #[derive(Clone, Debug)]
    pub struct BriefRequest {
        pub kind: BriefSubjectKind,
        pub raw_subject: String,
        pub budget_bytes: u32,
        pub since: Option<Digest32>,
        pub bindings: BindingInputs,
        pub anchor: AnchorView,
        pub build: BuildId,
        pub principal: Principal,
        pub scope: String,
        pub clearance: Clearance,
        pub clearance_labels: Vec<String>,
        pub milestone: Milestone,
    }

    /// Output of executing a `brief` leaf: the `FMT-ENV-1` envelope plus the stored `Brief`
    /// CAS digest.
    #[derive(Clone, Debug, PartialEq)]
    pub struct BriefOutcome {
        pub envelope: Envelope,
        pub brief_digest: Digest32,
    }

    /// Execute `fforest brief stand|tract|basket|portfolio|plan|sale <id>` end-to-end:
    /// 1. Check world binding (refuses 110 unbound, 308 implicit Real or world mismatch).
    /// 2. Validate `<id>` kind (`110`/2 on wrong kind).
    /// 3. Re-authorize every candidate item against `req.clearance` (`INV-SURF-7`).
    /// 4. Check claim ceiling keys via `ceiling_guard` (`492`/3 on claim above ceiling).
    /// 5. Collect the 5 sections in fixed order (unproduced sections emit single `Ref(robot-docs ceiling)`).
    /// 6. Sort each section by `|FlipMargin|` ascending then canonical id.
    /// 7. Greedily fill `budget_bytes` canonical-JSON bytes, recording `omitted` and `Page`.
    /// 8. Store Brief in `cas` by `derive_key("FMT-BRIEF-1/brief")`.
    /// 9. If `--since <base>` supplied, diff re-authorized base or fall back to full brief + warning.
    pub fn execute_brief(
        req: &BriefRequest,
        candidates: &BriefCandidates,
        ceiling_guard: Option<&dyn CeilingGuard>,
        cas: &mut BriefCasStore,
    ) -> Result<BriefOutcome, BriefRefusal> {
        let binding = check_verb_world_access(
            req.kind.verb_name(),
            &[ViewKind::Sim, ViewKind::Replay, ViewKind::Shadow, ViewKind::Real],
            &req.bindings,
        )?;
        let subject = parse_subject_id(req.kind, &req.raw_subject)?;

        let world_spec = format!(
            "{}:{:?}:{:?}",
            binding.view.kind.as_str(),
            binding.view.instance,
            binding.view.tenant
        );
        let view = compute_view_digest(
            &req.principal,
            &world_spec,
            &req.scope,
            &req.clearance_labels,
        );

        let mut ordered_sections: Vec<(SectionId, Vec<BriefItem>)> =
            Vec::with_capacity(BRIEF_SECTION_IDS.len());
        let mut kept_labels: BTreeMap<Digest32, Label> = BTreeMap::new();
        let mut ceiling_keys: Vec<Option<CeilingKey>> = Vec::new();

        for &sec_name in &BRIEF_SECTION_IDS {
            let sec_id = SectionId(sec_name.to_owned());
            match candidates.sections.get(sec_name) {
                Some(Some(raw_items)) => {
                    let mut authorized: Vec<CandidateBriefItem> = raw_items
                        .iter()
                        .filter(|c| req.clearance.can_read(&c.label))
                        .cloned()
                        .collect();
                    sort_section_items(&mut authorized);
                    let mut items = Vec::with_capacity(authorized.len());
                    for c in authorized {
                        ceiling_keys.push(c.ceiling_key.clone());
                        kept_labels.insert(brief_item_digest(&c.item), c.label);
                        items.push(c.item);
                    }
                    ordered_sections.push((sec_id, items));
                }
                _ => {
                    // B3D-FINAL-28: unproduced class emits one Ref to `fforest robot-docs ceiling`,
                    // zero Warning and zero Stale notice.
                    let notice = unproduced_class_notice_item();
                    kept_labels.insert(brief_item_digest(&notice), Label::public());
                    ordered_sections.push((sec_id, vec![notice]));
                }
            }
        }

        if let Some(guard) = ceiling_guard
            && let Err(code) = check_ceiling_keys(&ceiling_keys, guard)
        {
            if code == REF_492 {
                let slug = ceiling_keys
                    .iter()
                    .flatten()
                    .next()
                    .map(|k| k.slug.as_str())
                    .unwrap_or("claim");
                return Err(BriefRefusal::ceiling_492(slug));
            }
            return Err(Refusal::at(code, "brief.ceiling").expect("refusal").into());
        }

        let budgeted = fill_brief_budget(
            subject,
            req.anchor.clone(),
            req.build,
            view,
            ordered_sections,
            req.budget_bytes,
        );
        let (brief_digest, _) = cas.put(&budgeted.brief, kept_labels);

        let (data, warnings) = if let Some(base_digest) = req.since {
            match compute_since_delta(
                base_digest,
                brief_digest,
                &budgeted.brief,
                &req.clearance,
                cas,
            ) {
                SinceOutcome::Delta(d) => (Data::BriefDelta(d), Vec::new()),
                SinceOutcome::FallbackFull(w) => (Data::Brief(budgeted.brief), vec![w]),
            }
        } else {
            (Data::Brief(budgeted.brief), Vec::new())
        };

        let mut env = Envelope::ok(
            VerbId(req.kind.verb_name().to_owned()),
            SchemaId("FMT-BRIEF-1".to_owned()),
            binding.view,
            req.anchor.clone(),
            data,
            Epistemic::empty_data(CeilingId::new(milestone_str(req.milestone)).expect("ceiling")),
        );
        env.pagination = Some(budgeted.page);
        env.warnings = warnings;
        env.next_actions = budgeted.drilldown_actions;
        Ok(BriefOutcome {
            envelope: env,
            brief_digest,
        })
    }
}

#[cfg(test)]
pub mod tests {
    use super::assemble::{BriefRequest, execute_brief};
    use super::store::BriefCasStore;
    use super::*;
    use crate::envelope::{Data, validate};
    use std::collections::BTreeSet;
    use fforest_claim::claim::assess::{AssessAt, AssessEvidence, StateFacts, assess};
    use fforest_claim::claim::representation::Representation;
    use fforest_claim::claim::support::{SpatialSupport, Support, TemporalSupport};
    use fforest_claim::claim::{
        Additivity, Claim, ClaimCard, ClaimDraft, EpistemicStatus, ProvenanceNode, TransformCap,
    };
    use fforest_claim::measurand::MeasurandFamily;
    use fforest_core::authz::LabelTier;
    use fforest_core::data_contract::RowState;
    use fforest_core::ids::{
        BuildDigest, CELL_CLAIM, FamilyDigest, HostId, LandbaseId, MethodEditionId, PersonId,
        PolicyDigest, RoleId, StandId, SubjectRef, TenantId, TruthCommitment, WorldId, WorldKind,
    };
    use fforest_core::kernelctl::DeterminismClass;
    use fforest_core::refusal::{ArgName, REF_308, VerbSpec, VerbTable};
    use fforest_core::time::{
        ForestTime, RecordRef, TemporalStamp, TimeBounds, TimeEvidence, TimeSource,
    };
    use fforest_core::units::{
        BasisSet, DistSpec, FlipBound, FlipMargin, Interval, MeasUnit, MeasurandId, QtySpec,
        QuantityKind, Ratio, ValidityBox,
    };

    pub(crate) fn sample_anchor_at(seq: u64, digest: Digest32) -> AnchorView {
        let cells = Anchor::new(vec![(CELL_CLAIM, seq, digest)]).expect("anchor");
        AnchorView {
            as_of: ForestTime::from_micros(1_767_225_600_000_000),
            build: BuildDigest(Digest32([0x22; 32])),
            cells,
            data_hash: digest,
            freshness: "current".to_owned(),
            stale_parents: vec![],
        }
    }

    pub(crate) fn sample_anchor() -> AnchorView {
        sample_anchor_at(1, Digest32([0x33; 32]))
    }

    pub(crate) fn make_ref_item(verb: &str, arg: &str) -> BriefItem {
        BriefItem::Ref(CommandRef {
            verb: VerbId(verb.to_owned()),
            argv: vec![Arg::new(arg.to_owned()).expect("arg")],
        })
    }

    pub(crate) fn make_card(seed: u8, margin: Option<ExactQty>) -> CandidateBriefItem {
        let world = WorldKind::Sim {
            world: WorldId(Digest32([0x51; 32])),
            truth: TruthCommitment::new(
                FamilyDigest(Digest32([0x52; 32])),
                Digest32([0x53; 32]),
                vec![],
                HostId("sealer-1".to_owned()),
            )
            .expect("truth"),
        };
        let transform = Digest32([seed; 32]);
        let (provenance, _) = ProvenanceNode::from_edges(vec![], transform, vec![], vec![])
            .expect("prov")
            .into_parts();
        let t0 = ForestTime::from_micros(1_767_225_600_000_000);
        let t1 = ForestTime::from_micros(1_767_312_000_000_000);
        let tb = TimeBounds::new(
            t0,
            t0,
            TimeEvidence {
                source: TimeSource::Mirror,
                receipt: None,
            },
        )
        .expect("tb");
        let uu = margin.map(|m| {
            UuTerm::FlipMargin(FlipMargin::new(
                Digest32([seed; 32]),
                m,
                FlipBound::Unbounded,
            ))
        });
        let draft = ClaimDraft {
            world,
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
                scale: None,
            },
            support: Support {
                landbase: Some(LandbaseId(Digest32([1; 32]))),
                space: SpatialSupport::Stand(StandId::new("stand-1").expect("stand")),
                time: TemporalSupport::Instant(t0),
                cluster: None,
            },
            additivity: Additivity::NonAdditive { rule: None },
            repr: Representation::Closed(DistSpec::Bernoulli {
                p: Ratio::new(1, 2).expect("1/2"),
            }),
            epistemic: EpistemicStatus::KnownKnown,
            absence: None,
            uu,
            validity: ValidityBox::new(vec![]).expect("vb"),
            provenance,
            provenance_spill: None,
            confidentiality: Label::public(),
            origin: Principal::Human {
                person: PersonId::new("analyst").expect("p"),
                role: RoleId::new("analyst").expect("r"),
            },
            forecast: None,
            time: TemporalStamp {
                valid: Interval::new(t0, t1).expect("iv"),
                collected: None,
                available: tb,
                recorded: RecordRef {
                    cell: CELL_CLAIM,
                    seq: u64::from(seed) + 1,
                    at: tb,
                },
                vintage: None,
            },
            determinism: DeterminismClass::BitwisePortable,
            supersedes: None,
        };
        let claim = Claim::new(draft, &[], TransformCap::assertion(transform)).expect("claim");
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
                as_of: t0,
                anchor: Anchor::new(vec![(CELL_CLAIM, 1, Digest32([1; 32]))]).expect("a"),
                policy: PolicyDigest(Digest32([2; 32])),
            },
            &[],
            &AssessEvidence {
                calibration: &[],
                acts: &[],
                facts: &facts,
            },
        )
        .expect("assess");
        CandidateBriefItem {
            item: BriefItem::Card(Box::new(ClaimCard::render(&claim, &assessment))),
            label: Label::public(),
            extra_margins: Vec::new(),
            ceiling_key: None,
        }
    }

    fn sim_bindings() -> BindingInputs {
        BindingInputs {
            flag_world: Some(format!("sim:W-{}", Digest32([0x51; 32]).to_hex())),
            env_world: None,
            session_world: None,
        }
    }

    fn base_req(kind: BriefSubjectKind, raw_subject: &str) -> BriefRequest {
        BriefRequest {
            kind,
            raw_subject: raw_subject.to_owned(),
            budget_bytes: DEFAULT_BRIEF_BUDGET_BYTES,
            since: None,
            bindings: sim_bindings(),
            anchor: sample_anchor(),
            build: BuildId(Digest32([0xbb; 32])),
            principal: Principal::Human {
                person: PersonId::new("analyst").expect("p"),
                role: RoleId::new("analyst").expect("r"),
            },
            scope: "m1-default".to_owned(),
            clearance: Clearance::public(),
            clearance_labels: vec!["public".to_owned()],
            milestone: Milestone::M1,
        }
    }

    #[test]
    fn wrong_kind_id_refuses_110() {
        let req = base_req(
            BriefSubjectKind::Stand,
            "C-1111111111111111111111111111111111111111111111111111111111111111",
        );
        let mut cas = BriefCasStore::new();
        let err = execute_brief(&req, &BriefCandidates::default(), None, &mut cas)
            .expect_err("wrong kind refuses 110");
        assert_eq!(err.code(), REF_110);
        assert_eq!(err.exit().0, 2);
        assert!(err.what().contains("ClaimId"));
        assert!(err.what().contains("StandId"));
        assert_eq!(err.fix_cmd(), None);
        assert!(err.fix_hint().contains("StandId"));
    }

    #[test]
    fn portfolio_and_sale_ids_parse() {
        assert!(parse_subject_id(BriefSubjectKind::Portfolio, "south-pine-fund-1").is_ok());
        assert!(parse_subject_id(BriefSubjectKind::Sale, "ga-tract-2026-q1").is_ok());
        let bad = parse_subject_id(
            BriefSubjectKind::Sale,
            "C-2222222222222222222222222222222222222222222222222222222222222222",
        )
        .expect_err("prefixed ClaimId rejected for Sale");
        assert_eq!(bad.code(), REF_110);
    }

    #[test]
    fn unproduced_class_ref_notice() {
        let mut cands = BriefCandidates::default();
        cands.set_produced("claims", vec![make_card(1, None)]);
        cands.set_unproduced("obligations");
        cands.set_unproduced("market");
        cands.set_produced("decisions", vec![]);
        cands.set_produced("next_actions", vec![]);

        let mut cas = BriefCasStore::new();
        let out = execute_brief(
            &base_req(BriefSubjectKind::Stand, "STD-1"),
            &cands,
            None,
            &mut cas,
        )
        .expect("brief");
        assert!(out.envelope.warnings.is_empty());
        let Data::Brief(ref brief) = out.envelope.data else {
            panic!("expected Brief");
        };
        assert_eq!(brief.sections.len(), 5);
        for sec_name in ["obligations", "market"] {
            let sec = brief
                .sections
                .iter()
                .find(|s| s.id.as_str() == sec_name)
                .expect("section present");
            assert_eq!(sec.items.len(), 1);
            assert_eq!(sec.items[0], unproduced_class_notice_item());
        }
    }

    #[test]
    fn rows_values_decided() {
        assert_eq!(BRIEF_ROWS.len(), 6);
        for row in &BRIEF_ROWS {
            assert_eq!(row.cluster, "brief");
            assert_eq!(row.milestone, Milestone::M1);
            assert_eq!(row.kind, VerbKind::Read);
            assert_eq!(row.worlds, &["sim", "replay", "shadow", "real"]);
            assert!(row.runs_as.is_empty());
            assert_eq!(row.latency_class, "bounded_sync");
            assert_eq!(row.default_timeout_s, 30);
            assert!(!row.pagination_supported);
            assert_eq!(row.output_schema, "FMT-BRIEF-1");
            assert_eq!(row.refusals, &["FFOREST-REF-110", "FFOREST-REF-308", "FFOREST-REF-492"]);
            assert_eq!(row.exits, &[0, 2, 3, 7]);
            assert_eq!(row.mcp_profile, "core");
            match row.name {
                "brief stand" => {
                    assert_eq!(row.subject_id_kind, Some("StandId"));
                    assert!(row.has_landbase_discovery);
                }
                "brief tract" => {
                    assert_eq!(row.subject_id_kind, Some("TractId"));
                    assert!(row.has_landbase_discovery);
                }
                "brief basket" => {
                    assert_eq!(row.subject_id_kind, Some("BasketId"));
                    assert!(row.has_landbase_discovery);
                }
                _ => {
                    assert_eq!(row.subject_id_kind, None);
                    assert!(!row.has_landbase_discovery);
                }
            }
        }
    }

    #[test]
    fn payload_variants() {
        let mut cands = BriefCandidates::default();
        cands.set_produced("claims", vec![make_card(1, None)]);
        let mut cas = BriefCasStore::new();
        let req1 = base_req(BriefSubjectKind::Stand, "STD-1");
        let out1 = execute_brief(&req1, &cands, None, &mut cas).expect("brief");
        assert!(matches!(out1.envelope.data, Data::Brief(_)));

        let mut req2 = req1;
        req2.since = Some(out1.brief_digest);
        let out2 = execute_brief(&req2, &cands, None, &mut cas).expect("delta");
        assert!(matches!(out2.envelope.data, Data::BriefDelta(_)));
    }

    #[test]
    fn view_digest_inputs() {
        let p1 = Principal::Human {
            person: PersonId::new("a").expect("p"),
            role: RoleId::new("r").expect("r"),
        };
        let p2 = Principal::Human {
            person: PersonId::new("b").expect("p"),
            role: RoleId::new("r").expect("r"),
        };
        let d0 = compute_view_digest(&p1, "sim:W-1", "s1", &["b".into(), "a".into()]);
        // Reordering clearance labels gives identical digest!
        let d_reordered = compute_view_digest(&p1, "sim:W-1", "s1", &["a".into(), "b".into()]);
        assert_eq!(d0, d_reordered);
        // Changing principal, world, scope, or one label changes digest.
        assert_ne!(d0, compute_view_digest(&p2, "sim:W-1", "s1", &["a".into(), "b".into()]));
        assert_ne!(d0, compute_view_digest(&p1, "sim:W-2", "s1", &["a".into(), "b".into()]));
        assert_ne!(d0, compute_view_digest(&p1, "sim:W-1", "s2", &["a".into(), "b".into()]));
        assert_ne!(d0, compute_view_digest(&p1, "sim:W-1", "s1", &["a".into(), "c".into()]));
    }

    #[test]
    fn claim_above_ceiling_refuses_492() {
        struct DenyAll492;
        impl CeilingGuard for DenyAll492 {
            fn check(&self, _key: &CeilingKey) -> Result<(), RefusalCode> {
                Err(REF_492)
            }
        }
        let mut card = make_card(1, None);
        card.ceiling_key = Some(CeilingKey {
            slug: "claim.m2.live_skill".to_owned(),
            scope: "us-ga".to_owned(),
            receipt_task: None,
        });
        let mut cands = BriefCandidates::default();
        cands.set_produced("claims", vec![card]);
        let mut cas = BriefCasStore::new();
        let err = execute_brief(
            &base_req(BriefSubjectKind::Stand, "STD-1"),
            &cands,
            Some(&DenyAll492),
            &mut cas,
        )
        .expect_err("above ceiling must refuse 492");
        assert_eq!(err.code(), REF_492);
        assert_eq!(err.exit().0, 3);
    }

    #[test]
    fn implicit_real_refuses_308() {
        let mut req = base_req(BriefSubjectKind::Stand, "STD-1");
        req.bindings = BindingInputs {
            flag_world: None,
            env_world: None,
            session_world: Some("real:pineco".to_owned()),
        };
        let mut cas = BriefCasStore::new();
        let err = execute_brief(&req, &BriefCandidates::default(), None, &mut cas)
            .expect_err("implicit real refuses 308");
        assert_eq!(err.code(), REF_308);
        assert_eq!(err.exit().0, 7);
    }

    #[test]
    fn cursor_flag_refuses_110() {
        let err = check_brief_flags(&["--cursor", "abc"]).expect_err("cursor refuses 110");
        assert_eq!(err.code(), REF_110);
        assert_eq!(err.exit().0, 2);
    }

    #[test]
    fn no_bare_numbers() {
        let mut cands = BriefCandidates::default();
        cands.set_produced("claims", vec![make_card(1, Some(ExactQty::new(5, 0, MeasUnit(0))))]);
        let mut cas = BriefCasStore::new();
        let out = execute_brief(
            &base_req(BriefSubjectKind::Stand, "STD-1"),
            &cands,
            None,
            &mut cas,
        )
        .expect("brief");
        let line = out.envelope.to_json_line().expect("json");
        let verbs = VerbTable::new(
            vec![VerbSpec {
                name: VerbId("brief stand".to_owned()),
                milestone: Milestone::M1,
                kind: VerbKind::Read,
                args: vec![ArgName::new("<stand>").expect("arg")],
            }],
            Milestone::M1,
        )
        .expect("verbs");
        let res = validate(line.as_bytes(), &verbs);
        assert!(res.is_ok(), "envelope validation failed: {res:?}");
    }

    #[test]
    fn prop_determinism_20_runs() {
        let mut cands = BriefCandidates::default();
        cands.set_produced(
            "claims",
            vec![
                make_card(1, Some(ExactQty::new(3, 0, MeasUnit(0)))),
                make_card(2, Some(ExactQty::new(-1, 0, MeasUnit(0)))),
            ],
        );
        let req = base_req(BriefSubjectKind::Stand, "STD-1");
        let mut cas0 = BriefCasStore::new();
        let out0 = execute_brief(&req, &cands, None, &mut cas0).expect("brief");
        let line0 = out0.envelope.to_json_line().expect("json");
        for _ in 0..20 {
            let mut cas = BriefCasStore::new();
            let out = execute_brief(&req, &cands, None, &mut cas).expect("brief");
            assert_eq!(out.brief_digest, out0.brief_digest);
            assert_eq!(out.envelope.to_json_line().expect("json"), line0);
        }
    }

    #[test]
    fn prop_budget_monotonicity_and_bound() {
        let mut cands = BriefCandidates::default();
        cands.set_produced(
            "claims",
            (0..6u8)
                .map(|i| make_card(i, Some(ExactQty::new(i128::from(i) + 1, 0, MeasUnit(0)))))
                .collect(),
        );
        let mut prev_ids: BTreeSet<Digest32> = BTreeSet::new();
        for budget in [512u32, 1024, 2048, 4096, 8192, 32_768] {
            let mut req = base_req(BriefSubjectKind::Stand, "STD-1");
            req.budget_bytes = budget;
            let mut cas = BriefCasStore::new();
            let out = execute_brief(&req, &cands, None, &mut cas).expect("brief");
            let page = out.envelope.pagination.as_ref().expect("page");
            assert!(
                page.bytes_used <= budget || page.truncated,
                "budget={budget} bytes_used={} truncated={}",
                page.bytes_used,
                page.truncated
            );
            let Data::Brief(ref b) = out.envelope.data else {
                panic!("brief");
            };
            let cur_ids: BTreeSet<Digest32> = b.sections[0]
                .items
                .iter()
                .map(brief_item_digest)
                .collect();
            assert!(
                prev_ids.is_subset(&cur_ids),
                "monotonicity violated at budget={budget}"
            );
            prev_ids = cur_ids;
        }
    }

    #[test]
    fn prop_order_independence() {
        let items: Vec<CandidateBriefItem> = (1..=5u8)
            .map(|i| make_card(i, Some(ExactQty::new(i128::from(6 - i), 0, MeasUnit(0)))))
            .collect();
        let mut c1 = BriefCandidates::default();
        c1.set_produced("claims", items.clone());
        let mut rev = items;
        rev.reverse();
        let mut c2 = BriefCandidates::default();
        c2.set_produced("claims", rev);

        let req = base_req(BriefSubjectKind::Stand, "STD-1");
        let mut cas1 = BriefCasStore::new();
        let mut cas2 = BriefCasStore::new();
        let o1 = execute_brief(&req, &c1, None, &mut cas1).expect("b1");
        let o2 = execute_brief(&req, &c2, None, &mut cas2).expect("b2");
        assert_eq!(o1.brief_digest, o2.brief_digest);
        assert_eq!(
            o1.envelope.to_json_line().expect("j1"),
            o2.envelope.to_json_line().expect("j2")
        );
    }

    #[test]
    fn prop_reauthorization() {
        let mut secret_label = Label::public();
        secret_label.tier = LabelTier::Venture;
        secret_label
            .tenants
            .insert(TenantId::new("pineco").expect("tenant"));
        let mut restricted_card = make_card(9, Some(ExactQty::new(1, 0, MeasUnit(0))));
        restricted_card.label = secret_label;
        let public_card = make_card(2, Some(ExactQty::new(5, 0, MeasUnit(0))));

        let mut cands = BriefCandidates::default();
        cands.set_produced("claims", vec![restricted_card.clone(), public_card]);

        // Cleared caller sees both items and stores base brief in CAS.
        let mut cleared = Clearance::public();
        cleared.max_tier = LabelTier::Venture;
        cleared
            .tenants
            .insert(TenantId::new("pineco").expect("tenant"));
        let mut req_cleared = base_req(BriefSubjectKind::Stand, "STD-1");
        req_cleared.clearance = cleared;
        let mut cas = BriefCasStore::new();
        let base_out = execute_brief(&req_cleared, &cands, None, &mut cas).expect("cleared");

        // Revoked caller (public clearance) requesting --since base_digest gets full brief +
        // warning, and the restricted item appears nowhere!
        let mut req_revoked = base_req(BriefSubjectKind::Stand, "STD-1");
        req_revoked.since = Some(base_out.brief_digest);
        let rev_out = execute_brief(&req_revoked, &cands, None, &mut cas).expect("revoked");
        assert!(
            rev_out
                .envelope
                .warnings
                .iter()
                .any(|w| w.code.as_str() == WARN_BRIEF_BASE_UNAVAILABLE)
        );
        let line = rev_out.envelope.to_json_line().expect("json");
        let restricted_id = match &restricted_card.item {
            BriefItem::Card(c) => c.id().0.to_hex(),
            _ => unreachable!(),
        };
        assert!(!line.contains(&restricted_id));
    }
}

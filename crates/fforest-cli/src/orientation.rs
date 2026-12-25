#![forbid(unsafe_code)]
//! §29.5 orientation verbs: bare `fforest`, `fforest triage`, `fforest next`, and
//! `fforest capabilities --json` (`BD-307`, Layer U; `B3D-WP-09-02`, `B3D-WP-09-03`,
//! `B3D-WP-09-60`, `B3D-WP-09-64`, `B3D-WP-09-65`, `B3D-WP-09-67`, `B3D-WP-09-73`).
//!
//! Pure U-layer orientation surface (`BitwisePortable`, zero `HashMap` iteration):
//! - Bare `fforest` dispatches identically to `fforest triage --json`.
//! - Every slice is bounded to a 1 s deadline (configurable per slice for deterministic tests);
//!   timeout emits `SliceState::Timeout`, `Warning("triage_slice_timeout")`, a runnable
//!   `fforest triage --focus <slice>` next action, `status: degraded`, exit `4`.
//! - `--actionable` drops `Requires::Human`, `Requires::Mandate`, and any `InputNeed::Role`
//!   not held by the caller.
//! - `capabilities` publishes ONLY rows at or below the active milestone ceiling (zero locked
//!   names anywhere in output) while listing `FFOREST-REF-322` with its fix
//!   `fforest capabilities --json`.

use crate::envelope::{
    AnchorView, CapabilitiesReport, CeilingId, ComponentHealth, Cursor, CursorBody, CursorStore,
    Data, Envelope, Epistemic, HealthState, Limit, NextAction, Omitted, Page, Requires,
    SliceState, TriageReport, TriageSlice, VerbEntry, Warning,
};
use crate::next_actions::Clearance;
use crate::world::{BindingInputs, WorldRefusal, resolve_world_binding};
use fforest_core::ids::{
    BuildDigest, CodeId, Digest32, RoleId, SchemaId, SectionId, SemVer, TypedId, VerbId,
};
use fforest_core::lift::hash::hash_bytes;
use fforest_core::refusal::{
    Arg, ArgName, CommandRef, DocAnchor, ExitCode, InputNeed, Milestone, REF_110, REF_218,
    REF_322, Refusal, RefusalCode, RefusalRow, VerbKind,
};
use fforest_core::time::ForestTime;
use fforest_runtime::wall_clock;

fn milestone_str(m: Milestone) -> &'static str {
    match m {
        Milestone::M0 => "M0",
        Milestone::M1 => "M1",
        Milestone::M2 => "M2",
        Milestone::M3 => "M3",
        Milestone::M4 => "M4",
    }
}
use std::collections::{BTreeMap, BTreeSet};
use std::sync::{OnceLock, RwLock};
use std::time::Duration;

/// Fixed warning code emitted when a triage slice exceeds its deadline (`B3D-WP-09-64`).
pub const WARN_TRIAGE_SLICE_TIMEOUT: &str = "triage_slice_timeout";

/// Canonical slice order for `triage` and `next` ranking (`B3D-WP-09-65 (2)`).
pub const SLICE_ORDER: [&str; 4] = ["ops", "authority", "gym", "forecasts"];

/// Default per-slice deadline (§29.5: 1 s).
pub const DEFAULT_SLICE_DEADLINE: Duration = Duration::from_secs(1);

/// Global CLI flags reported by `capabilities` (`B3D-WP-09-67`, CLI flags only).
pub const GLOBAL_CLI_FLAGS: [&str; 5] = [
    "--json",
    "--ndjson",
    "--color",
    "--world",
    "--progress",
];

/// Registered `FFOREST_*` environment variables reported by `capabilities` (`B3D-WP-09-73`).
pub const CAPABILITIES_ENV_VARS: [&str; 3] = [
    "FFOREST_WORLD",
    "FFOREST_SESSION",
    "FFOREST_JOB",
];

/// Spine §S10 exit codes reported by `capabilities` (exit 1 is never used).
pub const SPINE_EXITS: [u8; 9] = [0, 2, 3, 4, 5, 6, 7, 8, 9];

/// Decided `FMT-VERBS-1` row metadata for the 5 `BD-307` orientation verbs (`B3D-WP-09-02`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OrientationRowSpec {
    pub name: &'static str,
    pub cluster: &'static str,
    pub milestone: Milestone,
    pub kind: VerbKind,
    pub worlds: &'static [&'static str],
    pub runs_as: &'static [&'static str],
    pub latency_class: &'static str,
    pub default_timeout_s: u32,
    pub pagination_supported: bool,
    pub batch_stdin_supported: bool,
    pub args: &'static [&'static str],
    pub refusals: &'static [&'static str],
    pub exits: &'static [u8],
    pub mcp_profile: &'static str,
}

/// Canonical `B3D-WP-09-02` row definitions for `triage`, `next`, `capabilities`, `world list`,
/// and `world show`.
pub const ORIENTATION_ROWS: [OrientationRowSpec; 5] = [
    OrientationRowSpec {
        name: "triage",
        cluster: "triage",
        milestone: Milestone::M1,
        kind: VerbKind::Read,
        worlds: &[],
        runs_as: &[],
        latency_class: "bounded_sync",
        default_timeout_s: 30,
        pagination_supported: false,
        batch_stdin_supported: false,
        args: &["--focus", "--actionable"],
        refusals: &["FFOREST-REF-110"],
        exits: &[0, 2, 4],
        mcp_profile: "core",
    },
    OrientationRowSpec {
        name: "next",
        cluster: "next",
        milestone: Milestone::M1,
        kind: VerbKind::Read,
        worlds: &[],
        runs_as: &[],
        latency_class: "fast_sync",
        default_timeout_s: 30,
        pagination_supported: false,
        batch_stdin_supported: false,
        args: &["--actionable", "--count"],
        refusals: &["FFOREST-REF-110"],
        exits: &[0, 2],
        mcp_profile: "core",
    },
    OrientationRowSpec {
        name: "capabilities",
        cluster: "capabilities",
        milestone: Milestone::M1,
        kind: VerbKind::Read,
        worlds: &[],
        runs_as: &[],
        latency_class: "bounded_sync",
        default_timeout_s: 30,
        pagination_supported: true,
        batch_stdin_supported: false,
        args: &["--cluster"],
        refusals: &["FFOREST-REF-110"],
        exits: &[0, 2],
        mcp_profile: "core",
    },
    OrientationRowSpec {
        name: "world list",
        cluster: "world",
        milestone: Milestone::M1,
        kind: VerbKind::Read,
        worlds: &[],
        runs_as: &[],
        latency_class: "fast_sync",
        default_timeout_s: 30,
        pagination_supported: true,
        batch_stdin_supported: false,
        args: &[],
        refusals: &["FFOREST-REF-110"],
        exits: &[0, 2],
        mcp_profile: "core",
    },
    OrientationRowSpec {
        name: "world show",
        cluster: "world",
        milestone: Milestone::M1,
        kind: VerbKind::Read,
        worlds: &[],
        runs_as: &[],
        latency_class: "fast_sync",
        default_timeout_s: 30,
        pagination_supported: false,
        batch_stdin_supported: false,
        args: &[],
        refusals: &["FFOREST-REF-110"],
        exits: &[0, 2],
        mcp_profile: "core",
    },
];

/// One pending triage/next item produced by a [`TriageProvider`] (`B3D-WP-09-65 (3)`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TriageItem {
    pub id: TypedId,
    pub deadline: Option<ForestTime>,
    pub action: NextAction,
}

/// Extension trait implemented by M1–M4 sources to contribute pending items to `triage` and `next`
/// under a strict per-slice deadline (`B3D-WP-09-65 (3)`).
pub trait TriageProvider: Send + Sync {
    /// One of `"ops"`, `"authority"`, `"gym"`, or `"forecasts"`.
    fn slice(&self) -> &'static str;
    /// Produce pending items at `at`, aborting if `wall_clock() > deadline`.
    fn items(&self, at: &AnchorView, deadline: ForestTime) -> Result<Vec<TriageItem>, Refusal>;
}

static PROVIDERS: OnceLock<RwLock<Vec<Box<dyn TriageProvider>>>> = OnceLock::new();

fn providers() -> &'static RwLock<Vec<Box<dyn TriageProvider>>> {
    PROVIDERS.get_or_init(|| RwLock::new(Vec::new()))
}

/// Register a process-wide [`TriageProvider`] (`B3D-WP-09-65 (3)`).
pub fn register_provider(p: Box<dyn TriageProvider>) {
    if let Ok(mut guard) = providers().write() {
        guard.push(p);
    }
}

/// Deterministic in-memory [`TriageProvider`] useful for M1 fixtures and unit tests.
#[derive(Clone, Debug)]
pub struct StaticTriageProvider {
    pub slice_name: &'static str,
    pub entries: Vec<TriageItem>,
    pub simulate_timeout: bool,
}

impl TriageProvider for StaticTriageProvider {
    fn slice(&self) -> &'static str {
        self.slice_name
    }

    fn items(&self, _at: &AnchorView, deadline: ForestTime) -> Result<Vec<TriageItem>, Refusal> {
        if self.simulate_timeout || wall_clock() >= deadline {
            return Err(Refusal::at(REF_218, "triage.slice.timeout").expect("218"));
        }
        Ok(self.entries.clone())
    }
}

/// Build the operator triage item for an unanchored Shadow registration (`BD-307`, `B3D-WP-02a-15`,
/// `B3D-WP-09-15`): `fforest ledger anchor`, `requires: Human`, `destructive: true`, and
/// `InputNeed::Role { role: "ledger:operator", verb: "ledger anchor" }`.
pub fn unanchored_shadow_operator_item(
    registration_id: TypedId,
    deadline: Option<ForestTime>,
) -> TriageItem {
    TriageItem {
        id: registration_id,
        deadline,
        action: NextAction {
            cmd: CommandRef {
                verb: VerbId("ledger anchor".to_owned()),
                argv: Vec::new(),
            },
            why: "anchor unanchored Shadow registration as ledger:operator".to_owned(),
            requires: Requires::Human,
            destructive: true,
            requires_input: vec![InputNeed::Role {
                role: RoleId("ledger:operator".to_owned()),
                verb: VerbId("ledger anchor".to_owned()),
            }],
        },
    }
}

/// Default M1 doctor health header covering sealer, separation, FA, and mirrors (§29.5).
pub fn default_health_header() -> Vec<ComponentHealth> {
    vec![
        ComponentHealth {
            component: "sealer".to_owned(),
            state: HealthState::Healthy,
            since: None,
            details: "sealer socket reachable".to_owned(),
        },
        ComponentHealth {
            component: "separation".to_owned(),
            state: HealthState::Healthy,
            since: None,
            details: "world separation intact".to_owned(),
        },
        ComponentHealth {
            component: "fa".to_owned(),
            state: HealthState::Healthy,
            since: None,
            details: "financial authority closed at M1".to_owned(),
        },
        ComponentHealth {
            component: "mirrors".to_owned(),
            state: HealthState::Healthy,
            since: None,
            details: "mirrors verified".to_owned(),
        },
    ]
}

/// True iff `action` survives `--actionable` for `caller` (`B3D-WP-09-65 (1)`):
/// drops `Requires::Human`, `Requires::Mandate`, and any `InputNeed::Role` the caller lacks.
pub fn is_actionable_for(action: &NextAction, caller: &Clearance) -> bool {
    if matches!(action.requires, Requires::Human | Requires::Mandate) {
        return false;
    }
    for need in &action.requires_input {
        if let InputNeed::Role { role, .. } = need
            && !caller.roles.contains(role.as_str())
        {
            return false;
        }
    }
    true
}

fn slice_rank(slice: &str) -> usize {
    SLICE_ORDER
        .iter()
        .position(|s| *s == slice)
        .unwrap_or(SLICE_ORDER.len())
}

// ---------------------------------------------------------------------------
// triage submodule
// ---------------------------------------------------------------------------
pub mod triage {
    use super::*;

    /// `--focus` selector for `fforest triage`.
    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    pub enum Focus {
        Ops,
        Authority,
        Gym,
        Forecasts,
        All,
    }

    impl Focus {
        pub fn parse(raw: &str) -> Option<Self> {
            match raw {
                "ops" => Some(Self::Ops),
                "authority" => Some(Self::Authority),
                "gym" => Some(Self::Gym),
                "forecasts" => Some(Self::Forecasts),
                "all" => Some(Self::All),
                _ => None,
            }
        }

        pub const fn includes(self, slice: &str) -> bool {
            match self {
                Self::All => true,
                Self::Ops => matches!(slice.as_bytes(), b"ops"),
                Self::Authority => matches!(slice.as_bytes(), b"authority"),
                Self::Gym => matches!(slice.as_bytes(), b"gym"),
                Self::Forecasts => matches!(slice.as_bytes(), b"forecasts"),
            }
        }
    }

    /// Execution options for `fforest triage`.
    #[derive(Clone, Debug)]
    pub struct TriageRequest {
        pub focus: Focus,
        pub actionable: bool,
        pub milestone: Milestone,
        pub bindings: BindingInputs,
        pub anchor: AnchorView,
        pub health: Vec<ComponentHealth>,
        /// Optional per-slice deadline overrides (set `Duration::ZERO` on a slice to test
        /// deterministic timeout behavior per `B3D-WP-09-64`).
        pub slice_deadlines: BTreeMap<String, Duration>,
    }

    impl TriageRequest {
        pub fn default_at(anchor: AnchorView) -> Self {
            Self {
                focus: Focus::All,
                actionable: false,
                milestone: Milestone::M1,
                bindings: BindingInputs::default(),
                anchor,
                health: default_health_header(),
                slice_deadlines: BTreeMap::new(),
            }
        }
    }

    /// Collected triage slices, ranked items, timeout warnings, and rerun actions.
    pub type CollectedSlices = (
        Vec<TriageSlice>,
        Vec<(String, TriageItem)>,
        Vec<Warning>,
        Vec<NextAction>,
    );

    /// Collect ranked `(slice, TriageItem)` entries across the four slices, tracking per-slice
    /// `SliceState` and timeout warnings (`B3D-WP-09-64`, `B3D-WP-09-65`).
    pub fn collect_slices(
        req: &TriageRequest,
        caller: &Clearance,
        extra_providers: &[&dyn TriageProvider],
    ) -> CollectedSlices {
        let mut slice_states = Vec::with_capacity(SLICE_ORDER.len());
        let mut collected: Vec<(String, TriageItem)> = Vec::new();
        let mut warnings = Vec::new();
        let mut timeout_actions = Vec::new();

        for &slice_name in &SLICE_ORDER {
            if !req.focus.includes(slice_name) {
                slice_states.push(TriageSlice {
                    slice: slice_name.to_owned(),
                    state: SliceState::Skipped,
                });
                continue;
            }
            let budget = req
                .slice_deadlines
                .get(slice_name)
                .copied()
                .unwrap_or(DEFAULT_SLICE_DEADLINE);

            // Deterministic deadline-0 timeout path (B3D-WP-09-64).
            if budget.is_zero() {
                slice_states.push(TriageSlice {
                    slice: slice_name.to_owned(),
                    state: SliceState::Timeout,
                });
                warnings.push(Warning {
                    code: CodeId(WARN_TRIAGE_SLICE_TIMEOUT.to_owned()),
                    message: format!("triage slice `{slice_name}` exceeded its 1 s deadline"),
                });
                timeout_actions.push(NextAction {
                    cmd: CommandRef {
                        verb: VerbId("triage".to_owned()),
                        argv: vec![
                            Arg::new("--focus".to_owned()).expect("arg"),
                            Arg::new(slice_name.to_owned()).expect("arg"),
                        ],
                    },
                    why: format!("rerun timed-out triage slice `{slice_name}` individually"),
                    requires: Requires::None,
                    destructive: false,
                    requires_input: Vec::new(),
                });
                continue;
            }

            let budget_us = i64::try_from(budget.as_micros()).unwrap_or(i64::MAX);
            let deadline =
                ForestTime::from_micros(wall_clock().as_micros().saturating_add(budget_us));
            let mut slice_items = Vec::new();
            let mut timed_out = false;
            for provider in extra_providers {
                if provider.slice() != slice_name {
                    continue;
                }
                match provider.items(&req.anchor, deadline) {
                    Ok(items) => {
                        if wall_clock() > deadline {
                            timed_out = true;
                            break;
                        }
                        slice_items.extend(items);
                    }
                    Err(_) => {
                        timed_out = true;
                        break;
                    }
                }
            }

            if timed_out {
                // Discard partial items on timeout (BD-307 Scope §2).
                slice_states.push(TriageSlice {
                    slice: slice_name.to_owned(),
                    state: SliceState::Timeout,
                });
                warnings.push(Warning {
                    code: CodeId(WARN_TRIAGE_SLICE_TIMEOUT.to_owned()),
                    message: format!("triage slice `{slice_name}` exceeded its 1 s deadline"),
                });
                timeout_actions.push(NextAction {
                    cmd: CommandRef {
                        verb: VerbId("triage".to_owned()),
                        argv: vec![
                            Arg::new("--focus".to_owned()).expect("arg"),
                            Arg::new(slice_name.to_owned()).expect("arg"),
                        ],
                    },
                    why: format!("rerun timed-out triage slice `{slice_name}` individually"),
                    requires: Requires::None,
                    destructive: false,
                    requires_input: Vec::new(),
                });
            } else {
                slice_states.push(TriageSlice {
                    slice: slice_name.to_owned(),
                    state: SliceState::Computed,
                });
                for item in slice_items {
                    if !req.actionable || is_actionable_for(&item.action, caller) {
                        collected.push((slice_name.to_owned(), item));
                    }
                }
            }
        }

        // Canonical ranking: slice order -> deadline ascending (None last) -> id bytes.
        collected.sort_by(|(sa, ia), (sb, ib)| {
            slice_rank(sa)
                .cmp(&slice_rank(sb))
                .then_with(|| match (ia.deadline, ib.deadline) {
                    (Some(a), Some(b)) => a.cmp(&b),
                    (Some(_), None) => std::cmp::Ordering::Less,
                    (None, Some(_)) => std::cmp::Ordering::Greater,
                    (None, None) => std::cmp::Ordering::Equal,
                })
                .then_with(|| ia.id.as_str().as_bytes().cmp(ib.id.as_str().as_bytes()))
        });

        (slice_states, collected, warnings, timeout_actions)
    }

    /// Execute `fforest triage` (or bare `fforest`), returning `Data::Triage(TriageReport)`.
    pub fn execute_triage(
        req: &TriageRequest,
        caller: &Clearance,
        extra_providers: &[&dyn TriageProvider],
    ) -> Result<Envelope, WorldRefusal> {
        let binding = resolve_world_binding(&req.bindings)?;
        let (slices, items, warnings, timeout_actions) =
            collect_slices(req, caller, extra_providers);
        let any_timeout = slices.iter().any(|s| s.state == SliceState::Timeout);

        let report = TriageReport {
            milestone: CeilingId::new(milestone_str(req.milestone)).expect("ceiling"),
            slices,
            health: req.health.clone(),
        };

        let mut env = if any_timeout {
            Envelope::degraded(
                VerbId("triage".to_owned()),
                SchemaId("triage".to_owned()),
                binding.view,
                req.anchor.clone(),
                Data::Triage(report),
                Epistemic::empty_data(CeilingId::new(milestone_str(req.milestone)).expect("ceiling")),
            )
        } else {
            Envelope::ok(
                VerbId("triage".to_owned()),
                SchemaId("triage".to_owned()),
                binding.view,
                req.anchor.clone(),
                Data::Triage(report),
                Epistemic::empty_data(CeilingId::new(milestone_str(req.milestone)).expect("ceiling")),
            )
        };
        env.warnings = warnings;
        let mut actions: Vec<NextAction> = items.into_iter().map(|(_, i)| i.action).collect();
        actions.extend(timeout_actions);
        env.next_actions = actions;
        Ok(env)
    }

    /// Dispatch argv for bare `fforest` (`[]`) or `fforest triage [--focus ...] [--actionable]`.
    pub fn dispatch_bare_or_triage(
        argv: &[&str],
        base_req: &TriageRequest,
        caller: &Clearance,
        extra_providers: &[&dyn TriageProvider],
    ) -> Result<Envelope, WorldRefusal> {
        let mut req = base_req.clone();
        let mut i = 0;
        if argv.first().copied() == Some("triage") {
            i = 1;
        }
        while i < argv.len() {
            match argv[i] {
                "--json" | "--ndjson" => i += 1,
                "--actionable" => {
                    req.actionable = true;
                    i += 1;
                }
                "--focus" => {
                    let Some(val) = argv.get(i + 1).copied() else {
                        return Err(WorldRefusal::invalid_world_id_110("--focus"));
                    };
                    let Some(focus) = Focus::parse(val) else {
                        return Err(WorldRefusal::invalid_world_id_110(val));
                    };
                    req.focus = focus;
                    i += 2;
                }
                _ => i += 1,
            }
        }
        execute_triage(&req, caller, extra_providers)
    }

    #[cfg(test)]
    pub mod tests {
        use super::*;
        use crate::envelope::{Status, ViewKind};
        use fforest_core::ids::{Anchor, CELL_CLAIM};

        fn sample_anchor() -> AnchorView {
            let cells = Anchor::new(vec![(CELL_CLAIM, 1, Digest32([0x11; 32]))]).expect("anchor");
            AnchorView {
                as_of: ForestTime::from_micros(1_767_225_600_000_000),
                build: BuildDigest(Digest32([0x22; 32])),
                cells,
                data_hash: Digest32([0x33; 32]),
                freshness: "current".to_owned(),
                stale_parents: vec![],
            }
        }

        fn mk_item(id: &str, verb: &str, requires: Requires, role: Option<&str>) -> TriageItem {
            let mut inputs = Vec::new();
            if let Some(r) = role {
                inputs.push(InputNeed::Role {
                    role: RoleId(r.to_owned()),
                    verb: VerbId(verb.to_owned()),
                });
            }
            TriageItem {
                id: TypedId::new(id).expect("id"),
                deadline: None,
                action: NextAction {
                    cmd: CommandRef {
                        verb: VerbId(verb.to_owned()),
                        argv: Vec::new(),
                    },
                    why: "fixture".to_owned(),
                    requires,
                    destructive: false,
                    requires_input: inputs,
                },
            }
        }

        #[test]
        fn bare_fforest_is_triage() {
            let req = TriageRequest::default_at(sample_anchor());
            let env_bare =
                dispatch_bare_or_triage(&[], &req, &Clearance::public(), &[]).expect("bare");
            let env_triage =
                dispatch_bare_or_triage(&["triage", "--json"], &req, &Clearance::public(), &[])
                    .expect("triage");
            assert_eq!(env_bare.exit, ExitCode(0));
            assert_eq!(
                env_bare.to_json_line().expect("json"),
                env_triage.to_json_line().expect("json")
            );
        }

        #[test]
        fn unbound_reports_unbound() {
            let req = TriageRequest::default_at(sample_anchor());
            let env = execute_triage(&req, &Clearance::public(), &[]).expect("triage");
            assert_eq!(env.world.kind, ViewKind::Unbound);
            assert_eq!(env.exit, ExitCode(0));
        }

        #[test]
        fn focus_selects_slice() {
            for (focus_str, active) in [
                ("ops", "ops"),
                ("authority", "authority"),
                ("gym", "gym"),
                ("forecasts", "forecasts"),
            ] {
                let mut req = TriageRequest::default_at(sample_anchor());
                req.focus = Focus::parse(focus_str).expect("focus");
                let env = execute_triage(&req, &Clearance::public(), &[]).expect("triage");
                let Data::Triage(rep) = env.data else {
                    panic!("expected Data::Triage");
                };
                for s in &rep.slices {
                    if s.slice == active {
                        assert_eq!(s.state, SliceState::Computed);
                    } else {
                        assert_eq!(s.state, SliceState::Skipped);
                    }
                }
            }
            let req_all = TriageRequest::default_at(sample_anchor());
            let env_all = execute_triage(&req_all, &Clearance::public(), &[]).expect("all");
            let Data::Triage(rep_all) = env_all.data else {
                panic!("expected Data::Triage");
            };
            assert!(rep_all.slices.iter().all(|s| s.state == SliceState::Computed));
        }

        #[test]
        fn slow_slice_times_out() {
            let mut req = TriageRequest::default_at(sample_anchor());
            req.slice_deadlines
                .insert("forecasts".to_owned(), Duration::ZERO);
            let env = execute_triage(&req, &Clearance::public(), &[]).expect("partial");
            assert_eq!(env.status, Status::Degraded);
            assert_eq!(env.exit, ExitCode(4));
            let Data::Triage(ref rep) = env.data else {
                panic!("expected Data::Triage");
            };
            let fcst = rep
                .slices
                .iter()
                .find(|s| s.slice == "forecasts")
                .expect("forecasts");
            assert_eq!(fcst.state, SliceState::Timeout);
            assert!(
                rep.slices
                    .iter()
                    .filter(|s| s.slice != "forecasts")
                    .all(|s| s.state == SliceState::Computed)
            );
            assert!(env.warnings.iter().any(|w| {
                w.code.as_str() == WARN_TRIAGE_SLICE_TIMEOUT && w.message.contains("forecasts")
            }));
            assert!(env.next_actions.iter().any(|a| {
                a.cmd.verb.as_str() == "triage"
                    && a.cmd.argv.len() == 2
                    && a.cmd.argv[0].as_str() == "--focus"
                    && a.cmd.argv[1].as_str() == "forecasts"
            }));
        }

        #[test]
        fn complete_triage_exits_0() {
            let req = TriageRequest::default_at(sample_anchor());
            let env = execute_triage(&req, &Clearance::public(), &[]).expect("complete");
            assert_eq!(env.status, Status::Ok);
            assert_eq!(env.exit, ExitCode(0));
            assert!(
                !env.warnings
                    .iter()
                    .any(|w| w.code.as_str() == WARN_TRIAGE_SLICE_TIMEOUT)
            );
        }

        #[test]
        fn actionable_drops_mandate_and_role_items() {
            let prov = StaticTriageProvider {
                slice_name: "ops",
                entries: vec![
                    mk_item("IT-1", "world list", Requires::None, None),
                    mk_item("IT-2", "effect execute", Requires::Mandate, None),
                    mk_item("IT-3", "ledger anchor", Requires::None, Some("ledger:operator")),
                ],
                simulate_timeout: false,
            };
            let mut req = TriageRequest::default_at(sample_anchor());
            let env_all = execute_triage(&req, &Clearance::public(), &[&prov]).expect("all");
            assert_eq!(env_all.next_actions.len(), 3);

            req.actionable = true;
            let env_act = execute_triage(&req, &Clearance::public(), &[&prov]).expect("act");
            assert_eq!(env_act.next_actions.len(), 1);
            assert_eq!(env_act.next_actions[0].cmd.verb.as_str(), "world list");
        }

        #[test]
        fn provider_registered_slice() {
            let good_gym = StaticTriageProvider {
                slice_name: "gym",
                entries: vec![mk_item("GYM-1", "gym status", Requires::None, None)],
                simulate_timeout: false,
            };
            let req_ops = TriageRequest {
                focus: Focus::Ops,
                ..TriageRequest::default_at(sample_anchor())
            };
            let env_ops = execute_triage(&req_ops, &Clearance::public(), &[&good_gym]).expect("ops");
            assert!(env_ops.next_actions.is_empty());

            let req_gym = TriageRequest {
                focus: Focus::Gym,
                ..TriageRequest::default_at(sample_anchor())
            };
            let env_gym = execute_triage(&req_gym, &Clearance::public(), &[&good_gym]).expect("gym");
            assert_eq!(env_gym.next_actions.len(), 1);
            assert_eq!(env_gym.next_actions[0].cmd.verb.as_str(), "gym status");

            // Slow provider causes Timeout and contributes zero partial items.
            let slow_gym = StaticTriageProvider {
                slice_name: "gym",
                entries: vec![mk_item("GYM-2", "gym status", Requires::None, None)],
                simulate_timeout: true,
            };
            let env_slow =
                execute_triage(&req_gym, &Clearance::public(), &[&slow_gym]).expect("slow");
            assert_eq!(env_slow.exit, ExitCode(4));
            assert!(
                !env_slow
                    .next_actions
                    .iter()
                    .any(|a| a.cmd.verb.as_str() == "gym status")
            );
        }

        #[test]
        fn actionable_drops_human_gated() {
            let prov = StaticTriageProvider {
                slice_name: "authority",
                entries: vec![
                    mk_item("AUT-1", "qual approve", Requires::Human, None),
                    mk_item("AUT-2", "world list", Requires::None, None),
                ],
                simulate_timeout: false,
            };
            let mut req = TriageRequest::default_at(sample_anchor());
            let env_full = execute_triage(&req, &Clearance::public(), &[&prov]).expect("full");
            assert_eq!(env_full.next_actions.len(), 2);

            req.actionable = true;
            let env_act = execute_triage(&req, &Clearance::public(), &[&prov]).expect("act");
            assert_eq!(env_act.next_actions.len(), 1);
            assert_eq!(env_act.next_actions[0].cmd.verb.as_str(), "world list");
        }

        #[test]
        fn unanchored_shadow_is_operator_item() {
            let item = unanchored_shadow_operator_item(
                TypedId::new("SHD-001").expect("id"),
                None,
            );
            assert_eq!(item.action.cmd.verb.as_str(), "ledger anchor");
            assert_eq!(item.action.requires, Requires::Human);
            assert!(item.action.destructive);
            assert_eq!(
                item.action.requires_input,
                vec![InputNeed::Role {
                    role: RoleId("ledger:operator".to_owned()),
                    verb: VerbId("ledger anchor".to_owned()),
                }]
            );
        }
    }
}

// ---------------------------------------------------------------------------
// next submodule
// ---------------------------------------------------------------------------
pub mod next {
    use super::triage::{Focus, TriageRequest, collect_slices};
    use super::*;

    /// Execution options for `fforest next [--actionable] [--count N]`.
    #[derive(Clone, Debug)]
    pub struct NextRequest {
        pub actionable: bool,
        pub count: Option<usize>,
        pub milestone: Milestone,
        pub bindings: BindingInputs,
        pub anchor: AnchorView,
    }

    /// Execute `fforest next`, returning `Data::Empty` with ranked `next_actions`
    /// (`B3D-WP-09-60`, `B3D-WP-09-65 (2)`).
    pub fn execute_next(
        req: &NextRequest,
        caller: &Clearance,
        extra_providers: &[&dyn TriageProvider],
    ) -> Result<Envelope, WorldRefusal> {
        let binding = resolve_world_binding(&req.bindings)?;
        let triage_req = TriageRequest {
            focus: Focus::All,
            actionable: req.actionable,
            milestone: req.milestone,
            bindings: req.bindings.clone(),
            anchor: req.anchor.clone(),
            health: Vec::new(),
            slice_deadlines: BTreeMap::new(),
        };
        let (_slices, items, _warnings, _timeout_actions) =
            collect_slices(&triage_req, caller, extra_providers);
        let mut actions: Vec<NextAction> = items.into_iter().map(|(_, i)| i.action).collect();
        if let Some(n) = req.count {
            actions.truncate(n);
        }

        let mut env = Envelope::ok(
            VerbId("next".to_owned()),
            SchemaId("next".to_owned()),
            binding.view,
            req.anchor.clone(),
            Data::Empty,
            Epistemic::empty_data(CeilingId::new(milestone_str(req.milestone)).expect("ceiling")),
        );
        env.next_actions = actions;
        Ok(env)
    }

    #[cfg(test)]
    pub mod tests {
        use super::*;
        use fforest_core::ids::{Anchor, CELL_CLAIM};

        fn sample_anchor() -> AnchorView {
            let cells = Anchor::new(vec![(CELL_CLAIM, 1, Digest32([0x11; 32]))]).expect("anchor");
            AnchorView {
                as_of: ForestTime::from_micros(1_767_225_600_000_000),
                build: BuildDigest(Digest32([0x22; 32])),
                cells,
                data_hash: Digest32([0x33; 32]),
                freshness: "current".to_owned(),
                stale_parents: vec![],
            }
        }

        fn timed_item(id: &str, verb: &str, deadline_us: Option<i64>) -> TriageItem {
            TriageItem {
                id: TypedId::new(id).expect("id"),
                deadline: deadline_us.map(ForestTime::from_micros),
                action: NextAction {
                    cmd: CommandRef {
                        verb: VerbId(verb.to_owned()),
                        argv: Vec::new(),
                    },
                    why: id.to_owned(),
                    requires: Requires::None,
                    destructive: false,
                    requires_input: Vec::new(),
                },
            }
        }

        #[test]
        fn count_limits() {
            let p = StaticTriageProvider {
                slice_name: "ops",
                entries: (0..7)
                    .map(|i| timed_item(&format!("OPS-{i}"), &format!("ops verb {i}"), Some(i * 100)))
                    .collect(),
                simulate_timeout: false,
            };
            let env = execute_next(
                &NextRequest {
                    actionable: false,
                    count: Some(3),
                    milestone: Milestone::M1,
                    bindings: BindingInputs::default(),
                    anchor: sample_anchor(),
                },
                &Clearance::public(),
                &[&p],
            )
            .expect("next");
            assert_eq!(env.data, Data::Empty);
            assert_eq!(env.next_actions.len(), 3);
            assert_eq!(env.next_actions[0].why, "OPS-0");
            assert_eq!(env.next_actions[1].why, "OPS-1");
            assert_eq!(env.next_actions[2].why, "OPS-2");
        }

        #[test]
        fn rank_order() {
            let p_fcst = StaticTriageProvider {
                slice_name: "forecasts",
                entries: vec![timed_item("F-1", "forecast due", Some(10))],
                simulate_timeout: false,
            };
            let p_gym = StaticTriageProvider {
                slice_name: "gym",
                entries: vec![timed_item("G-1", "gym status", Some(5))],
                simulate_timeout: false,
            };
            let p_auth = StaticTriageProvider {
                slice_name: "authority",
                entries: vec![timed_item("A-1", "world show", None)],
                simulate_timeout: false,
            };
            let p_ops = StaticTriageProvider {
                slice_name: "ops",
                entries: vec![
                    timed_item("O-NONE", "ops none", None),
                    timed_item("O-B", "ops tie-b", Some(100)),
                    timed_item("O-A", "ops tie-a", Some(100)),
                    timed_item("O-EARLY", "ops early", Some(50)),
                ],
                simulate_timeout: false,
            };
            let env = execute_next(
                &NextRequest {
                    actionable: false,
                    count: None,
                    milestone: Milestone::M1,
                    bindings: BindingInputs::default(),
                    anchor: sample_anchor(),
                },
                &Clearance::public(),
                &[&p_fcst, &p_gym, &p_auth, &p_ops],
            )
            .expect("next");
            let order: Vec<&str> = env.next_actions.iter().map(|a| a.why.as_str()).collect();
            assert_eq!(
                order,
                vec!["O-EARLY", "O-A", "O-B", "O-NONE", "A-1", "G-1", "F-1"]
            );
        }
    }
}

// ---------------------------------------------------------------------------
// capabilities submodule
// ---------------------------------------------------------------------------
pub mod capabilities {
    use super::*;

    /// One candidate verb row fed into `capabilities` (filtered strictly by `ceiling`).
    #[derive(Clone, Debug, Eq, PartialEq)]
    pub struct CapabilityVerbSource {
        pub name: VerbId,
        pub cluster: String,
        pub milestone: Milestone,
        pub kind: VerbKind,
        pub latency_class: String,
        pub input_schema: SchemaId,
        pub output_schema: SchemaId,
        pub args: Vec<ArgName>,
        pub pagination_supported: bool,
        pub has_dry_run: bool,
        pub confirm_digest_required: bool,
        pub id_discovery: BTreeMap<String, VerbId>,
        pub refusals: Vec<RefusalCode>,
    }

    impl CapabilityVerbSource {
        /// Build a [`VerbEntry`] including derived CLI flags (`B3D-WP-09-67`).
        pub fn to_entry(&self) -> VerbEntry {
            let mut all_args = self.args.clone();
            let mut push_unique = |flag: &str| {
                if !all_args.iter().any(|a| a.as_str() == flag)
                    && let Ok(a) = ArgName::new(flag)
                {
                    all_args.push(a);
                }
            };
            if matches!(self.kind, VerbKind::Read | VerbKind::Explain) {
                push_unique("--view");
                push_unique("--budget-bytes");
                push_unique("--fields");
            }
            if self.pagination_supported {
                push_unique("--limit");
                push_unique("--cursor");
                push_unique("--count");
            }
            if self.has_dry_run {
                push_unique("--dry-run");
            }
            if self.confirm_digest_required {
                push_unique("--confirm");
            }
            VerbEntry {
                name: self.name.clone(),
                kind: match self.kind {
                    VerbKind::Read => "read",
                    VerbKind::Explain => "explain",
                    VerbKind::Plan => "plan",
                    VerbKind::Prepare => "prepare",
                    VerbKind::Execute => "execute",
                    VerbKind::Commit => "commit",
                    VerbKind::Admin => "admin",
                }
                .to_owned(),
                latency_class: self.latency_class.clone(),
                input_schema: self.input_schema.clone(),
                output_schema: self.output_schema.clone(),
                args: all_args,
                id_discovery: self.id_discovery.clone(),
                refusals: self.refusals.clone(),
            }
        }
    }

    /// Standard §29.5 limits list verbatim: 32,768 B, list 50/1,000, wait 30 s, 40 MCP tools.
    pub fn standard_limits() -> Vec<Limit> {
        vec![
            Limit {
                name: "budget_bytes".to_owned(),
                value: 32_768,
                unit: "B".to_owned(),
            },
            Limit {
                name: "list_default".to_owned(),
                value: 50,
                unit: "items".to_owned(),
            },
            Limit {
                name: "list_max".to_owned(),
                value: 1_000,
                unit: "items".to_owned(),
            },
            Limit {
                name: "wait".to_owned(),
                value: 30,
                unit: "s".to_owned(),
            },
            Limit {
                name: "mcp_tools".to_owned(),
                value: 40,
                unit: "tools".to_owned(),
            },
        ]
    }

    /// Build the canonical `FFOREST-REF-322` refusal row naming `fforest capabilities --json`
    /// without listing any locked verb name (`INV-SURF-8`, §28.14).
    pub fn refusal_322_row() -> RefusalRow {
        RefusalRow {
            code: REF_322,
            name: "Locked verb: name above the milestone ceiling".to_owned(),
            exit: ExitCode(2),
            retryable: false,
            retry_after_s: None,
            owner: "28.14".to_owned(),
            what: "Locked verb: a §29.4 locked name above the active milestone ceiling".to_owned(),
            fix_cmd: Some("fforest capabilities --json".to_owned()),
            fix_hint: "Inspect the verbs published at the active milestone with `fforest capabilities --json`.".to_owned(),
            alternatives: Vec::new(),
            alt_exits: Vec::new(),
            docs: DocAnchor::new("robot-docs#FFOREST-REF-322").expect("docs"),
            retired_by: Vec::new(),
        }
    }

    /// Request parameters for `fforest capabilities --json`.
    #[derive(Clone, Debug)]
    pub struct CapabilitiesRequest {
        pub cluster: Option<String>,
        pub budget_bytes: u32,
        pub limit: u32,
        pub cursor: Option<Cursor>,
        pub count_only: bool,
        pub ceiling: Milestone,
        pub bindings: BindingInputs,
        pub anchor: AnchorView,
        pub build: BuildDigest,
        pub view_digest: Digest32,
    }

    /// Execute `fforest capabilities --json` with strict milestone-ceiling filtering (`INV-SURF-8`),
    /// cluster filtering, and budgeted cursor pagination (`B3D-WP-09-03`, `B3D-WP-09-60`, `B3D-WP-09-67`).
    pub fn execute_capabilities(
        req: &CapabilitiesRequest,
        all_rows: &[CapabilityVerbSource],
        extra_refusals: &[RefusalRow],
        cursors: &mut CursorStore,
    ) -> Result<Envelope, WorldRefusal> {
        let binding = resolve_world_binding(&req.bindings)?;

        // Strictly filter to rows <= ceiling (locked future names NEVER enter `allowed`).
        let mut allowed: Vec<&CapabilityVerbSource> = all_rows
            .iter()
            .filter(|r| r.milestone <= req.ceiling)
            .filter(|r| req.cluster.as_deref().is_none_or(|c| r.cluster == c))
            .collect();
        allowed.sort_by(|a, b| a.name.as_str().cmp(b.name.as_str()));

        let total = allowed.len() as u64;
        if req.count_only {
            let mut env = Envelope::ok(
                VerbId("capabilities".to_owned()),
                SchemaId("capabilities".to_owned()),
                binding.view,
                req.anchor.clone(),
                Data::Empty,
                Epistemic::empty_data(CeilingId::new(milestone_str(req.ceiling)).expect("ceiling")),
            );
            env.pagination = Some(Page {
                total,
                returned: 0,
                truncated: false,
                next_cursor: None,
                budget_bytes: req.budget_bytes,
                bytes_used: 0,
                omitted: Vec::new(),
            });
            return Ok(env);
        }

        let query_str = format!(
            "capabilities:{}:{}",
            milestone_str(req.ceiling),
            req.cluster.as_deref().unwrap_or("*")
        );
        let query_digest = Digest32(hash_bytes(query_str.as_bytes()).0);

        let mut start_idx = 0usize;
        if let Some(cur) = req.cursor {
            let body = cursors
                .resume(
                    true,
                    cur,
                    query_digest,
                    req.anchor.data_hash,
                    req.build,
                    req.view_digest,
                )
                .map_err(|code| Refusal::at(code, "capabilities.cursor").expect("cursor refusal"))?;
            if let Some(pos) = allowed
                .iter()
                .position(|r| r.name.as_str() == body.last_key)
            {
                start_idx = pos + 1;
            } else {
                return Err(WorldRefusal::invalid_world_id_110("cursor"));
            }
        }

        // Fixed header overhead estimate for budget accounting.
        let limit = req.limit.clamp(1, 1000) as usize;
        let mut emitted = Vec::new();
        let mut bytes_used = 256u32;
        let mut omitted_bytes = 0u32;

        for row in allowed.iter().skip(start_idx) {
            let entry = row.to_entry();
            let est = (entry.name.as_str().len() as u32)
                .saturating_add((entry.args.len() as u32) * 20)
                .saturating_add(160);
            if emitted.len() < limit
                && (emitted.is_empty() || bytes_used.saturating_add(est) <= req.budget_bytes)
            {
                emitted.push(entry);
                bytes_used = bytes_used.saturating_add(est);
            } else {
                omitted_bytes = omitted_bytes.saturating_add(est);
            }
        }

        let truncated = start_idx + emitted.len() < allowed.len();
        let next_cursor = if truncated {
            let last_key = emitted
                .last()
                .map(|e| e.name.as_str().to_owned())
                .unwrap_or_default();
            let cur = cursors
                .store(CursorBody {
                    query_digest,
                    anchor: req.anchor.data_hash,
                    build: req.build,
                    view: req.view_digest,
                    last_key,
                })
                .map_err(|_| Refusal::at(REF_218, "capabilities.cursor").expect("218"))?;
            Some(cur)
        } else {
            None
        };

        // Reachable refusals: union of emitted verbs' refusals + always FFOREST-REF-322.
        let mut refusal_map: BTreeMap<RefusalCode, RefusalRow> = BTreeMap::new();
        for r in extra_refusals {
            refusal_map.insert(r.code, r.clone());
        }
        refusal_map.insert(REF_322, refusal_322_row());
        let mut needed_codes: BTreeSet<RefusalCode> = BTreeSet::new();
        needed_codes.insert(REF_322);
        needed_codes.insert(REF_110);
        for v in &emitted {
            for &c in &v.refusals {
                needed_codes.insert(c);
            }
        }
        let mut refusals = Vec::new();
        for code in needed_codes {
            if let Some(row) = refusal_map.get(&code) {
                refusals.push(row.clone());
            } else if let Some(core_row) = fforest_core::refusal::row(code) {
                refusals.push(core_row.clone());
            }
        }

        let report = CapabilitiesReport {
            contract_version: SemVer {
                major: 1,
                minor: 0,
                patch: 0,
            },
            build: req.build,
            global_flags: GLOBAL_CLI_FLAGS
                .iter()
                .map(|f| ArgName::new(*f).expect("global flag"))
                .collect(),
            env_vars: CAPABILITIES_ENV_VARS
                .iter()
                .map(|s| (*s).to_owned())
                .collect(),
            exits: SPINE_EXITS.into_iter().map(ExitCode).collect(),
            limits: standard_limits(),
            verbs: emitted.clone(),
            refusals,
        };

        let mut next_actions = Vec::new();
        let omitted = if let Some(cur) = next_cursor {
            let mut argv = vec![
                Arg::new("--json".to_owned()).expect("arg"),
                Arg::new("--cursor".to_owned()).expect("arg"),
                Arg::new(cur.0.to_hex()).expect("arg"),
            ];
            if let Some(ref c) = req.cluster {
                argv.push(Arg::new("--cluster".to_owned()).expect("arg"));
                argv.push(Arg::new(c.clone()).expect("arg"));
            }
            let cmd = CommandRef {
                verb: VerbId("capabilities".to_owned()),
                argv,
            };
            next_actions.push(NextAction {
                cmd: cmd.clone(),
                why: "fetch the next page of published capabilities".to_owned(),
                requires: Requires::None,
                destructive: false,
                requires_input: Vec::new(),
            });
            vec![Omitted {
                name: SectionId("verbs".to_owned()),
                bytes: omitted_bytes,
                drilldown: cmd,
            }]
        } else {
            Vec::new()
        };

        let mut env = Envelope::ok(
            VerbId("capabilities".to_owned()),
            SchemaId("capabilities".to_owned()),
            binding.view,
            req.anchor.clone(),
            Data::Capabilities(report),
            Epistemic::empty_data(CeilingId::new(milestone_str(req.ceiling)).expect("ceiling")),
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
        env.next_actions = next_actions;
        Ok(env)
    }

    #[cfg(test)]
    pub mod tests {
        use super::*;
        use crate::envelope::FLAG_KEYS;
        use fforest_core::canonical::{self, Value};
        use fforest_core::ids::{Anchor, CELL_CLAIM};

        fn sample_anchor() -> AnchorView {
            let cells = Anchor::new(vec![(CELL_CLAIM, 1, Digest32([0x11; 32]))]).expect("anchor");
            AnchorView {
                as_of: ForestTime::from_micros(1_767_225_600_000_000),
                build: BuildDigest(Digest32([0x22; 32])),
                cells,
                data_hash: Digest32([0x33; 32]),
                freshness: "current".to_owned(),
                stale_parents: vec![],
            }
        }

        pub(crate) fn fixture_verb_rows() -> Vec<CapabilityVerbSource> {
            vec![
                CapabilityVerbSource {
                    name: VerbId("triage".to_owned()),
                    cluster: "triage".to_owned(),
                    milestone: Milestone::M1,
                    kind: VerbKind::Read,
                    latency_class: "bounded_sync".to_owned(),
                    input_schema: SchemaId("triage".to_owned()),
                    output_schema: SchemaId("triage".to_owned()),
                    args: vec![
                        ArgName::new("--focus").expect("arg"),
                        ArgName::new("--actionable").expect("arg"),
                    ],
                    pagination_supported: false,
                    has_dry_run: false,
                    confirm_digest_required: false,
                    id_discovery: BTreeMap::new(),
                    refusals: vec![REF_110],
                },
                CapabilityVerbSource {
                    name: VerbId("world list".to_owned()),
                    cluster: "world".to_owned(),
                    milestone: Milestone::M1,
                    kind: VerbKind::Read,
                    latency_class: "fast_sync".to_owned(),
                    input_schema: SchemaId("world list".to_owned()),
                    output_schema: SchemaId("world list".to_owned()),
                    args: vec![],
                    pagination_supported: true,
                    has_dry_run: false,
                    confirm_digest_required: false,
                    id_discovery: BTreeMap::new(),
                    refusals: vec![REF_110],
                },
                CapabilityVerbSource {
                    name: VerbId("world show".to_owned()),
                    cluster: "world".to_owned(),
                    milestone: Milestone::M1,
                    kind: VerbKind::Read,
                    latency_class: "fast_sync".to_owned(),
                    input_schema: SchemaId("world show".to_owned()),
                    output_schema: SchemaId("world show".to_owned()),
                    args: vec![],
                    pagination_supported: false,
                    has_dry_run: false,
                    confirm_digest_required: false,
                    id_discovery: BTreeMap::new(),
                    refusals: vec![REF_110],
                },
                // Locked M2 row above M1 ceiling: MUST NEVER appear anywhere in M1 output!
                CapabilityVerbSource {
                    name: VerbId("effect execute secret_m2".to_owned()),
                    cluster: "effect".to_owned(),
                    milestone: Milestone::M2,
                    kind: VerbKind::Execute,
                    latency_class: "bounded_sync".to_owned(),
                    input_schema: SchemaId("effect execute secret_m2".to_owned()),
                    output_schema: SchemaId("effect execute secret_m2".to_owned()),
                    args: vec![ArgName::new("--confirm").expect("arg")],
                    pagination_supported: false,
                    has_dry_run: false,
                    confirm_digest_required: true,
                    id_discovery: BTreeMap::new(),
                    refusals: vec![REF_110],
                },
            ]
        }

        fn base_req() -> CapabilitiesRequest {
            CapabilitiesRequest {
                cluster: None,
                budget_bytes: 32_768,
                limit: 50,
                cursor: None,
                count_only: false,
                ceiling: Milestone::M1,
                bindings: BindingInputs::default(),
                anchor: sample_anchor(),
                build: BuildDigest(Digest32([0x22; 32])),
                view_digest: Digest32([0x44; 32]),
            }
        }

        #[test]
        fn flags_are_cli_only() {
            let mut cursors = CursorStore::default();
            let env = execute_capabilities(&base_req(), &fixture_verb_rows(), &[], &mut cursors)
                .expect("caps");
            let Data::Capabilities(ref cap) = env.data else {
                panic!("expected Data::Capabilities");
            };
            let gflags: Vec<&str> = cap.global_flags.iter().map(ArgName::as_str).collect();
            assert_eq!(gflags, GLOBAL_CLI_FLAGS);

            let world_list = cap
                .verbs
                .iter()
                .find(|v| v.name.as_str() == "world list")
                .expect("world list");
            let wl_args: Vec<&str> = world_list.args.iter().map(ArgName::as_str).collect();
            assert!(wl_args.contains(&"--limit"));
            assert!(wl_args.contains(&"--cursor"));
            assert!(wl_args.contains(&"--count"));
            assert!(wl_args.contains(&"--view"));

            // Ensure no no-claim flag key appears inside `data`.
            let line = env.to_json_line().expect("json");
            let val = crate::envelope::parse_envelope_json(&line).expect("decode");
            let data_bytes = canonical::encode(val.get("data").expect("data")).expect("enc");
            let data_str = String::from_utf8(data_bytes).expect("utf8");
            for fk in FLAG_KEYS {
                assert!(
                    !data_str.contains(fk),
                    "no-claim flag `{fk}` must not appear inside data"
                );
            }
        }

        #[test]
        fn payload_shape() {
            let mut cursors = CursorStore::default();
            let env = execute_capabilities(&base_req(), &fixture_verb_rows(), &[], &mut cursors)
                .expect("caps");
            let Data::Capabilities(ref cap) = env.data else {
                panic!("expected Data::Capabilities");
            };
            assert_eq!(
                cap.env_vars,
                vec!["FFOREST_WORLD", "FFOREST_SESSION", "FFOREST_JOB"]
            );
            assert_eq!(cap.limits.len(), 5);
            let line = env.to_json_line().expect("json");
            let val = crate::envelope::parse_envelope_json(&line).expect("decode");
            let cap_obj = val
                .get("data")
                .and_then(|d| d.get("capabilities"))
                .and_then(Value::as_object)
                .expect("capabilities object");
            let keys: Vec<&str> = cap_obj.iter().map(|(k, _)| k.as_str()).collect();
            assert_eq!(
                keys,
                vec![
                    "contract_version",
                    "build",
                    "global_flags",
                    "env_vars",
                    "exits",
                    "limits",
                    "verbs",
                    "refusals"
                ]
            );
        }

        #[test]
        fn limits_verbatim() {
            let limits = standard_limits();
            assert!(limits.iter().any(|l| l.name == "budget_bytes" && l.value == 32_768 && l.unit == "B"));
            assert!(limits.iter().any(|l| l.name == "list_default" && l.value == 50));
            assert!(limits.iter().any(|l| l.name == "list_max" && l.value == 1_000));
            assert!(limits.iter().any(|l| l.name == "wait" && l.value == 30 && l.unit == "s"));
            assert!(limits.iter().any(|l| l.name == "mcp_tools" && l.value == 40));
        }

        #[test]
        fn locked_name_absent_322_present() {
            let mut cursors = CursorStore::default();
            let env = execute_capabilities(&base_req(), &fixture_verb_rows(), &[], &mut cursors)
                .expect("caps");
            let line = env.to_json_line().expect("json");
            assert!(
                !line.contains("secret_m2"),
                "locked M2 verb name leaked into M1 capabilities output"
            );
            let Data::Capabilities(ref cap) = env.data else {
                panic!("expected Data::Capabilities");
            };
            let r322 = cap
                .refusals
                .iter()
                .find(|r| r.code == REF_322)
                .expect("322 present");
            assert_eq!(r322.fix_cmd.as_deref(), Some("fforest capabilities --json"));
        }

        #[test]
        fn pages_by_cluster() {
            let mut cursors = CursorStore::default();
            let mut req = base_req();
            req.cluster = Some("world".to_owned());
            let env_w = execute_capabilities(&req, &fixture_verb_rows(), &[], &mut cursors)
                .expect("world cluster");
            let Data::Capabilities(ref cap_w) = env_w.data else {
                panic!("caps");
            };
            assert_eq!(cap_w.verbs.len(), 2);
            assert!(cap_w.verbs.iter().all(|v| v.name.as_str().starts_with("world ")));

            // Small budget clips and emits truncated pagination + next-page next_action.
            let mut big_rows = Vec::new();
            for i in 0..12u32 {
                big_rows.push(CapabilityVerbSource {
                    name: VerbId(format!("world verb_{i:02}")),
                    cluster: "world".to_owned(),
                    milestone: Milestone::M1,
                    kind: VerbKind::Read,
                    latency_class: "fast_sync".to_owned(),
                    input_schema: SchemaId(format!("world.verb_{i:02}")),
                    output_schema: SchemaId(format!("world.verb_{i:02}")),
                    args: vec![],
                    pagination_supported: false,
                    has_dry_run: false,
                    confirm_digest_required: false,
                    id_discovery: BTreeMap::new(),
                    refusals: vec![REF_110],
                });
            }
            let mut req_small = base_req();
            req_small.budget_bytes = 1024;
            let env_p1 = execute_capabilities(&req_small, &big_rows, &[], &mut cursors)
                .expect("clipped page 1");
            let page1 = env_p1.pagination.expect("pagination");
            assert!(page1.truncated);
            assert!(page1.next_cursor.is_some());
            assert!(!env_p1.next_actions.is_empty());
            assert_eq!(env_p1.next_actions[0].cmd.verb.as_str(), "capabilities");
        }
    }
}

#[cfg(test)]
pub mod tests {
    use super::capabilities::{CapabilitiesRequest, CapabilityVerbSource, execute_capabilities};
    use super::triage::{Focus, TriageRequest, execute_triage};
    use super::*;
    use fforest_core::ids::{Anchor, CELL_CLAIM};

    fn sample_anchor() -> AnchorView {
        let cells = Anchor::new(vec![(CELL_CLAIM, 1, Digest32([0x11; 32]))]).expect("anchor");
        AnchorView {
            as_of: ForestTime::from_micros(1_767_225_600_000_000),
            build: BuildDigest(Digest32([0x22; 32])),
            cells,
            data_hash: Digest32([0x33; 32]),
            freshness: "current".to_owned(),
            stale_parents: vec![],
        }
    }

    #[test]
    fn rows_values_decided() {
        assert_eq!(ORIENTATION_ROWS.len(), 5);
        for row in &ORIENTATION_ROWS {
            assert_eq!(row.milestone, Milestone::M1);
            assert_eq!(row.kind, VerbKind::Read);
            assert!(row.worlds.is_empty());
            assert!(row.runs_as.is_empty());
            assert_eq!(row.default_timeout_s, 30);
            assert!(!row.batch_stdin_supported);
            assert_eq!(row.refusals, &["FFOREST-REF-110"]);
            assert_eq!(row.mcp_profile, "core");
        }
        assert_eq!(ORIENTATION_ROWS[0].name, "triage");
        assert_eq!(ORIENTATION_ROWS[0].exits, &[0, 2, 4]);
        assert!(!ORIENTATION_ROWS[0].pagination_supported);
        assert_eq!(ORIENTATION_ROWS[1].name, "next");
        assert_eq!(ORIENTATION_ROWS[1].latency_class, "fast_sync");
        assert_eq!(ORIENTATION_ROWS[2].name, "capabilities");
        assert!(ORIENTATION_ROWS[2].pagination_supported);
        assert_eq!(ORIENTATION_ROWS[3].name, "world list");
        assert!(ORIENTATION_ROWS[3].pagination_supported);
        assert_eq!(ORIENTATION_ROWS[4].name, "world show");
        assert!(!ORIENTATION_ROWS[4].pagination_supported);
    }

    #[test]
    fn prop_determinism_20_runs() {
        let prov = StaticTriageProvider {
            slice_name: "ops",
            entries: vec![unanchored_shadow_operator_item(
                TypedId::new("SHD-001").expect("id"),
                None,
            )],
            simulate_timeout: false,
        };
        let req = TriageRequest::default_at(sample_anchor());
        let baseline_triage = execute_triage(&req, &Clearance::public(), &[&prov])
            .expect("triage")
            .to_json_line()
            .expect("json");
        for _ in 0..20 {
            let line = execute_triage(&req, &Clearance::public(), &[&prov])
                .expect("triage")
                .to_json_line()
                .expect("json");
            assert_eq!(line, baseline_triage);
        }

        let rows = capabilities::tests::fixture_verb_rows();
        let cap_req = CapabilitiesRequest {
            cluster: None,
            budget_bytes: 32_768,
            limit: 50,
            cursor: None,
            count_only: false,
            ceiling: Milestone::M1,
            bindings: BindingInputs::default(),
            anchor: sample_anchor(),
            build: BuildDigest(Digest32([0x22; 32])),
            view_digest: Digest32([0x44; 32]),
        };
        let mut c0 = CursorStore::default();
        let baseline_cap = execute_capabilities(&cap_req, &rows, &[], &mut c0)
            .expect("caps")
            .to_json_line()
            .expect("json");
        for _ in 0..20 {
            let mut c = CursorStore::default();
            let line = execute_capabilities(&cap_req, &rows, &[], &mut c)
                .expect("caps")
                .to_json_line()
                .expect("json");
            assert_eq!(line, baseline_cap);
        }
    }

    #[test]
    fn prop_focus_partition() {
        let providers: Vec<StaticTriageProvider> = SLICE_ORDER
            .iter()
            .enumerate()
            .map(|(i, &s)| StaticTriageProvider {
                slice_name: s,
                entries: vec![TriageItem {
                    id: TypedId::new(format!("IT-{i}")).expect("id"),
                    deadline: Some(ForestTime::from_micros((i as i64 + 1) * 1000)),
                    action: NextAction {
                        cmd: CommandRef {
                            verb: VerbId(format!("verb {s}")),
                            argv: Vec::new(),
                        },
                        why: format!("slice-{s}"),
                        requires: Requires::None,
                        destructive: false,
                        requires_input: Vec::new(),
                    },
                }],
                simulate_timeout: false,
            })
            .collect();
        let refs: Vec<&dyn TriageProvider> =
            providers.iter().map(|p| p as &dyn TriageProvider).collect();
        let req_all = TriageRequest::default_at(sample_anchor());
        let env_all = execute_triage(&req_all, &Clearance::public(), &refs).expect("all");
        let all_set: BTreeSet<String> = env_all
            .next_actions
            .iter()
            .map(|a| a.why.clone())
            .collect();

        let mut union_set = BTreeSet::new();
        for f in [Focus::Ops, Focus::Authority, Focus::Gym, Focus::Forecasts] {
            let mut r = TriageRequest::default_at(sample_anchor());
            r.focus = f;
            let e = execute_triage(&r, &Clearance::public(), &refs).expect("focus");
            for a in e.next_actions {
                union_set.insert(a.why);
            }
        }
        assert_eq!(all_set, union_set);
    }

    #[test]
    fn prop_actionable_monotonicity() {
        let prov = StaticTriageProvider {
            slice_name: "ops",
            entries: vec![
                unanchored_shadow_operator_item(TypedId::new("SHD-1").expect("id"), None),
                TriageItem {
                    id: TypedId::new("OK-1").expect("id"),
                    deadline: None,
                    action: NextAction {
                        cmd: CommandRef {
                            verb: VerbId("world list".to_owned()),
                            argv: Vec::new(),
                        },
                        why: "ok".to_owned(),
                        requires: Requires::None,
                        destructive: false,
                        requires_input: Vec::new(),
                    },
                },
            ],
            simulate_timeout: false,
        };
        let mut req = TriageRequest::default_at(sample_anchor());
        let full = execute_triage(&req, &Clearance::public(), &[&prov]).expect("full");
        req.actionable = true;
        let act = execute_triage(&req, &Clearance::public(), &[&prov]).expect("act");
        let full_set: BTreeSet<String> = full.next_actions.iter().map(|a| a.why.clone()).collect();
        let act_set: BTreeSet<String> = act.next_actions.iter().map(|a| a.why.clone()).collect();
        assert!(act_set.is_subset(&full_set));
    }

    #[test]
    fn prop_no_locked_name_leaks() {
        let ceilings = [Milestone::M0, Milestone::M1, Milestone::M2, Milestone::M3];
        let rows: Vec<CapabilityVerbSource> = [
            ("v_m0_alpha", Milestone::M0),
            ("v_m1_beta", Milestone::M1),
            ("v_m2_gamma", Milestone::M2),
            ("v_m3_delta", Milestone::M3),
            ("v_m4_epsilon", Milestone::M4),
        ]
        .into_iter()
        .map(|(name, ms)| CapabilityVerbSource {
            name: VerbId(name.to_owned()),
            cluster: "world".to_owned(),
            milestone: ms,
            kind: VerbKind::Read,
            latency_class: "fast_sync".to_owned(),
            input_schema: SchemaId(name.to_owned()),
            output_schema: SchemaId(name.to_owned()),
            args: vec![],
            pagination_supported: false,
            has_dry_run: false,
            confirm_digest_required: false,
            id_discovery: BTreeMap::new(),
            refusals: vec![REF_110],
        })
        .collect();

        for ceiling in ceilings {
            let mut cursors = CursorStore::default();
            let env = execute_capabilities(
                &CapabilitiesRequest {
                    cluster: None,
                    budget_bytes: 32_768,
                    limit: 50,
                    cursor: None,
                    count_only: false,
                    ceiling,
                    bindings: BindingInputs::default(),
                    anchor: sample_anchor(),
                    build: BuildDigest(Digest32([0x22; 32])),
                    view_digest: Digest32([0x44; 32]),
                },
                &rows,
                &[],
                &mut cursors,
            )
            .expect("caps");
            let line = env.to_json_line().expect("json");
            for r in &rows {
                if r.milestone > ceiling {
                    assert!(
                        !line.contains(r.name.as_str()),
                        "locked verb `{}` above ceiling {ceiling:?} leaked!",
                        r.name.as_str()
                    );
                }
            }
        }
    }
}

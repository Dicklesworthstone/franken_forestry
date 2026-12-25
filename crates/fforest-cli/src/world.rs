#![forbid(unsafe_code)]
//! §28.4 / §28.15 world binding resolver, `WorldCatalogue` trait, and `fforest world list|show`
//! (`BD-307`, Layer U; `B3D-WP-01a-14`, `B3D-WP-09-02`, `B3D-WP-09-22`, `B3D-WP-09-60`,
//! `B3D-WP-09-66`).
//!
//! Pure U-layer binding & catalogue logic:
//! - Precedence: `--world <id>` > `FFOREST_WORLD` > session file at `FFOREST_SESSION`.
//! - No global mutable default world; parallel agents never share a world implicitly.
//! - `Real` NEVER resolves implicitly: a session file or env variable naming `real:<tenant>`
//!   without an explicit `--world real:<tenant>` refuses `FFOREST-REF-308` (exit 7).
//! - A row with `worlds = []` runs unbound (`ViewKind::Unbound`); any domain verb with non-empty
//!   `worlds` called unbound refuses `FFOREST-REF-110` (exit 2) with `fix_cmd = fforest world list`.
//! - A bound world outside the row's `worlds` refuses `FFOREST-REF-308` (exit 7) with
//!   `fix_cmd = fforest world show`.

use crate::envelope::{
    AnchorView, BoundBy, CeilingId, Cursor, CursorBody, CursorStore, Data, Envelope, Epistemic,
    Omitted, Page, ViewKind, WorldBinding, WorldRow, WorldView,
};
use fforest_core::canonical::{self, Value};
use fforest_core::ids::{
    BuildDigest, Digest32, Principal, SchemaId, SectionId, TenantId, VerbId, WorldId,
};
use fforest_core::lift::hash::hash_bytes;
use fforest_core::refusal::{
    Arg, CommandRef, ExitCode, REF_110, REF_308, Refusal, RefusalCode,
};
use std::collections::BTreeMap;
use std::fmt;
use std::fs;
use std::path::Path;
use std::sync::{OnceLock, RwLock};

#[derive(Clone, Debug, Eq, PartialEq)]
struct WorldRefusalInner {
    code: RefusalCode,
    exit: ExitCode,
    what: String,
    where_: String,
    fix_cmd: Option<CommandRef>,
    fix_hint: String,
}

/// Structured world-binding refusal preserving per-instance `fix_cmd` (`fforest world list` for
/// unbound 110, `fforest world show` for 308).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct WorldRefusal {
    inner: Box<WorldRefusalInner>,
}

impl WorldRefusal {
    pub fn unbound_110(verb: &str) -> Self {
        Self {
            inner: Box::new(WorldRefusalInner {
                code: REF_110,
                exit: ExitCode(2),
                what: format!("no world is bound for domain verb `{verb}`"),
                where_: "world.binding".to_owned(),
                fix_cmd: Some(CommandRef {
                    verb: VerbId("world list".to_owned()),
                    argv: Vec::new(),
                }),
                fix_hint: "List bindable worlds with `fforest world list` and pass `--world <id>`."
                    .to_owned(),
            }),
        }
    }

    pub fn invalid_world_id_110(raw: &str) -> Self {
        Self {
            inner: Box::new(WorldRefusalInner {
                code: REF_110,
                exit: ExitCode(2),
                what: format!(
                    "invalid world binding `{raw}`; expected sim:<W-...>, replay:<anchor>, shadow:<tenant>, or real:<tenant>"
                ),
                where_: "world.id".to_owned(),
                fix_cmd: Some(CommandRef {
                    verb: VerbId("world list".to_owned()),
                    argv: Vec::new(),
                }),
                fix_hint: "Use `fforest world list` to inspect valid bindable world IDs.".to_owned(),
            }),
        }
    }

    pub fn implicit_real_308(source: BoundBy) -> Self {
        Self {
            inner: Box::new(WorldRefusalInner {
                code: REF_308,
                exit: ExitCode(7),
                what: format!(
                    "Real world may never resolve implicitly (found in {}); pass explicit `--world real:<tenant>`",
                    source.as_str()
                ),
                where_: "world.real_implicit".to_owned(),
                fix_cmd: Some(CommandRef {
                    verb: VerbId("world show".to_owned()),
                    argv: Vec::new(),
                }),
                fix_hint: "Inspect the current binding with `fforest world show` and pass `--world real:<tenant>` explicitly."
                    .to_owned(),
            }),
        }
    }

    pub fn world_mismatch_308(verb: &str, bound: ViewKind, allowed: &[ViewKind]) -> Self {
        let allowed_s: Vec<&'static str> = allowed.iter().map(|w| w.as_str()).collect();
        Self {
            inner: Box::new(WorldRefusalInner {
                code: REF_308,
                exit: ExitCode(7),
                what: format!(
                    "bound world `{}` is not permitted for `{verb}` (allowed: [{}])",
                    bound.as_str(),
                    allowed_s.join(", ")
                ),
                where_: "world.mismatch".to_owned(),
                fix_cmd: Some(CommandRef {
                    verb: VerbId("world show".to_owned()),
                    argv: Vec::new(),
                }),
                fix_hint: "Check your active binding with `fforest world show` and bind an allowed world."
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

impl From<Refusal> for WorldRefusal {
    fn from(r: Refusal) -> Self {
        Self {
            inner: Box::new(WorldRefusalInner {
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

impl fmt::Display for WorldRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} (exit {}) at {}: {}",
            self.inner.code, self.inner.exit.0, self.inner.where_, self.inner.what
        )
    }
}

impl std::error::Error for WorldRefusal {}

/// World catalogue trait (`B3D-WP-09-66`).
///
/// `BD-246` and M1 fixtures implement this trait to publish bindable Sim instances and Replay
/// anchors without exposing Real as bindable by default.
pub trait WorldCatalogue: Send + Sync {
    fn rows(&self, caller: &Principal) -> Result<Vec<WorldRow>, Refusal>;
}

static CATALOGUES: OnceLock<RwLock<Vec<Box<dyn WorldCatalogue>>>> = OnceLock::new();

fn catalogues() -> &'static RwLock<Vec<Box<dyn WorldCatalogue>>> {
    CATALOGUES.get_or_init(|| RwLock::new(Vec::new()))
}

/// Register a process-wide [`WorldCatalogue`] provider (`B3D-WP-09-66`).
pub fn register_catalogue(c: Box<dyn WorldCatalogue>) {
    if let Ok(mut guard) = catalogues().write() {
        guard.push(c);
    }
}

/// Collect rows from all registered global catalogues in deterministic order.
pub fn registered_catalogue_rows(caller: &Principal) -> Result<Vec<WorldRow>, Refusal> {
    let guard = catalogues()
        .read()
        .map_err(|_| Refusal::at(fforest_core::refusal::REF_218, "world.catalogue.lock").expect("218"))?;
    let mut rows = Vec::new();
    for cat in guard.iter() {
        rows.extend(cat.rows(caller)?);
    }
    Ok(rows)
}

/// Deterministic in-memory M1 [`WorldCatalogue`] combining Sim instances (session file / ledger),
/// Replay anchors (ledger heads), and optional non-bindable Real entries (`B3D-WP-09-66`).
#[derive(Clone, Debug, Default)]
pub struct StaticWorldCatalogue {
    pub rows: Vec<WorldRow>,
}

impl StaticWorldCatalogue {
    pub fn new(rows: Vec<WorldRow>) -> Self {
        Self { rows }
    }

    /// Add one bindable Sim instance (`sim:W-<hex>`).
    pub fn push_sim(&mut self, world: WorldId) {
        let bind_as = format!("sim:W-{}", world.0.to_hex());
        self.rows.push(WorldRow {
            view: WorldView::m1(ViewKind::Sim, Some(world), None, None),
            bindable: true,
            bind_as,
        });
    }

    /// Add one bindable Replay anchor (`replay:<hex>`).
    pub fn push_replay(&mut self, anchor_digest: Digest32) {
        let bind_as = format!("replay:{}", anchor_digest.to_hex());
        self.rows.push(WorldRow {
            view: WorldView::m1(ViewKind::Replay, None, None, None),
            bindable: true,
            bind_as,
        });
    }

    /// Add one non-bindable Real world row (`real:<tenant>`, `bindable: false`, `effects_real: false`
    /// at M1 default-closed trial policy, §28.4).
    pub fn push_real_closed(&mut self, tenant: TenantId) {
        let bind_as = format!("real:{}", tenant.as_str());
        self.rows.push(WorldRow {
            view: WorldView::m1(ViewKind::Real, None, Some(tenant), None),
            bindable: false,
            bind_as,
        });
    }
}

impl WorldCatalogue for StaticWorldCatalogue {
    fn rows(&self, _caller: &Principal) -> Result<Vec<WorldRow>, Refusal> {
        let mut out = self.rows.clone();
        out.sort_by(|a, b| a.bind_as.cmp(&b.bind_as));
        Ok(out)
    }
}

/// Inputs to the §28.4 world-binding resolver (`--world` > `FFOREST_WORLD` > `FFOREST_SESSION`).
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct BindingInputs {
    pub flag_world: Option<String>,
    pub env_world: Option<String>,
    pub session_world: Option<String>,
}

impl BindingInputs {
    /// Load `session_world` from a session file path (trimmed first non-empty line, or JSON
    /// object `{"world":"..."}`), returning `None` if the file does not exist or is empty.
    pub fn from_env_and_session_file(
        flag_world: Option<String>,
        env_world: Option<String>,
        session_file: Option<&Path>,
    ) -> Self {
        let session_world = session_file.and_then(read_session_world_file);
        Self {
            flag_world: flag_world.filter(|s| !s.trim().is_empty()),
            env_world: env_world.filter(|s| !s.trim().is_empty()),
            session_world: session_world.filter(|s| !s.trim().is_empty()),
        }
    }
}

/// Read the active world spec from a session file (plain token or `{"world":"..."}`).
pub fn read_session_world_file(path: &Path) -> Option<String> {
    let raw = fs::read_to_string(path).ok()?;
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    if trimmed.starts_with('{')
        && let Ok(val) = canonical::decode(trimmed.as_bytes())
        && let Some(w) = val.get("world").and_then(Value::as_str)
    {
        return Some(w.to_owned());
    }
    trimmed
        .lines()
        .map(str::trim)
        .find(|l| !l.is_empty() && !l.starts_with('#'))
        .map(str::to_owned)
}

/// Parse a §28.4 world binding token (`sim:<W-…>`, `replay:<anchor>`, `shadow:<tenant>`,
/// `shadow:syn-<W-…>`, `real:<tenant>`) into a [`WorldView`].
pub fn parse_world_spec(raw: &str) -> Result<WorldView, WorldRefusal> {
    let trimmed = raw.trim();
    let Some((prefix, body)) = trimmed.split_once(':') else {
        return Err(WorldRefusal::invalid_world_id_110(raw));
    };
    if body.is_empty() {
        return Err(WorldRefusal::invalid_world_id_110(raw));
    }
    match prefix {
        "sim" => {
            let hex = body
                .strip_prefix("W-")
                .ok_or_else(|| WorldRefusal::invalid_world_id_110(raw))?;
            let digest = if hex.len() == 64 {
                Digest32::from_hex_full(hex)
                    .map_err(|_| WorldRefusal::invalid_world_id_110(raw))?
            } else if hex.len() >= 4
                && hex.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
            {
                Digest32::derive("FMT-WORLD-1/sim-short", hex.as_bytes())
            } else {
                return Err(WorldRefusal::invalid_world_id_110(raw));
            };
            Ok(WorldView::m1(ViewKind::Sim, Some(WorldId(digest)), None, None))
        }
        "replay" => {
            if body.len() < 8
                || !body
                    .bytes()
                    .all(|b| b.is_ascii_hexdigit() || b == b'-' || b == b'_')
            {
                return Err(WorldRefusal::invalid_world_id_110(raw));
            }
            Ok(WorldView::m1(ViewKind::Replay, None, None, None))
        }
        "shadow" => {
            if let Some(syn_rest) = body.strip_prefix("syn-W-") {
                if syn_rest.len() < 4 {
                    return Err(WorldRefusal::invalid_world_id_110(raw));
                }
                let digest = if syn_rest.len() == 64 {
                    Digest32::from_hex_full(syn_rest)
                        .map_err(|_| WorldRefusal::invalid_world_id_110(raw))?
                } else {
                    Digest32::derive("FMT-WORLD-1/shadow-syn", syn_rest.as_bytes())
                };
                Ok(WorldView::m1(ViewKind::Shadow, Some(WorldId(digest)), None, None))
            } else {
                let tenant = TenantId::new(body)
                    .map_err(|_| WorldRefusal::invalid_world_id_110(raw))?;
                Ok(WorldView::m1(ViewKind::Shadow, None, Some(tenant), None))
            }
        }
        "real" => {
            let tenant = TenantId::new(body)
                .map_err(|_| WorldRefusal::invalid_world_id_110(raw))?;
            Ok(WorldView::m1(ViewKind::Real, None, Some(tenant), None))
        }
        _ => Err(WorldRefusal::invalid_world_id_110(raw)),
    }
}

/// Resolve the active [`WorldBinding`] under §28.4 precedence (`--world` > `FFOREST_WORLD` >
/// `FFOREST_SESSION`), refusing `FFOREST-REF-308` if `Real` appears via `Env` or `Session`
/// without an explicit `--world real:<tenant>` flag.
pub fn resolve_world_binding(inputs: &BindingInputs) -> Result<WorldBinding, WorldRefusal> {
    let chosen: Option<(&str, BoundBy)> = if let Some(ref f) = inputs.flag_world {
        Some((f.as_str(), BoundBy::Flag))
    } else if let Some(ref e) = inputs.env_world {
        Some((e.as_str(), BoundBy::Env))
    } else if let Some(ref s) = inputs.session_world {
        Some((s.as_str(), BoundBy::Session))
    } else {
        None
    };

    let Some((raw, source)) = chosen else {
        return Ok(WorldBinding {
            view: WorldView::m1(ViewKind::Unbound, None, None, None),
            bound_by: None,
        });
    };

    let view = parse_world_spec(raw)?;
    if view.kind == ViewKind::Real && source != BoundBy::Flag {
        return Err(WorldRefusal::implicit_real_308(source));
    }
    Ok(WorldBinding {
        view,
        bound_by: Some(source),
    })
}

/// Enforce `B3D-WP-09-22` world-binding rules for a verb row:
/// - `allowed_worlds.is_empty()` → runs unbound (`ViewKind::Unbound`) or with whatever valid
///   world is bound (still rejecting implicit `Real` 308);
/// - `!allowed_worlds.is_empty()` → refuses `110`/2 (`fix_cmd = world list`) if unbound, or
///   refuses `308`/7 (`fix_cmd = world show`) if the bound world kind is outside `allowed_worlds`.
pub fn check_verb_world_access(
    verb_name: &str,
    allowed_worlds: &[ViewKind],
    inputs: &BindingInputs,
) -> Result<WorldBinding, WorldRefusal> {
    let binding = resolve_world_binding(inputs)?;
    if allowed_worlds.is_empty() {
        return Ok(binding);
    }
    if binding.view.kind == ViewKind::Unbound {
        return Err(WorldRefusal::unbound_110(verb_name));
    }
    if !allowed_worlds.contains(&binding.view.kind) {
        return Err(WorldRefusal::world_mismatch_308(
            verb_name,
            binding.view.kind,
            allowed_worlds,
        ));
    }
    Ok(binding)
}

/// Pagination options for `fforest world list`.
#[derive(Clone, Debug)]
pub struct WorldListRequest {
    pub limit: u32,
    pub cursor: Option<Cursor>,
    pub count_only: bool,
    pub budget_bytes: u32,
    pub anchor: AnchorView,
    pub build: BuildDigest,
    pub view_digest: Digest32,
}

/// Execute `fforest world list` (`Data::Worlds(Vec<WorldRow>)`, or `Data::Empty` on `--count`,
/// `B3D-WP-09-02`, `B3D-WP-09-03`, `B3D-WP-09-66`).
pub fn execute_world_list(
    caller: &Principal,
    inputs: &BindingInputs,
    catalogue: &dyn WorldCatalogue,
    req: &WorldListRequest,
    cursors: &mut CursorStore,
) -> Result<Envelope, WorldRefusal> {
    let binding = resolve_world_binding(inputs)?;
    let mut rows = catalogue.rows(caller)?;
    rows.sort_by(|a, b| a.bind_as.cmp(&b.bind_as));
    let total = rows.len() as u64;

    if req.count_only {
        let mut env = Envelope::ok(
            VerbId("world list".to_owned()),
            SchemaId("world list".to_owned()),
            binding.view,
            req.anchor.clone(),
            Data::Empty,
            Epistemic::empty_data(CeilingId::new("M1").expect("M1")),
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

    let query_digest = Digest32(hash_bytes(b"world list").0);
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
            .map_err(|code| Refusal::at(code, "world.list.cursor").expect("cursor refusal"))?;
        if let Some(pos) = rows.iter().position(|r| r.bind_as == body.last_key) {
            start_idx = pos + 1;
        } else {
            return Err(WorldRefusal::invalid_world_id_110("cursor"));
        }
    }

    let limit = req.limit.clamp(1, 1000) as usize;
    let mut emitted = Vec::new();
    let mut bytes_used = 0u32;
    let mut omitted_bytes = 0u32;

    for row in rows.iter().skip(start_idx) {
        let est = (row.bind_as.len() as u32).saturating_add(96);
        if emitted.len() < limit
            && (emitted.is_empty() || bytes_used.saturating_add(est) <= req.budget_bytes)
        {
            emitted.push(row.clone());
            bytes_used = bytes_used.saturating_add(est);
        } else {
            omitted_bytes = omitted_bytes.saturating_add(est);
        }
    }

    let truncated = start_idx + emitted.len() < rows.len();
    let next_cursor = if truncated {
        let last_key = emitted
            .last()
            .map(|r| r.bind_as.clone())
            .unwrap_or_default();
        let cur = cursors
            .store(CursorBody {
                query_digest,
                anchor: req.anchor.data_hash,
                build: req.build,
                view: req.view_digest,
                last_key,
            })
            .map_err(|_| Refusal::at(fforest_core::refusal::REF_218, "world.list.cursor").expect("218"))?;
        Some(cur)
    } else {
        None
    };

    let omitted = if truncated {
        vec![Omitted {
            name: SectionId("worlds".to_owned()),
            bytes: omitted_bytes,
            drilldown: CommandRef {
                verb: VerbId("world list".to_owned()),
                argv: vec![
                    Arg::new("--cursor".to_owned()).expect("arg"),
                    Arg::new(next_cursor.map(|c| c.0.to_hex()).unwrap_or_default()).expect("arg"),
                ],
            },
        }]
    } else {
        Vec::new()
    };

    let mut env = Envelope::ok(
        VerbId("world list".to_owned()),
        SchemaId("world list".to_owned()),
        binding.view,
        req.anchor.clone(),
        Data::Worlds(emitted.clone()),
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

/// Execute `fforest world show` (`Data::World(WorldBinding)`, `B3D-WP-09-66`).
pub fn execute_world_show(
    inputs: &BindingInputs,
    anchor: AnchorView,
) -> Result<Envelope, WorldRefusal> {
    let binding = resolve_world_binding(inputs)?;
    let env = Envelope::ok(
        VerbId("world show".to_owned()),
        SchemaId("world show".to_owned()),
        binding.view.clone(),
        anchor,
        Data::World(binding),
        Epistemic::empty_data(CeilingId::new("M1").expect("M1")),
    );
    Ok(env)
}

/// Parse CLI args for `--world <spec>` into a [`BindingInputs`] paired with an env map and
/// optional session file path.
pub fn binding_inputs_from_argv(
    argv: &[String],
    env: &BTreeMap<String, String>,
) -> BindingInputs {
    let mut flag_world = None;
    for (i, tok) in argv.iter().enumerate() {
        if tok == "--world" {
            flag_world = argv.get(i + 1).cloned();
            break;
        }
        if let Some(rest) = tok.strip_prefix("--world=") {
            flag_world = Some(rest.to_owned());
            break;
        }
    }
    let env_world = env.get("FFOREST_WORLD").cloned();
    let session_path = env.get("FFOREST_SESSION").map(Path::new);
    BindingInputs::from_env_and_session_file(flag_world, env_world, session_path)
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use fforest_core::ids::{Anchor, CELL_CLAIM, PersonId, RoleId};
    use fforest_core::time::ForestTime;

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

    fn caller() -> Principal {
        Principal::Human {
            person: PersonId::new("analyst-1").expect("person"),
            role: RoleId::new("analyst").expect("role"),
        }
    }

    #[test]
    fn precedence() {
        let w_flag = WorldId(Digest32([0xaa; 32]));
        let w_env = WorldId(Digest32([0xbb; 32]));
        let w_sess = WorldId(Digest32([0xcc; 32]));

        // Flag beats Env and Session.
        let b1 = resolve_world_binding(&BindingInputs {
            flag_world: Some(format!("sim:W-{}", w_flag.0.to_hex())),
            env_world: Some(format!("sim:W-{}", w_env.0.to_hex())),
            session_world: Some(format!("sim:W-{}", w_sess.0.to_hex())),
        })
        .expect("flag wins");
        assert_eq!(b1.bound_by, Some(BoundBy::Flag));
        assert_eq!(b1.view.instance, Some(w_flag));

        // Env beats Session when Flag absent.
        let b2 = resolve_world_binding(&BindingInputs {
            flag_world: None,
            env_world: Some(format!("sim:W-{}", w_env.0.to_hex())),
            session_world: Some(format!("sim:W-{}", w_sess.0.to_hex())),
        })
        .expect("env wins");
        assert_eq!(b2.bound_by, Some(BoundBy::Env));
        assert_eq!(b2.view.instance, Some(w_env));

        // Session used when Flag and Env absent.
        let b3 = resolve_world_binding(&BindingInputs {
            flag_world: None,
            env_world: None,
            session_world: Some(format!("sim:W-{}", w_sess.0.to_hex())),
        })
        .expect("session wins");
        assert_eq!(b3.bound_by, Some(BoundBy::Session));
        assert_eq!(b3.view.instance, Some(w_sess));
    }

    #[test]
    fn domain_verb_unbound_refuses_110() {
        let err = check_verb_world_access(
            "brief stand",
            &[ViewKind::Sim, ViewKind::Replay, ViewKind::Shadow, ViewKind::Real],
            &BindingInputs::default(),
        )
        .expect_err("unbound domain verb must refuse 110");
        assert_eq!(err.code(), REF_110);
        assert_eq!(err.exit().0, 2);
        assert_eq!(
            err.fix_cmd(),
            Some(&CommandRef {
                verb: VerbId("world list".to_owned()),
                argv: Vec::new(),
            })
        );
    }

    #[test]
    fn implicit_real_refuses_308() {
        // Session file naming Real without explicit --world real:<tenant> -> 308/7!
        let err_sess = resolve_world_binding(&BindingInputs {
            flag_world: None,
            env_world: None,
            session_world: Some("real:pineco".to_owned()),
        })
        .expect_err("implicit real via session must refuse 308");
        assert_eq!(err_sess.code(), REF_308);
        assert_eq!(err_sess.exit().0, 7);

        // Env naming Real without explicit --world real:<tenant> -> 308/7!
        let err_env = resolve_world_binding(&BindingInputs {
            flag_world: None,
            env_world: Some("real:pineco".to_owned()),
            session_world: None,
        })
        .expect_err("implicit real via env must refuse 308");
        assert_eq!(err_env.code(), REF_308);
        assert_eq!(err_env.exit().0, 7);

        // Explicit --world real:<tenant> resolves cleanly with effects_real = false at M1.
        let ok = resolve_world_binding(&BindingInputs {
            flag_world: Some("real:pineco".to_owned()),
            env_world: None,
            session_world: None,
        })
        .expect("explicit real resolves");
        assert_eq!(ok.view.kind, ViewKind::Real);
        assert_eq!(ok.bound_by, Some(BoundBy::Flag));
        assert!(!ok.view.effects_real);
    }

    #[test]
    fn world_show_unbound() {
        let env = execute_world_show(&BindingInputs::default(), sample_anchor()).expect("show");
        let Data::World(binding) = env.data else {
            panic!("expected Data::World");
        };
        assert_eq!(binding.view.kind, ViewKind::Unbound);
        assert_eq!(binding.bound_by, None);
    }

    #[test]
    fn world_show_bound_by() {
        let w = format!("sim:W-{}", Digest32([0x77; 32]).to_hex());
        let cases = [
            (
                BindingInputs {
                    flag_world: Some(w.clone()),
                    env_world: None,
                    session_world: None,
                },
                BoundBy::Flag,
            ),
            (
                BindingInputs {
                    flag_world: None,
                    env_world: Some(w.clone()),
                    session_world: None,
                },
                BoundBy::Env,
            ),
            (
                BindingInputs {
                    flag_world: None,
                    env_world: None,
                    session_world: Some(w),
                },
                BoundBy::Session,
            ),
        ];
        for (inputs, expected) in cases {
            let env = execute_world_show(&inputs, sample_anchor()).expect("show");
            let Data::World(binding) = env.data else {
                panic!("expected Data::World");
            };
            assert_eq!(binding.bound_by, Some(expected));
            assert_eq!(binding.view.kind, ViewKind::Sim);
        }
    }

    #[test]
    fn world_list_rows() {
        let mut cat = StaticWorldCatalogue::default();
        let sim_id = WorldId(Digest32([0x10; 32]));
        let rep_dig = Digest32([0x20; 32]);
        cat.push_sim(sim_id);
        cat.push_replay(rep_dig);
        cat.push_real_closed(TenantId::new("pineco").expect("tenant"));

        let mut cursors = CursorStore::default();
        let env = execute_world_list(
            &caller(),
            &BindingInputs::default(),
            &cat,
            &WorldListRequest {
                limit: 50,
                cursor: None,
                count_only: false,
                budget_bytes: 32_768,
                anchor: sample_anchor(),
                build: BuildDigest(Digest32([0x22; 32])),
                view_digest: Digest32([0x44; 32]),
            },
            &mut cursors,
        )
        .expect("world list");

        let Data::Worlds(rows) = env.data else {
            panic!("expected Data::Worlds");
        };
        assert_eq!(rows.len(), 3);
        let sim = rows.iter().find(|r| r.view.kind == ViewKind::Sim).expect("sim");
        assert!(sim.bindable);
        assert!(sim.bind_as.starts_with("sim:W-"));
        let rep = rows
            .iter()
            .find(|r| r.view.kind == ViewKind::Replay)
            .expect("replay");
        assert!(rep.bindable);
        assert!(rep.bind_as.starts_with("replay:"));
        let real = rows
            .iter()
            .find(|r| r.view.kind == ViewKind::Real)
            .expect("real");
        assert!(!real.bindable);
        assert_eq!(real.bind_as, "real:pineco");
    }

    #[test]
    fn bound_world_outside_worlds_refuses_308() {
        let err = check_verb_world_access(
            "gym step",
            &[ViewKind::Sim],
            &BindingInputs {
                flag_world: Some(format!("replay:{}", Digest32([0x33; 32]).to_hex())),
                env_world: None,
                session_world: None,
            },
        )
        .expect_err("replay outside [sim] must refuse 308");
        assert_eq!(err.code(), REF_308);
        assert_eq!(err.exit().0, 7);
    }
}

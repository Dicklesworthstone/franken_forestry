//! Registry-generated M0 adapters for BD-289's `forecast` verbs:
//! `forecast due`, `forecast ledger`, `forecast register`, `forecast resolve`
//! (B3D-WP-08-58, B3D-LEAD-15c-2).
//!
//! Each adapter parses CLI flags/world/store bindings and delegates directly to the corresponding
//! S1 `fforest_ledger::forecast_registry::verbs` function returning canonical P-8 JSON bytes.

use super::{
    WorldSelector, paginate_array_field, parse_digest, parse_p8_value, store_root,
    validate_selector_against_store,
};
use crate::{Failure, Invocation};
use fforest_core::canonical::{self, Canonical, Value};
use fforest_core::ids::{
    BaselineId, ClaimId, Digest32, InputManifestDigest, InstitutionId, LaneId, ModelId, PersonId,
    Principal, QuestionId, RoleId, SemVer, SeriesId, SessionId, WorldKind,
};
use fforest_core::time::{Days, ForestTime, TimeBounds};
use fforest_ledger::forecast_registry::{CorrectionTag, FcstRegistry, ForecasterIdentity};
use fforest_ledger::forecast_registry::eligibility::InfoSetSnapshots;
use fforest_ledger::forecast_registry::investigation::InvestigationStore;
use fforest_ledger::forecast_registry::verbs::{
    self, BaselineSpec, CaseLookup, DueRequest, InvestigateCloseMode, InvestigateCloseRequest,
    InvestigateOpenRequest, InvestigateShowRequest, LanesRequest, LedgerRequest, MonitorShowRequest,
    RegisterRequest, ResolveRequest, ScoreMode, StudyPurpose, load_store_resolvers,
    parse_case_id_hex, parse_question_arg, parse_rule_arg, question_id_of, resolve_question_arg,
};
use fforest_ledger::humanact::{HumanActBody, HumanKeys};
use fforest_ledger::ledger::store::{StorageModel, StoreOptions};
use fforest_ledger::witness::WitnessKeys;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

fn read_strict_p8(path: &Path, label: &str) -> Result<Option<Value>, Failure> {
    if !path.is_file() {
        return Ok(None);
    }
    let bytes =
        fs::read(path).map_err(|e| Failure::io(format!("{}: {e}", path.display())))?;
    let val = canonical::decode(&bytes)
        .map_err(|e| Failure::refused(218, 8, format!("noncanonical {label}: {e}")))?;
    let canon = canonical::encode(&val)
        .map_err(|e| Failure::refused(218, 8, format!("cannot re-encode {label}: {e}")))?;
    if canon != bytes {
        return Err(Failure::refused(
            218,
            8,
            format!("{label} is not canonical P-8 JSON"),
        ));
    }
    Ok(Some(val))
}

fn load_store_clock(base: &Path) -> Result<Option<TimeBounds>, Failure> {
    let path = base.join("ledger_clock.p8.json");
    let Some(val) = read_strict_p8(&path, "ledger_clock.p8.json")? else {
        return Ok(None);
    };
    let tb = TimeBounds::from_value(&val)
        .map_err(|e| Failure::refused(218, 8, format!("invalid ledger_clock.p8.json: {e}")))?;
    Ok(Some(tb))
}

fn load_store_principal(base: &Path) -> Result<Option<Principal>, Failure> {
    let path = base.join("principal.p8.json");
    let Some(val) = read_strict_p8(&path, "principal.p8.json")? else {
        return Ok(None);
    };
    let p = Principal::from_value(&val)
        .map_err(|e| Failure::refused(218, 8, format!("invalid principal.p8.json: {e}")))?;
    Ok(Some(p))
}

fn load_store_procedure(base: &Path) -> Result<Option<(Digest32, CorrectionTag)>, Failure> {
    let path = base.join("procedure.p8.json");
    let Some(val) = read_strict_p8(&path, "procedure.p8.json")? else {
        return Ok(None);
    };
    if let Ok(identity) = ForecasterIdentity::from_value(&val) {
        return Ok(Some((identity.id(), CorrectionTag::Raw)));
    }
    if val.get("identity").is_some() {
        canonical::require_fields(&val, &["correction", "identity"]).map_err(|e| {
            Failure::refused(218, 8, format!("invalid procedure.p8.json: {e}"))
        })?;
        let identity = ForecasterIdentity::from_value(val.get("identity").expect("checked"))
            .map_err(|e| Failure::refused(218, 8, format!("invalid procedure.p8.json: {e}")))?;
        let correction = CorrectionTag::from_value(val.get("correction").expect("checked"))
            .map_err(|e| Failure::refused(218, 8, format!("invalid procedure.p8.json: {e}")))?;
        return Ok(Some((identity.id(), correction)));
    }
    if val.get("procedure").is_some() {
        canonical::require_fields(&val, &["correction", "procedure"]).map_err(|e| {
            Failure::refused(218, 8, format!("invalid procedure.p8.json: {e}"))
        })?;
        let proc_dig = Digest32::from_value(val.get("procedure").expect("checked"))
            .map_err(|e| Failure::refused(218, 8, format!("invalid procedure.p8.json: {e}")))?;
        let correction = CorrectionTag::from_value(val.get("correction").expect("checked"))
            .map_err(|e| Failure::refused(218, 8, format!("invalid procedure.p8.json: {e}")))?;
        return Ok(Some((proc_dig, correction)));
    }
    Err(Failure::refused(
        218,
        8,
        "procedure.p8.json must encode a FMT-FORECASTER-1 ForecasterIdentity or {correction, identity|procedure}",
    ))
}

fn load_store_info_set(base: &Path) -> Result<Option<InputManifestDigest>, Failure> {
    let path = base.join("info_set.p8.json");
    let Some(val) = read_strict_p8(&path, "info_set.p8.json")? else {
        return Ok(None);
    };
    let dig = InputManifestDigest::from_value(&val)
        .map_err(|e| Failure::refused(218, 8, format!("invalid info_set.p8.json: {e}")))?;
    Ok(Some(dig))
}

fn store_options_from_env(writable: bool) -> Result<StoreOptions, Failure> {
    if !writable {
        return Ok(StoreOptions {
            storage_model: StorageModel::ReadOnly,
            ..StoreOptions::default()
        });
    }
    if let Some(hex) = crate::env_var("FFOREST_STORAGE_EVIDENCE")
        && !hex.is_empty()
    {
        let evidence = parse_digest(&hex)?;
        return Ok(StoreOptions {
            storage_model: StorageModel::RecordedExt4LinuxX86_64 { evidence },
            ..StoreOptions::default()
        });
    }
    Ok(StoreOptions::default())
}

fn resolve_store_world(args: &Invocation, base: &Path) -> Result<WorldKind, Failure> {
    let (selector, stored) = validate_selector_against_store(args, base)?;
    if let Some(world) = stored {
        return Ok(world);
    }
    match selector {
        WorldSelector::Shadow(tenant) => Ok(WorldKind::Shadow { tenant }),
        WorldSelector::Real(tenant) => Ok(WorldKind::Real { tenant }),
        WorldSelector::Sim(_) | WorldSelector::Replay(_) => Err(Failure::refused(
            217,
            6,
            "no committed world header supplies the requested Sim truth or Replay anchor",
        )),
    }
}

fn open_registry(args: &Invocation, writable: bool) -> Result<FcstRegistry, Failure> {
    let base = store_root(args);
    let world = resolve_store_world(args, &base)?;
    let opts = store_options_from_env(writable)?;
    let mut reg = FcstRegistry::open_existing(&base, world, opts).map_err(Failure::from)?;

    // Load registered resolver rows from <store>/resolvers.p8.json when present.
    for spec in load_store_resolvers(&base).map_err(Failure::from)? {
        reg.register_resolver(spec).map_err(Failure::from)?;
    }

    // Load pinned witness keys from <store>/witness_keys.toml when present.
    let keys_path = base.join("witness_keys.toml");
    if keys_path.is_file() {
        let text = fs::read_to_string(&keys_path)
            .map_err(|e| Failure::io(format!("{}: {e}", keys_path.display())))?;
        let keys = WitnessKeys::load(&text)
            .map_err(|e| Failure::refused(e.code.0, e.exit, e.message))?;
        let remote = crate::env_var("FFOREST_WITNESS_REMOTE")
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "origin".to_string());
        reg.set_witness_config(remote, keys);
    }

    // Ledger-owned clock admission takes strict precedence over caller env hints so changing an
    // ignored hint alone cannot alter committed time bounds or eligibility.
    if let Some(admitted) = load_store_clock(&base)? {
        reg.admit_ledger_clock(admitted).map_err(Failure::from)?;
        return Ok(reg);
    }

    // Deterministic fixture clock injection for tests/e2e (never supplied by forecaster flags,
    // and never labeled TimeSource::Mirror outside WorldKind::Sim).
    let raw_lo = crate::env_var("FFOREST_LEDGER_CLOCK_LO_US").filter(|s| !s.is_empty());
    let raw_hi = crate::env_var("FFOREST_LEDGER_CLOCK_HI_US").filter(|s| !s.is_empty());
    match (raw_lo, raw_hi) {
        (Some(lo_s), Some(hi_s)) => {
            let lo: i64 = lo_s.parse().map_err(|_| {
                Failure::usage("FFOREST_LEDGER_CLOCK_LO_US must be an i64 microsecond timestamp")
            })?;
            let hi: i64 = hi_s.parse().map_err(|_| {
                Failure::usage("FFOREST_LEDGER_CLOCK_HI_US must be an i64 microsecond timestamp")
            })?;
            reg.set_fixture_clock(ForestTime::from_micros(lo), ForestTime::from_micros(hi))
                .map_err(Failure::from)?;
        }
        (Some(_), None) | (None, Some(_)) => {
            return Err(Failure::usage(
                "FFOREST_LEDGER_CLOCK_LO_US and FFOREST_LEDGER_CLOCK_HI_US must be set together",
            ));
        }
        (None, None) => {
            if let Some(raw_us) = crate::env_var("FFOREST_LEDGER_CLOCK_US")
                && !raw_us.is_empty()
            {
                let micros: i64 = raw_us.parse().map_err(|_| {
                    Failure::usage("FFOREST_LEDGER_CLOCK_US must be an i64 microsecond timestamp")
                })?;
                let t = ForestTime::from_micros(micros);
                reg.set_fixture_clock(t, t).map_err(Failure::from)?;
            }
        }
    }

    Ok(reg)
}

fn resolve_caller_principal(base: &Path) -> Result<Option<Principal>, Failure> {
    if let Some(bound) = load_store_principal(base)? {
        return Ok(Some(bound));
    }
    parse_principal_env()
}

fn parse_principal_env() -> Result<Option<Principal>, Failure> {
    let Some(raw) = crate::env_var("FFOREST_PRINCIPAL") else {
        return Ok(None);
    };
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Ok(None);
    }
    if trimmed.starts_with('{') {
        let val = canonical::decode(trimmed.as_bytes())
            .map_err(|e| Failure::usage(format!("invalid FFOREST_PRINCIPAL JSON: {e}")))?;
        let p = Principal::from_value(&val)
            .map_err(|e| Failure::usage(format!("invalid FFOREST_PRINCIPAL: {e}")))?;
        return Ok(Some(p));
    }
    let parts: Vec<&str> = trimmed.split(':').collect();
    match parts.as_slice() {
        ["human", person, role] => Ok(Some(Principal::Human {
            person: PersonId::new(*person).map_err(|e| Failure::usage(e.to_string()))?,
            role: RoleId::new(*role).map_err(|e| Failure::usage(e.to_string()))?,
        })),
        ["agent", program, model, version, session] => Ok(Some(Principal::Agent {
            program: (*program).to_owned(),
            model: (*model).to_owned(),
            version: (*version).to_owned(),
            session: SessionId::new(*session).map_err(|e| Failure::usage(e.to_string()))?,
        })),
        ["model", id, ver] => {
            let nums: Vec<u16> = ver
                .split('.')
                .map(|n| n.parse::<u16>())
                .collect::<Result<Vec<_>, _>>()
                .map_err(|_| Failure::usage("model version must be major.minor.patch"))?;
            if nums.len() != 3 {
                return Err(Failure::usage("model version must be major.minor.patch"));
            }
            Ok(Some(Principal::Model {
                id: ModelId::new(*id).map_err(|e| Failure::usage(e.to_string()))?,
                version: SemVer {
                    major: nums[0],
                    minor: nums[1],
                    patch: nums[2],
                },
            }))
        }
        ["baseline", id] => Ok(Some(Principal::Baseline {
            id: BaselineId::new(*id).map_err(|e| Failure::usage(e.to_string()))?,
        })),
        ["reference", inst, series] => Ok(Some(Principal::Reference {
            institution: InstitutionId::new(*inst).map_err(|e| Failure::usage(e.to_string()))?,
            series: SeriesId::new(*series).map_err(|e| Failure::usage(e.to_string()))?,
        })),
        _ => Err(Failure::usage(
            "FFOREST_PRINCIPAL must be canonical JSON or human:<p>:<r>|agent:<prog>:<m>:<v>:<s>|model:<id>:<maj.min.pat>|baseline:<id>|reference:<inst>:<series>",
        )),
    }
}

fn info_set_from_context(base: &Path) -> Result<InputManifestDigest, Failure> {
    if let Some(bound) = load_store_info_set(base)? {
        return Ok(bound);
    }
    if let Some(hex) = crate::env_var("FFOREST_INFO_SET")
        && !hex.is_empty()
    {
        return Ok(InputManifestDigest(parse_digest(&hex)?));
    }
    Err(Failure::refused(
        224,
        3,
        "forecast register requires an explicit retained FFOREST_INFO_SET or store info_set.p8.json",
    ))
}

fn parse_correction_env() -> Result<CorrectionTag, Failure> {
    let Some(raw) = crate::env_var("FFOREST_CORRECTION") else {
        return Ok(CorrectionTag::Raw);
    };
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed == "Raw" || trimmed == "raw" {
        return Ok(CorrectionTag::Raw);
    }
    if trimmed.starts_with('{') {
        let val = canonical::decode(trimmed.as_bytes())
            .map_err(|e| Failure::usage(format!("invalid FFOREST_CORRECTION JSON: {e}")))?;
        return CorrectionTag::from_value(&val)
            .map_err(|e| Failure::usage(format!("invalid FFOREST_CORRECTION: {e}")));
    }
    if let Some(hex) = trimmed.strip_prefix("corrected:") {
        return Ok(CorrectionTag::Corrected {
            correction: ClaimId(parse_digest(hex)?),
        });
    }
    Err(Failure::usage(
        "FFOREST_CORRECTION must be Raw, corrected:<64-hex>, or canonical CorrectionTag JSON",
    ))
}

fn procedure_from_context(
    base: &Path,
    caller: Option<&Principal>,
) -> Result<(Digest32, CorrectionTag), Failure> {
    if let Some(bound) = load_store_procedure(base)? {
        return Ok(bound);
    }
    let correction = parse_correction_env()?;
    if let Some(raw) = crate::env_var("FFOREST_PROCEDURE") {
        let trimmed = raw.trim();
        if !trimmed.is_empty() {
            if trimmed.starts_with('{') {
                let identity = ForecasterIdentity::from_p8(trimmed.as_bytes()).map_err(|e| {
                    Failure::usage(format!(
                        "invalid FMT-FORECASTER-1 FFOREST_PROCEDURE JSON: {e}"
                    ))
                })?;
                return Ok((identity.id(), correction));
            }
            return Ok((parse_digest(trimmed)?, correction));
        }
    }
    let bytes = caller
        .and_then(|p| canonical::encode(&p.to_value()).ok())
        .unwrap_or_default();
    Ok((Digest32::derive("FMT-FCST-2/procedure", &bytes), correction))
}

fn parse_optional_lane(args: &Invocation) -> Result<Option<LaneId>, Failure> {
    match args.flags.get("--lane") {
        Some(raw) => Ok(Some(
            LaneId::new(raw).map_err(|e| Failure::usage(e.to_string()))?,
        )),
        None => Ok(None),
    }
}

pub fn register(args: &Invocation) -> Result<Value, Failure> {
    let raw_question = args.required("--question")?;
    let raw_dist = args.required("--dist")?;
    let raw_rule = args.required("--rule")?;
    let raw_baseline = args.flags.get("--baseline").map(String::as_str);
    let lead = match args.flags.get("--lead") {
        Some(raw) => {
            let days: u32 = raw
                .parse()
                .map_err(|_| Failure::usage("--lead requires an unsigned integer number of days"))?;
            Some(Days(days))
        }
        None => None,
    };
    let dry_run = args.flags.contains_key("--dry-run");
    let base = store_root(args);
    let caller = resolve_caller_principal(&base)?;
    if matches!(
        &caller,
        None | Some(Principal::Baseline { .. } | Principal::Reference { .. })
    ) {
        return Err(Failure::refused(
            235,
            3,
            "forecast register requires a candidate principal",
        ));
    }
    let mut reg = open_registry(args, !dry_run)?;
    let q_arg = parse_question_arg(raw_question).map_err(Failure::from)?;
    let rule = parse_rule_arg(raw_rule).map_err(Failure::from)?;
    let baseline = raw_baseline.map(|token| BaselineSpec::FromInputs(token.to_owned()));
    let (procedure, correction) = procedure_from_context(&base, caller.as_ref())?;
    let info_set = info_set_from_context(&base)?;

    let req = RegisterRequest {
        question: q_arg,
        dist_json: raw_dist.to_owned(),
        rule,
        baseline,
        lead,
        procedure,
        info_set,
        status_p: None,
        dry_run,
        known_questions: BTreeMap::new(),
    };
    // register retains the canonical question before appending. Rewriting
    // the advisory catalogue here could report failure after a durable commit.
    let bytes = verbs::register_with_correction(&mut reg, &req, caller, correction)
        .map_err(Failure::from)?;
    parse_p8_value(&bytes)
}

pub fn due(args: &Invocation) -> Result<Value, Failure> {
    let reg = open_registry(args, false)?;
    let lane = parse_optional_lane(args)?;
    let now = match args.flags.get("--now") {
        Some(raw) => {
            let micros: i64 = raw
                .parse()
                .map_err(|_| Failure::usage("--now requires an i64 microsecond timestamp"))?;
            ForestTime::from_micros(micros)
        }
        None => {
            if let Some(raw) = crate::env_var("FFOREST_NOW_US")
                && !raw.is_empty()
            {
                let micros: i64 = raw
                    .parse()
                    .map_err(|_| Failure::usage("FFOREST_NOW_US must be an i64 microsecond timestamp"))?;
                ForestTime::from_micros(micros)
            } else if !matches!(reg.world(), WorldKind::Sim { .. }) && reg.is_epoch_uninitialized()
            {
                return Err(Failure::refused(
                    222,
                    3,
                    "forecast due requires --now, FFOREST_NOW_US, or an initialized ledger clock",
                ));
            } else {
                reg.ledger_clock().hi
            }
        }
    };
    let req = DueRequest {
        now,
        lane,
        auction_lot_dates: BTreeMap::new(),
        info_sets: InfoSetSnapshots::default(),
    };
    let bytes = verbs::due(&reg, &req).map_err(Failure::from)?;
    let val = parse_p8_value(&bytes)?;
    paginate_array_field(val, "slots", args)
}

pub fn resolve(args: &Invocation) -> Result<Value, Failure> {
    let raw_question = args.required("--question")?;
    let dry_run = args.flags.contains_key("--dry-run");
    let confirm = match args.flags.get("--confirm") {
        Some(hex) => Some(parse_digest(hex)?),
        None => None,
    };
    let mut reg = open_registry(args, !dry_run)?;
    let known = verbs::registered_questions(&reg).map_err(Failure::from)?;
    let q_arg = parse_question_arg(raw_question).map_err(Failure::from)?;
    let question = resolve_question_arg(&q_arg, &known).map_err(Failure::from)?;
    let req = ResolveRequest {
        question,
        dry_run,
        confirm,
    };
    let bytes = verbs::resolve(&mut reg, &req).map_err(Failure::from)?;
    parse_p8_value(&bytes)
}

pub fn ledger(args: &Invocation) -> Result<Value, Failure> {
    let reg = open_registry(args, false)?;
    let lane = parse_optional_lane(args)?;
    let question: Option<QuestionId> = match args.flags.get("--question") {
        Some(raw) => {
            let arg = parse_question_arg(raw).map_err(Failure::from)?;
            Some(question_id_of(&arg))
        }
        None => None,
    };
    let req = LedgerRequest {
        lane,
        question,
        known_questions: BTreeMap::new(),
        info_sets: InfoSetSnapshots::default(),
    };
    let bytes = verbs::ledger(&reg, &req).map_err(Failure::from)?;
    let val = parse_p8_value(&bytes)?;
    paginate_array_field(val, "records", args)
}

// ------------------------------------------------------------------------------------------------
// M1 forecast adapters (`BD-285` `score`; `BD-770` `lanes`, `monitor_show`, `investigate_*`;
// `B3D-LEAD-15c-2`, locked above M0 allowlist ceiling until M1 unlock).
// ------------------------------------------------------------------------------------------------

fn open_investigation_store(
    args: &Invocation,
    writable: bool,
) -> Result<InvestigationStore, Failure> {
    let base = store_root(args);
    let world = resolve_store_world(args, &base)?;
    let opts = store_options_from_env(writable)?;
    let mut store = if writable {
        InvestigationStore::open(&base, world, opts).map_err(Failure::from)?
    } else {
        InvestigationStore::open_existing(&base, world, opts).map_err(Failure::from)?
    };
    let floors_path = base.join("refclass.toml");
    if floors_path.is_file() {
        let raw = fs::read(&floors_path)
            .map_err(|e| Failure::io(format!("{}: {e}", floors_path.display())))?;
        store.set_floors(&raw).map_err(Failure::from)?;
    }
    let keys_path = base.join("witness_keys.toml");
    if keys_path.is_file() {
        let text = fs::read_to_string(&keys_path)
            .map_err(|e| Failure::io(format!("{}: {e}", keys_path.display())))?;
        let keys = WitnessKeys::load(&text)
            .map_err(|e| Failure::refused(e.code.0, e.exit, e.message))?;
        let remote = crate::env_var("FFOREST_WITNESS_REMOTE")
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "origin".to_string());
        store.set_witness_config(remote, keys);
    }
    Ok(store)
}

fn parse_case_target(args: &Invocation) -> Result<CaseLookup, Failure> {
    match (args.flags.get("--case"), args.flags.get("--key")) {
        (Some(raw_case), None) => {
            let cid = parse_case_id_hex(raw_case).map_err(Failure::from)?;
            Ok(CaseLookup::ById(cid))
        }
        (None, Some(raw_key)) => Ok(CaseLookup::ByMonitorKeyJson(raw_key.clone())),
        (Some(_), Some(_)) => Err(Failure::usage(
            "pass either --case <64-hex> or --key <P-8 MonitorKey>, not both",
        )),
        (None, None) => Err(Failure::usage(
            "missing --case <64-hex> or --key <P-8 MonitorKey>",
        )),
    }
}

fn recorded_at_from_context(base: &Path) -> Result<ForestTime, Failure> {
    if let Some(clock) = load_store_clock(base)? {
        return Ok(clock.hi);
    }
    if let Some(raw) = crate::env_var("FFOREST_LEDGER_CLOCK_US")
        && !raw.is_empty()
    {
        let micros: i64 = raw
            .parse()
            .map_err(|_| Failure::usage("FFOREST_LEDGER_CLOCK_US must be an i64 microsecond timestamp"))?;
        return Ok(ForestTime::from_micros(micros));
    }
    Ok(ForestTime::EPOCH)
}

pub fn lanes(args: &Invocation) -> Result<Value, Failure> {
    let reg = open_registry(args, false)?;
    let lane = parse_optional_lane(args)?;
    let base = store_root(args);
    let caller = resolve_caller_principal(&base)?;
    let req = LanesRequest {
        lane,
        diagnostics: BTreeMap::new(),
    };
    let bytes = verbs::lanes(&reg, &req, caller.as_ref()).map_err(Failure::from)?;
    parse_p8_value(&bytes)
}

pub fn monitor_show(args: &Invocation) -> Result<Value, Failure> {
    let reg = open_registry(args, false)?;
    let lane = parse_optional_lane(args)?;
    let monitor = args.flags.get("--monitor").cloned();
    let epoch = match args.flags.get("--epoch") {
        Some(raw) => Some(
            raw.parse::<u32>()
                .map_err(|_| Failure::usage("--epoch requires a non-negative integer"))?,
        ),
        None => None,
    };
    let cursor = match args.flags.get("--cursor") {
        Some(raw) => raw
            .parse::<usize>()
            .map_err(|_| Failure::usage("--cursor requires a non-negative integer"))?,
        None => 0,
    };
    let limit = match args.flags.get("--limit") {
        Some(raw) => Some(
            raw.parse::<usize>()
                .map_err(|_| Failure::usage("--limit requires a non-negative integer"))?,
        ),
        None => None,
    };
    let base = store_root(args);
    let caller = resolve_caller_principal(&base)?;
    let req = MonitorShowRequest {
        lane,
        monitor,
        epoch,
        null_bases: BTreeMap::new(),
        cursor,
        limit,
    };
    let bytes = verbs::monitor_show(&reg, &req, caller.as_ref()).map_err(Failure::from)?;
    parse_p8_value(&bytes)
}

pub fn investigate_open(args: &Invocation) -> Result<Value, Failure> {
    let target = parse_case_target(args)?;
    let probe_p8 = args.flags.get("--probe").cloned();
    let dry_run = args.flags.contains_key("--dry-run");
    let base = store_root(args);
    let caller = resolve_caller_principal(&base)?;
    let recorded_at = recorded_at_from_context(&base)?;
    let mut store = open_investigation_store(args, !dry_run)?;
    let req = InvestigateOpenRequest {
        target,
        probe_p8,
        dry_run,
        expected_head: None,
        recorded_at,
    };
    let bytes = verbs::investigate_open(&mut store, &req, caller.as_ref()).map_err(Failure::from)?;
    parse_p8_value(&bytes)
}

pub fn investigate_show(args: &Invocation) -> Result<Value, Failure> {
    let target = parse_case_target(args)?;
    let base = store_root(args);
    let caller = resolve_caller_principal(&base)?;
    let store = open_investigation_store(args, false)?;
    let req = InvestigateShowRequest { target };
    let bytes = verbs::investigate_show(&store, &req, caller.as_ref()).map_err(Failure::from)?;
    parse_p8_value(&bytes)
}

pub fn investigate_close(args: &Invocation) -> Result<Value, Failure> {
    let case_id_hex = args.required("--case")?;
    let disposition_p8 = args.required("--disposition")?;
    let dry_run = args.flags.contains_key("--dry-run");
    let mode = if dry_run {
        InvestigateCloseMode::DryRun
    } else {
        let confirm = args.required("--confirm")?;
        InvestigateCloseMode::Confirm(parse_digest(confirm)?)
    };
    let base = store_root(args);
    let caller = resolve_caller_principal(&base)?;
    let recorded_at = recorded_at_from_context(&base)?;

    let human_keys_path = base.join("human_keys.toml");
    let human_keys = if human_keys_path.is_file() {
        let text = fs::read_to_string(&human_keys_path)
            .map_err(|e| Failure::io(format!("{}: {e}", human_keys_path.display())))?;
        HumanKeys::load(&text)
            .map_err(|e| Failure::refused(e.code.0, e.exit, e.message))?
    } else {
        HumanKeys::from_rows(Vec::new())
            .map_err(|e| Failure::refused(e.code.0, e.exit, e.message))?
    };

    let human_act_path = base.join("human_act.p8.json");
    let human_act_body = if human_act_path.is_file() {
        let bytes = fs::read(&human_act_path)
            .map_err(|e| Failure::io(format!("{}: {e}", human_act_path.display())))?;
        Some(
            HumanActBody::decode_p8(&bytes)
                .map_err(|e| Failure::refused(e.code.0, e.exit, e.message))?,
        )
    } else {
        None
    };

    let mut store = open_investigation_store(args, !dry_run)?;
    let registered_members = BTreeSet::new();
    let req = InvestigateCloseRequest {
        case_id_hex,
        disposition_p8,
        mode,
        human_act_body: human_act_body.as_ref(),
        human_keys: &human_keys,
        study_purpose: StudyPurpose::Calibration,
        registered_members: &registered_members,
        correction_detail: None,
        expected_head: None,
        recorded_at,
    };
    let bytes =
        verbs::investigate_close(&mut store, &req, caller.as_ref()).map_err(Failure::from)?;
    parse_p8_value(&bytes)
}

pub fn score(args: &Invocation) -> Result<Value, Failure> {
    let raw_lane = args.required("--lane")?;
    let lane = LaneId::new(raw_lane).map_err(|e| Failure::usage(e.to_string()))?;
    let dry_run = args.flags.contains_key("--dry-run");
    let mode = if dry_run {
        ScoreMode::DryRun
    } else {
        let confirm = args.required("--confirm")?;
        ScoreMode::Confirm(parse_digest(confirm)?)
    };
    let base = store_root(args);
    let caller = resolve_caller_principal(&base)?.ok_or_else(|| {
        Failure::refused(235, 3, "forecast score requires an explicit principal")
    })?;
    let unit_path = base.join("score_unit.p8.json");
    let unit_bytes = fs::read(&unit_path).map_err(|e| {
        Failure::refused(
            218,
            8,
            format!("missing or unreadable {}: {e}", unit_path.display()),
        )
    })?;
    let mut reg = open_registry(args, !dry_run)?;
    let bytes =
        verbs::score_from_p8(&mut reg, &lane, &unit_bytes, mode, &caller).map_err(Failure::from)?;
    parse_p8_value(&bytes)
}

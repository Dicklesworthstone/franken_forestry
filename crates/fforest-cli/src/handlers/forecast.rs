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
    BaselineId, Digest32, InputManifestDigest, InstitutionId, LaneId, ModelId, PersonId, Principal,
    QuestionId, RoleId, SemVer, SeriesId, SessionId, WorldKind,
};
use fforest_core::time::{Days, ForestTime, TimeBounds, TimeEvidence, TimeSource};
use fforest_core::units::{ExactQty, MeasUnit};
use fforest_ledger::forecast_registry::FcstRegistry;
use fforest_ledger::forecast_registry::eligibility::InfoSetSnapshots;
use fforest_ledger::forecast_registry::verbs::{
    self, DueRequest, LedgerRequest, QuestionArg, RegisterRequest, ResolveRequest,
    load_store_questions, load_store_resolvers, parse_baseline_token, parse_question_arg,
    parse_rule_arg, question_id_of, resolve_question_arg, save_store_questions,
    series_for_question_arg,
};
use fforest_ledger::ledger::store::{StorageModel, StoreOptions};
use fforest_ledger::witness::WitnessKeys;
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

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

fn open_registry(args: &Invocation, writable: bool) -> Result<(FcstRegistry, std::path::PathBuf), Failure> {
    let base = store_root(args);
    let world = resolve_store_world(args, &base)?;
    let opts = store_options_from_env(writable)?;
    let mut reg = FcstRegistry::open(&base, world, opts).map_err(Failure::from)?;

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

    // Deterministic ledger clock injection for tests/e2e (never supplied by forecaster flags).
    if let Some(raw_us) = crate::env_var("FFOREST_LEDGER_CLOCK_US")
        && !raw_us.is_empty()
    {
        let micros: i64 = raw_us
            .parse()
            .map_err(|_| Failure::usage("FFOREST_LEDGER_CLOCK_US must be an i64 microsecond timestamp"))?;
        let t = ForestTime::from_micros(micros);
        let tb = TimeBounds::new(
            t,
            t,
            TimeEvidence {
                source: TimeSource::Mirror,
                receipt: None,
            },
        )
        .map_err(|e| Failure::usage(e.to_string()))?;
        reg.set_ledger_clock(tb);
    }

    Ok((reg, base))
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

fn info_set_from_env() -> Result<InputManifestDigest, Failure> {
    if let Some(hex) = crate::env_var("FFOREST_INFO_SET")
        && !hex.is_empty()
    {
        return Ok(InputManifestDigest(parse_digest(&hex)?));
    }
    Ok(InputManifestDigest(Digest32::derive(
        "FMT-BOOTCHAIN-1/info",
        b"[]",
    )))
}

fn procedure_from_env(caller: Option<&Principal>) -> Result<Digest32, Failure> {
    if let Some(hex) = crate::env_var("FFOREST_PROCEDURE")
        && !hex.is_empty()
    {
        return parse_digest(&hex);
    }
    let bytes = caller
        .and_then(|p| canonical::encode(&p.to_value()).ok())
        .unwrap_or_default();
    Ok(Digest32::derive("FMT-FCST-2/procedure", &bytes))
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
    let (mut reg, base) = open_registry(args, !dry_run)?;
    let mut known = load_store_questions(&base).map_err(Failure::from)?;
    let q_arg = parse_question_arg(raw_question).map_err(Failure::from)?;
    if let QuestionArg::Spec(ref q) = q_arg {
        known.insert(question_id_of(&q_arg), q.clone());
    }
    let rule = parse_rule_arg(raw_rule).map_err(Failure::from)?;
    let series = series_for_question_arg(&q_arg, &known);
    let baseline = match raw_baseline {
        Some(tok) => Some(
            parse_baseline_token(tok, ExactQty::new(1, 0, MeasUnit(1)), &series)
                .map_err(Failure::from)?,
        ),
        None => None,
    };
    let caller = parse_principal_env()?;
    let procedure = procedure_from_env(caller.as_ref())?;
    let info_set = info_set_from_env()?;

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
        known_questions: known.clone(),
    };
    let bytes = verbs::register(&mut reg, &req, caller).map_err(Failure::from)?;
    if !dry_run && !known.is_empty() {
        // A committed forecast must not be reported as successfully registered when
        // its question catalogue cannot be retained. Otherwise a subsequent
        // forecast resolve/ledger invocation may be unable to identify it.
        // The journal commit cannot be rolled back here, so surface the failure
        // instead of silently treating a partially persisted registration as OK.
        save_store_questions(&base, &known).map_err(Failure::from)?;
    }
    parse_p8_value(&bytes)
}

pub fn due(args: &Invocation) -> Result<Value, Failure> {
    let (reg, _base) = open_registry(args, false)?;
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
    let (mut reg, base) = open_registry(args, !dry_run)?;
    let known = load_store_questions(&base).map_err(Failure::from)?;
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
    let (reg, base) = open_registry(args, false)?;
    let lane = parse_optional_lane(args)?;
    let known = load_store_questions(&base).map_err(Failure::from)?;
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
        known_questions: known,
        info_sets: InfoSetSnapshots::default(),
    };
    let bytes = verbs::ledger(&reg, &req).map_err(Failure::from)?;
    let val = parse_p8_value(&bytes)?;
    paginate_array_field(val, "records", args)
}

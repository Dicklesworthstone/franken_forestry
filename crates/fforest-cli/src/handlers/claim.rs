//! Registry-generated M0 adapters for `fforest claim *` (BD-051 / ff-d9ea).
//!
//! All six leaves delegate directly to K0 `fforest_claim::read` and enforce
//! G-WORLD, G-AOA, and G-EXEC without inventing data or bypassing `assess`.

use crate::handlers::{
    load_claim, paginate_array_field, parse_p8_value, repo_root, resolve_claim_world, store_root,
    validate_selector_against_store,
};
use crate::{Failure, Invocation};
use fforest_claim::absence::{ObservationModel, SurveyLikelihood};
use fforest_claim::claim::Claim;
use fforest_claim::claim::assess::{AssessAt, AssessEvidence, ClaimAssessment, StateFacts, assess};
use fforest_claim::claim::support::{
    SpatialSupport, Support, SupportAtoms, SupportOp, TemporalSupport,
};
use fforest_claim::guards::read::{AoaSource, AoaVerdict};
use fforest_claim::read::{
    claim_absence_json, claim_refclass_list_json, claim_refclass_show_json, claim_show_json,
    claim_support_check_json, claim_support_show_json, parse_view_flag,
};
use fforest_claim::uu::RefClassRegistry;
use fforest_core::canonical::{self, Canonical, Value};
use fforest_core::data_contract::RowState;
use fforest_core::ids::{
    AgentId, Anchor, AoaId, CellId, Digest32, LandbaseId, PolicyDigest, RefClassId,
};
use fforest_core::time::ForestTime;
use fforest_core::units::Known;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

struct EmptyAtoms;

impl SupportAtoms for EmptyAtoms {
    fn atoms(
        &self,
        _landbase: LandbaseId,
        _unit: &SpatialSupport,
        _at: &TemporalSupport,
    ) -> Known<Vec<(CellId, u16, u32)>> {
        Known::Is(Vec::new())
    }
}

struct FileAoaSource {
    verdicts: BTreeMap<Digest32, AoaVerdict>,
    default_verdict: Option<AoaVerdict>,
}

impl AoaSource for FileAoaSource {
    fn verdict(&self, aoa: AoaId) -> AoaVerdict {
        self.verdicts
            .get(&aoa.0)
            .copied()
            .or(self.default_verdict)
            .unwrap_or(AoaVerdict::NoTrain)
    }
}

fn parse_aoa_verdict(raw: &str) -> Result<AoaVerdict, Failure> {
    match raw {
        "Inside" | "inside" => Ok(AoaVerdict::Inside),
        "Outside" | "outside" => Ok(AoaVerdict::Outside),
        "NoTrain" | "no_train" => Ok(AoaVerdict::NoTrain),
        _ => Err(Failure::refused(218, 8, format!("invalid AOA verdict: {raw}"))),
    }
}

fn load_aoa_source(claim_path: Option<&Path>) -> Result<Option<FileAoaSource>, Failure> {
    let path = std::env::var("FFOREST_AOA_SOURCE")
        .ok()
        .filter(|s| !s.is_empty())
        .map(PathBuf::from)
        .or_else(|| {
            claim_path
                .map(|p| PathBuf::from(format!("{}.aoa.json", p.display())))
                .filter(|p| p.is_file())
        });
    let Some(path) = path else {
        return Ok(None);
    };
    let bytes = fs::read(&path).map_err(|e| Failure::io(format!("{}: {e}", path.display())))?;
    let val = canonical::decode(&bytes).map_err(|e| Failure::refused(218, 8, e.to_string()))?;
    let Some(entries) = val.as_object() else {
        return Err(Failure::refused(218, 8, "AOA source file must be a JSON object"));
    };
    let mut verdicts = BTreeMap::new();
    let mut default_verdict = None;
    for (k, v) in entries {
        let Some(s) = v.as_str() else {
            return Err(Failure::refused(218, 8, "AOA verdict must be a string"));
        };
        let verdict = parse_aoa_verdict(s)?;
        if k == "default" {
            default_verdict = Some(verdict);
        } else {
            let digest = Digest32::from_hex_full(k)
                .map_err(|e| Failure::refused(218, 8, format!("invalid AOA key {k}: {e}")))?;
            verdicts.insert(digest, verdict);
        }
    }
    Ok(Some(FileAoaSource {
        verdicts,
        default_verdict,
    }))
}

fn load_state_facts(claim: &Claim, claim_path: Option<&Path>) -> Result<StateFacts, Failure> {
    let default_facts = StateFacts {
        rows: RowState::Emitted,
        applicable: true,
        expires: None,
        landbase: claim.support.landbase,
        source_revised: false,
        conflicted: false,
        straddles: false,
    };
    let path = std::env::var("FFOREST_STATE_FACTS")
        .ok()
        .filter(|s| !s.is_empty())
        .map(PathBuf::from)
        .or_else(|| {
            claim_path
                .map(|p| PathBuf::from(format!("{}.facts.json", p.display())))
                .filter(|p| p.is_file())
        });
    let Some(path) = path else {
        return Ok(default_facts);
    };
    let bytes = fs::read(&path).map_err(|e| Failure::io(format!("{}: {e}", path.display())))?;
    let val = canonical::decode(&bytes).map_err(|e| Failure::refused(218, 8, e.to_string()))?;
    let rows = match val.get("rows") {
        Some(v) => RowState::from_value(v).map_err(|e| Failure::refused(218, 8, e.to_string()))?,
        None => default_facts.rows,
    };
    let applicable = match val.get("applicable") {
        Some(Value::Bool(b)) => *b,
        None => default_facts.applicable,
        Some(_) => return Err(Failure::refused(218, 8, "facts.applicable must be bool")),
    };
    let expires = match val.get("expires") {
        Some(Value::Null) | None => None,
        Some(v) => Some(
            ForestTime::from_value(v).map_err(|e| Failure::refused(218, 8, e.to_string()))?,
        ),
    };
    let landbase = match val.get("landbase") {
        Some(Value::Null) => None,
        Some(v) => Some(
            LandbaseId::from_value(v).map_err(|e| Failure::refused(218, 8, e.to_string()))?,
        ),
        None => default_facts.landbase,
    };
    let bool_field = |name: &str, fallback: bool| -> Result<bool, Failure> {
        match val.get(name) {
            Some(Value::Bool(b)) => Ok(*b),
            None => Ok(fallback),
            Some(_) => Err(Failure::refused(218, 8, format!("facts.{name} must be bool"))),
        }
    };
    Ok(StateFacts {
        rows,
        applicable,
        expires,
        landbase,
        source_revised: bool_field("source_revised", false)?,
        conflicted: bool_field("conflicted", false)?,
        straddles: bool_field("straddles", false)?,
    })
}

fn compute_assessment(
    claim: &Claim,
    claim_path: Option<&Path>,
    as_of: Option<ForestTime>,
) -> Result<ClaimAssessment, Failure> {
    let facts = load_state_facts(claim, claim_path)?;
    let at = AssessAt {
        as_of: as_of.unwrap_or(claim.time.recorded.at.hi),
        anchor: Anchor::new(Vec::new()).expect("empty anchor is valid"),
        policy: PolicyDigest(Digest32([0; 32])),
    };
    assess(
        claim,
        at,
        &[],
        &AssessEvidence {
            calibration: &[],
            acts: &[],
            facts: &facts,
        },
    )
    .map_err(Failure::from)
}

fn parse_forest_time(raw: &str) -> Result<ForestTime, Failure> {
    let micros = raw
        .parse::<i64>()
        .map_err(|_| Failure::usage("--as-of requires a signed integer microsecond timestamp"))?;
    Ok(ForestTime::from_micros(micros))
}

fn load_refclass_registry(base: &Path) -> Result<RefClassRegistry, Failure> {
    let path = std::env::var("FFOREST_REFCLASS_TOML")
        .ok()
        .filter(|s| !s.is_empty())
        .map(PathBuf::from)
        .or_else(|| {
            let store_p = base.join("registries/refclass.toml");
            store_p.is_file().then_some(store_p)
        })
        .unwrap_or_else(|| repo_root().join("registries/refclass.toml"));
    let bytes = fs::read(&path).map_err(|e| Failure::io(format!("{}: {e}", path.display())))?;
    RefClassRegistry::load(&bytes)
        .map_err(|e| Failure::refused(e.code().0, e.exit().0, e.to_string()))
}

pub fn show(args: &Invocation) -> Result<Value, Failure> {
    let raw_id = args
        .positionals
        .first()
        .ok_or_else(|| Failure::usage("missing <id>; see fforest claim show --help"))?;
    let as_of = match args.flags.get("--as-of") {
        Some(raw) => Some(parse_forest_time(raw)?),
        None => None,
    };
    let card_alias = args.flags.contains_key("--card");
    let view = parse_view_flag(args.flags.get("--view").map(String::as_str), card_alias)
        .map_err(Failure::from)?;
    let base = store_root(args);
    let (claim, claim_path) = load_claim(raw_id, &base)?;
    let verb_world = resolve_claim_world(args, &base, &claim.world)?;
    let assessment = compute_assessment(&claim, claim_path.as_deref(), as_of)?;
    let aoa = load_aoa_source(claim_path.as_deref())?;
    let bytes = claim_show_json(
        &claim,
        &assessment,
        &verb_world,
        as_of,
        view,
        aoa.as_ref().map(|s| s as &dyn AoaSource),
    )
    .map_err(Failure::from)?;
    parse_p8_value(&bytes)
}

pub fn absence(args: &Invocation) -> Result<Value, Failure> {
    let raw_subject = args
        .positionals
        .first()
        .ok_or_else(|| Failure::usage("missing <subject>; see fforest claim absence --help"))?;
    let raw_agent = args.required("--agent")?;
    let agent = AgentId::new(raw_agent).map_err(|e| Failure::usage(e.to_string()))?;
    let base = store_root(args);
    let (claim, claim_path) = load_claim(raw_subject, &base)?;
    let verb_world = resolve_claim_world(args, &base, &claim.world)?;
    let assessment = compute_assessment(&claim, claim_path.as_deref(), None)?;

    let survey_path = std::env::var("FFOREST_SURVEY")
        .ok()
        .filter(|s| !s.is_empty())
        .map(PathBuf::from)
        .or_else(|| {
            claim_path
                .as_deref()
                .map(|p| PathBuf::from(format!("{}.survey.json", p.display())))
                .filter(|p| p.is_file())
        });
    let survey = match survey_path {
        Some(p) => {
            let bytes = fs::read(&p).map_err(|e| Failure::io(format!("{}: {e}", p.display())))?;
            let val = canonical::decode(&bytes)
                .map_err(|e| Failure::refused(218, 8, e.to_string()))?;
            Some(
                SurveyLikelihood::from_value(&val)
                    .map_err(|e| Failure::refused(218, 8, e.to_string()))?,
            )
        }
        None => None,
    };

    let obs_path = std::env::var("FFOREST_OBS_MODEL")
        .ok()
        .filter(|s| !s.is_empty())
        .map(PathBuf::from)
        .or_else(|| {
            claim_path
                .as_deref()
                .map(|p| PathBuf::from(format!("{}.obs.json", p.display())))
                .filter(|p| p.is_file())
        });
    let obs_model = match obs_path {
        Some(p) => {
            let bytes = fs::read(&p).map_err(|e| Failure::io(format!("{}: {e}", p.display())))?;
            let val = canonical::decode(&bytes)
                .map_err(|e| Failure::refused(218, 8, e.to_string()))?;
            Some(
                ObservationModel::from_value(&val)
                    .map_err(|e| Failure::refused(218, 8, e.to_string()))?,
            )
        }
        None => None,
    };

    let bytes = claim_absence_json(
        &claim,
        &assessment,
        &verb_world,
        &agent,
        survey.as_ref(),
        obs_model.as_ref(),
    )
    .map_err(Failure::from)?;
    parse_p8_value(&bytes)
}

pub fn refclass_list(args: &Invocation) -> Result<Value, Failure> {
    let base = store_root(args);
    let _ = validate_selector_against_store(args, &base)?;
    let reg = load_refclass_registry(&base)?;
    let bytes = claim_refclass_list_json(&reg).map_err(Failure::from)?;
    let value = parse_p8_value(&bytes)?;
    paginate_array_field(value, "refclasses", args)
}

pub fn refclass_show(args: &Invocation) -> Result<Value, Failure> {
    let raw_id = args
        .positionals
        .first()
        .ok_or_else(|| Failure::usage("missing <id>; see fforest claim refclass show --help"))?;
    let id = RefClassId::new(raw_id).map_err(|e| Failure::usage(e.to_string()))?;
    let base = store_root(args);
    let _ = validate_selector_against_store(args, &base)?;
    let reg = load_refclass_registry(&base)?;
    let bytes = claim_refclass_show_json(&reg, &id).map_err(Failure::from)?;
    parse_p8_value(&bytes)
}

pub fn support_show(args: &Invocation) -> Result<Value, Failure> {
    let raw_claim = args
        .positionals
        .first()
        .ok_or_else(|| Failure::usage("missing <claim>; see fforest claim support show --help"))?;
    let base = store_root(args);
    let (claim, _) = load_claim(raw_claim, &base)?;
    let verb_world = resolve_claim_world(args, &base, &claim.world)?;
    let bytes = claim_support_show_json(&claim, &verb_world).map_err(Failure::from)?;
    parse_p8_value(&bytes)
}

pub fn support_check(args: &Invocation) -> Result<Value, Failure> {
    let raw_a = args
        .positionals
        .first()
        .ok_or_else(|| Failure::usage("missing <a>; see fforest claim support check --help"))?;
    let raw_b = args
        .positionals
        .get(1)
        .ok_or_else(|| Failure::usage("missing <b>; see fforest claim support check --help"))?;
    let op = match args.required("--op")? {
        "sum" => SupportOp::Sum,
        "mean" => SupportOp::Mean,
        "join" => SupportOp::Join,
        other => {
            return Err(Failure::usage(format!(
                "invalid --op {other}; expected sum, mean, or join"
            )));
        }
    };
    let to = match args.flags.get("--to") {
        Some(raw_to) => {
            let bytes = if Path::new(raw_to).is_file() {
                fs::read(raw_to).map_err(|e| Failure::io(format!("{raw_to}: {e}")))?
            } else {
                raw_to.as_bytes().to_vec()
            };
            let val = canonical::decode(&bytes)
                .map_err(|e| Failure::usage(format!("invalid --to support JSON: {e}")))?;
            Some(
                Support::from_value(&val)
                    .map_err(|e| Failure::usage(format!("invalid --to support: {e}")))?,
            )
        }
        None => None,
    };
    let base = store_root(args);
    let (claim_a, _) = load_claim(raw_a, &base)?;
    let (claim_b, _) = load_claim(raw_b, &base)?;
    let verb_world = resolve_claim_world(args, &base, &claim_a.world)?;
    let atoms = EmptyAtoms;
    let bytes = claim_support_check_json(
        &claim_a,
        &claim_b,
        &verb_world,
        op,
        to.as_ref(),
        &atoms,
        None,
    )
    .map_err(Failure::from)?;
    parse_p8_value(&bytes)
}

//! Read-only adapters and M0 verb handlers. Every public leaf is registered in verbs.toml.
pub mod claim;
pub mod data;
pub mod forecast;
pub mod forest;
pub mod ledger;
pub mod substrate;
pub mod units;

use crate::{Failure, Invocation};
use fforest_claim::claim::codec::{DecodedClaim, decode, decode_verified};
use fforest_claim::claim::{Claim, CodeClassTable};
use fforest_core::canonical::{self, Value};
use fforest_core::ids::{ClaimId, Digest32, TenantId, WorldId, WorldKind};
use fforest_core::refusal::{REF_114, Refusal};
use fforest_ledger::cas::CasStore;
use fforest_ledger::ledger::store::CellJournal;
use fforest_ledger::verbs::{ALL_CELLS, DEFAULT_MAX_BYTES};
use std::fs;
use std::path::{Path, PathBuf};

pub(crate) enum WorldSelector {
    Sim(WorldId),
    Replay(Digest32),
    Shadow(TenantId),
    Real(TenantId),
}

impl WorldSelector {
    pub(crate) fn parse(text: &str) -> Result<Self, Failure> {
        let (kind, identity) = text
            .split_once(':')
            .ok_or_else(|| Failure::usage("--world requires kind:identity"))?;
        match kind {
            "sim" => {
                let identity = identity.strip_prefix("W-").ok_or_else(|| {
                    Failure::usage("sim requires W- followed by a full lowercase digest")
                })?;
                Ok(Self::Sim(WorldId(parse_digest(identity)?)))
            }
            "replay" => Ok(Self::Replay(parse_digest(identity)?)),
            "shadow" | "real" => {
                let tenant = TenantId::new(identity).map_err(|e| Failure::usage(e.to_string()))?;
                Ok(if kind == "shadow" {
                    Self::Shadow(tenant)
                } else {
                    Self::Real(tenant)
                })
            }
            _ => Err(Failure::usage("unknown world kind")),
        }
    }

    pub(crate) fn matches(&self, world: &WorldKind) -> bool {
        match (self, world) {
            (Self::Sim(want), WorldKind::Sim { world, .. }) => want == world,
            (Self::Replay(want), WorldKind::Replay { as_of }) => *want == as_of.anchor().digest(),
            (Self::Shadow(want), WorldKind::Shadow { tenant })
            | (Self::Real(want), WorldKind::Real { tenant }) => want == tenant,
            _ => false,
        }
    }
}

pub(crate) fn parse_digest(value: &str) -> Result<Digest32, Failure> {
    Digest32::from_hex_full(value).map_err(|e| Failure::usage(e.to_string()))
}

pub(crate) fn store_root(args: &Invocation) -> PathBuf {
    if let Some(p) = args.flags.get("--store") {
        return PathBuf::from(p);
    }
    if let Some(p) = crate::env_var("FFOREST_STORE")
        && !p.is_empty()
    {
        return PathBuf::from(p);
    }
    PathBuf::from(".")
}

pub(crate) fn repo_root() -> PathBuf {
    if let Some(p) = crate::env_var("FFOREST_ROOT")
        && !p.is_empty()
    {
        return PathBuf::from(p);
    }
    if let Ok(cwd) = std::env::current_dir() {
        for ancestor in cwd.ancestors() {
            if ancestor.join("franken-stack.lock").is_file() {
                return ancestor.to_path_buf();
            }
        }
    }
    PathBuf::from(".")
}

pub(crate) fn validate_selector_against_store(
    args: &Invocation,
    base: &Path,
) -> Result<(WorldSelector, Option<WorldKind>), Failure> {
    let selector = WorldSelector::parse(
        args.world
            .as_deref()
            .ok_or_else(|| Failure::usage("a world selection is required"))?,
    )?;
    let mut found: Option<WorldKind> = None;
    for cell in ALL_CELLS {
        if let Some(stored) = CellJournal::stored_world(base, cell)? {
            if found.as_ref().is_some_and(|other| other != &stored) {
                return Err(Failure::refused(
                    218,
                    8,
                    "committed cells disagree on the complete world identity",
                ));
            }
            found = Some(stored);
        }
    }
    if let Some(ref world) = found
        && !selector.matches(world)
    {
        return Err(Failure::refused(
            308,
            7,
            "selected world does not match the committed store",
        ));
    }
    Ok((selector, found))
}

/// Resolve the verb's [`WorldKind`] for claim/unit reads.
///
/// If committed ledger cells exist at `base`, their stored world must match
/// the selector (308 on mismatch, 218 on cell disagreement). Otherwise, for
/// standalone claim files, `shadow:<tenant>` and `real:<tenant>` build the
/// exact `WorldKind`, while `sim:W-<digest>` and `replay:<digest>` match
/// against `reference_world` (or refuse `FFOREST-REF-114` on mismatch).
pub(crate) fn resolve_claim_world(
    args: &Invocation,
    base: &Path,
    reference_world: &WorldKind,
) -> Result<WorldKind, Failure> {
    let (selector, stored) = validate_selector_against_store(args, base)?;
    if let Some(world) = stored {
        return Ok(world);
    }
    match selector {
        WorldSelector::Shadow(tenant) => Ok(WorldKind::Shadow { tenant }),
        WorldSelector::Real(tenant) => Ok(WorldKind::Real { tenant }),
        WorldSelector::Sim(want) => match reference_world {
            WorldKind::Sim { world, .. } if *world == want => Ok(reference_world.clone()),
            WorldKind::Sim { .. } => {
                Err(Failure::from(Refusal::at(REF_114, "world.instance").expect("registered 114")))
            }
            _ => Err(Failure::from(
                Refusal::at(REF_114, "world.kind").expect("registered 114"),
            )),
        },
        WorldSelector::Replay(want) => match reference_world {
            WorldKind::Replay { as_of } if as_of.anchor().digest() == want => {
                Ok(reference_world.clone())
            }
            WorldKind::Replay { .. } => {
                Err(Failure::from(Refusal::at(REF_114, "world.instance").expect("registered 114")))
            }
            _ => Err(Failure::from(
                Refusal::at(REF_114, "world.kind").expect("registered 114"),
            )),
        },
    }
}

/// Load a decoded FMT-CLAIM-2 [`Claim`] from either an explicit file path or a
/// 64-hex `ClaimId` (with optional `CLM-` prefix) located in `<store>/claims/`
/// or the store CAS. Never fabricates missing claims: absent objects refuse
/// `217`, corrupt bytes refuse `218`, malformed identifiers refuse `110`.
pub(crate) fn load_claim(raw: &str, base: &Path) -> Result<(Claim, Option<PathBuf>), Failure> {
    let as_path = Path::new(raw);
    let looks_like_path = raw.contains('/')
        || raw.contains('\\')
        || raw.ends_with(".claim")
        || raw.ends_with(".bin")
        || as_path.is_file();

    if looks_like_path {
        if !as_path.exists() {
            return Err(Failure::refused(
                217,
                6,
                format!("claim artifact not found: {raw}"),
            ));
        }
        let bytes = fs::read(as_path).map_err(|e| Failure::io(format!("{raw}: {e}")))?;
        let claim = decode_v2_only(&bytes, None)?;
        return Ok((claim, Some(as_path.to_path_buf())));
    }

    let hex = raw.strip_prefix("CLM-").unwrap_or(raw);
    let digest = parse_digest(hex)?;
    let claim_id = ClaimId(digest);

    for ext in ["claim", "bin"] {
        let candidate = base.join("claims").join(format!("{hex}.{ext}"));
        if candidate.is_file() {
            let bytes = fs::read(&candidate)
                .map_err(|e| Failure::io(format!("{}: {e}", candidate.display())))?;
            let claim = decode_v2_only(&bytes, Some(claim_id))?;
            return Ok((claim, Some(candidate)));
        }
    }

    if base.join("cas").is_dir() {
        let cas = CasStore::open(base)?;
        if cas.contains(digest)? {
            let bytes = cas.get(digest, DEFAULT_MAX_BYTES)?;
            let claim = decode_v2_only(&bytes, Some(claim_id))?;
            return Ok((claim, None));
        }
    }

    Err(Failure::refused(
        217,
        6,
        format!("claim {hex} not found in store {}", base.display()),
    ))
}

fn decode_v2_only(bytes: &[u8], expected: Option<ClaimId>) -> Result<Claim, Failure> {
    let decoded = match expected {
        Some(id) => decode_verified(id, bytes, &CodeClassTable::default()).map_err(Failure::from)?,
        None => decode(bytes).map_err(Failure::from)?,
    };
    match decoded {
        DecodedClaim::V2(claim) => Ok(claim),
        DecodedClaim::V1(_) => Err(Failure::refused(
            218,
            8,
            "legacy FMT-CLAIM-1 bytes cannot be inspected as FMT-CLAIM-2",
        )),
    }
}

pub(crate) fn parse_p8_value(bytes: &[u8]) -> Result<Value, Failure> {
    canonical::decode(bytes).map_err(|e| Failure::refused(218, 8, e.to_string()))
}

/// Apply optional `--cursor` / `--limit` pagination to a canonical array field
/// inside an object payload. When neither flag is passed, returns `value`
/// byte-identically unchanged so non-paginated outputs preserve exact K0 parity.
pub(crate) fn paginate_array_field(
    value: Value,
    field: &str,
    args: &Invocation,
) -> Result<Value, Failure> {
    let cursor = match args.flags.get("--cursor") {
        Some(raw) => Some(
            raw.parse::<usize>()
                .map_err(|_| Failure::usage("--cursor requires a non-negative integer"))?,
        ),
        None => None,
    };
    let limit = match args.flags.get("--limit") {
        Some(raw) => Some(
            raw.parse::<usize>()
                .ok()
                .filter(|n| *n >= 1)
                .ok_or_else(|| Failure::usage("--limit requires a positive integer"))?,
        ),
        None => None,
    };
    if cursor.is_none() && limit.is_none() {
        return Ok(value);
    }
    let start = cursor.unwrap_or(0);
    if let Value::Array(items) = value {
        let total = items.len();
        let end = match limit {
            Some(n) => start.saturating_add(n).min(total),
            None => total,
        };
        let sliced = if start >= total {
            Vec::new()
        } else {
            items[start..end].to_vec()
        };
        let next_cursor = if end < total { Some(end) } else { None };
        let mut entries = vec![
            (field.to_owned(), Value::Array(sliced)),
            (
                "next_cursor".to_owned(),
                match next_cursor {
                    Some(c) => Value::Int(c as i128),
                    None => Value::Null,
                },
            ),
            ("total".to_owned(), Value::Int(total as i128)),
        ];
        entries.sort_by(|a, b| a.0.cmp(&b.0));
        return Ok(Value::Object(entries));
    }
    let Value::Object(mut entries) = value else {
        return Err(Failure::refused(
            218,
            8,
            "paginated response must be a JSON object or array",
        ));
    };
    let mut total = 0usize;
    let mut next_cursor: Option<usize> = None;
    for (k, v) in &mut entries {
        if k == field
            && let Value::Array(items) = v
        {
            total = items.len();
            let end = match limit {
                Some(n) => start.saturating_add(n).min(total),
                None => total,
            };
            let sliced = if start >= total {
                Vec::new()
            } else {
                items[start..end].to_vec()
            };
            if end < total {
                next_cursor = Some(end);
            }
            *items = sliced;
        }
    }
    entries.push((
        "next_cursor".to_owned(),
        match next_cursor {
            Some(c) => Value::Int(c as i128),
            None => Value::Null,
        },
    ));
    entries.push(("total".to_owned(), Value::Int(total as i128)));
    entries.sort_by(|a, b| a.0.cmp(&b.0));
    Ok(Value::Object(entries))
}

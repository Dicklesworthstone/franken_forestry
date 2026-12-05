//! Registry-generated adapters for BD-070's M0 `ledger` verbs.
//! Read verbs inspect retained ledger/CAS bytes without acquiring a writer or repairing storage.
//! `anchor` enforces `ledger:operator` (330); `act commit` enforces `--cell` (110) and BD-063's
//! `humanact::verify` (247; Real 325).

use crate::{Failure, Invocation};
use fforest_core::canonical::{self, Canonical, Value};
use fforest_core::ids::{
    AnchorRef, CELL_EVID, CampaignId, CertRef, Digest32, LedgerCell, TenantId, WorldId, WorldKind,
};
use fforest_core::refusal::{REF_218, Refusal};
use fforest_core::time::ForestTime;
use fforest_gym::arena::layout::SealerLayout;
use fforest_gym::arena::protocol::SealerClient;
use fforest_gym::wire::CampaignId as WireCampaignId;
use fforest_ledger::humanact::HumanKeys;
use fforest_ledger::ledger::store::{CellJournal, StorageModel, StoreOptions};
use fforest_ledger::replay::{
    DirSealedStatus, KernelCatalog, KernelRegistry, MemoryReaderIndex, MemoryRetentionIndex,
    SealedStatus, default_m0_kernel_registry, load_retention_and_readers, replay_in_store,
};
use fforest_ledger::verbs::{
    ALL_CELLS, ActCommitRequest, AnchorRequest, DEFAULT_MAX_BYTES, MAX_RENDER_BYTES,
    OsGroupChecker, act_commit_json, act_digest_json, anchor_json, cas_get_json, cas_verify_json,
    cert_show_json, head_json, parse_act_commit_cell, parse_cell, verify_json,
};
use fforest_ledger::witness::WitnessKeys;
use std::fs;
use std::path::{Path, PathBuf};

enum Selector {
    Sim(WorldId),
    Replay(Digest32),
    Shadow(TenantId),
    Real(TenantId),
}

impl Selector {
    fn parse(text: &str) -> Result<Self, Failure> {
        let (kind, identity) = text
            .split_once(':')
            .ok_or_else(|| Failure::usage("--world requires kind:identity"))?;
        match kind {
            "sim" => {
                let identity = identity.strip_prefix("W-").ok_or_else(|| {
                    Failure::usage("sim requires W- followed by a full lowercase digest")
                })?;
                Ok(Self::Sim(WorldId(digest(identity)?)))
            }
            "replay" => Ok(Self::Replay(digest(identity)?)),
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

    fn matches(&self, world: &WorldKind) -> bool {
        match (self, world) {
            (Self::Sim(want), WorldKind::Sim { world, .. }) => want == world,
            (Self::Replay(want), WorldKind::Replay { as_of }) => *want == as_of.anchor().digest(),
            (Self::Shadow(want), WorldKind::Shadow { tenant })
            | (Self::Real(want), WorldKind::Real { tenant }) => want == tenant,
            _ => false,
        }
    }
}

fn digest(value: &str) -> Result<Digest32, Failure> {
    Digest32::from_hex_full(value).map_err(|e| Failure::usage(e.to_string()))
}

fn store_dir(args: &Invocation, required_flag: bool) -> Result<PathBuf, Failure> {
    if required_flag {
        return Ok(PathBuf::from(args.required("--store")?));
    }
    if let Some(p) = args.flags.get("--store") {
        return Ok(PathBuf::from(p));
    }
    if let Ok(p) = std::env::var("FFOREST_STORE")
        && !p.is_empty()
    {
        return Ok(PathBuf::from(p));
    }
    Ok(PathBuf::from("."))
}

fn world(args: &Invocation, base: &Path) -> Result<WorldKind, Failure> {
    let selector = Selector::parse(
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
    match found {
        Some(world) => {
            if !selector.matches(&world) {
                return Err(Failure::refused(
                    308,
                    7,
                    "selected world does not match the committed store",
                ));
            }
            Ok(world)
        }
        None => match selector {
            Selector::Shadow(tenant) => Ok(WorldKind::Shadow { tenant }),
            Selector::Real(tenant) => Ok(WorldKind::Real { tenant }),
            Selector::Sim(_) | Selector::Replay(_) => Err(Failure::refused(
                217,
                6,
                "no committed world header supplies the requested Sim truth or Replay anchor",
            )),
        },
    }
}

fn cells(args: &Invocation) -> Result<Vec<LedgerCell>, Failure> {
    let Some(value) = args.flags.get("--cell") else {
        return Ok(ALL_CELLS.to_vec());
    };
    Ok(vec![parse_cell(value)?])
}

fn budget(args: &Invocation) -> Result<u64, Failure> {
    args.flags
        .get("--max-bytes")
        .map_or(Ok(DEFAULT_MAX_BYTES), |value| {
            value
                .parse::<u64>()
                .map_err(|_| Failure::usage("--max-bytes requires an unsigned integer"))
        })
}

fn write_options_from_env() -> Result<StoreOptions, Failure> {
    if let Ok(hex) = std::env::var("FFOREST_STORAGE_EVIDENCE")
        && !hex.is_empty()
    {
        let evidence = digest(&hex)?;
        return Ok(StoreOptions {
            storage_model: StorageModel::RecordedExt4LinuxX86_64 { evidence },
            ..StoreOptions::default()
        });
    }
    Ok(StoreOptions::default())
}

fn requested_window(args: &Invocation) -> Result<Option<(u64, usize)>, Failure> {
    let Some(length) = args.flags.get("--length") else {
        if args.flags.contains_key("--offset") {
            return Err(Failure::usage("--offset requires --length"));
        }
        return Ok(None);
    };
    let length = length
        .parse::<u64>()
        .map_err(|_| Failure::usage("--length requires an unsigned integer"))?;
    if length > MAX_RENDER_BYTES {
        return Err(Failure {
            code: None,
            exit: 4,
            locator: None,
            detail: format!(
                "requested byte window exceeds the {MAX_RENDER_BYTES}-byte render limit"
            ),
            role_required: None,
        });
    }
    let offset = args.flags.get("--offset").map_or(Ok(0), |value| {
        value
            .parse::<u64>()
            .map_err(|_| Failure::usage("--offset requires an unsigned integer"))
    })?;
    Ok(Some((offset, length as usize)))
}

fn parse_seed_hex(hex: &str) -> Result<[u8; 32], Failure> {
    let d = digest(hex)?;
    Ok(d.0)
}

pub fn head(args: &Invocation) -> Result<Value, Failure> {
    let base = store_dir(args, true)?;
    let world = world(args, &base)?;
    let cells = cells(args)?;
    head_json(&base, &world, &cells).map_err(Failure::from)
}

pub fn verify(args: &Invocation) -> Result<Value, Failure> {
    let base = store_dir(args, true)?;
    let world = world(args, &base)?;
    let cells = cells(args)?;
    verify_json(&base, &world, &cells, budget(args)?).map_err(Failure::from)
}

pub fn cas_verify(args: &Invocation) -> Result<Value, Failure> {
    let base = store_dir(args, true)?;
    let world = world(args, &base)?;
    let root = digest(
        args.positionals
            .first()
            .ok_or_else(|| Failure::usage("a full CAS digest is required"))?,
    )?;
    cas_verify_json(&base, &world, root, budget(args)?).map_err(Failure::from)
}

pub fn cas_get(args: &Invocation) -> Result<Value, Failure> {
    let base = store_dir(args, true)?;
    let window = requested_window(args)?;
    let limit = budget(args)?;
    let world = world(args, &base)?;
    let root = digest(
        args.positionals
            .first()
            .ok_or_else(|| Failure::usage("a full CAS digest is required"))?,
    )?;
    cas_get_json(&base, &world, root, limit, window).map_err(Failure::from)
}

pub fn cert_show(args: &Invocation) -> Result<Value, Failure> {
    let base = store_dir(args, false)?;
    let world = world(args, &base)?;
    let root = digest(
        args.positionals
            .first()
            .ok_or_else(|| Failure::usage("a full certificate CAS digest is required"))?,
    )?;
    cert_show_json(&base, &world, root, DEFAULT_MAX_BYTES).map_err(Failure::from)
}

pub fn anchor(args: &Invocation) -> Result<Value, Failure> {
    // Defense in depth: owner guard enforces 330 alongside generated dispatcher.
    fforest_ledger::verbs::check_operator_role(&OsGroupChecker)?;
    let base = store_dir(args, false)?;
    let world = world(args, &base)?;
    let cell = match args.flags.get("--cell") {
        Some(c) => parse_cell(c)?,
        None => CELL_EVID,
    };
    let batch_label = args.flags.get("--batch").map(String::as_str);
    let remote = std::env::var("FFOREST_WITNESS_REMOTE")
        .map_err(|_| Failure::usage("FFOREST_WITNESS_REMOTE must be set for ledger anchor"))?;
    let commit_id = std::env::var("FFOREST_WITNESS_COMMIT")
        .map_err(|_| Failure::usage("FFOREST_WITNESS_COMMIT must be set for ledger anchor"))?;
    let refname = std::env::var("FFOREST_WITNESS_REF")
        .map_err(|_| Failure::usage("FFOREST_WITNESS_REF must be set for ledger anchor"))?;
    let received_us: i64 = std::env::var("FFOREST_WITNESS_RECEIVED")
        .map_err(|_| Failure::usage("FFOREST_WITNESS_RECEIVED must be set for ledger anchor"))?
        .parse()
        .map_err(|_| {
            Failure::usage("FFOREST_WITNESS_RECEIVED must be an integer microsecond timestamp")
        })?;
    let seed_hex = std::env::var("FFOREST_WITNESS_SEED")
        .map_err(|_| Failure::usage("FFOREST_WITNESS_SEED must be set for ledger anchor"))?;
    let signer_seed = parse_seed_hex(&seed_hex)?;
    let keys_path = std::env::var("FFOREST_WITNESS_KEYS")
        .map_err(|_| Failure::usage("FFOREST_WITNESS_KEYS must be set for ledger anchor"))?;
    let keys_text =
        fs::read_to_string(&keys_path).map_err(|e| Failure::io(format!("{keys_path}: {e}")))?;
    let keys = WitnessKeys::load(&keys_text)
        .map_err(|e| Failure::from(fforest_ledger::verbs::VerbError::from(e)))?;
    let options = write_options_from_env()?;

    anchor_json(
        &base,
        &world,
        &AnchorRequest {
            cell,
            batch_label,
            remote: &remote,
            commit_id: &commit_id,
            refname: &refname,
            received: ForestTime::from_micros(received_us),
            signer_seed,
            keys: &keys,
            expected_head: None,
            options,
        },
        &OsGroupChecker,
    )
    .map_err(Failure::from)
}

pub fn act_digest(args: &Invocation) -> Result<Value, Failure> {
    let body_path = args.required("--body")?;
    let body_bytes = fs::read(body_path).map_err(|e| Failure::io(format!("{body_path}: {e}")))?;
    act_digest_json(&body_bytes).map_err(Failure::from)
}

pub fn act_commit(args: &Invocation) -> Result<Value, Failure> {
    // Check required --cell FIRST so missing or CELL-GYM always emits 110 with where_ = "arg.--cell".
    let cell_flag = args.flags.get("--cell").map(String::as_str);
    let _ = parse_act_commit_cell(cell_flag)?;
    let body_path = args.required("--body")?;
    let sig_hex = args.required("--sig")?;
    let body_bytes = fs::read(body_path).map_err(|e| Failure::io(format!("{body_path}: {e}")))?;
    let base = store_dir(args, false)?;
    let world = world(args, &base)?;

    let keys_path = match std::env::var("FFOREST_HUMAN_KEYS") {
        Ok(p) if !p.is_empty() => PathBuf::from(p),
        _ => {
            let store_keys = base.join("registries/human_keys.toml");
            if store_keys.exists() {
                store_keys
            } else {
                PathBuf::from("registries/human_keys.toml")
            }
        }
    };
    let keys_text = fs::read_to_string(&keys_path)
        .map_err(|e| Failure::io(format!("{}: {e}", keys_path.display())))?;
    let keys = HumanKeys::load(&keys_text)
        .map_err(|e| Failure::from(fforest_ledger::verbs::VerbError::from(e)))?;

    let dry_run = args.flags.contains_key("--dry-run");
    let options = write_options_from_env()?;

    act_commit_json(
        &base,
        &world,
        &ActCommitRequest {
            cell: cell_flag,
            body_bytes: &body_bytes,
            sig_hex,
            keys: &keys,
            expected_head: None,
            options,
            dry_run,
        },
    )
    .map_err(Failure::from)
}

fn load_replay_kernels(base: &Path) -> Result<KernelRegistry, Failure> {
    let candidate = std::env::var("FFOREST_KERNELS_TOML")
        .ok()
        .filter(|s| !s.is_empty())
        .map(PathBuf::from)
        .or_else(|| {
            let p = base.join("registries/kernels.toml");
            p.exists().then_some(p)
        })
        .or_else(|| {
            let p = PathBuf::from("registries/kernels.toml");
            p.exists().then_some(p)
        });
    let Some(path) = candidate else {
        return Ok(default_m0_kernel_registry());
    };
    let bytes = fs::read(&path).map_err(|e| Failure::io(format!("{}: {e}", path.display())))?;
    let label = path.to_string_lossy();
    KernelRegistry::parse(&label, &bytes)
        .map_err(|e| Failure::refused_at(e.code.0, e.exit, e.locator, e.message))
}

fn load_replay_retention(
    base: &Path,
) -> Result<(MemoryRetentionIndex, MemoryReaderIndex), Failure> {
    let candidate = std::env::var("FFOREST_RETENTION_INDEX")
        .ok()
        .filter(|s| !s.is_empty())
        .map(PathBuf::from)
        .or_else(|| {
            let p = base.join("retention/index.json");
            p.exists().then_some(p)
        });
    let Some(path) = candidate else {
        return Ok((MemoryRetentionIndex::new(), MemoryReaderIndex::new()));
    };
    let bytes = fs::read(&path).map_err(|e| Failure::io(format!("{}: {e}", path.display())))?;
    load_retention_and_readers(&bytes)
        .map_err(|e| Failure::refused_at(e.code.0, e.exit, e.locator, e.message))
}

/// Live Unix-socket [`SealedStatus`] adapter (`BD-082`): sends `status(CampaignId)` over
/// BD-081's sealer socket and returns ONLY the public status result (`match` or redacted `219/8`)
/// without ever reading `CELL-GYM` or adding a fifth socket call.
#[cfg(unix)]
struct SocketSealedStatus {
    layout: SealerLayout,
}

#[cfg(unix)]
impl SealedStatus for SocketSealedStatus {
    fn status(&self, campaign: &CampaignId) -> Result<Vec<u8>, Refusal> {
        let client = SealerClient::new(self.layout.clone());
        let head = client.status(WireCampaignId(campaign.0))?;
        let val = Value::object([
            ("campaign", campaign.0.to_value()),
            ("entries", Value::Int(i128::from(head.entries))),
            ("outcome", Value::str("match")),
            ("root", head.root.0.to_value()),
        ]);
        canonical::encode(&val)
            .map_err(|_| Refusal::at(REF_218, "replay.sealed.status.encode").expect("218"))
    }
}

pub fn replay(args: &Invocation) -> Result<Value, Failure> {
    let raw_cert = args
        .positionals
        .first()
        .ok_or_else(|| Failure::usage("a full certificate digest is required"))?;
    let cert_ref = CertRef(digest(raw_cert.strip_prefix("CERT-").unwrap_or(raw_cert))?);
    let base = store_dir(args, false)?;
    let campaign = match args.flags.get("--campaign") {
        Some(raw) => Some(CampaignId(digest(raw.strip_prefix("CAMP-").unwrap_or(raw))?)),
        None => None,
    };

    let sealed_dir = std::env::var("FFOREST_SEALED_STATUS_DIR")
        .ok()
        .filter(|s| !s.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| base.join("sealed/status"));
    let dir_sealed = DirSealedStatus::new(sealed_dir);

    // Step 0: with --campaign, dispatch strictly to SealedStatus without reading CAS or cells.
    if let Some(camp) = campaign.as_ref() {
        let registry = default_m0_kernel_registry();
        let catalog = KernelCatalog::m0_default();
        let retention = MemoryRetentionIndex::new();
        let readers = MemoryReaderIndex::new();
        #[cfg(unix)]
        let sock_sealed = match std::env::var("FFOREST_SEALER_SOCK_DIR")
            .ok()
            .filter(|s| !s.is_empty())
        {
            Some(sock_dir) => {
                let service_uid = std::env::var("FFOREST_SEALER_UID")
                    .ok()
                    .and_then(|s| s.parse::<u32>().ok())
                    .ok_or_else(|| {
                        Failure::usage(
                            "FFOREST_SEALER_UID must be set to a u32 when FFOREST_SEALER_SOCK_DIR is set",
                        )
                    })?;
                let mut layout = SealerLayout::host_default(service_uid);
                layout.set_sock_dir(PathBuf::from(sock_dir));
                Some(SocketSealedStatus { layout })
            }
            None => None,
        };
        #[cfg(unix)]
        let sealed_ref: &dyn SealedStatus = match sock_sealed.as_ref() {
            Some(s) => s,
            None => &dir_sealed,
        };
        #[cfg(not(unix))]
        let sealed_ref: &dyn SealedStatus = &dir_sealed;
        let report = replay_in_store(
            &base,
            cert_ref,
            Some(camp),
            &retention,
            &readers,
            sealed_ref,
            &registry,
            &catalog,
            None,
        )?;
        return report
            .to_value()
            .map_err(|e| Failure::refused_at(e.code.0, e.exit, e.locator, e.message));
    }

    // Validate world binding if committed cells exist, capturing expected Replay AnchorRef.
    let expected_anchor: Option<AnchorRef> = match world(args, &base)? {
        WorldKind::Replay { as_of } => Some(as_of),
        _ => None,
    };
    let registry = load_replay_kernels(&base)?;
    let (retention, readers) = load_replay_retention(&base)?;
    let catalog = KernelCatalog::m0_default();
    let report = replay_in_store(
        &base,
        cert_ref,
        None,
        &retention,
        &readers,
        &dir_sealed,
        &registry,
        &catalog,
        expected_anchor.as_ref(),
    )?;
    report
        .to_value()
        .map_err(|e| Failure::refused_at(e.code.0, e.exit, e.locator, e.message))
}

pub fn bundle_verify(args: &Invocation) -> Result<Value, Failure> {
    let bundle_path = args
        .positionals
        .first()
        .ok_or_else(|| Failure::usage("a path to an FMT-BUNDLE-1 directory is required"))?;
    // Validate world syntax without touching or creating any ledger store.
    let _ = Selector::parse(
        args.world
            .as_deref()
            .ok_or_else(|| Failure::usage("a world selection is required"))?,
    )?;
    let report = fforest_ledger::bundle::verify_bundle(Path::new(bundle_path))?;
    Ok(report.to_value())
}

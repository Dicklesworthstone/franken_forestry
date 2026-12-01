//! Inspect retained ledger and CAS bytes without acquiring a writer or repairing storage.
use crate::{Failure, Invocation};
use fforest_core::canonical::{Canonical, Value};
use fforest_core::ids::{
    Anchor, CELL_CLAIM, CELL_EFFECT, CELL_EVID, CELL_FCST, CELL_GYM, CELL_OBL, CELL_PLAN,
    CELL_QUAR, Digest32, LedgerCell, TenantId, WorldId, WorldKind,
};
use fforest_ledger::cas::CasStore;
use fforest_ledger::ledger::{
    CommittedHead,
    store::{CellJournal, StoreOptions},
};
use std::path::Path;

const CELLS: [LedgerCell; 8] = [
    CELL_EVID,
    CELL_CLAIM,
    CELL_FCST,
    CELL_PLAN,
    CELL_EFFECT,
    CELL_QUAR,
    CELL_GYM,
    CELL_OBL,
];
const DEFAULT_BYTES: u64 = 64 * 1024 * 1024;
const MAX_RENDER_BYTES: u64 = 64 * 1024 * 1024;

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

fn world(args: &Invocation, base: &Path) -> Result<WorldKind, Failure> {
    let selector = Selector::parse(
        args.world
            .as_deref()
            .ok_or_else(|| Failure::usage("a world selection is required"))?,
    )?;
    let mut found: Option<WorldKind> = None;
    for cell in CELLS {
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
        return Ok(CELLS.to_vec());
    };
    let cell = match value.as_str() {
        "CELL-EVID" => CELL_EVID,
        "CELL-CLAIM" => CELL_CLAIM,
        "CELL-FCST" => CELL_FCST,
        "CELL-PLAN" => CELL_PLAN,
        "CELL-EFFECT" => CELL_EFFECT,
        "CELL-QUAR" => CELL_QUAR,
        "CELL-GYM" => CELL_GYM,
        "CELL-OBL" => CELL_OBL,
        _ => {
            let number = value
                .parse::<u16>()
                .ok()
                .filter(|n| (1..=8).contains(n))
                .ok_or_else(|| Failure::usage("--cell requires 1..8 or a canonical CELL-* name"))?;
            LedgerCell::new(number).map_err(|e| Failure::usage(e.to_string()))?
        }
    };
    Ok(vec![cell])
}

fn budget(args: &Invocation) -> Result<u64, Failure> {
    args.flags
        .get("--max-bytes")
        .map_or(Ok(DEFAULT_BYTES), |value| {
            value
                .parse::<u64>()
                .map_err(|_| Failure::usage("--max-bytes requires an unsigned integer"))
        })
}

fn head_value(cell: LedgerCell, head: Option<CommittedHead>) -> Value {
    Value::object([
        ("cell", cell.to_value()),
        (
            "head",
            head.map_or(Value::Null, |head| {
                Value::object([
                    ("epoch", head.epoch().to_value()),
                    ("seq", head.seq().to_value()),
                    ("digest", head.digest().to_value()),
                ])
            }),
        ),
    ])
}

pub fn head(args: &Invocation) -> Result<Value, Failure> {
    let base = Path::new(args.required("--store")?);
    let world = world(args, base)?;
    let mut rows = Vec::new();
    let mut heads = Vec::new();
    for cell in cells(args)? {
        let journal = CellJournal::open(base, cell, world.clone(), StoreOptions::default())?;
        let head = journal.head()?;
        if let Some(head) = head {
            rows.push((cell, head.seq(), head.digest()));
        }
        heads.push(head_value(cell, head));
    }
    let anchor = Anchor::new(rows).map_err(|e| Failure::refused(218, 8, e.to_string()))?;
    Ok(Value::object([
        ("world", world.to_value()),
        ("anchor", anchor.to_value()),
        ("anchor_digest", anchor.digest().to_value()),
        ("heads", Value::Array(heads)),
    ]))
}

pub fn verify(args: &Invocation) -> Result<Value, Failure> {
    let base = Path::new(args.required("--store")?);
    let world = world(args, base)?;
    let limit = budget(args)?;
    let mut reports = Vec::new();
    let mut any = false;
    for cell in cells(args)? {
        let options = StoreOptions {
            max_cas_payload_len: limit,
            ..StoreOptions::default()
        };
        let journal = CellJournal::open(base, cell, world.clone(), options)?;
        let report = journal.verify()?;
        any |= report.head.is_some();
        reports.push(Value::object([
            ("cell", cell.to_value()),
            (
                "head",
                head_value(cell, report.head)
                    .get("head")
                    .cloned()
                    .unwrap_or(Value::Null),
            ),
            ("record_count", report.record_count.to_value()),
            (
                "dependency_record_count",
                report.dependency_record_count.to_value(),
            ),
            ("cas_root_count", report.cas_root_count.to_value()),
            ("cas_object_count", report.cas_object_count.to_value()),
            ("payload_bytes", report.payload_bytes.to_value()),
        ]));
    }
    Ok(Value::object([
        ("world", world.to_value()),
        (
            "verdict",
            Value::str(if any { "verified" } else { "empty" }),
        ),
        ("cells", Value::Array(reports)),
    ]))
}

fn requested_root(store: &CasStore, args: &Invocation) -> Result<Digest32, Failure> {
    let root = digest(
        args.positionals
            .first()
            .ok_or_else(|| Failure::usage("a full CAS digest is required"))?,
    )?;
    // An absent requested object is a stale reference. Missing descendants of an
    // existing root are retained-data damage and keep the backend's 218/8.
    if !store.contains(root)? {
        return Err(Failure::refused(
            217,
            6,
            format!("requested CAS root {root} is absent"),
        ));
    }
    Ok(root)
}

pub fn cas_verify(args: &Invocation) -> Result<Value, Failure> {
    let base = Path::new(args.required("--store")?);
    let world = world(args, base)?;
    let store = CasStore::open(base)?;
    let root = requested_root(&store, args)?;
    let tree = store.verify_tree(root, budget(args)?)?;
    Ok(Value::object([
        ("world", world.to_value()),
        ("verdict", Value::str("verified")),
        ("root", tree.object.root.to_value()),
        ("len", tree.object.len.to_value()),
        ("chunks", tree.object.chunks.to_value()),
        ("object_count", Value::Int(tree.objects.len() as i128)),
    ]))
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
            detail: format!(
                "requested byte window exceeds the {MAX_RENDER_BYTES}-byte render limit"
            ),
        });
    }
    let offset = args.flags.get("--offset").map_or(Ok(0), |value| {
        value
            .parse::<u64>()
            .map_err(|_| Failure::usage("--offset requires an unsigned integer"))
    })?;
    Ok(Some((offset, length as usize)))
}

pub fn cas_get(args: &Invocation) -> Result<Value, Failure> {
    let base = Path::new(args.required("--store")?);
    let window = requested_window(args)?;
    let limit = budget(args)?;
    let world = world(args, base)?;
    let store = CasStore::open(base)?;
    let root = requested_root(&store, args)?;
    let (offset, length) = window.unwrap_or((0, MAX_RENDER_BYTES as usize));
    let verify_limit = if window.is_some() {
        limit
    } else {
        limit.min(MAX_RENDER_BYTES)
    };
    let (object, bytes) = store.get_range(root, verify_limit, offset, length)?;
    if offset > object.len {
        return Err(Failure::usage(
            "--offset exceeds the verified object length",
        ));
    }

    let mut fields = vec![
        ("world", world.to_value()),
        ("verdict", Value::str("verified")),
        ("root", root.to_value()),
        ("len", object.len.to_value()),
        ("encoding", Value::str("hex")),
        ("payload", fforest_core::canonical::hex_bytes(&bytes)),
    ];
    if window.is_some() {
        fields.push(("offset", offset.to_value()));
        fields.push(("returned_len", Value::Int(bytes.len() as i128)));
        fields.push(("chunk_count", Value::Int(object.chunks.len() as i128)));
    } else {
        fields.push(("chunks", object.chunks.to_value()));
    }
    Ok(Value::object(fields))
}

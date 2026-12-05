//! Registry-generated M0 read-only adapters for `fforest substrate *` (ff-d9ea).
//!
//! Pure std + `fforest-core::registry` readers over committed registries and
//! contract files (`franken-stack.lock`, `registries/allowlist.toml`,
//! `registries/lifts.toml`, `crates/*/CONTRACT.md`, `docs/delivery/drift/`).
//! Zero dependency on `xtask`, zero network access, zero writes.
//!
//! `substrate drift record` (`kind = "prepare"`, xtask-only) and
//! `substrate lift verify` (git origin replay) intentionally remain locked.

use crate::handlers::{parse_p8_value, repo_root, store_root, validate_selector_against_store};
use crate::{Failure, Invocation};
use fforest_core::assurance::{CardPin, GitObjectId};
use fforest_core::canonical::{self, Value, obj};
use fforest_core::card_conventions::load_card_conventions;
use fforest_core::registry::{self, Table, Value as TomlValue};
use fforest_growth::cards::{
    ACTIVE_FF_SIM_REV, CardCorpus, asks as card_asks, read_pinned, verbs as card_verbs,
};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

const REQUIRED_CONTRACT_HEADINGS: [&str; 9] = [
    "Purpose, layer, closure and unlock",
    "Ownership and exclusions",
    "Public types and formats",
    "Invariants and guards",
    "Refusals",
    "No claims",
    "Stack, lifts and analogues",
    "Verbs and gates",
    "Split or retirement",
];

fn parse_toml_file(path: &Path) -> Result<Table, Failure> {
    let bytes = fs::read(path).map_err(|e| Failure::io(format!("{}: {e}", path.display())))?;
    let label = path.to_string_lossy();
    let doc = registry::parse(&label, &bytes)
        .map_err(|v| Failure::refused(v.code, registry::EXIT_CODE as u8, v.to_string()))?;
    Ok(doc.root)
}

fn toml_to_canonical(val: &TomlValue) -> Result<Value, Failure> {
    match val {
        TomlValue::Str(s) => Ok(Value::str(s.clone())),
        TomlValue::Int(n) => Ok(Value::Int(i128::from(*n))),
        TomlValue::Float(f) => {
            if f.is_finite() {
                Ok(Value::Float(*f))
            } else {
                Err(Failure::refused(527, 8, "non-finite float in registry"))
            }
        }
        TomlValue::Bool(b) => Ok(Value::Bool(*b)),
        TomlValue::Array(items) => {
            let mut out = Vec::with_capacity(items.len());
            for item in items {
                out.push(toml_to_canonical(item)?);
            }
            Ok(Value::Array(out))
        }
        TomlValue::Table(table) => table_to_canonical(table),
    }
}

fn table_to_canonical(table: &Table) -> Result<Value, Failure> {
    let mut entries = Vec::with_capacity(table.entries.len());
    for (k, v) in &table.entries {
        entries.push((k.clone(), toml_to_canonical(v)?));
    }
    entries.sort_by(|a, b| a.0.cmp(&b.0));
    Ok(Value::Object(entries))
}

fn req_str<'a>(t: &'a Table, key: &str) -> &'a str {
    match t.get(key) {
        Some(TomlValue::Str(s)) => s.as_str(),
        _ => "",
    }
}

fn table_array<'a>(root: &'a Table, key: &str) -> Result<Vec<&'a Table>, Failure> {
    match root.get(key) {
        None => Ok(Vec::new()),
        Some(TomlValue::Array(items)) => items
            .iter()
            .map(|v| match v {
                TomlValue::Table(t) => Ok(t),
                _ => Err(Failure::refused(
                    527,
                    8,
                    format!("{key} must be an array of tables"),
                )),
            })
            .collect(),
        Some(_) => Err(Failure::refused(
            527,
            8,
            format!("{key} must be an array of tables"),
        )),
    }
}

pub fn status(args: &Invocation) -> Result<Value, Failure> {
    let base = store_root(args);
    let _ = validate_selector_against_store(args, &base)?;
    let root_dir = repo_root();
    let lock_path = root_dir.join("franken-stack.lock");
    let root = parse_toml_file(&lock_path)?;

    let closure_filter = match args.flags.get("--closure") {
        Some(raw) => {
            let normalized = match raw.to_ascii_lowercase().as_str() {
                "main" => "Main",
                "ingest" => "Ingest",
                "mcp" => "Mcp",
                _ => {
                    return Err(Failure::usage(format!(
                        "unknown closure `{raw}`; expected Main, Ingest, or Mcp"
                    )));
                }
            };
            Some(normalized)
        }
        None => None,
    };

    let mut foundations = Vec::new();
    for row in table_array(&root, "foundation")? {
        let closure = req_str(row, "closure");
        if let Some(want) = closure_filter
            && closure != want
        {
            continue;
        }
        foundations.push(table_to_canonical(row)?);
    }
    let archive_licences = table_array(&root, "archive_licence")?.len();

    Ok(obj([
        ("archive_licence_count", Value::Int(archive_licences as i128)),
        (
            "closure_filter",
            match closure_filter {
                Some(c) => Value::str(c),
                None => Value::Null,
            },
        ),
        ("count", Value::Int(foundations.len() as i128)),
        ("foundations", Value::Array(foundations)),
        ("source", Value::str("franken-stack.lock")),
    ]))
}

pub fn scope_status(args: &Invocation) -> Result<Value, Failure> {
    let base = store_root(args);
    let _ = validate_selector_against_store(args, &base)?;
    let root_dir = repo_root();
    let allow_path = root_dir.join("registries/allowlist.toml");
    let root = parse_toml_file(&allow_path)?;

    let active = req_str(&root, "active");
    if active.is_empty() {
        return Err(Failure::refused(
            218,
            8,
            "registries/allowlist.toml missing active milestone",
        ));
    }

    let milestones = table_array(&root, "allow")?;
    let mut active_row = Value::Null;
    let mut milestone_names = Vec::new();
    for row in milestones {
        let name = req_str(row, "milestone");
        milestone_names.push(Value::str(name));
        if name == active {
            active_row = table_to_canonical(row)?;
        }
    }
    if active_row == Value::Null {
        return Err(Failure::refused(
            218,
            8,
            format!("active milestone `{active}` missing from registries/allowlist.toml"),
        ));
    }

    Ok(obj([
        ("active", Value::str(active)),
        ("active_scope", active_row),
        ("milestones", Value::Array(milestone_names)),
        ("source", Value::str("registries/allowlist.toml")),
    ]))
}

pub fn lift_list(args: &Invocation) -> Result<Value, Failure> {
    let base = store_root(args);
    let _ = validate_selector_against_store(args, &base)?;
    let root_dir = repo_root();
    let lifts_path = root_dir.join("registries/lifts.toml");
    let root = parse_toml_file(&lifts_path)?;

    let id_filter = args.flags.get("--id").map(String::as_str);
    let mut rows = Vec::new();
    for row in table_array(&root, "lift")? {
        let id = req_str(row, "id");
        if let Some(want) = id_filter
            && id != want
        {
            continue;
        }
        rows.push(table_to_canonical(row)?);
    }
    if let Some(want) = id_filter
        && rows.is_empty()
    {
        return Err(Failure::usage(format!(
            "unknown lift id `{want}` in registries/lifts.toml"
        )));
    }

    Ok(obj([
        ("count", Value::Int(rows.len() as i128)),
        ("lifts", Value::Array(rows)),
        ("source", Value::str("registries/lifts.toml")),
    ]))
}

fn is_safe_crate_name(name: &str) -> bool {
    !name.is_empty()
        && name
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-' || b == b'_')
}

fn find_contract_path(root_dir: &Path, crate_name: &str) -> Option<(PathBuf, String)> {
    let candidates = [
        (
            root_dir.join("crates").join(crate_name).join("CONTRACT.md"),
            format!("crates/{crate_name}/CONTRACT.md"),
        ),
        (
            root_dir
                .join("ingest/crates")
                .join(crate_name)
                .join("CONTRACT.md"),
            format!("ingest/crates/{crate_name}/CONTRACT.md"),
        ),
    ];
    candidates.into_iter().find(|(p, _)| p.is_file())
}

fn section_matches(heading: &str, query: &str) -> bool {
    let h = heading.to_ascii_lowercase();
    let q = query.trim().to_ascii_lowercase();
    let slug = h
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect::<String>();
    h == q || h.starts_with(&q) || slug.starts_with(&q)
}

pub fn crate_contract(args: &Invocation) -> Result<Value, Failure> {
    let base = store_root(args);
    let _ = validate_selector_against_store(args, &base)?;
    let crate_name = args.positionals.first().ok_or_else(|| {
        Failure::usage("missing <crate>; see fforest substrate crate contract --help")
    })?;
    if !is_safe_crate_name(crate_name) {
        return Err(Failure::usage(format!(
            "invalid crate identifier `{crate_name}`"
        )));
    }

    let root_dir = repo_root();
    let (path, rel_path) = find_contract_path(&root_dir, crate_name).ok_or_else(|| {
        Failure::usage(format!(
            "no CONTRACT.md found for crate `{crate_name}`; run fforest substrate scope status"
        ))
    })?;
    let text = fs::read_to_string(&path)
        .map_err(|e| Failure::io(format!("{}: {e}", path.display())))?;

    let mut status_line = String::new();
    let mut sections: Vec<(String, String)> = Vec::new();
    for line in text.lines() {
        if let Some(heading) = line.strip_prefix("## ") {
            sections.push((heading.trim().to_owned(), String::new()));
        } else if let Some((_, body)) = sections.last_mut() {
            if !body.is_empty() {
                body.push('\n');
            }
            body.push_str(line);
        } else if status_line.is_empty() && line.starts_with("Status:") {
            status_line = line.trim().to_owned();
        }
    }

    let headings: Vec<&str> = sections.iter().map(|(h, _)| h.as_str()).collect();
    if headings.as_slice() != REQUIRED_CONTRACT_HEADINGS {
        return Err(Failure::refused(
            525,
            8,
            format!("{rel_path} does not match the nine required CONTRACT.md headings"),
        ));
    }

    let section_filter = args.flags.get("--section").map(String::as_str);
    let mut out_sections = Vec::new();
    for (heading, body) in &sections {
        if let Some(q) = section_filter
            && !section_matches(heading, q)
        {
            continue;
        }
        out_sections.push(obj([
            ("body", Value::str(body.trim().to_owned())),
            ("heading", Value::str(heading.clone())),
        ]));
    }
    if let Some(q) = section_filter
        && out_sections.is_empty()
    {
        return Err(Failure::usage(format!(
            "unknown contract section `{q}` for crate `{crate_name}`"
        )));
    }

    Ok(obj([
        ("crate", Value::str(crate_name.clone())),
        (
            "headings",
            Value::Array(
                REQUIRED_CONTRACT_HEADINGS
                    .iter()
                    .map(|h| Value::str(*h))
                    .collect(),
            ),
        ),
        ("path", Value::str(rel_path)),
        ("sections", Value::Array(out_sections)),
        ("status", Value::str(status_line)),
    ]))
}

fn valid_iso_date(raw: &str) -> bool {
    let bytes = raw.as_bytes();
    if bytes.len() != 10 || bytes[4] != b'-' || bytes[7] != b'-' {
        return false;
    }
    let digits = |r: std::ops::Range<usize>| bytes[r].iter().all(u8::is_ascii_digit);
    digits(0..4) && digits(5..7) && digits(8..10)
}

pub fn drift(args: &Invocation) -> Result<Value, Failure> {
    let base = store_root(args);
    let _ = validate_selector_against_store(args, &base)?;
    let since = match args.flags.get("--since") {
        Some(raw) => {
            if !valid_iso_date(raw) {
                return Err(Failure::usage(
                    "--since requires an ISO date formatted as YYYY-MM-DD",
                ));
            }
            Some(raw.as_str())
        }
        None => None,
    };

    let drift_dir = repo_root().join("docs/delivery/drift");
    let mut files = Vec::new();
    if drift_dir.is_dir() {
        let mut quarters: Vec<PathBuf> = fs::read_dir(&drift_dir)
            .map_err(|e| Failure::io(format!("{}: {e}", drift_dir.display())))?
            .filter_map(|e| e.ok().map(|e| e.path()))
            .filter(|p| p.is_dir())
            .collect();
        quarters.sort();
        for qdir in quarters {
            let mut entries: Vec<PathBuf> = fs::read_dir(&qdir)
                .map_err(|e| Failure::io(format!("{}: {e}", qdir.display())))?
                .filter_map(|e| e.ok().map(|e| e.path()))
                .filter(|p| p.extension().is_some_and(|e| e == "json"))
                .collect();
            entries.sort();
            files.extend(entries);
        }
    }

    let mut records = Vec::new();
    for path in files {
        let bytes =
            fs::read(&path).map_err(|e| Failure::io(format!("{}: {e}", path.display())))?;
        let val = canonical::decode(&bytes).map_err(|e| Failure::refused(527, 8, e.to_string()))?;
        if let Some(min_date) = since {
            let at = val
                .get("at")
                .and_then(Value::as_str)
                .ok_or_else(|| Failure::refused(527, 8, "drift record missing `at` timestamp"))?;
            let date_part = at.get(..10).unwrap_or(at);
            if date_part < min_date {
                continue;
            }
        }
        records.push(val);
    }

    Ok(obj([
        ("count", Value::Int(records.len() as i128)),
        ("records", Value::Array(records)),
        (
            "since",
            match since {
                Some(s) => Value::str(s),
                None => Value::Null,
            },
        ),
        ("source", Value::str("docs/delivery/drift")),
    ]))
}

// --------------------------------------------------------------------------- M0 Card & Ask leaves (BD-821)

fn active_fsim_pin(root_dir: &Path) -> String {
    let lock_path = root_dir.join("franken-stack.lock");
    if let Ok(root) = parse_toml_file(&lock_path)
        && let Ok(foundations) = table_array(&root, "foundation")
    {
        for row in foundations {
            if req_str(row, "id") == "FF-SIM-00"
                && let Some(TomlValue::Table(pin)) = row.get("pin")
                && let Some(TomlValue::Array(revs)) = pin.get("revs")
            {
                for rev_item in revs {
                    if let TomlValue::Table(rev_row) = rev_item
                        && req_str(rev_row, "name") == "frankensim"
                        && let Some(TomlValue::Table(rev_pin)) = rev_row.get("pin")
                        && let Some(TomlValue::Str(commit)) = rev_pin.get("commit")
                    {
                        return commit.clone();
                    }
                }
            }
        }
    }
    ACTIVE_FF_SIM_REV.to_owned()
}

fn collect_cache_files(
    base: &Path,
    dir: &Path,
    out: &mut BTreeMap<String, Vec<u8>>,
) -> Result<(), Failure> {
    let entries = fs::read_dir(dir).map_err(|e| Failure::io(format!("{}: {e}", dir.display())))?;
    for entry in entries {
        let entry = entry.map_err(|e| Failure::io(format!("{}: {e}", dir.display())))?;
        let path = entry.path();
        let meta = fs::symlink_metadata(&path)
            .map_err(|e| Failure::io(format!("{}: {e}", path.display())))?;
        if meta.file_type().is_symlink() {
            return Err(Failure::refused(
                530,
                6,
                format!("symlink in card cache refused: {}", path.display()),
            ));
        }
        if meta.is_dir() {
            collect_cache_files(base, &path, out)?;
        } else if meta.is_file() {
            let rel = path
                .strip_prefix(base)
                .map_err(|e| Failure::io(format!("{}: {e}", path.display())))?;
            let rel_posix = rel.to_string_lossy().replace('\\', "/");
            if rel_posix == "cardpin.json" {
                continue;
            }
            let bytes =
                fs::read(&path).map_err(|e| Failure::io(format!("{}: {e}", path.display())))?;
            out.insert(rel_posix, bytes);
        }
    }
    Ok(())
}

struct PinBundle {
    cardpin_bytes: Vec<u8>,
    cached_files: BTreeMap<String, Vec<u8>>,
    conv_bytes: Vec<u8>,
}

fn load_pin_bundle(root_dir: &Path, pin_rev: &str) -> Result<PinBundle, Failure> {
    let cache_dir = root_dir.join("corpus/fsim-seed-v1").join(pin_rev);
    let cardpin_path = cache_dir.join("cardpin.json");
    if !cardpin_path.is_file() {
        return Err(Failure::refused(
            530,
            6,
            format!("missing cardpin.json at {}", cardpin_path.display()),
        ));
    }
    let cardpin_bytes = fs::read(&cardpin_path)
        .map_err(|e| Failure::io(format!("{}: {e}", cardpin_path.display())))?;
    let mut cached_files = BTreeMap::new();
    collect_cache_files(&cache_dir, &cache_dir, &mut cached_files)?;

    let conv_path = root_dir.join("registries/card_conventions.toml");
    let conv_bytes = fs::read(&conv_path)
        .map_err(|e| Failure::io(format!("{}: {e}", conv_path.display())))?;
    Ok(PinBundle {
        cardpin_bytes,
        cached_files,
        conv_bytes,
    })
}

fn load_card_corpus(root_dir: &Path) -> Result<CardCorpus, Failure> {
    let pin_rev = active_fsim_pin(root_dir);
    let bundle = load_pin_bundle(root_dir, &pin_rev)?;
    let pin = CardPin::from_p8(&bundle.cardpin_bytes)
        .map_err(|e| Failure::refused(530, 6, format!("invalid cardpin.json: {e}")))?;
    let convs = load_card_conventions(&bundle.conv_bytes)
        .map_err(|e| Failure::refused(527, 8, format!("card_conventions.toml: {e}")))?;
    let mut corpus = read_pinned(&pin, &bundle.cached_files, &convs).map_err(Failure::from)?;

    let twins_dir = root_dir.join("corpus/twins");
    if twins_dir.is_dir() {
        let mut dirs: Vec<PathBuf> = fs::read_dir(&twins_dir)
            .map_err(|e| Failure::io(format!("{}: {e}", twins_dir.display())))?
            .filter_map(|e| e.ok().map(|e| e.path()))
            .filter(|p| p.is_dir())
            .collect();
        dirs.sort();
        for tdir in dirs {
            let Some(twin_id) = tdir.file_name().and_then(|s| s.to_str()) else {
                continue;
            };
            let manifest_path = tdir.join("manifest.tsv");
            let props_path = tdir.join("properties.tsv");
            if !manifest_path.is_file() || !props_path.is_file() {
                continue;
            }
            let manifest = fs::read(&manifest_path)
                .map_err(|e| Failure::io(format!("{}: {e}", manifest_path.display())))?;
            let props = fs::read(&props_path)
                .map_err(|e| Failure::io(format!("{}: {e}", props_path.display())))?;
            let mut src = BTreeMap::new();
            src.insert("properties.tsv".to_owned(), props);
            corpus
                .insert_twin(twin_id, &manifest, &src, &convs)
                .map_err(Failure::from)?;
        }
    }
    Ok(corpus)
}

pub fn ask_list(args: &Invocation) -> Result<Value, Failure> {
    let base = store_root(args);
    let _ = validate_selector_against_store(args, &base)?;
    let repo = args.required("--repo")?;
    let root_dir = repo_root();
    let asks_path = root_dir.join("registries/upstream_asks.toml");
    let asks_bytes =
        fs::read(&asks_path).map_err(|e| Failure::io(format!("{}: {e}", asks_path.display())))?;
    let p8_bytes = card_asks::ask_list(&asks_bytes, repo).map_err(Failure::from)?;
    parse_p8_value(&p8_bytes)
}

pub fn card_show(args: &Invocation) -> Result<Value, Failure> {
    let base = store_root(args);
    let _ = validate_selector_against_store(args, &base)?;
    let species = args.positionals.first().ok_or_else(|| {
        Failure::usage("missing <species>; see fforest substrate card show --help")
    })?;
    let property = args.required("--property")?;
    let root_dir = repo_root();
    let corpus = load_card_corpus(&root_dir)?;
    let p8_bytes = card_verbs::card_show(&corpus, species, property).map_err(Failure::from)?;
    parse_p8_value(&p8_bytes)
}

pub fn card_explain(args: &Invocation) -> Result<Value, Failure> {
    let base = store_root(args);
    let _ = validate_selector_against_store(args, &base)?;
    let species = args.positionals.first().ok_or_else(|| {
        Failure::usage("missing <species>; see fforest substrate card explain --help")
    })?;
    let law_name = args.required("--law")?;
    let root_dir = repo_root();
    let corpus = load_card_corpus(&root_dir)?;
    let asks_path = root_dir.join("registries/upstream_asks.toml");
    let asks_bytes =
        fs::read(&asks_path).map_err(|e| Failure::io(format!("{}: {e}", asks_path.display())))?;
    let p8_bytes = card_verbs::card_explain(&corpus, &asks_bytes, species, law_name)
        .map_err(Failure::from)?;
    parse_p8_value(&p8_bytes)
}

pub fn card_verify(args: &Invocation) -> Result<Value, Failure> {
    let base = store_root(args);
    let _ = validate_selector_against_store(args, &base)?;
    let pin_rev = args.required("--pin")?;
    if GitObjectId::parse(pin_rev).is_none() {
        return Err(Failure::refused(
            529,
            8,
            format!("--pin `{pin_rev}` is not a full 40- or 64-char git object id"),
        ));
    }
    let root_dir = repo_root();
    let bundle = load_pin_bundle(&root_dir, pin_rev)?;

    let mut exported_records = Vec::new();
    let gate_dir = root_dir.join("docs/delivery/gates/GATE-CARD-01a");
    if gate_dir.is_dir() {
        let mut files: Vec<PathBuf> = fs::read_dir(&gate_dir)
            .map_err(|e| Failure::io(format!("{}: {e}", gate_dir.display())))?
            .filter_map(|e| e.ok().map(|e| e.path()))
            .filter(|p| p.extension().is_some_and(|e| e == "json"))
            .collect();
        files.sort();
        for path in files {
            let stem = path
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("")
                .to_owned();
            let raw =
                fs::read(&path).map_err(|e| Failure::io(format!("{}: {e}", path.display())))?;
            exported_records.push((stem, raw));
        }
    }

    let p8_bytes = card_verbs::card_verify(
        pin_rev,
        &bundle.cardpin_bytes,
        &bundle.cached_files,
        &bundle.conv_bytes,
        &exported_records,
    )
    .map_err(Failure::from)?;
    parse_p8_value(&p8_bytes)
}

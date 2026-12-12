//! Registry-generated M0 adapters for `fforest units *` (BD-049 / BD-050 / ff-d9ea).
//!
//! All seven leaves delegate directly to K0 `fforest_claim::units_json` and
//! `fforest_claim::claim::units_map_request_json`. Raw typed-in conversion
//! factors are strictly refused with `FFOREST-REF-109` (exit 3).

use crate::handlers::{
    load_claim, paginate_array_field, parse_p8_value, repo_root, resolve_claim_world, store_root,
    validate_selector_against_store,
};
use crate::{Failure, Invocation};
use fforest_claim::claim::{MapRequest, units_map_request_json};
use fforest_claim::guards::read::{ClaimUse, check_world};
use fforest_claim::units_json::{
    CalendarShowRef, CardSupportFilter, units_calendar_show_json, units_cards_json,
    units_money_rate_show_json, units_money_show_json, units_show_json, units_time_show_json,
};
use fforest_claim::uu::parse_exact_qty;
use fforest_core::canonical::{self, Canonical, Value};
use fforest_core::ids::{CardId, CodeId, MethodEditionId, RegionId};
use fforest_core::money::{FaUnitRef, MoneyBasis, RateClaim};
use fforest_core::time::{GrowthCalendar, ReportingCalendar, SeasonMask, SiteCalendar};
use fforest_core::units::{
    BasisSet, BasisTag, ConstantRow, ConversionCard, ExactQty, MeasUnit, MeasurandId,
    MemCardBook, ProductClass, QuantityKind, UnitRegistry,
};
use std::fs;
use std::path::{Path, PathBuf};

fn load_unit_constants(base: &Path) -> Result<Vec<ConstantRow>, Failure> {
    let candidate = std::env::var("FFOREST_UNITS_TOML")
        .ok()
        .filter(|s| !s.is_empty())
        .map(PathBuf::from)
        .or_else(|| {
            let p = base.join("registries/units.toml");
            p.is_file().then_some(p)
        })
        .or_else(|| {
            let p = repo_root().join("registries/units.toml");
            p.is_file().then_some(p)
        });
    let registry = match candidate {
        Some(path) => {
            let bytes =
                fs::read(&path).map_err(|e| Failure::io(format!("{}: {e}", path.display())))?;
            UnitRegistry::parse(&bytes).map_err(|e| {
                Failure::refused(
                    e.code.map_or(218, |c| c.0),
                    8,
                    e.to_string(),
                )
            })?
        }
        None => UnitRegistry::embedded().map_err(|e| Failure::refused(218, 8, e.to_string()))?,
    };
    Ok(registry.constants().cloned().collect())
}

pub(crate) fn load_cards(base: &Path) -> Result<Vec<ConversionCard>, Failure> {
    let mut out = Vec::new();
    if let Ok(path) = std::env::var("FFOREST_CARDS")
        && !path.is_empty()
    {
        let p = Path::new(&path);
        let bytes = fs::read(p).map_err(|e| Failure::io(format!("{path}: {e}")))?;
        let val = canonical::decode(&bytes).map_err(|e| Failure::refused(218, 8, e.to_string()))?;
        match val {
            Value::Array(items) => {
                for item in &items {
                    let card = ConversionCard::from_value(item)
                        .map_err(|e| Failure::refused(218, 8, e.to_string()))?;
                    out.push(card);
                }
            }
            other => {
                let card = ConversionCard::from_value(&other)
                    .map_err(|e| Failure::refused(218, 8, e.to_string()))?;
                out.push(card);
            }
        }
        return Ok(out);
    }
    let dir = base.join("cards");
    if dir.is_dir() {
        let mut entries: Vec<PathBuf> = fs::read_dir(&dir)
            .map_err(|e| Failure::io(format!("{}: {e}", dir.display())))?
            .filter_map(|e| e.ok().map(|e| e.path()))
            .filter(|p| p.extension().is_some_and(|e| e == "json"))
            .collect();
        entries.sort();
        for p in entries {
            let bytes = fs::read(&p).map_err(|e| Failure::io(format!("{}: {e}", p.display())))?;
            let val =
                canonical::decode(&bytes).map_err(|e| Failure::refused(218, 8, e.to_string()))?;
            let card = ConversionCard::from_value(&val)
                .map_err(|e| Failure::refused(218, 8, e.to_string()))?;
            out.push(card);
        }
    }
    Ok(out)
}

/// Parse a [`MeasurandId`] from either canonical P-8 JSON (`{"bases":[...],"kind":"...","method":"..."}`)
/// or compact CLI shorthand `<QuantityKind>:<method>[:<tag1,tag2,...>]`.
fn parse_measurand(raw: &str, flag: &str) -> Result<MeasurandId, Failure> {
    if raw.starts_with('{') {
        let val = canonical::decode(raw.as_bytes())
            .map_err(|e| Failure::usage(format!("invalid {flag} JSON: {e}")))?;
        return MeasurandId::from_value(&val)
            .map_err(|e| Failure::usage(format!("invalid {flag} measurand: {e}")));
    }
    let mut parts = raw.splitn(3, ':');
    let kind_str = parts
        .next()
        .ok_or_else(|| Failure::usage(format!("{flag} requires <Kind>:<method>[:<bases>] or JSON")))?;
    let method_str = parts
        .next()
        .filter(|s| !s.is_empty())
        .ok_or_else(|| Failure::usage(format!("{flag} requires <Kind>:<method>[:<bases>] or JSON")))?;
    let kind: QuantityKind = kind_str
        .parse()
        .map_err(|e| Failure::usage(format!("invalid {flag} kind: {e}")))?;
    let mut bases = BasisSet::new();
    if let Some(bases_str) = parts.next()
        && !bases_str.is_empty()
    {
        for tag_str in bases_str.split(',') {
            let tag = BasisTag::parse(tag_str)
                .map_err(|e| Failure::usage(format!("invalid {flag} basis tag {tag_str}: {e}")))?;
            bases.insert(tag);
        }
    }
    MeasurandId::new(kind, MethodEditionId(method_str.to_owned()), bases)
        .map_err(|e| Failure::usage(format!("invalid {flag} measurand: {e}")))
}

fn parse_support_filter(raw: &str) -> Result<CardSupportFilter, Failure> {
    let mut filter = CardSupportFilter::default();
    if raw.starts_with('{') {
        let val = canonical::decode(raw.as_bytes())
            .map_err(|e| Failure::usage(format!("invalid --support JSON: {e}")))?;
        if let Some(v) = val.get("species_group") {
            filter.species_group =
                Some(CodeId::from_value(v).map_err(|e| Failure::usage(e.to_string()))?);
        }
        if let Some(v) = val.get("product") {
            filter.product =
                Some(ProductClass::from_value(v).map_err(|e| Failure::usage(e.to_string()))?);
        }
        if let Some(v) = val.get("region") {
            filter.region =
                Some(RegionId::from_value(v).map_err(|e| Failure::usage(e.to_string()))?);
        }
        if let Some(v) = val.get("season") {
            filter.season =
                Some(SeasonMask::from_value(v).map_err(|e| Failure::usage(e.to_string()))?);
        }
        if let Some(v) = val.get("mill") {
            filter.mill = Some(
                v.as_str()
                    .ok_or_else(|| Failure::usage("support.mill must be a string"))?
                    .to_owned(),
            );
        }
        return Ok(filter);
    }
    for pair in raw.split(',') {
        if pair.is_empty() {
            continue;
        }
        let (k, v) = pair
            .split_once('=')
            .ok_or_else(|| Failure::usage("--support entries must be key=value or JSON"))?;
        match k {
            "species_group" | "species" => {
                filter.species_group =
                    Some(CodeId::new(v).map_err(|e| Failure::usage(e.to_string()))?);
            }
            "product" => {
                filter.product = Some(
                    ProductClass::from_value(&Value::str(v))
                        .map_err(|e| Failure::usage(e.to_string()))?,
                );
            }
            "region" => {
                filter.region =
                    Some(RegionId::new(v).map_err(|e| Failure::usage(e.to_string()))?);
            }
            "season" => {
                let bits = v
                    .parse::<u16>()
                    .map_err(|_| Failure::usage("support season must be a 12-bit integer mask"))?;
                filter.season = Some(
                    SeasonMask::from_value(&Value::Int(i128::from(bits)))
                        .map_err(|e| Failure::usage(e.to_string()))?,
                );
            }
            "mill" => {
                filter.mill = Some(v.to_owned());
            }
            other => {
                return Err(Failure::usage(format!("unknown --support key: {other}")));
            }
        }
    }
    Ok(filter)
}

/// Detect whether `--card` carries a raw typed-in numeric/rational factor
/// (which MUST refuse `FFOREST-REF-109` under G-UNIT-3) rather than a card id.
fn parse_raw_factor_if_numeric(raw: &str) -> Option<ExactQty> {
    if let Ok(q) = parse_exact_qty(raw) {
        return Some(q);
    }
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    if let Some((num, den)) = trimmed.split_once('/')
        && num.parse::<i128>().is_ok()
        && den.parse::<i128>().is_ok()
    {
        return Some(ExactQty::new(1, 0, MeasUnit(21)));
    }
    let unsigned = trimmed.strip_prefix('-').unwrap_or(trimmed);
    let has_digit = unsigned.bytes().any(|b| b.is_ascii_digit());
    let all_num = unsigned.bytes().all(|b| b.is_ascii_digit() || b == b'.');
    if has_digit && all_num && unsigned.matches('.').count() <= 1 {
        let scale = unsigned.split_once('.').map_or(0, |(_, f)| f.len());
        let digits: String = unsigned.chars().filter(|c| *c != '.').collect();
        if let (Ok(mut m), Ok(s)) = (digits.parse::<i128>(), u8::try_from(scale)) {
            if trimmed.starts_with('-') {
                m = -m;
            }
            return Some(ExactQty::new(m, s, MeasUnit(21)));
        }
        return Some(ExactQty::new(1, 0, MeasUnit(21)));
    }
    None
}

pub fn show(args: &Invocation) -> Result<Value, Failure> {
    let raw_claim = args
        .positionals
        .first()
        .ok_or_else(|| Failure::usage("missing <claim>; see fforest units show --help"))?;
    let base = store_root(args);
    let (claim, _) = load_claim(raw_claim, &base)?;
    let verb_world = resolve_claim_world(args, &base, &claim.world)?;
    check_world(&claim, &verb_world, ClaimUse::Combined).map_err(Failure::from)?;
    let bytes = units_show_json(&claim).map_err(Failure::from)?;
    parse_p8_value(&bytes)
}

pub fn time_show(args: &Invocation) -> Result<Value, Failure> {
    let raw_claim = args
        .positionals
        .first()
        .ok_or_else(|| Failure::usage("missing <claim>; see fforest units time show --help"))?;
    let base = store_root(args);
    let (claim, _) = load_claim(raw_claim, &base)?;
    let verb_world = resolve_claim_world(args, &base, &claim.world)?;
    check_world(&claim, &verb_world, ClaimUse::Combined).map_err(Failure::from)?;
    let bytes = units_time_show_json(&claim).map_err(Failure::from)?;
    parse_p8_value(&bytes)
}

pub fn calendar_show(args: &Invocation) -> Result<Value, Failure> {
    let base = store_root(args);
    let _ = validate_selector_against_store(args, &base)?;
    let site = args.flags.get("--site").map(String::as_str);
    let source = args.flags.get("--source").map(String::as_str);
    let (kind, key) = match (site, source) {
        (Some(s), None) => ("site", s),
        (None, Some(s)) => ("source", s),
        (None, None) => {
            return Err(Failure::usage(
                "specify one of --site <id> or --source <id>; see fforest units calendar show --help",
            ));
        }
        (Some(_), Some(_)) => {
            return Err(Failure::usage(
                "choose one of --site or --source, not both",
            ));
        }
    };

    let cal_val = load_calendar_value(&base, kind, key)?;
    let bytes = if kind == "site" {
        if let Ok(site_cal) = SiteCalendar::from_value(&cal_val) {
            units_calendar_show_json(CalendarShowRef::Site(&site_cal)).map_err(Failure::from)?
        } else if let Ok(growth_cal) = GrowthCalendar::from_value(&cal_val) {
            units_calendar_show_json(CalendarShowRef::Growth(&growth_cal))
                .map_err(Failure::from)?
        } else {
            return Err(Failure::refused(
                218,
                8,
                "calendar record is neither a valid SiteCalendar nor GrowthCalendar",
            ));
        }
    } else {
        let rep = ReportingCalendar::from_value(&cal_val)
            .map_err(|e| Failure::refused(218, 8, e.to_string()))?;
        units_calendar_show_json(CalendarShowRef::Source(&rep)).map_err(Failure::from)?
    };
    parse_p8_value(&bytes)
}

fn load_calendar_value(base: &Path, kind: &str, key: &str) -> Result<Value, Failure> {
    if Path::new(key).is_file() {
        let bytes = fs::read(key).map_err(|e| Failure::io(format!("{key}: {e}")))?;
        return canonical::decode(&bytes).map_err(|e| Failure::refused(218, 8, e.to_string()));
    }
    if let Ok(path) = std::env::var("FFOREST_CALENDARS")
        && !path.is_empty()
    {
        let bytes = fs::read(&path).map_err(|e| Failure::io(format!("{path}: {e}")))?;
        let doc = canonical::decode(&bytes).map_err(|e| Failure::refused(218, 8, e.to_string()))?;
        if let Some(bucket) = doc.get(kind)
            && let Some(entry) = bucket.get(key)
        {
            return Ok(entry.clone());
        }
        return Err(Failure::usage(format!(
            "unknown {kind} calendar `{key}` in {path}"
        )));
    }
    let store_path = base.join("calendars").join(kind).join(format!("{key}.json"));
    if store_path.is_file() {
        let bytes = fs::read(&store_path)
            .map_err(|e| Failure::io(format!("{}: {e}", store_path.display())))?;
        return canonical::decode(&bytes).map_err(|e| Failure::refused(218, 8, e.to_string()));
    }
    Err(Failure::usage(format!(
        "calendar `{key}` not found (pass a JSON file path or set FFOREST_CALENDARS)"
    )))
}

pub fn money_show(args: &Invocation) -> Result<Value, Failure> {
    let raw_claim = args
        .positionals
        .first()
        .ok_or_else(|| Failure::usage("missing <claim>; see fforest units money show --help"))?;
    let base = store_root(args);
    let (claim, claim_path) = load_claim(raw_claim, &base)?;
    let verb_world = resolve_claim_world(args, &base, &claim.world)?;
    check_world(&claim, &verb_world, ClaimUse::Combined).map_err(Failure::from)?;

    let sidecar = std::env::var("FFOREST_MONEY_BASIS")
        .ok()
        .filter(|s| !s.is_empty())
        .map(PathBuf::from)
        .or_else(|| {
            claim_path
                .as_deref()
                .map(|p| PathBuf::from(format!("{}.money.json", p.display())))
                .filter(|p| p.is_file())
        })
        .ok_or_else(|| {
            Failure::refused(
                217,
                6,
                "money basis record not found for claim (supply <claim>.money.json or FFOREST_MONEY_BASIS)",
            )
        })?;
    let bytes =
        fs::read(&sidecar).map_err(|e| Failure::io(format!("{}: {e}", sidecar.display())))?;
    let val = canonical::decode(&bytes).map_err(|e| Failure::refused(218, 8, e.to_string()))?;
    let unit = FaUnitRef::from_value(
        val.get("unit")
            .ok_or_else(|| Failure::refused(218, 8, "money record missing unit"))?,
    )
    .map_err(|e| Failure::refused(218, 8, e.to_string()))?;
    let basis = MoneyBasis::from_value(
        val.get("basis")
            .ok_or_else(|| Failure::refused(218, 8, "money record missing basis"))?,
    )
    .map_err(|e| Failure::refused(218, 8, e.to_string()))?;
    let out_bytes = units_money_show_json(&claim, &unit, &basis).map_err(Failure::from)?;
    parse_p8_value(&out_bytes)
}

pub fn money_rate_show(args: &Invocation) -> Result<Value, Failure> {
    let raw_rate = args
        .positionals
        .first()
        .ok_or_else(|| Failure::usage("missing <rate>; see fforest units money rate show --help"))?;
    let base = store_root(args);
    let _ = validate_selector_against_store(args, &base)?;

    let path = if Path::new(raw_rate).is_file() {
        PathBuf::from(raw_rate)
    } else {
        let candidate = base.join("rates").join(format!("{raw_rate}.json"));
        if candidate.is_file() {
            candidate
        } else {
            return Err(Failure::refused(
                217,
                6,
                format!("rate claim `{raw_rate}` not found"),
            ));
        }
    };
    let bytes = fs::read(&path).map_err(|e| Failure::io(format!("{}: {e}", path.display())))?;
    let val = canonical::decode(&bytes).map_err(|e| Failure::refused(218, 8, e.to_string()))?;

    let (rate, resolved_basis) = if let Some(inner_rate) = val.get("rate") {
        let rate = RateClaim::from_value(inner_rate)
            .map_err(|e| Failure::refused(218, 8, e.to_string()))?;
        let basis = match val.get("basis") {
            Some(Value::Null) | None => None,
            Some(b) => Some(
                MoneyBasis::from_value(b).map_err(|e| Failure::refused(218, 8, e.to_string()))?,
            ),
        };
        (rate, basis)
    } else {
        let rate =
            RateClaim::from_value(&val).map_err(|e| Failure::refused(218, 8, e.to_string()))?;
        (rate, None)
    };
    let out_bytes =
        units_money_rate_show_json(&rate, resolved_basis.as_ref()).map_err(Failure::from)?;
    parse_p8_value(&out_bytes)
}

pub fn cards(args: &Invocation) -> Result<Value, Failure> {
    let base = store_root(args);
    let _ = validate_selector_against_store(args, &base)?;
    let from = parse_measurand(args.required("--from")?, "--from")?;
    let to = parse_measurand(args.required("--to")?, "--to")?;
    let filter = match args.flags.get("--support") {
        Some(raw) => Some(parse_support_filter(raw)?),
        None => None,
    };
    let cards = load_cards(&base)?;
    let constants = load_unit_constants(&base)?;
    let bytes = units_cards_json(&from, &to, filter.as_ref(), &cards, &constants)
        .map_err(Failure::from)?;
    let value = parse_p8_value(&bytes)?;
    paginate_array_field(value, "cards", args)
}

pub fn map(args: &Invocation) -> Result<Value, Failure> {
    let raw_claim = args
        .positionals
        .first()
        .ok_or_else(|| Failure::usage("missing <claim>; see fforest units map --help"))?;
    let raw_card = args.required("--card")?;
    let dry_run = args.flags.contains_key("--dry-run");
    let base = store_root(args);
    let (claim, _) = load_claim(raw_claim, &base)?;
    let verb_world = resolve_claim_world(args, &base, &claim.world)?;
    check_world(&claim, &verb_world, ClaimUse::Combined).map_err(Failure::from)?;

    let mut book = MemCardBook::new();
    for card in load_cards(&base)? {
        book.insert(card);
    }

    let request = if let Some(raw_factor) = parse_raw_factor_if_numeric(raw_card) {
        MapRequest::RawFactor(raw_factor)
    } else if Path::new(raw_card).is_file() {
        let bytes = fs::read(raw_card).map_err(|e| Failure::io(format!("{raw_card}: {e}")))?;
        let val = canonical::decode(&bytes).map_err(|e| Failure::refused(218, 8, e.to_string()))?;
        let card = ConversionCard::from_value(&val)
            .map_err(|e| Failure::refused(218, 8, e.to_string()))?;
        let id = card.id().clone();
        book.insert(card);
        MapRequest::Card(id)
    } else {
        MapRequest::Card(CardId(raw_card.to_owned()))
    };

    let bytes = units_map_request_json(&claim, &request, &book, dry_run).map_err(Failure::from)?;
    parse_p8_value(&bytes)
}

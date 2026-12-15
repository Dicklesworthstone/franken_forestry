//! Sim haul workpaper. Physical evidence and the carrier's schedule are
//! frozen separately from both the declaration and its detailed lines.
use crate::{
    fixture::{Run, at, day},
    guarded,
};
use fforest_core::{
    canonical::{Canonical, Value, decode, encode, obj, require_fields},
    sha256::sha256,
    units::{ExactQty, Ratio},
};
use fforest_market::woodflow::CustodyExitKind;
use std::{collections::BTreeMap, error::Error, fs};

type Result<T> = std::result::Result<T, Box<dyn Error>>;

fn load(path: &str) -> Result<Value> {
    let bytes = fs::read(path)?;
    Ok(decode(bytes.strip_suffix(b"\n").unwrap_or(&bytes))?)
}
fn digest(value: &Value) -> Result<String> {
    Ok(sha256(&encode(value)?).to_hex())
}
fn text<'a>(doc: &'a Value, key: &str) -> Result<&'a str> {
    doc.get(key)
        .and_then(Value::as_str)
        .filter(|s| !s.trim().is_empty() && s.len() <= 128 && s.trim() == *s)
        .ok_or_else(|| format!("invalid {key}").into())
}
fn unsigned(doc: &Value, key: &str) -> Result<i128> {
    doc.get(key)
        .and_then(Value::as_int)
        .filter(|n| *n >= 0)
        .ok_or_else(|| format!("expected nonnegative integer {key}").into())
}
fn rows<'a>(doc: &'a Value, key: &str) -> Result<&'a [Value]> {
    doc.get(key)
        .and_then(Value::as_array)
        .filter(|a| a.len() <= 4096)
        .ok_or_else(|| format!("missing or oversized {key}").into())
}

struct Source {
    lot: String,
    role: &'static str,
    cents: i128,
}

struct Roster {
    frozen: Value,
    sources: BTreeMap<String, Source>,
    reserved: i128,
    charges: i128,
    unresolved: Option<String>,
}

fn freeze(policy: &Value, run: &Run) -> Result<Roster> {
    require_fields(
        policy,
        &[
            "scope",
            "policy",
            "owner",
            "recipient",
            "unit",
            "visible_day",
            "valid_through_day",
            "cutoff_day",
            "charges",
            "opening_cents",
            "job_cents",
            "decision",
        ],
    )?;
    if text(policy, "scope")? != "Sim" || text(policy, "unit")? != "USD@v0" {
        return Err("expected Sim USD@v0".into());
    }
    for key in ["owner", "recipient", "decision", "policy"] {
        text(policy, key)?;
    }
    let cutoff = unsigned(policy, "cutoff_day")?;
    if !(1..=730).contains(&cutoff) {
        return Err("cut must include both day-one deliveries and lie within the episode".into());
    }
    let mut unresolved = if unsigned(policy, "visible_day")? > cutoff
        || unsigned(policy, "valid_through_day")? < cutoff
    {
        Some("carrier terms unavailable or expired".to_owned())
    } else {
        None
    };
    let mut duties = BTreeMap::new();
    for duty in rows(policy, "charges")? {
        require_fields(
            duty,
            &["event", "cents", "reserved_cents", "reversal_cents"],
        )?;
        let event = text(duty, "event")?;
        if duties.insert(event, duty).is_some() {
            return Err("duplicate duty".into());
        }
    }
    let [ingress] = run.ingresses.as_slice() else {
        return Err("missing physical harvest".into());
    };
    let qty = ingress.commercial_quantity();
    let dispatch = ExactQty::new(guarded::tonnes(&run.market, qty)?, 0, qty.unit());
    let custody = guarded::ship(
        run,
        ingress.lots(),
        ingress.state(),
        day(1),
        at(2031),
        dispatch,
    )?;
    let mut exits = Vec::new();
    let mut sources = BTreeMap::new();
    let mut reserved = 0;
    let mut charges = 0;
    for exit in custody.exits() {
        let event = exit.event().to_hex();
        let lot = exit.lot().id().0.to_hex();
        let visible = custody
            .history()
            .iter()
            .find(|e| e.id == exit.event())
            .ok_or("missing custody witness")?
            .available_at;
        let mut components = Vec::new();
        let disposition = if visible > day(cutoff as i64) || exit.at() > day(cutoff as i64) {
            "outside_cut"
        } else if exit.kind() != CustodyExitKind::Delivered {
            "nonfinancial"
        } else if let Some(duty) = duties.remove(event.as_str()) {
            let due = unsigned(duty, "cents")?;
            let held = unsigned(duty, "reserved_cents")?;
            let credit = unsigned(duty, "reversal_cents")?;
            if credit > due || held > due {
                return Err("reservation or reversal exceeds the obligation".into());
            }
            charges += due;
            reserved += held;
            for (role, cents) in [("haul", -due), ("reversal", credit)] {
                if cents == 0 {
                    continue;
                }
                let id = format!("{event}/{role}");
                components.push(obj([
                    ("source", Value::str(&id)),
                    ("role", Value::str(role)),
                    ("signed_cents", cents.to_value()),
                ]));
                sources.insert(
                    id,
                    Source {
                        lot: lot.clone(),
                        role,
                        cents,
                    },
                );
            }
            if due == 0 { "no_charge" } else { "eligible" }
        } else {
            unresolved.get_or_insert_with(|| format!("missing carrier duty for {event}"));
            "unknown"
        };
        exits.push(obj([
            ("event", Value::str(event)),
            ("lot", Value::str(lot)),
            ("at", exit.at().to_value()),
            ("visible_at", visible.to_value()),
            ("mill", Value::str(exit.route().to.as_str())),
            (
                "tonnes",
                Value::Int(guarded::tonnes(&run.market, exit.lot().quantity())?),
            ),
            ("disposition", Value::str(disposition)),
            ("components", Value::Array(components)),
        ]));
    }
    if let Some(event) = duties.keys().next() {
        unresolved.get_or_insert_with(|| format!("duty without a delivery {event}"));
    }
    if exits.len() != 2 {
        return Err("incomplete two-load fixture".into());
    }
    let frozen = obj([
        ("policy_sha256", Value::str(digest(policy)?)),
        ("cutoff", day(cutoff as i64).to_value()),
        ("exits", Value::Array(exits)),
    ]);
    Ok(Roster {
        frozen,
        sources,
        reserved,
        charges,
        unresolved,
    })
}

// Each declaration is a single owner, recipient, role, unit and date.
// Each part must identify the physical lot as well as the occurrence.
fn reconcile(roster: &Roster, policy: &Value, report: &Value) -> Result<()> {
    require_fields(report, &["roster_sha256", "groups", "parts"])?;
    if text(report, "roster_sha256")? != digest(&roster.frozen)? {
        return Err("stale source cut".into());
    }
    let mut groups = BTreeMap::new();
    for group in rows(report, "groups")? {
        require_fields(
            group,
            &[
                "group",
                "owner",
                "recipient",
                "unit",
                "at",
                "role",
                "signed_cents",
            ],
        )?;
        let id = text(group, "group")?;
        for k in ["owner", "recipient", "unit"] {
            if group.get(k) != policy.get(k) {
                return Err(format!("{id} wrong {k}").into());
            }
        }
        if group.get("at") != Some(&day(1).to_value()) {
            return Err(format!("{id} wrong date").into());
        }
        let amount = group
            .get("signed_cents")
            .and_then(Value::as_int)
            .ok_or("missing group cents")?;
        if amount == 0 || groups.insert(id, (text(group, "role")?, amount)).is_some() {
            return Err(format!("{id} duplicate or empty declaration").into());
        }
    }
    let mut parts = BTreeMap::new();
    for part in rows(report, "parts")? {
        require_fields(
            part,
            &["source", "lot", "group", "part", "of", "signed_cents"],
        )?;
        let id = text(part, "source")?;
        let source = roster
            .sources
            .get(id)
            .ok_or_else(|| format!("{id} unknown source"))?;
        let group = text(part, "group")?;
        let (role, balance) = groups
            .get_mut(group)
            .ok_or_else(|| format!("{group} missing declaration"))?;
        let n = unsigned(part, "part")?;
        let count = unsigned(part, "of")?;
        let amount = part
            .get("signed_cents")
            .and_then(Value::as_int)
            .ok_or("missing part cents")?;
        if source.role != *role
            || text(part, "lot")? != source.lot
            || amount.signum() != source.cents.signum()
            || n == 0
            || n > count
            || count > 4096
        {
            return Err(format!("{id} wrong role, lot, sign or split").into());
        }
        let (total, seen) = parts.entry(id).or_insert_with(|| (count, BTreeMap::new()));
        if count != *total || seen.insert(n, amount).is_some() {
            return Err(format!("{id} repeated or inconsistent part").into());
        }
        *balance -= amount;
    }
    for (id, source) in &roster.sources {
        let Some((count, seen)) = parts.get(id.as_str()) else {
            return Err(format!("{id} missing detail").into());
        };
        if *count != seen.len() as i128 || seen.values().sum::<i128>() != source.cents {
            return Err(format!("{id} incomplete split or wrong amount").into());
        }
    }
    for (id, (_, balance)) in groups {
        if balance != 0 {
            return Err(format!("{id} group does not reconcile").into());
        }
    }
    Ok(())
}

pub(super) fn run(path: &str, report: Option<&str>) -> Result<Value> {
    let policy = load(path)?;
    let mut run = Run::before_sale(true, true, 366, Ratio::ZERO);
    let roster = freeze(&policy, &run)?;
    let pin = digest(&roster.frozen)?;
    // The normal invoice replay cannot determine which obligations are expected.
    guarded::sell_up_to(
        &mut run,
        10_000,
        [Some(61); 2],
        guarded::DeliveryLimit::All,
        None,
    )?;
    let mut receipts = Vec::new();
    for ((exit, cash), physical) in rows(&roster.frozen, "exits")?
        .iter()
        .zip(&run.cash)
        .zip(run.custody.exits())
    {
        let [invoice] = cash.invoices() else {
            return Err("expected one invoice per exit".into());
        };
        if invoice.operational_source().to_value()
            != *exit.get("event").ok_or("unidentified exit")?
            || physical.event() != invoice.operational_source()
            || physical.lot().id().0.to_hex() != text(exit, "lot")?
            || physical.at().to_value() != *exit.get("at").ok_or("missing delivery date")?
            || guarded::tonnes(&run.market, physical.lot().quantity())? != unsigned(exit, "tonnes")?
            || invoice.gross().mantissa != unsigned(exit, "tonnes")? * 10_000
            || cash.totals().actual_cash.mantissa + invoice.open_principal().mantissa
                != invoice.gross().mantissa
        {
            return Err("delivery and contract controls disagree".into());
        }
        receipts.push(cash.digest().to_value());
    }
    if receipts.len() != 2 || run.cash.len() != 2 || run.custody.exits().len() != 2 {
        return Err("incomplete contract replay".into());
    }
    let mut reason = roster.unresolved.clone();
    let mut report_hash = Value::Null;
    if let Some(file) = report {
        match load(file) {
            Ok(detail) => {
                report_hash = Value::str(digest(&detail)?);
                if let Err(error) = reconcile(&roster, &policy, &detail) {
                    reason.get_or_insert_with(|| error.to_string());
                }
            }
            Err(_) => {
                reason.get_or_insert_with(|| "workpaper unavailable".into());
            }
        }
    }
    let supported = report.is_some() && reason.is_none();
    // The opening is gross of prior reservations. A declared reversal is
    // separate evidence and does not release an existing payable or add cash.
    let unreserved = roster.charges - roster.reserved;
    let remaining = unsigned(&policy, "opening_cents")? - roster.reserved - unreserved;
    let job = unsigned(&policy, "job_cents")?;
    Ok(obj([
        ("scope", Value::str("Sim haul only, no posting")),
        ("decision", Value::str(text(&policy, "decision")?)),
        ("roster_sha256", Value::str(pin)),
        ("roster", roster.frozen),
        ("report_sha256", report_hash),
        ("contract_receipts", Value::Array(receipts)),
        (
            "status",
            Value::str(if reason.is_some() {
                "hold"
            } else if supported {
                "covered"
            } else {
                "roster"
            }),
        ),
        ("reason", reason.map_or(Value::Null, Value::str)),
        ("reserved_cents", roster.reserved.to_value()),
        (
            "additional_cents",
            if supported {
                unreserved.to_value()
            } else {
                Value::Null
            },
        ),
        (
            "remaining_cents",
            if supported {
                remaining.to_value()
            } else {
                Value::Null
            },
        ),
        (
            "job_funded",
            if supported {
                (remaining >= job).to_value()
            } else {
                Value::Null
            },
        ),
    ]))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_exits_and_one_preexisting_payable_survive_an_empty_report() {
        let run = Run::before_sale(true, true, 366, Ratio::ZERO);
        let policy = include_str!("haul.json").trim().replacen(
            "\"reserved_cents\":0",
            "\"reserved_cents\":1",
            1,
        );
        let policy = decode(policy.as_bytes()).unwrap();
        let roster = freeze(&policy, &run).unwrap();
        assert!(roster.unresolved.is_none());
        assert_eq!(
            (roster.sources.len(), roster.charges, roster.reserved),
            (2, 101, 1)
        );
        assert!(run.cash.is_empty());
        let empty = obj([
            ("roster_sha256", Value::str(digest(&roster.frozen).unwrap())),
            ("groups", Value::Array(vec![])),
            ("parts", Value::Array(vec![])),
        ]);
        assert!(
            reconcile(&roster, &policy, &empty)
                .unwrap_err()
                .to_string()
                .ends_with("missing detail")
        );
    }

    #[test]
    fn an_unavailable_rule_or_an_expired_cut_cannot_free_the_haul_budget() {
        let run = Run::before_sale(true, true, 366, Ratio::ZERO);
        let source = include_str!("haul.json").trim();
        for invalid in [
            source.replace("visible_day\":0", "visible_day\":2"),
            source.replace("valid_through_day\":30", "valid_through_day\":0"),
            source.replace(&"d2".repeat(32), &"a2".repeat(32)),
        ] {
            let policy = decode(invalid.as_bytes()).unwrap();
            assert!(freeze(&policy, &run).unwrap().unresolved.is_some());
        }
    }
}

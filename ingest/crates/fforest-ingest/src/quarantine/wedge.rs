//! Synthetic BD-114/099/179 handoff. Only the caller running the pinned SQLite
//! query in quarantine sees its rows. Never echo a rejected value or row.
use fforest_core::canonical::{self, Value, obj};
use fforest_core::{cas, sha256::sha256};
use std::collections::BTreeMap;

type Check<T> = Result<T, &'static str>;

fn field<'a>(v: &'a Value, k: &str) -> Check<&'a Value> {
    v.get(k).ok_or("missing")
}

fn digest(v: &Value) -> Check<Value> {
    Ok(Value::str(
        sha256(&canonical::encode(v).map_err(|_| "encoding")?).to_hex(),
    ))
}

// The fixture roster is versioned separately from the rows returned by SQL.
// No production county may be admitted on the strength of this list.
fn support(rows: &Value) -> Check<Value> {
    let mut visits = BTreeMap::new();
    let mut counties = BTreeMap::new();
    for row in rows.as_array().ok_or("rows")? {
        let [
            Value::Int(state),
            Value::Str(plot),
            Value::Str(prev),
            Value::Int(county),
            Value::Int(year),
            Value::Int(east),
            Value::Int(west),
            Value::Str(label),
        ] = row.as_array().ok_or("visit")?
        else {
            return Err("visit");
        };
        let region = match (*state, *county, label.as_str(), *east, *west) {
            (48, 1..=15, "TX", 1, 0) => "east",
            (48, 16..=21, "TX", 0, 0) => "tx",
            (22, 85, "LA", 0, 1) => "west",
            _ => return Err("roster"),
        };
        let (plot, prev) = (plot.trim(), prev.trim());
        if plot.is_empty() || prev.is_empty() || plot == prev || !(2015..=2025).contains(year) {
            return Err("visit");
        }
        let detail = (prev, county, year);
        if let Some(old) = visits.insert((state, plot), detail) {
            if old != detail {
                return Err("conflict");
            }
            continue;
        }
        *counties.entry((state * 1000 + county, region)).or_insert(0) += 1;
    }
    Ok(Value::Array(
        counties
            .into_iter()
            .map(|((fips, region), n)| {
                Value::Array(vec![Value::Int(fips), Value::str(region), Value::Int(n)])
            })
            .collect(),
    ))
}

fn pin(source: &str, release: &str, body: &[u8], terms: &[u8]) -> Check<Value> {
    Ok(obj([
        (
            "cas",
            Value::str(cas::root(body).map_err(|_| "cas")?.to_hex()),
        ),
        ("content", Value::str(sha256(body).to_hex())),
        ("release", Value::str(release)),
        ("source", Value::str(source)),
        ("terms", Value::str(sha256(terms).to_hex())),
        ("vintage", Value::str(release)),
    ]))
}

/// The marked issue fixture carries the release and quantity tokens in the
/// source bytes. A real PDF still needs its approved dialect and extractor.
fn issue(key: &str, bytes: &Value, terms: &[u8]) -> Check<(Value, Value)> {
    if bytes == &Value::Null {
        return Ok((
            Value::Null,
            Value::Array(vec![Value::str(key), Value::Null, Value::Null]),
        ));
    }
    let body = bytes.as_str().ok_or("issue")?;
    let cells = body
        .strip_prefix(key)
        .and_then(|s| s.strip_prefix('|'))
        .ok_or("issue_key")?;
    let share = if cells == "suspended" {
        Value::str("suspended")
    } else {
        let mut counts = [0; 3];
        for token in cells.bytes() {
            counts[match token {
                b'R' | b'*' => 0,
                b'E' => 1,
                b'N' => 2,
                _ => return Err("quantity"),
            }] += 1;
        }
        Value::Array(counts.into_iter().map(Value::Int).collect())
    };
    let p = pin("fixture.ttpt", key, body.as_bytes(), terms)?;
    let result = Value::Array(vec![Value::str(key), field(&p, "content")?.clone(), share]);
    Ok((p, result))
}

/// `selected` is supplied by the independent fixture selector, never rebuilt
/// from the submitted mirror. The query runner pins its ordered result as well
/// as the actual SQLite image, SQL, extension hash and engine source ID.
pub fn derive_fixture(selected: &Value, submitted: &Value) -> Check<Value> {
    canonical::require_fields(
        submitted,
        &[
            "mirror",
            "db",
            "terms",
            "issues",
            "provisional",
            "final",
            "rows",
            "sql",
            "tool",
        ],
    )
    .map_err(|_| "shape")?;
    let terms = field(submitted, "terms")?
        .as_str()
        .filter(|s| !s.is_empty())
        .ok_or("terms")?
        .as_bytes();
    let raw = canonical::read_hex_bytes(field(submitted, "db")?).map_err(|_| "sqlite")?;
    let fia = pin("fixture.fia", "2026-02-01", &raw, terms)?;
    let calendar = ["2026-01", "2026-03"];
    let issues = field(submitted, "issues")?
        .as_array()
        .filter(|x| x.len() == 2)
        .ok_or("calendar")?;
    let mut pins = vec![fia.clone()];
    let mut observed = Vec::new();
    for (key, body) in calendar.iter().zip(issues) {
        let (p, row) = issue(key, body, terms)?;
        pins.push(p);
        observed.push(row);
    }
    let pins = Value::Array(pins);
    if field(submitted, "mirror")? != &pins || field(selected, "pins")? != &pins {
        return Err("mirror");
    }
    let provisional = obj([
        ("evalid", Value::str("fixture-grow")),
        ("provisional", Value::Bool(true)),
        ("snapshot", field(&fia, "content")?.clone()),
    ]);
    if field(submitted, "provisional")? != &provisional {
        return Err("provisional");
    }
    let rows = field(submitted, "rows")?;
    let sql = field(submitted, "sql")?.as_str().ok_or("sql")?;
    let receipt = obj([
        ("calendar", Value::Array(calendar.map(Value::str).to_vec())),
        ("cut", Value::str("2026-03-15")),
        ("edition", Value::str("NSVB-2023-09")),
        ("effective", Value::str("2026-02-01")),
        ("evalid", Value::str("fixture-grow")),
        ("mirror", digest(&pins)?),
        ("provisional", digest(&provisional)?),
        ("roster", Value::str("fixture-counties-v1")),
        ("rows", digest(rows)?),
        ("sql", Value::str(sha256(sql.as_bytes()).to_hex())),
        ("tool", digest(field(submitted, "tool")?)?),
    ]);
    let expected = field(selected, "final")?;
    if &receipt != expected || &receipt != field(submitted, "final")? {
        return Err("remeasurement");
    }
    Ok(obj([
        ("counties", support(rows)?),
        ("fixture", Value::Bool(true)),
        ("issues", Value::Array(observed)),
        ("la_floor", field(selected, "la_floor")?.clone()),
        ("pending", field(selected, "pending")?.clone()),
        ("receipt", receipt),
        ("selection", digest(selected)?),
        ("snapshot", field(&fia, "content")?.clone()),
    ]))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn visit_types_identity_and_roster_precede_counting() {
        let row = |county, prev| {
            Value::Array(vec![
                Value::Int(48),
                Value::str(" current "),
                Value::str(prev),
                county,
                Value::Int(2025),
                Value::Int(1),
                Value::Int(0),
                Value::str("TX"),
            ])
        };
        let a = row(Value::Int(1), "old");
        assert_eq!(
            support(&Value::Array(vec![row(Value::Int(1), "current")])),
            Err("visit")
        );
        assert_eq!(
            support(&Value::Array(vec![a.clone(), row(Value::Int(1), " old ")])),
            support(&Value::Array(vec![a.clone()]))
        );
        for bad in [
            Value::Null,
            Value::str("001"),
            Value::Int(85),
            Value::Float(1.0),
        ] {
            assert!(support(&Value::Array(vec![a.clone(), row(bad, "old")])).is_err());
        }
        assert_eq!(
            support(&Value::Array(vec![a, row(Value::Int(1), "other")])),
            Err("conflict")
        );
    }
}

//! Reconstruct one comparable Sim sample from a pinned publication index.
//! Trust comes from the caller's frozen index digest, never the candidate rows.
use super::*;
use fforest_core::{canonical, sha256::sha256, time::ForestTime};
mod variance;
pub use variance::settlement_variance;

pub fn prepare_settlements(snapshot: &str, rules: &str, args: &[String]) -> Result<Value, String> {
    let [at] = args else {
        return Err("expected one inclusive cutoff in UTC microseconds".into());
    };
    prepare_files(snapshot, rules, at)
}

fn prepare_files(snapshot: &str, rules: &str, at: &str) -> Result<Value, String> {
    let cut = at.parse::<i64>().map_err(|_| "invalid cutoff")?;
    prepare(
        &document(Path::new(snapshot))?,
        &document(Path::new(rules))?,
        ForestTime::from_micros(cut),
    )
}

/// Derive rates from the reconstructed rows. Checking only the supplied
/// report's own digests would let an edited sample vouch for itself.
pub(in crate::value) fn verified_sample(
    report: &str,
    snapshot: &str,
    rules: &str,
    at: &str,
) -> Result<(Value, Value), String> {
    let replay = prepare_files(snapshot, rules, at)?;
    if digest(&document(Path::new(report))?)? != digest(&replay)? {
        return Err("prepared report does not match the settlement source".into());
    }
    if text(&replay, "status")? != "prepared" {
        return Err("no comparable settlements at this cutoff".into());
    }
    let source = obj([
        ("mode", Value::str("prepared")),
        ("cutoff", field(&replay, "cutoff")?.clone()),
        ("rules_sha256", field(&replay, "rules_sha256")?.clone()),
        ("index_sha256", field(&replay, "index_sha256")?.clone()),
        (
            "settlements_sha256",
            field(&replay, "settlements_sha256")?.clone(),
        ),
    ]);
    Ok((field(&replay, "settlements")?.clone(), source))
}

fn digest(value: &Value) -> Result<String, String> {
    Ok(sha256(&canonical::encode(value).map_err(|e| e.to_string())?).to_hex())
}

fn text<'a>(doc: &'a Value, key: &str) -> Result<&'a str, String> {
    field(doc, key)?
        .as_str()
        .filter(|s| {
            !s.is_empty() && s.len() <= 128 && s.trim() == *s && !s.chars().any(char::is_control)
        })
        .ok_or_else(|| format!("invalid {key}"))
}

fn settlements(rows: Vec<Value>) -> Value {
    obj([
        ("scope", Value::str("Sim")),
        ("fa_revision", Value::str(FA_PIN_REVISION)),
        ("fa_unit", Value::str("USD@v0")),
        ("rows", Value::Array(rows)),
    ])
}

fn prepare(snapshot: &Value, rules: &Value, cut: ForestTime) -> Result<Value, String> {
    require_fields(
        snapshot,
        &[
            "scope",
            "authority",
            "population",
            "fa_revision",
            "fa_unit",
            "publications",
        ],
    )
    .map_err(|e| e.to_string())?;
    require_fields(
        rules,
        &[
            "scope",
            "authority",
            "population",
            "geography",
            "kind",
            "product",
            "unit",
            "from",
            "cutoff",
            "index_sha256",
        ],
    )
    .map_err(|e| e.to_string())?;
    let start = read::<ForestTime>(rules, "from")?;
    if read::<ForestTime>(rules, "cutoff")? != cut
        || start > cut
        || text(snapshot, "scope")? != "Sim"
        || text(rules, "scope")? != "Sim"
        || text(snapshot, "fa_revision")? != FA_PIN_REVISION
        || text(snapshot, "fa_unit")? != "USD@v0"
        || text(snapshot, "population")? != text(rules, "population")?
        || text(snapshot, "authority")? != text(rules, "authority")?
    {
        return Err("wrong Sim population, authority, basis or cutoff".into());
    }
    let geography = text(rules, "geography")?;
    let wanted = Activity::kind(rules)?;
    if text(rules, "unit")? != wanted.unit()
        || (!matches!(wanted, Activity::Stumpage(_)) && field(rules, "product")? != &Value::Null)
    {
        return Err("inconsistent product or physical unit".into());
    }

    // Read only the visibility witness before the cut. Unpublished revisions
    // must not even change the counts or digests on an older report.
    let mut visible = BTreeMap::new();
    for publication in field(snapshot, "publications")?
        .as_array()
        .ok_or("expected publications")?
    {
        let source = field(publication, "source")?;
        let at = read::<ForestTime>(source, "visible_at")?;
        if at > cut {
            continue;
        }
        require_fields(publication, &["source", "sha256"]).map_err(|e| e.to_string())?;
        let id = text(publication, "sha256")?;
        if digest(source)? != id {
            return Err("stale publication bytes".into());
        }
        visible.insert(id, (at, source));
        if visible.len() > 4096 {
            return Err("too many visible revisions".into());
        }
    }
    let index = Value::Array(visible.keys().map(|s| Value::str(*s)).collect());
    let pin = digest(&index)?;
    if pin != text(rules, "index_sha256")? {
        return Err("incomplete or changed publication index".into());
    }

    let mut occurrences = BTreeMap::<_, Vec<_>>::new();
    let mut aliases = BTreeMap::new();
    for (id, (at, source)) in visible {
        require_fields(
            source,
            &[
                "visible_at",
                "effective_at",
                "occurrence",
                "work",
                "geography",
                "previous",
                "row",
            ],
        )
        .map_err(|e| e.to_string())?;
        let occurrence = text(source, "occurrence")?;
        let work = text(source, "work")?;
        if aliases
            .insert(work, occurrence)
            .is_some_and(|other| other != occurrence)
        {
            return Err("one job has multiple occurrence ids".into());
        }
        let row = field(source, "row")?;
        if row != &Value::Null {
            if text(row, "id")? != occurrence {
                return Err("row identity mismatch".into());
            }
            // The actual feedback reader checks exposure, sign, render and
            // product even for visible rows superseded or outside this pool.
            pools(&settlements(vec![row.clone()]))?;
        }
        let effective = read::<ForestTime>(source, "effective_at")?;
        let region = text(source, "geography")?;
        occurrences.entry(occurrence).or_default().push((
            at,
            id,
            work,
            field(source, "previous")?,
            effective,
            region,
            row,
        ));
    }
    let mut rows = Vec::new();
    let mut manifest = Vec::new();
    let mut counts = BTreeMap::<&str, u64>::new();
    for (occurrence, mut history) in occurrences {
        history.sort_by_key(|r| r.0);
        let work = history[0].2;
        let mut previous = Value::Null;
        let mut last_at = None;
        for &(at, id, job, parent, _, _, row) in &history {
            if job != work
                || parent != &previous
                || last_at == Some(at)
                || (last_at.is_none() && row == &Value::Null)
            {
                return Err("ambiguous publication order, missing parent, alias or fork".into());
            }
            previous = Value::str(id);
            last_at = Some(at);
        }
        let &(at, id, _, _, effective, region, row) =
            history.last().expect("one history per occurrence");
        let reason = if row == &Value::Null {
            "void"
        } else if effective < start || effective > cut {
            "outside_period"
        } else if region != geography {
            "other_geography"
        } else if Activity::parse(row)? != wanted {
            "other_activity_or_product"
        } else {
            rows.push(row.clone());
            "included"
        };
        *counts.entry(reason).or_default() += 1;
        manifest.push(obj([
            ("occurrence", Value::str(occurrence)),
            ("revision", Value::str(id)),
            ("visible_at", at.to_value()),
            ("effective_at", effective.to_value()),
            ("reason", Value::str(reason)),
            (
                "history",
                Value::Array(history.iter().map(|r| Value::str(r.1)).collect()),
            ),
        ]));
    }
    let selected = rows.len() as u64;
    let output = if rows.is_empty() {
        Value::Null
    } else {
        let sample = settlements(rows);
        pools(&sample)?;
        sample
    };
    Ok(obj([
        ("scope", Value::str("Sim, caller-pinned publication index")),
        ("cutoff", cut.to_value()),
        ("rules_sha256", Value::str(digest(rules)?)),
        ("index_sha256", Value::str(pin)),
        ("occurrences", (manifest.len() as u64).to_value()),
        ("selected", selected.to_value()),
        (
            "counts",
            Value::object(counts.into_iter().map(|(k, v)| (k, v.to_value()))),
        ),
        ("coverage", Value::Array(manifest)),
        (
            "status",
            Value::str(if selected == 0 {
                "missing_support"
            } else {
                "prepared"
            }),
        ),
        ("settlements_sha256", Value::str(digest(&output)?)),
        ("settlements", output),
    ]))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn publication(
        at: i128,
        occurrence: &str,
        parent: Option<&Value>,
        amount: Option<&str>,
    ) -> Value {
        let row = amount.map_or(Value::Null, |v| {
            obj([
                ("id", Value::str(occurrence)),
                ("amount", Value::str(v)),
                ("kind", Value::str("thin")),
                ("acres", Value::Int(1)),
            ])
        });
        let source = obj([
            ("visible_at", Value::Int(at)),
            ("effective_at", Value::Int(3)),
            ("occurrence", Value::str(occurrence)),
            ("work", Value::str("job")),
            ("geography", Value::str("north")),
            ("row", row),
            (
                "previous",
                parent.map_or(Value::Null, |p| p.get("sha256").unwrap().clone()),
            ),
        ]);
        obj([
            ("sha256", Value::str(digest(&source).unwrap())),
            ("source", source),
        ])
    }

    fn inputs(records: &[&Value], cutoff: i64) -> (Value, Value) {
        let snapshot = obj([
            ("scope", Value::str("Sim")),
            ("population", Value::str("operations")),
            ("authority", Value::str("witness")),
            ("fa_revision", Value::str(FA_PIN_REVISION)),
            ("fa_unit", Value::str("USD@v0")),
            (
                "publications",
                Value::Array(records.iter().map(|r| (*r).clone()).collect()),
            ),
        ]);
        let ids = records
            .iter()
            .map(|r| text(r, "sha256").unwrap())
            .collect::<BTreeSet<_>>();
        let index = Value::Array(ids.into_iter().map(Value::str).collect());
        let rules = obj([
            ("scope", Value::str("Sim")),
            ("population", Value::str("operations")),
            ("authority", Value::str("witness")),
            ("kind", Value::str("thin")),
            ("product", Value::Null),
            ("geography", Value::str("north")),
            ("unit", Value::str("acres")),
            ("from", Value::Int(1)),
            ("cutoff", Value::Int(cutoff.into())),
            ("index_sha256", Value::str(digest(&index).unwrap())),
        ]);
        (snapshot, rules)
    }

    #[test]
    fn verified_stand_feedback_stops_at_the_inventory_cut() {
        let scratch = crate::support::TestDir::new("verified-stand-sample");
        let publication = publication(5, "one", None, Some("-1.00 USD"));
        let (snapshot, rules) = inputs(&[&publication], 5);
        let at = ForestTime::from_micros(5);
        let report = prepare(&snapshot, &rules, at).unwrap();
        let write = |name: &str, value: &Value| {
            let path = scratch.path().join(name);
            std::fs::write(&path, canonical::encode(value).unwrap()).unwrap();
            path.to_str().unwrap().to_owned()
        };
        let args = [
            "--settlement-feedback".into(),
            write("prepared.json", &report),
            "1900".into(),
            "--settlement-source".into(),
            write("snapshot.json", &snapshot),
            write("rules.json", &rules),
            "5".into(),
        ];
        let (request, tail) = super::super::posterior(&args).unwrap();
        let request = request.unwrap();
        assert!(tail.is_empty());
        assert!(request.check_opening(at).is_ok());
        assert!(request.check_opening(ForestTime::from_micros(4)).is_err());
        write("prepared.json", field(&report, "settlements").unwrap());
        assert!(super::super::posterior(&args).is_err());
    }

    #[test]
    fn witnessed_replacements_are_inclusive_deduplicated_and_order_independent() {
        let a = publication(5, "one", None, Some("-1.00 USD"));
        let b = publication(10, "one", Some(&a), Some("-2.00 USD"));
        let void = publication(11, "one", Some(&b), None);
        let at = ForestTime::from_micros(10);
        let (first, rules) = inputs(&[&a, &b], 10);
        let (more, later) = inputs(&[&void, &b, &a, &a], 11);
        let v = prepare(&first, &rules, at).unwrap();
        assert_eq!(v, prepare(&more, &rules, at).unwrap());
        let rows = field(field(&v, "settlements").unwrap(), "rows")
            .unwrap()
            .as_array()
            .unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(text(&rows[0], "amount").unwrap(), "-2.00 USD");
        let end = prepare(&more, &later, ForestTime::from_micros(11)).unwrap();
        assert_eq!(text(&end, "status").unwrap(), "missing_support");
        assert_eq!(field(&end, "settlements").unwrap(), &Value::Null);
    }

    #[test]
    fn only_complete_unambiguous_splits_support_funding() {
        let a = publication(5, "one", None, Some("-0.12 USD"));
        let mut b = publication(6, "two", None, Some("-0.24 USD"));
        let source = entry(&mut b, "source").unwrap();
        *entry(source, "work").unwrap() = Value::str("second");
        let hash = digest(source).unwrap();
        *entry(&mut b, "sha256").unwrap() = Value::str(hash);
        let void = publication(11, "one", Some(&a), None);
        let line = |id: &str, parts: &[&str]| {
            obj([
                (
                    "row",
                    obj([
                        ("id", Value::str(id)),
                        ("kind", Value::str("thin")),
                        ("acres", Value::Int(2)),
                        ("amount", Value::str("-0.20 USD")),
                    ]),
                ),
                ("at", Value::Int(2)),
                (
                    "occurrences",
                    Value::Array(parts.iter().map(|&s| Value::str(s)).collect()),
                ),
            ])
        };
        let run = |lines, cutoff| {
            let mut data = vec![&a, &b];
            if cutoff == 11 {
                data.push(&void);
            }
            let (snapshot, rule) = inputs(&data, cutoff);
            let forecast = obj([
                ("scope", Value::str("Sim")),
                ("fa_unit", Value::str("USD@v0")),
                ("fa_revision", Value::str(FA_PIN_REVISION)),
                ("authority", Value::str("witness")),
                ("population", Value::str("operations")),
                ("geography", Value::str("north")),
                ("cutoff", Value::Int(0)),
                ("opening_cents", Value::Int(20)),
                ("floor_cents", Value::Int(0)),
                ("lines", Value::Array(lines)),
            ]);
            let policy = obj([
                ("forecast_sha256", Value::str(digest(&forecast).unwrap())),
                ("rules", Value::Array(vec![rule])),
            ]);
            variance::compare(
                &forecast,
                &snapshot,
                &policy,
                ForestTime::from_micros(cutoff),
            )
        };
        let split = line("job", &["one", "two"]);
        let valid = run(vec![split.clone()], 10).unwrap();
        assert_eq!(field(&valid, "complete").unwrap().as_bool(), Some(true));
        assert_eq!(read::<i128>(&valid, "total_change_cents").unwrap(), -16);
        for (lines, cut, reason) in [
            (vec![split.clone()], 11, "void"),
            (vec![split, line("again", &["one"])], 10, "ambiguous"),
            (vec![line("job", &["missing"])], 10, "missing"),
        ] {
            let v = run(lines, cut).unwrap();
            assert_eq!(field(&v, "observed_cash").unwrap(), &Value::Null);
            assert!(field(&v, "counts").unwrap().get(reason).is_some());
        }
        assert!(run(vec![line("job", &["one", "one"])], 10).is_err());
    }

    #[test]
    fn refuse_aliases_forks_stale_or_missing_evidence_and_wrong_basis() {
        let a = publication(5, "one", None, Some("-1.00 USD"));
        let b = publication(10, "one", Some(&a), Some("-2.00 USD"));
        let alias = publication(8, "two", None, Some("-2.00 USD"));
        let fork = publication(8, "one", Some(&a), Some("-3.00 USD"));
        let duplicate = publication(9, "one", None, Some("-4.00 USD"));
        let same = publication(5, "one", Some(&a), Some("-5.00 USD"));
        let bad = publication(9, "one", None, Some("-1.0 USD"));
        let at = ForestTime::from_micros(10);
        for rows in [
            vec![&b],
            vec![&a, &alias],
            vec![&b, &fork, &a],
            vec![&a, &duplicate],
            vec![&a, &same],
            vec![&bad],
        ] {
            let (s, r) = inputs(&rows, 10);
            assert!(prepare(&s, &r, at).is_err());
        }
        let (s, r) = inputs(&[&a, &b], 10);
        assert!(prepare(&inputs(&[&a], 10).0, &r, at).is_err());
        assert!(prepare(&s, &r, ForestTime::from_micros(9)).is_err());
        let mut stale = a.clone();
        *entry(entry(&mut stale, "source").unwrap(), "effective_at").unwrap() = Value::Int(4);
        assert!(prepare(&inputs(&[&stale, &b], 10).0, &r, at).is_err());
        for (key, wrong) in [
            ("product", "Sawlog"),
            ("unit", "trees"),
            ("authority", "other"),
        ] {
            let mut rules = r.clone();
            *entry(&mut rules, key).unwrap() = Value::str(wrong);
            assert!(prepare(&s, &rules, at).is_err());
        }
    }
}

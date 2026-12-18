//! Counts-only handoff for the M0 fixture. The trusted outer driver retains
//! the selection and the digest taken at quarantine exit independently of
//! the transferred aggregate. No file access or live gate record here.
use super::*;
use fforest_core::ids::{PersonId, Principal, ReleaseId, RoleId, SourceId};
use fforest_core::sha256::sha256;
use fforest_core::snapshot::Snapshot;
use fforest_core::time::{CivilDate, ForestTime, TimeBounds, TimeEvidence, TimeSource, VintageRef};

type Check<T> = Result<T, &'static str>;

fn field<'a>(value: &'a Value, name: &str) -> Check<&'a Value> {
    value.get(name).ok_or("missing")
}

fn hash(value: &Value) -> Check<Sha256> {
    Ok(sha256(&canonical::encode(value).map_err(|_| "encoding")?))
}

fn sha(value: &Value) -> Check<Sha256> {
    Sha256::from_hex_full(value.as_str().ok_or("digest")?).map_err(|_| "digest")
}

fn number(value: &Value) -> Check<u64> {
    u32::try_from(value.as_int().ok_or("count")?)
        .map(u64::from)
        .map_err(|_| "count")
}

fn counts(value: &Value) -> Check<FiaCountSummary> {
    let mut tx = Vec::new();
    let mut east = Vec::new();
    let mut west = Vec::new();
    let (mut t, mut e, mut w) = (0, 0, 0);
    let mut last = 0;
    for row in value.as_array().ok_or("support")? {
        let [key, region, pairs] = row.as_array().ok_or("support")? else {
            return Err("support");
        };
        let (k, n) = (number(key)?, number(pairs)?);
        if k <= last || n == 0 {
            return Err("support");
        }
        last = k;
        match (k, region.as_str()) {
            (22085, Some("west")) => {
                west.push(k.to_string());
                w += n;
            }
            (48001..=48015, Some("east")) => {
                east.push(k.to_string());
                e += n;
                tx.push(k.to_string());
                t += n;
            }
            (48016..=48021, Some("tx")) => {
                tx.push(k.to_string());
                t += n;
            }
            _ => return Err("support"),
        }
    }
    Ok(FiaCountSummary {
        pinned_evalid: "fixture-grow".into(),
        tx_counties: tx.len() as u64,
        tx_valid_pairs: t,
        tx_county_fips: tx,
        east_tx_counties: east.len() as u64,
        east_tx_valid_pairs: e,
        east_tx_county_fips: east,
        w_la_counties: west.len() as u64,
        w_la_valid_pairs: w,
        w_la_county_fips: west,
    })
}

fn notice(key: &str, body: Sha256, terms: Sha256) -> Option<Snapshot> {
    let source = SourceId::new("fixture.ttpt").ok()?;
    let vintage = VintageRef {
        source: source.clone(),
        tag: key.into(),
    };
    let t = ForestTime::from_civil(CivilDate::new(2026, 3, 15).ok()?, 0)?;
    let bounds = TimeBounds::new(
        t,
        t,
        TimeEvidence {
            source: TimeSource::Mirror,
            receipt: None,
        },
    )
    .ok()?;
    let mirror = Principal::Human {
        person: PersonId::new("fixture-mirror").ok()?,
        role: RoleId::new("fforest-mirror").ok()?,
    };
    Snapshot::new(
        source,
        vintage,
        ReleaseId::new(key).ok()?,
        bounds,
        body,
        t,
        terms,
        mirror,
    )
    .ok()
}

// Construct observations and ordered scope digests in the same loop. There
// is no independent input for a verdict, county total or issue digest list.
struct CheckedFixture {
    input: GateWedge01Input,
    provenance: Sha256,
}

impl CheckedFixture {
    fn bind(anchor: &Value, packet: &Value) -> Check<Self> {
        let [selected, expected] = anchor.as_array().ok_or("anchor")? else {
            return Err("anchor");
        };
        let provenance = hash(packet)?;
        if provenance != sha(expected)?
            || hash(selected)? != sha(field(packet, "selection")?)?
            || field(packet, "fixture")? != &Value::Bool(true)
        {
            return Err("anchor");
        }
        let receipt = field(selected, "final")?;
        let pins = field(selected, "pins")?;
        let tool = field(selected, "tool")?;
        if receipt != field(packet, "receipt")?
            || hash(pins)? != sha(field(receipt, "mirror")?)?
            || hash(tool)? != sha(field(receipt, "tool")?)?
            || field(selected, "la_floor")? != field(packet, "la_floor")?
            || field(selected, "pending")? != field(packet, "pending")?
            || field(receipt, "evalid")?.as_str() != Some("fixture-grow")
            || field(receipt, "roster")?.as_str() != Some("fixture-counties-v1")
            || field(receipt, "cut")?.as_str() != Some("2026-03-15")
            || field(receipt, "effective")?.as_str() != Some("2026-02-01")
            || field(receipt, "edition")?.as_str() != Some("NSVB-2023-09")
        {
            return Err("receipt");
        }
        let pins = pins.as_array().filter(|a| a.len() == 3).ok_or("pins")?;
        let issues = field(packet, "issues")?
            .as_array()
            .filter(|a| a.len() == 2)
            .ok_or("issues")?;
        let mut snapshot_pins = Vec::new();
        let mut ttpt_issues = Vec::new();
        let mut ttpt_issue_digests = Vec::new();
        for (i, (source, key)) in [
            ("fixture.fia", "2026-02-01"),
            ("fixture.ttpt", "2026-01"),
            ("fixture.ttpt", "2026-03"),
        ]
        .into_iter()
        .enumerate()
        {
            let pin = &pins[i];
            let (observed, cells) = if i == 0 {
                (field(packet, "snapshot")?, &Value::Null)
            } else {
                let [issue_key, digest, cells] = issues[i - 1].as_array().ok_or("issue")? else {
                    return Err("issue");
                };
                if issue_key.as_str() != Some(key) {
                    return Err("calendar");
                }
                (digest, cells)
            };
            if i > 0 && *pin == Value::Null && *observed == Value::Null && *cells == Value::Null {
                ttpt_issues.push(TtptIssue {
                    issue_id: key.into(),
                    status: TtptIssueStatus::Pending268,
                });
                continue;
            }
            if field(pin, "source")?.as_str() != Some(source)
                || field(pin, "release")?.as_str() != Some(key)
            {
                return Err("pins");
            }
            let digest = sha(observed)?;
            let check = SnapshotPinCheck {
                source_id: source.into(),
                expected_sha256: sha(field(pin, "content")?)?,
                observed_sha256: Some(digest),
                manifest_release: key.into(),
                vintage_tag: field(pin, "vintage")?.as_str().ok_or("vintage")?.into(),
                expected_volume_edition: (i == 0).then(|| "NSVB-2023-09".into()),
                observed_volume_edition: (i == 0).then(|| "NSVB-2023-09".into()),
            };
            check_snapshot_pin(&check).map_err(|_| "pins")?;
            snapshot_pins.push(check);
            if i == 0 {
                continue;
            }
            let status = if cells.as_str() == Some("suspended") {
                let notice = notice(key, digest, sha(field(pin, "terms")?)?).ok_or("notice")?;
                TtptIssueStatus::Suspended {
                    notice_snapshot: Box::new(notice),
                }
            } else {
                let [r, e, n] = cells.as_array().ok_or("cells")? else {
                    return Err("cells");
                };
                TtptIssueStatus::Observed {
                    share: TtptRedactedShare::new(number(r)?, number(e)?, number(n)?),
                    archived: true,
                }
            };
            ttpt_issues.push(TtptIssue {
                issue_id: key.into(),
                status,
            });
            ttpt_issue_digests.push((key.into(), digest));
        }
        let la_thresholds = match field(selected, "la_floor")? {
            Value::Null => None,
            v => {
                let [c, p] = v.as_array().ok_or("floor")? else {
                    return Err("floor");
                };
                Some(LaThresholds {
                    min_counties: number(c)?,
                    min_valid_pairs: number(p)?,
                })
            }
        };
        let input = GateWedge01Input {
            synthetic: true,
            provisional_log_sha256: sha(field(receipt, "provisional")?)?,
            counts_recomputed_under_s14: true,
            fia_counts: counts(field(packet, "counties")?)?,
            la_thresholds,
            volume_edition: "NSVB-2023-09".into(),
            effective_release: "2026-02-01".into(),
            sqlite3_version: field(tool, "version")?.as_str().ok_or("tool")?.into(),
            sqlite3_sha256: sha(field(tool, "binary")?)?,
            query_sql_sha256: sha(field(receipt, "sql")?)?,
            snapshot_pins,
            missing_required_snapshot_pending: field(selected, "pending")?
                .as_bool()
                .ok_or("pending")?,
            ttpt_issues,
            ttpt_issue_digests,
            frozen_ttpt_snapshot: SnapshotId(Digest32::derive(
                FMT_GATEREC_DOMAIN,
                b"fixture-frozen-ttpt",
            )),
            tx_sources: vec!["fixture.fia.tx".into()],
            la_sources: vec!["fixture.fia.la".into()],
            gulf_south_sources: vec!["fixture.fia.tx".into(), "fixture.fia.la".into()],
            fallback_decision_entry: None,
            failed_fixture_digest: None,
        };
        Ok(Self { input, provenance })
    }
}

/// Return only the synthetic decision, never a gate record or measurements.
pub fn diagnose_fixture(anchor: &Value, packet: &Value) -> Check<Value> {
    let checked = CheckedFixture::bind(anchor, packet)?;
    let result = evaluate_arithmetic(&checked.input).map_err(|_| "evaluation")?;
    let c = &checked.input.fia_counts;
    Ok(obj([
        ("synthetic", Value::Bool(true)),
        ("verdict", Value::str(result.verdict.as_str())),
        ("scope", result.scope_doc.to_value()),
        (
            "indeterminate",
            Value::Bool(result.current_prices_indeterminate),
        ),
        ("ldaf", Value::str(format!("{:?}", result.ldaf_role))),
        ("la", Value::str(format!("{:?}", result.la_branch_status))),
        ("provenance", Value::str(checked.provenance.to_hex())),
        (
            "support",
            Value::Array(
                [
                    (c.tx_valid_pairs, &c.tx_county_fips),
                    (c.east_tx_valid_pairs, &c.east_tx_county_fips),
                    (c.w_la_valid_pairs, &c.w_la_county_fips),
                ]
                .map(|(pairs, keys)| Value::Array(vec![Value::Int(pairs.into()), keys.to_value()]))
                .to_vec(),
            ),
        ),
    ]))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn disallow_repeated_or_relabelled_support() {
        let row = Value::Array(vec![Value::Int(48001), Value::str("east"), Value::Int(2)]);
        assert!(counts(&Value::Array(vec![row.clone(), row])).is_err());
        assert!(
            counts(&Value::Array(vec![Value::Array(vec![
                Value::Int(48001),
                Value::str("tx"),
                Value::Int(2)
            ])]))
            .is_err()
        );
    }
}

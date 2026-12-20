//! Reconcile the counts-only handoff before it can select a wedge or a fallback.

use super::*;

// Every represented county has at least one pair. An empty region has none.
fn possible(counties: u64, pairs: u64) -> bool {
    counties <= pairs && (counties == 0) == (pairs == 0)
}

pub(super) fn county_support(state: &str, keys: &[String], counties: u64, pairs: u64) -> bool {
    counties == keys.len() as u64
        && possible(counties, pairs)
        && keys.windows(2).all(|w| w[0] < w[1])
        && keys.iter().all(|key| {
            key.strip_prefix(state).is_some_and(|code| {
                code.len() == 3 && code != "000" && code.bytes().all(|b| b.is_ascii_digit())
            })
        })
}

pub(super) fn regional_subset(
    all: &[String],
    pairs: u64,
    region: &[String],
    regional_pairs: u64,
) -> bool {
    region.len() <= all.len()
        && regional_pairs <= pairs
        && region.iter().all(|key| all.binary_search(key).is_ok())
        && possible((all.len() - region.len()) as u64, pairs - regional_pairs)
}

impl FiaCountSummary {
    /// The statewide total includes East Texas. The counties outside East Texas
    /// must be able to account for exactly the remaining statewide pairs.
    pub(super) fn check_support(&self) -> Result<(), Refusal> {
        if !county_support(
            "48",
            &self.tx_county_fips,
            self.tx_counties,
            self.tx_valid_pairs,
        ) || !county_support(
            "48",
            &self.east_tx_county_fips,
            self.east_tx_counties,
            self.east_tx_valid_pairs,
        ) || !county_support(
            "22",
            &self.w_la_county_fips,
            self.w_la_counties,
            self.w_la_valid_pairs,
        ) || !regional_subset(
            &self.tx_county_fips,
            self.tx_valid_pairs,
            &self.east_tx_county_fips,
            self.east_tx_valid_pairs,
        ) {
            return Err(r218("gates.wedge01.fia.county_support"));
        }
        Ok(())
    }
}

// Week-1 manifest keys are unversioned. Admission appends the release to
// the same key. Match exactly either way and never accept a POP_EVAL CSV
// as the state database. All pins have already passed check_snapshot_pin.
fn state_digest(
    input: &GateWedge01Input,
    key: &str,
    sources: &[String],
    required: bool,
) -> Result<Option<Sha256>, Refusal> {
    let selected = format!("{key}.{}", input.effective_release);
    let mut digest = None;
    for pin in &input.snapshot_pins {
        let id = pin.source_id.as_str();
        if id != key && !id.strip_prefix(key).is_some_and(|s| s.starts_with('.')) {
            continue;
        }
        if (id != key && id != selected)
            || pin.manifest_release != input.effective_release
            || pin.expected_volume_edition.as_ref() != Some(&input.volume_edition)
        {
            return Err(r258("gates.wedge01.fia.release"));
        }
        if digest.replace(pin.expected_sha256).is_some() {
            return Err(r218("gates.wedge01.fia.duplicate_pin"));
        }
    }
    if sources.is_empty()
        && digest.is_none()
        && (!required || input.missing_required_snapshot_pending)
    {
        return Ok(None);
    }
    if !matches!(sources, [source] if source == key || source == &selected) {
        return Err(r258("gates.wedge01.fia.source"));
    }
    if digest.is_none() && !input.missing_required_snapshot_pending {
        return Err(r258("gates.wedge01.fia.missing_pin"));
    }
    Ok(digest)
}

pub(super) fn checked_evidence(input: &GateWedge01Input) -> Result<Value, Refusal> {
    let counts = &input.fia_counts;
    counts.check_support()?;
    if input.synthetic {
        // The private rehearsal binds its single combined fixture in CheckedFixture.
        return Ok(Value::Null);
    }
    let tx = state_digest(input, "fia.fiadb.tx", &input.tx_sources, true)?;
    let la = state_digest(
        input,
        "fia.fiadb.la",
        &input.la_sources,
        counts.w_la_counties != 0 || input.la_thresholds.is_some(),
    )?;
    // The fallback scope can omit counties that determined the decision.
    // Retain the supporting rosters even then, without exposing any visit key.
    Ok(obj([
        ("tx_sha256", tx.to_value()),
        ("la_sha256", la.to_value()),
        ("tx_counties", counts.tx_county_fips.to_value()),
        ("east_tx_counties", counts.east_tx_county_fips.to_value()),
        ("w_la_counties", counts.w_la_county_fips.to_value()),
        ("la_thresholds", input.la_thresholds.to_value()),
        ("query_sql_sha256", input.query_sql_sha256.to_value()),
        ("sqlite3_sha256", input.sqlite3_sha256.to_value()),
        ("sqlite3_version", input.sqlite3_version.to_value()),
    ]))
}

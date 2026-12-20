//! Counts-only import from fiadb_counts.py or fiadb_capture.py --county-support.

use super::*;
use fforest_core::sha256::sha256;

/// Pins from the review and the independent quarantine handoff. Hash the exact
/// stdout bytes, including the final newline. The snapshot is the SQLite member.
pub struct PinnedGrowthReport<'a> {
    pub bytes: &'a [u8],
    pub report_sha256: Sha256,
    pub selection_sha256: Sha256,
    pub snapshot: &'a SnapshotPinCheck,
}

fn malformed() -> Refusal {
    r218("gates.wedge01.fia.growth_report")
}

fn read<T: Canonical>(value: &Value, name: &str) -> Result<T, Refusal> {
    T::from_value(value.get(name).ok_or_else(malformed)?).map_err(|_| malformed())
}

#[derive(Default)]
struct Support {
    keys: Vec<String>,
    pairs: u64,
}

impl Support {
    fn read(value: &Value, name: &str, prefix: &str) -> Result<Self, Refusal> {
        let totals = value.get(name).ok_or_else(malformed)?;
        let keys: Vec<String> = read(value.get("county_support").ok_or_else(malformed)?, name)?;
        let pairs = read(totals, "pairs")?;
        if !fia::county_support(prefix, &keys, read(totals, "counties")?, pairs) {
            return Err(malformed());
        }
        Ok(Self { keys, pairs })
    }
}

impl PinnedGrowthReport<'_> {
    fn checked(
        &self,
        state: &str,
        prefix: &str,
        region: &str,
    ) -> Result<(u32, Support, Support), Refusal> {
        if sha256(self.bytes) != self.report_sha256 {
            return Err(malformed());
        }
        check_snapshot_pin(self.snapshot)?;
        let raw = self.bytes.strip_suffix(b"\n").unwrap_or(self.bytes);
        check_counts_only_hygiene(raw)?;
        let data = canonical::decode(raw).map_err(|_| malformed())?;
        let key = format!("fia.fiadb.{}", state.to_ascii_lowercase());
        let pin = self.snapshot;
        if (pin.source_id != key && pin.source_id != format!("{key}.{}", pin.manifest_release))
            || read::<String>(&data, "state")? != state
            || read::<Sha256>(&data, "selection_sha256")? != self.selection_sha256
            || read::<Sha256>(&data, "snapshot_sha256")? != pin.expected_sha256
            || read::<String>(&data, "effective_release")? != pin.manifest_release
            || Some(read::<String>(&data, "volume_edition")?) != pin.expected_volume_edition
        {
            return Err(r258("gates.wedge01.fia.growth_selection"));
        }
        let evalid = read::<u32>(&data, "evalid")?;
        if evalid == 0
            || read::<String>(&data, "evaluation_type")? != "EXPGROW"
            || read::<String>(&data, "label")? != "growth_support"
            || read::<String>(data.get("region").ok_or_else(malformed)?, "name")? != region
        {
            return Err(malformed());
        }
        let all = Support::read(&data, "statewide", prefix)?;
        let part = Support::read(&data, "region", prefix)?;
        if !fia::regional_subset(&all.keys, all.pairs, &part.keys, part.pairs) {
            return Err(malformed());
        }
        let excluded = data.get("excluded").ok_or_else(malformed)?;
        let original = data.get("provisional").ok_or_else(malformed)?;
        let missing: u64 = read(excluded, "missing_remper")?;
        let nonpositive: u64 = read(excluded, "nonpositive_remper")?;
        if u128::from(all.pairs) + u128::from(missing) + u128::from(nonpositive)
            != u128::from(read::<u64>(original, "pairs")?)
        {
            return Err(malformed());
        }
        Ok((evalid, all, part))
    }
}

impl FiaCountSummary {
    /// Use the statewide Texas EXPGROW evaluation for the primary threshold.
    /// Keep Louisiana's separately selected western subtotal out of that count.
    /// Supply the same member pins to the gate. This does not admit a release.
    pub fn from_growth_reports(
        tx: PinnedGrowthReport<'_>,
        la: Option<PinnedGrowthReport<'_>>,
    ) -> Result<Self, Refusal> {
        let (evalid, statewide, east) = tx.checked("TX", "48", "east_tx")?;
        let west = if let Some(la) = la {
            if tx.snapshot.expected_volume_edition != la.snapshot.expected_volume_edition
                || tx.snapshot.manifest_release != la.snapshot.manifest_release
            {
                return Err(r258("gates.wedge01.fia.mixed_releases"));
            }
            la.checked("LA", "22", "west_la")?.2
        } else {
            Support::default()
        };
        Ok(Self {
            pinned_evalid: evalid.to_string(),
            tx_counties: statewide.keys.len() as u64,
            tx_valid_pairs: statewide.pairs,
            tx_county_fips: statewide.keys,
            east_tx_counties: east.keys.len() as u64,
            east_tx_valid_pairs: east.pairs,
            east_tx_county_fips: east.keys,
            w_la_counties: west.keys.len() as u64,
            w_la_valid_pairs: west.pairs,
            w_la_county_fips: west.keys,
        })
    }
}

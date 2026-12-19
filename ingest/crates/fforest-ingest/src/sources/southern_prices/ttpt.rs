//! Measure a single reviewed TTPT issue without moving its rows out of custody.

use super::*;
use crate::dialects::SupportTag;
use fforest_core::refusal::REF_267;
use fforest_core::units::QuantityKind;

/// Counts are per stumpage quantity, not per printed row. No prices or labels
/// cross this boundary. The caller still has to select the two expected issues.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TtptStumpageCounts {
    pub release: String,
    pub digests: ConversionDigests,
    pub emitted: u64,
    pub redacted: u64,
    pub not_observable: u64,
}

impl TtptStumpageCounts {
    /// Exactly half suppressed is on the usable side of the price criterion.
    /// No observations cannot establish either side.
    pub fn above_half(&self) -> Option<bool> {
        let other = u128::from(self.emitted) + u128::from(self.not_observable);
        (other > 0 || self.redacted > 0).then_some(u128::from(self.redacted) > other)
    }
}

fn custody_error() -> Refusal {
    Refusal::at(REF_267, "sources.southern_prices.issue_custody").expect("ref 267")
}

fn roster_error() -> Refusal {
    Refusal::at(REF_261, "sources.southern_prices.ttpt_roster").expect("ref 261")
}

impl SouthernAdmissionReport {
    /// Check the configured mirror UID before reading any stored bytes.
    /// Pin the reviewed conversion independently of the custody map.
    /// `expected_rows` is the independently reviewed product/region roster,
    /// one key per row in dialect ID-column order. Each retained quantity
    /// column contributes one cell for each key, including absence tokens.
    pub fn ttpt_stumpage_counts(
        &self,
        mirror_uid: u32,
        registry: &DialectRegistry,
        opts: &PriceParseOptions<'_>,
        expected_text_sha256: Sha256,
        expected_rows: &[Vec<String>],
    ) -> Result<TtptStumpageCounts, Refusal> {
        crate::mirror::mirror_role_check(mirror_uid)?;
        if !opts.is_mirror_role {
            mirror_role_check_uids(None, 0)?;
        }
        let dialect = bind_price_dialect(registry, opts)?;
        if !opts.is_ttpt || !opts.open_data_6_stumpage_only {
            return Err(dialect_error());
        }
        let mut ids = BTreeSet::new();
        let mut quantities = 0;
        for column in &dialect.columns {
            match &column.role {
                ColumnRole::Id => {
                    ids.insert(column.source.as_str());
                }
                ColumnRole::Qty(q) if !is_delivered_column(&column.source) => {
                    if q.unit.0 != UNIT_USD_PER_TON
                        || q.kind != QuantityKind::Price
                        || q.support != SupportTag::Region
                    {
                        return Err(dialect_error());
                    }
                    quantities += 1;
                }
                _ => {}
            }
        }
        if ids.is_empty() || quantities == 0 {
            return Err(dialect_error());
        }
        let mut remaining = BTreeSet::new();
        for key in expected_rows {
            if key.len() != ids.len()
                || key.iter().any(|s| s.is_empty() || s.trim() != s)
                || !remaining.insert(key.iter().map(String::as_str).collect::<Vec<_>>())
            {
                return Err(roster_error());
            }
        }
        if remaining.is_empty() || remaining.len() as u64 > dialect.max_rows {
            return Err(roster_error());
        }

        let (table, digests) = self.checked_ttpt_table(opts, expected_text_sha256)?;
        let (_, rows) = parse_bound_table(table, dialect, opts)?;
        let mut counts = TtptStumpageCounts {
            release: opts.provenance.release.clone(),
            digests,
            emitted: 0,
            redacted: 0,
            not_observable: 0,
        };
        for row in &rows {
            let mut key = Vec::new();
            let mut width = 0;
            for cell in &row.cells {
                match cell {
                    PriceCell::Label { column, text } => {
                        if ids.contains(column.as_str()) {
                            key.push(text.as_str());
                        }
                        continue;
                    }
                    PriceCell::NativeDecimal { .. } => counts.emitted += 1,
                    PriceCell::NotObservable { .. } => counts.not_observable += 1,
                    PriceCell::Redacted { .. } => counts.redacted += 1,
                }
                width += 1;
            }
            if width != quantities || !remaining.remove(&key) {
                return Err(roster_error());
            }
        }
        if !remaining.is_empty() {
            return Err(roster_error());
        }
        Ok(counts)
    }

    fn checked_ttpt_table(
        &self,
        opts: &PriceParseOptions<'_>,
        expected_text_sha256: Sha256,
    ) -> Result<(&str, ConversionDigests), Refusal> {
        let release = &opts.provenance.release;
        let source = format!("{TTPT_SOURCE_KEY}.{release}");
        if self
            .pending
            .iter()
            .any(|p| p.source_id == TTPT_SOURCE_KEY && p.release == *release)
        {
            return Err(
                Refusal::at(REF_268, "sources.southern_prices.ttpt_pending").expect("ref 268")
            );
        }
        let mut issues = self
            .admitted
            .iter()
            .filter(|a| a.record.source_id == source);
        let issue = issues.next().ok_or_else(custody_error)?;
        let record = &issue.record;
        let receipt = &issue.receipt;
        record.validate()?;
        receipt.validate()?;
        let digests = issue.custody.digests;
        let locator = issue_locator(TTPT_SOURCE_KEY, release, digests);
        if issues.next().is_some()
            || issue.val_only
            || record.vintage_tag != *release
            || record.dialect_id != opts.dialect_id
            || receipt.source_id != source
            || receipt.http_status != 200
            || receipt.retrieved != record.retrieved
            || receipt.terms_sha256 != record.terms_sha256
            || receipt.content_sha256 != digests.pdf_sha256
            || record.content_sha256 != digests.pdf_sha256
            || opts.provenance.pdf_sha256 != digests.pdf_sha256
            || expected_text_sha256 != digests.pdftotext_sha256
            || issue.custody != locator
            || self.mirror_metadata.get(&locator.mirror_receipt_path) != Some(&locator)
        {
            return Err(custody_error());
        }
        let pdf = self
            .custody_store
            .get(&locator.custody_pdf_path)
            .ok_or_else(custody_error)?;
        let text = locator
            .custody_text_path
            .as_ref()
            .and_then(|path| self.custody_store.get(path))
            .ok_or_else(custody_error)?;
        if pdf.len() as u64 != receipt.body_bytes
            || sha256(pdf) != digests.pdf_sha256
            || sha256(text) != digests.pdftotext_sha256
        {
            return Err(custody_error());
        }
        Ok((
            std::str::from_utf8(text).map_err(|_| custody_error())?,
            digests,
        ))
    }
}

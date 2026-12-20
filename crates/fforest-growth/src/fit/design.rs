//! Pure design-matrix construction from S0 [`FiaPairCorpus`] (`BD-167`, `FS-04`, `FS-05`,
//! `B3D-WP-05a-01`, `-41`, `-42`, `-43`, `-52`).
//!
//! Strictly I/O-free (`fit_no_io`): consumes in-memory S0 DTOs, enforces `FFOREST-REF-717`
//! (held-out lineage in training), `FFOREST-REF-258` (mixed `volume_edition`), `FFOREST-REF-113`
//! (unmapped height-protocol mix without a declared taper card), and canonical `(county, id)` pair
//! ordering so estimates are bit-identical across arbitrary `pairs` permutations.

use super::HeightChangeRule;
use fforest_core::data_contract::{
    CensoringRecord, DbhProtocol, FIA_UNIT_FEET, FIA_UNIT_INCHES, FIA_UNIT_METRES,
    FIA_UNIT_SQFT_PER_ACRE, FiaHoldoutManifest, FiaPairCond, FiaPairCorpus, FiaPairRow, FiaTreeStatus,
};
use fforest_core::ids::{CardRef, Digest32, Fips};
use fforest_core::refusal::{REF_113, REF_218, REF_258, REF_717, Refusal};
use fforest_core::units::{Known, Ratio};
use std::collections::{BTreeMap, BTreeSet};

/// Standard FIA breast height in feet (`4.5 ft`).
pub const FIA_BREAST_HEIGHT_FT: f64 = 4.5;
/// Exact international foot in metres (`0.3048 m/ft`).
pub const METRES_PER_FOOT: f64 = 0.3048;
/// British Columbia standard breast height (`1.3 m`).
pub const BC_BREAST_HEIGHT_M: f64 = 1.3;

fn ref_113(locator: &str) -> Refusal {
    Refusal::at(REF_113, locator).expect("registered REF_113")
}

fn ref_218(locator: &str) -> Refusal {
    Refusal::at(REF_218, locator).expect("registered REF_218")
}

fn ref_258(locator: &str) -> Refusal {
    Refusal::at(REF_258, locator).expect("registered REF_258")
}

fn ref_717(locator: &str) -> Refusal {
    Refusal::at(REF_717, locator).expect("registered REF_717")
}

/// Declared taper normalization card for FS-05 diameter-height protocol conversion (§14.1,
/// `BD-167`). Normalizes diameter on the latent side (`D(h) = D(h_ref) * (1 + slope * (h - h_ref))`)
/// and binds the `volume_edition` of the fit (`258` on mismatch).
#[derive(Clone, Debug, PartialEq)]
pub struct TaperCard {
    pub card_ref: CardRef,
    pub volume_edition: String,
    pub reference_height_ft: f64,
    pub slope_per_ft: f64,
}

impl TaperCard {
    /// Validate a taper card (for example, `reference_height_ft = 4.5`, `slope_per_ft = -0.01`
    /// for −1%/ft in RECOVER-01 Probe 3).
    #[allow(clippy::result_large_err)]
    pub fn validated(self) -> Result<Self, Refusal> {
        if self.volume_edition.is_empty()
            || !self.reference_height_ft.is_finite()
            || self.reference_height_ft <= 0.0
            || !self.slope_per_ft.is_finite()
        {
            return Err(ref_218("growth.fit.design.taper_card"));
        }
        Ok(self)
    }

    /// Multiplicative latent-side diameter ratio `D(h_ft) / D(reference_height_ft)` for a stem
    /// measured under `protocol`.
    #[allow(clippy::result_large_err)]
    pub fn latent_scale_for(&self, protocol: &DbhProtocol) -> Result<f64, Refusal> {
        let h_ft = protocol_height_ft(protocol)?;
        let scale = 1.0 + self.slope_per_ft * (h_ft - self.reference_height_ft);
        if !scale.is_finite() || scale <= 0.0 {
            return Err(ref_218("growth.fit.design.taper_scale_nonpositive"));
        }
        Ok(scale)
    }
}

/// Measurement height in feet for a [`DbhProtocol`].
#[allow(clippy::result_large_err)]
pub fn protocol_height_ft(protocol: &DbhProtocol) -> Result<f64, Refusal> {
    match protocol {
        DbhProtocol::FiaBreastHeight4_5Ft => Ok(FIA_BREAST_HEIGHT_FT),
        DbhProtocol::BcBreastHeight1_3m => Ok(BC_BREAST_HEIGHT_M / METRES_PER_FOOT),
        DbhProtocol::RootCollar => Ok(0.0),
        DbhProtocol::ExceptionalHeight { height_m } => {
            if height_m.unit != FIA_UNIT_METRES || !height_m.v.is_finite() || height_m.v < 0.0 {
                return Err(ref_218("growth.fit.design.exceptional_height"));
            }
            Ok(height_m.v / METRES_PER_FOOT)
        }
    }
}

/// Verify the frozen split before a fit. Visit IDs are unique across both files.
/// Different visits can share a lineage within one file, never across the split (717).
///
/// Called by `BD-167`, `BD-169`, and `BD-846`.
#[allow(clippy::result_large_err)]
pub fn check_holdout_lineage(
    train: &FiaPairCorpus,
    manifest: &FiaHoldoutManifest,
) -> Result<(), Refusal> {
    validate_training_input(train, Some(manifest))
}

#[allow(clippy::result_large_err)]
fn validate_manifest(manifest: &FiaHoldoutManifest) -> Result<BTreeSet<Digest32>, Refusal> {
    // S0 fields are public. A once-valid value can be edited after decoding.
    manifest
        .validate()
        .map_err(|_| ref_218("growth.fit.design.invalid_manifest"))?;
    if manifest.snapshots.is_empty() {
        return Err(ref_258("growth.fit.design.unpinned_manifest"));
    }
    let mut ids = BTreeSet::new();
    for entry in &manifest.entries {
        if !ids.insert(entry.id) {
            return Err(ref_218("growth.fit.design.duplicate_epoch"));
        }
    }
    Ok(ids)
}

#[allow(clippy::result_large_err)]
fn validate_training_input(
    train: &FiaPairCorpus,
    manifest: Option<&FiaHoldoutManifest>,
) -> Result<(), Refusal> {
    train
        .validate()
        .map_err(|_| ref_218("growth.fit.design.invalid_corpus"))?;
    let mut ids = if let Some(m) = manifest {
        let held_ids = validate_manifest(m)?;
        let held: BTreeSet<_> = m.entries.iter().map(|e| e.lineage).collect();
        if train.pairs.iter().any(|row| held.contains(&row.lineage)) {
            return Err(ref_717("growth.fit.design.holdout_lineage_in_training"));
        }
        check_volume_edition_match(&train.volume_edition, &[&m.volume_edition])?;
        if train.snapshot_sha256 != m.snapshot_sha256 || train.snapshots != m.snapshots {
            return Err(ref_258("growth.fit.design.snapshot_mismatch"));
        }
        if train.holdout != m.manifest_digest || train.as_of != m.train_as_of {
            return Err(ref_218("growth.fit.design.holdout_binding"));
        }
        held_ids
    } else {
        BTreeSet::new()
    };
    for row in &train.pairs {
        if !ids.insert(row.id) {
            return Err(ref_218("growth.fit.design.duplicate_pair"));
        }
    }
    Ok(())
}

/// Refuse `FFOREST-REF-717` (`HoldoutLineageInTraining`, exit 3) when a candidate registers with a
/// training lineage set meeting the [`FiaHoldoutManifest`]'s (`B3D-WP-05a-41`, `-52`).
#[allow(clippy::result_large_err)]
pub fn check_candidate_training_lineage(
    train_lineages: &BTreeSet<Digest32>,
    manifest: &FiaHoldoutManifest,
) -> Result<(), Refusal> {
    validate_manifest(manifest)?;
    for entry in &manifest.entries {
        if train_lineages.contains(&entry.lineage) {
            return Err(ref_717("growth.fit.design.candidate_holdout_lineage"));
        }
    }
    Ok(())
}

/// Refuse `FFOREST-REF-258` (`SnapshotUnpinned`, exit 6) when one fit joins corpora or cards with
/// differing `volume_edition` values (`B3D-WP-05a-42`).
#[allow(clippy::result_large_err)]
pub fn check_volume_edition_match(primary: &str, others: &[&str]) -> Result<(), Refusal> {
    if primary.is_empty() {
        return Err(ref_258("growth.fit.design.empty_volume_edition"));
    }
    for ed in others {
        if *ed != primary {
            return Err(ref_258("growth.fit.design.mixed_volume_edition"));
        }
    }
    Ok(())
}

/// Refuse `FFOREST-REF-258` if a slice of corpora mixes `volume_edition` strings (`B3D-WP-05a-42`).
#[allow(clippy::result_large_err)]
pub fn check_corpora_volume_edition(corpora: &[FiaPairCorpus]) -> Result<String, Refusal> {
    let Some(first) = corpora.first() else {
        return Err(ref_218("growth.fit.design.empty_corpora"));
    };
    let others: Vec<&str> = corpora[1..]
        .iter()
        .map(|c| c.volume_edition.as_str())
        .collect();
    check_volume_edition_match(&first.volume_edition, &others)?;
    Ok(first.volume_edition.clone())
}

/// One live-to-live stem row in a [`GrowthDesign`].
///
/// Includes EVERY `Survivor` with known `prev_dbh` and `dbh`, including `d1_obs_in <= d0_obs_in`
/// (`INV-GROW-18`). `taper_scale_0` and `taper_scale_1` map latent breast-height diameter `D*` to
/// the protocol height at visits 0 and 1 (`1.0` for standard FIA 4.5 ft; e.g. `0.99` at 5.5 ft
/// under a −1%/ft taper card).
#[derive(Clone, Debug, PartialEq)]
pub struct GrowthStemRecord {
    pub county: Fips,
    pub pair_id: Digest32,
    pub d0_obs_in: f64,
    pub d1_obs_in: f64,
    pub ba_ft2_ac: f64,
    pub si_ft: f64,
    pub remper_y: f64,
    pub taper_scale_0: f64,
    pub taper_scale_1: f64,
    pub height_changed: bool,
}

/// Canonical live-to-live growth design constructed from an S0 [`FiaPairCorpus`] or recovery panel.
#[derive(Clone, Debug, PartialEq)]
pub struct GrowthDesign {
    pub stems: Vec<GrowthStemRecord>,
    pub pairs: u64,
    pub counties: u32,
    pub volume_edition: String,
    pub excluded_height_change_count: u64,
}

/// One initially-live stem row in a [`MortalityDesign`] (`FS-05`).
#[derive(Clone, Debug, PartialEq)]
pub struct MortalityStemRecord {
    pub county: Fips,
    pub pair_id: Digest32,
    pub d0_obs_in: f64,
    pub ba_ft2_ac: f64,
    pub remper_y: f64,
    pub at_risk_lo_y: f64,
    pub at_risk_hi_y: f64,
    pub censoring: CensoringRecord,
}

/// Canonical initially-live mortality design constructed from an S0 [`FiaPairCorpus`] or recovery
/// panel (`FS-05`, `B3D-WP-05a-43`, `-56`).
#[derive(Clone, Debug, PartialEq)]
pub struct MortalityDesign {
    pub stems: Vec<MortalityStemRecord>,
    pub pairs: u64,
    pub counties: u32,
    pub missing_status_count: u64,
    pub volume_edition: String,
}

/// Check cross-field invariants before either fit filters its roster. S0
/// validates representations and units, but a decodable stem can still refer
/// to an absent condition or describe two incompatible event times.
#[allow(clippy::result_large_err)]
pub(super) fn checked_conditions(row: &FiaPairRow) -> Result<BTreeMap<u8, &FiaPairCond>, Refusal> {
    let period = row.remper_y;
    if period <= Ratio::ZERO {
        return Err(ref_218("growth.fit.design.remper_nonpositive"));
    }
    if row.prev_meas_year == 0 || row.prev_meas_year >= row.meas_year {
        return Err(ref_218("growth.fit.design.measurement_order"));
    }
    let mut conditions = BTreeMap::new();
    for cond in &row.conds {
        if cond.cond_id == 0 || conditions.insert(cond.cond_id, cond).is_some() {
            return Err(ref_218("growth.fit.design.ambiguous_cond"));
        }
    }
    for stem in &row.stems {
        if !conditions.contains_key(&stem.cond_id) {
            return Err(ref_218("growth.fit.design.missing_cond"));
        }
        // Do not round endpoints to f64 before checking them against REMPER.
        let (lo, hi) = stem.at_risk_y.into_endpoints();
        if lo < Ratio::ZERO || hi > period {
            return Err(ref_218("growth.fit.design.invalid_at_risk"));
        }
        let consistent = match (stem.status, stem.censoring) {
            (FiaTreeStatus::Survivor, CensoringRecord::Uncensored) => lo == period && hi == period,
            (FiaTreeStatus::Dead, CensoringRecord::IntervalDetected { lo_y, hi_y }) => {
                (lo, hi) == (lo_y, hi_y) && lo < hi && lo.as_f64() < hi.as_f64()
            }
            (FiaTreeStatus::Removed, CensoringRecord::TimedRemoval { removal_y }) => {
                removal_y > Ratio::ZERO && lo == removal_y && hi == removal_y
            }
            (FiaTreeStatus::Removed, CensoringRecord::UntimedRemoval)
            | (FiaTreeStatus::Unmatched, CensoringRecord::MissingStatus) => {
                lo == Ratio::ZERO && hi == period
            }
            // Entrants have no previous DBH and no initial risk contribution.
            (
                FiaTreeStatus::Ingrowth,
                CensoringRecord::Uncensored | CensoringRecord::MissingStatus,
            ) => true,
            _ => false,
        };
        if !consistent {
            return Err(ref_218("growth.fit.design.inconsistent_exposure"));
        }
    }
    Ok(conditions)
}

/// Build the full live-to-live [`GrowthDesign`] from an S0 [`FiaPairCorpus`].
///
/// - Refuses `717` if `manifest` is provided and shares any `lineage` with `corpus`.
/// - Refuses `258` if `manifest` or `taper` has a different `volume_edition`.
/// - Refuses `218` on any nonpositive `remper_y` or invalid/missing required covariates.
/// - Refuses `113` (`MeasurandFamilyMix`) when a stem uses a non-4.5 ft height protocol and no
///   declared [`TaperCard`] is supplied (under `ExplicitCovariate` or `SeparateStratum`).
/// - Keeps every `Survivor` stem including `d1_obs_in <= d0_obs_in` (`INV-GROW-18`).
/// - Canonicalizes pair and stem ordering so estimates are bit-identical under `pairs` permutation.
#[allow(clippy::result_large_err)]
pub fn build_growth_design(
    corpus: &FiaPairCorpus,
    manifest: Option<&FiaHoldoutManifest>,
    taper: Option<&TaperCard>,
    height_rule: HeightChangeRule,
) -> Result<GrowthDesign, Refusal> {
    validate_training_input(corpus, manifest)?;
    if let Some(t) = taper {
        check_volume_edition_match(&corpus.volume_edition, &[&t.volume_edition])?;
    }

    let mut row_order: Vec<usize> = (0..corpus.pairs.len()).collect();
    row_order.sort_by(|&a, &b| {
        let ra = &corpus.pairs[a];
        let rb = &corpus.pairs[b];
        ra.county.cmp(&rb.county).then_with(|| ra.id.cmp(&rb.id))
    });

    let mut stems = Vec::new();
    let mut counties = BTreeSet::new();
    let mut excluded_height_change_count = 0u64;

    for row_idx in row_order {
        let row = &corpus.pairs[row_idx];
        let conditions = checked_conditions(row)?;
        let remper_y = row.remper_y.as_f64();

        let mut row_stems = Vec::new();
        for stem in &row.stems {
            if stem.status != FiaTreeStatus::Survivor {
                continue;
            }
            let Some(prev_dbh) = &stem.prev_dbh else {
                continue;
            };
            let Known::Is(dbh) = &stem.dbh else {
                continue;
            };
            if prev_dbh.unit != FIA_UNIT_INCHES
                || dbh.unit != FIA_UNIT_INCHES
                || stem.condition_ba.unit != FIA_UNIT_SQFT_PER_ACRE
            {
                return Err(ref_218("growth.fit.design.stem_units"));
            }
            if !prev_dbh.v.is_finite()
                || prev_dbh.v <= 0.0
                || !dbh.v.is_finite()
                || dbh.v <= 0.0
                || !stem.condition_ba.v.is_finite()
                || stem.condition_ba.v < 0.0
            {
                return Err(ref_218("growth.fit.design.stem_values"));
            }

            let cond = conditions
                .get(&stem.cond_id)
                .ok_or_else(|| ref_218("growth.fit.design.missing_cond"))?;
            let Known::Is(si_qty) = &cond.si_ft else {
                return Err(ref_218("growth.fit.design.missing_si_ft"));
            };
            if si_qty.unit != FIA_UNIT_FEET || !si_qty.v.is_finite() || si_qty.v <= 0.0 {
                return Err(ref_218("growth.fit.design.invalid_si_ft"));
            }

            let is_standard_4_5 = matches!(
                stem.meas_protocol.dbh_protocol,
                DbhProtocol::FiaBreastHeight4_5Ft
            );
            let taper_scale_1 = if is_standard_4_5 {
                1.0
            } else {
                match height_rule {
                    HeightChangeRule::ExcludeAndCount => {
                        excluded_height_change_count += 1;
                        continue;
                    }
                    HeightChangeRule::ExplicitCovariate | HeightChangeRule::SeparateStratum => {
                        let card = taper.ok_or_else(|| {
                            ref_113("growth.fit.design.unmapped_height_protocol")
                        })?;
                        card.latent_scale_for(&stem.meas_protocol.dbh_protocol)?
                    }
                }
            };

            row_stems.push((
                stem.cond_id,
                stem.species.0,
                prev_dbh.v.to_bits(),
                dbh.v.to_bits(),
                stem.condition_ba.v.to_bits(),
                GrowthStemRecord {
                    county: row.county,
                    pair_id: row.id,
                    d0_obs_in: prev_dbh.v,
                    d1_obs_in: dbh.v,
                    ba_ft2_ac: stem.condition_ba.v,
                    si_ft: si_qty.v,
                    remper_y,
                    taper_scale_0: 1.0,
                    taper_scale_1,
                    height_changed: !is_standard_4_5,
                },
            ));
        }

        row_stems.sort_by_key(|s| {
            (
                s.0,
                s.1,
                s.2,
                s.3,
                s.4,
                s.5.height_changed,
                s.5.taper_scale_1.to_bits(),
            )
        });
        if !row_stems.is_empty() {
            counties.insert(row.county);
            for (_, _, _, _, _, rec) in row_stems {
                stems.push(rec);
            }
        }
    }

    let counties_u32 = u32::try_from(counties.len())
        .map_err(|_| ref_218("growth.fit.design.county_overflow"))?;

    Ok(GrowthDesign {
        stems,
        pairs: corpus.pairs.len() as u64,
        counties: counties_u32,
        volume_edition: corpus.volume_edition.clone(),
        excluded_height_change_count,
    })
}

/// Build the initially-live [`MortalityDesign`] from an S0 [`FiaPairCorpus`] (`FS-05`).
///
/// - Refuses `717` if `manifest` shares any `lineage` with `corpus`.
/// - Refuses `258` if `manifest` has a different `volume_edition`.
/// - Refuses `218` on any nonpositive `remper_y` or invalid exposure interval.
/// - Excludes `Ingrowth` (`prev_dbh.is_none()`), excludes and counts `CensoringRecord::MissingStatus`.
/// - Canonicalizes pair and stem order for bit-identical invariance under `pairs` permutation.
#[allow(clippy::result_large_err)]
pub fn build_mortality_design(
    corpus: &FiaPairCorpus,
    manifest: Option<&FiaHoldoutManifest>,
) -> Result<MortalityDesign, Refusal> {
    validate_training_input(corpus, manifest)?;

    let mut row_order: Vec<usize> = (0..corpus.pairs.len()).collect();
    row_order.sort_by(|&a, &b| {
        let ra = &corpus.pairs[a];
        let rb = &corpus.pairs[b];
        ra.county.cmp(&rb.county).then_with(|| ra.id.cmp(&rb.id))
    });

    let mut stems = Vec::new();
    let mut counties = BTreeSet::new();
    let mut missing_status_count = 0u64;

    for row_idx in row_order {
        let row = &corpus.pairs[row_idx];
        checked_conditions(row)?;
        let remper_y = row.remper_y.as_f64();

        let mut row_stems = Vec::new();
        for stem in &row.stems {
            // Only initially-live stems (`prev_dbh.is_some()`), excluding `Ingrowth`.
            let Some(prev_dbh) = &stem.prev_dbh else {
                continue;
            };
            if matches!(stem.censoring, CensoringRecord::MissingStatus) {
                missing_status_count += 1;
                continue;
            }
            if prev_dbh.unit != FIA_UNIT_INCHES
                || stem.condition_ba.unit != FIA_UNIT_SQFT_PER_ACRE
            {
                return Err(ref_218("growth.fit.design.mort_stem_units"));
            }
            if !prev_dbh.v.is_finite()
                || prev_dbh.v <= 0.0
                || !stem.condition_ba.v.is_finite()
                || stem.condition_ba.v < 0.0
            {
                return Err(ref_218("growth.fit.design.mort_stem_values"));
            }
            let at_risk_lo_y = stem.at_risk_y.lo().as_f64();
            let at_risk_hi_y = stem.at_risk_y.hi().as_f64();

            let censor_tag: u8 = match stem.censoring {
                CensoringRecord::Uncensored => 0,
                CensoringRecord::IntervalDetected { .. } => 1,
                CensoringRecord::TimedRemoval { .. } => 2,
                CensoringRecord::UntimedRemoval => 3,
                CensoringRecord::MissingStatus => 4,
            };
            row_stems.push((
                stem.cond_id,
                stem.species.0,
                prev_dbh.v.to_bits(),
                stem.condition_ba.v.to_bits(),
                (censor_tag, stem.at_risk_y.into_endpoints()),
                MortalityStemRecord {
                    county: row.county,
                    pair_id: row.id,
                    d0_obs_in: prev_dbh.v,
                    ba_ft2_ac: stem.condition_ba.v,
                    remper_y,
                    at_risk_lo_y,
                    at_risk_hi_y,
                    censoring: stem.censoring,
                },
            ));
        }

        row_stems.sort_by_key(|s| (s.0, s.1, s.2, s.3, s.4));
        if !row_stems.is_empty() {
            counties.insert(row.county);
            for (_, _, _, _, _, rec) in row_stems {
                stems.push(rec);
            }
        }
    }

    let counties_u32 = u32::try_from(counties.len())
        .map_err(|_| ref_218("growth.fit.design.county_overflow"))?;

    Ok(MortalityDesign {
        stems,
        pairs: corpus.pairs.len() as u64,
        counties: counties_u32,
        missing_status_count,
        volume_edition: corpus.volume_edition.clone(),
    })
}

#[cfg(test)]
pub(crate) mod test_fixtures {
    use super::*;
    use fforest_core::data_contract::{
        CauseProtocol, EvalType, FIA_UNIT_TREES_PER_ACRE, FiaEpochEntry, FiaPairCond, FiaPairRow,
        FiaPairTree, FiaSnapshotRef, SpeciesCode, StateCode, StemMeasurementProtocol,
    };
    use fforest_core::ids::{Sha256, SourceId};
    use fforest_core::time::ForestTime;
    use fforest_core::units::{BasisSet, Interval, QtyValue, Ratio, UnknownWhy};

    pub(crate) fn qty(v: f64, unit: fforest_core::units::MeasUnit) -> QtyValue {
        QtyValue {
            v,
            unit,
            bases: BasisSet::new(),
        }
    }

    pub(crate) fn sample_snapshot(state: &str) -> FiaSnapshotRef {
        FiaSnapshotRef {
            state: StateCode::new(state).unwrap(),
            source: SourceId::new("usfs-fiadb-tx").unwrap(),
            release: "2026-01".to_owned(),
            content_sha256: Sha256([0x11; 32]),
        }
    }

    pub(crate) fn sample_protocol(dbh_protocol: DbhProtocol) -> StemMeasurementProtocol {
        StemMeasurementProtocol {
            dbh_protocol,
            uphill_leaning_rule: "fia-v9.3".to_owned(),
            bark_basis: "outside-bark".to_owned(),
            age_ref: "bh".to_owned(),
            measured: true,
        }
    }

    pub(crate) fn sample_survivor(
        d0: f64,
        d1: f64,
        ba: f64,
        remper_tenths: i64,
        dbh_protocol: DbhProtocol,
    ) -> FiaPairTree {
        let r = Ratio::new(remper_tenths, 10).unwrap();
        FiaPairTree {
            species: SpeciesCode(131),
            cond_id: 1,
            prev_dbh: Some(qty(d0, FIA_UNIT_INCHES)),
            dbh: Known::Is(qty(d1, FIA_UNIT_INCHES)),
            prev_ht: Known::Unknown(UnknownWhy::Unrecorded),
            ht: Known::Unknown(UnknownWhy::Unrecorded),
            prev_cr_pct: Known::Is(45),
            tpa: qty(6.018046, FIA_UNIT_TREES_PER_ACRE),
            condition_ba: qty(ba, FIA_UNIT_SQFT_PER_ACRE),
            status: FiaTreeStatus::Survivor,
            at_risk_y: Interval::new(r, r).unwrap(),
            censoring: CensoringRecord::Uncensored,
            cause: CauseProtocol {
                cause_code: Known::Unknown(UnknownWhy::Unrecorded),
                status_edition: "FIADB-v9.3".to_owned(),
            },
            meas_protocol: sample_protocol(dbh_protocol),
        }
    }

    pub(crate) fn sample_row(
        tag: &[u8],
        lineage_tag: &[u8],
        county: &str,
        remper_tenths: i64,
        si: f64,
        stems: Vec<FiaPairTree>,
    ) -> FiaPairRow {
        FiaPairRow {
            id: Digest32::derive("fit/test/row", tag),
            lineage: Digest32::derive("fit/test/lineage", lineage_tag),
            county: Fips::new(county).unwrap(),
            prev_meas_year: 2018,
            meas_year: 2023,
            remper_y: Ratio::new(remper_tenths, 10).unwrap(),
            water_mm_y: Known::Unknown(UnknownWhy::Unrecorded),
            site: Known::Unknown(UnknownWhy::Unrecorded),
            eco_unit: Known::Unknown(UnknownWhy::Unrecorded),
            conds: vec![FiaPairCond {
                cond_id: 1,
                condprop: Ratio::new(1, 1).unwrap(),
                slope_pct: Known::Is(3),
                aspect_deg: Known::Is(180),
                si_ft: Known::Is(qty(si, FIA_UNIT_FEET)),
                stdage_y: Known::Is(18),
                siteclcd: Known::Is(3),
                fortypcd: 161,
                stdorgcd: 1,
                trtcd: [0, 0, 0],
                site_trees: Vec::new(),
            }],
            stems,
        }
    }

    pub(crate) fn sample_corpus(
        volume_edition: &str,
        pairs: Vec<FiaPairRow>,
        holdout: Digest32,
    ) -> FiaPairCorpus {
        FiaPairCorpus::new(
            vec![sample_snapshot("TX")],
            ForestTime::from_micros(1_780_272_000_000_000),
            volume_edition.to_owned(),
            vec![(StateCode::new("TX").unwrap(), EvalType::ExpGrow, 482303)],
            holdout,
            pairs,
        )
        .unwrap()
    }

    pub(crate) fn sample_manifest(
        volume_edition: &str,
        lineage_tags: &[&[u8]],
    ) -> FiaHoldoutManifest {
        let entries = lineage_tags
            .iter()
            .enumerate()
            .map(|(i, lt)| FiaEpochEntry {
                id: Digest32::derive("fit/test/holdout-id", &[i as u8]),
                lineage: Digest32::derive("fit/test/lineage", lt),
                county: Fips::new("48001").unwrap(),
                prev_meas_year: 2018,
                meas_year: 2023,
                water_mm_y: Known::Unknown(UnknownWhy::Unrecorded),
            })
            .collect();
        FiaHoldoutManifest::new(
            vec![sample_snapshot("TX")],
            ForestTime::from_micros(1_780_272_000_000_000),
            volume_edition.to_owned(),
            vec![(StateCode::new("TX").unwrap(), EvalType::ExpGrow, 482303)],
            entries,
        )
        .unwrap()
    }
}

#[cfg(test)]
mod tests {
    use super::test_fixtures::*;
    use super::*;

    fn training_pair(manifest: &FiaHoldoutManifest) -> FiaPairCorpus {
        let row = sample_row(
            b"visit",
            b"training",
            "48001",
            50,
            70.0,
            vec![sample_survivor(
                10.0,
                9.5,
                90.0,
                50,
                DbhProtocol::FiaBreastHeight4_5Ft,
            )],
        );
        sample_corpus("NSVB-2023", vec![row], manifest.manifest_digest)
    }

    #[test]
    fn frozen_holdout_substitution_refused_by_both_designs() {
        let frozen = sample_manifest("NSVB-2023", &[b"held"]);
        let mut train = training_pair(&frozen);
        // Training and held-out evaluations legitimately differ.
        train.evalids[0].2 = 481903;
        let growth =
            |m| build_growth_design(&train, Some(m), None, HeightChangeRule::ExplicitCovariate);
        assert_eq!(growth(&frozen).unwrap().stems.len(), 1);
        assert_eq!(
            build_mortality_design(&train, Some(&frozen))
                .unwrap()
                .stems
                .len(),
            1
        );
        let unrelated = sample_manifest("NSVB-2023", &[b"other"]);
        let mut edited = frozen.clone();
        edited.entries.clear();
        for wrong in [&unrelated, &edited] {
            assert_eq!(growth(wrong).unwrap_err().code(), REF_218);
            assert_eq!(
                build_mortality_design(&train, Some(wrong))
                    .unwrap_err()
                    .code(),
                REF_218
            );
            assert_eq!(
                check_holdout_lineage(&train, wrong).unwrap_err().code(),
                REF_218
            );
        }
        assert_eq!(
            check_candidate_training_lineage(&BTreeSet::new(), &edited)
                .unwrap_err()
                .code(),
            REF_218
        );
    }

    #[test]
    fn frozen_holdout_rejects_another_cut_or_capture() {
        let frozen = sample_manifest("NSVB-2023", &[b"held"]);
        let mut train = training_pair(&frozen);
        train.as_of = fforest_core::time::ForestTime::from_micros(1);
        assert_eq!(
            check_holdout_lineage(&train, &frozen).unwrap_err().code(),
            REF_218
        );
        train.as_of = frozen.train_as_of;
        train.snapshots[0].release = "other".to_owned();
        train.snapshot_sha256 = FiaPairCorpus::compute_snapshot_sha256(&train.snapshots).unwrap();
        train.validate().unwrap();
        assert_eq!(
            check_holdout_lineage(&train, &frozen).unwrap_err().code(),
            REF_258
        );
    }

    #[test]
    fn frozen_holdout_requires_snapshot_evidence() {
        let mut frozen = sample_manifest("NSVB-2023", &[b"held"]);
        frozen.snapshots.clear();
        frozen.snapshot_sha256 = FiaHoldoutManifest::compute_snapshot_sha256(&[]).unwrap();
        frozen.manifest_digest = frozen.compute_manifest_digest().unwrap();
        let mut train = training_pair(&frozen);
        train.snapshots.clear();
        train.snapshot_sha256 = frozen.snapshot_sha256;
        assert_eq!(
            build_mortality_design(&train, Some(&frozen))
                .unwrap_err()
                .code(),
            REF_258
        );
    }

    #[test]
    fn frozen_holdout_rejects_duplicate_and_relabelled_epochs() {
        let mut frozen = sample_manifest("NSVB-2023", &[b"held"]);
        let mut train = training_pair(&frozen);
        train.pairs.push(train.pairs[0].clone());
        assert_eq!(
            check_holdout_lineage(&train, &frozen).unwrap_err().code(),
            REF_218
        );
        train.pairs.pop();
        train.pairs[0].id = frozen.entries[0].id;
        assert_eq!(
            check_holdout_lineage(&train, &frozen).unwrap_err().code(),
            REF_218
        );
        frozen.entries.push(frozen.entries[0].clone());
        frozen.manifest_digest = frozen.compute_manifest_digest().unwrap();
        assert_eq!(
            check_holdout_lineage(&training_pair(&frozen), &frozen)
                .unwrap_err()
                .code(),
            REF_218
        );
    }

    #[test]
    fn heldout_lineage_refuses_717() {
        let manifest = sample_manifest("NSVB-2023", &[b"plot-holdout-1", b"plot-holdout-2"]);

        // Overlapping lineage refuses 717 (exit 3).
        let overlap_row = sample_row(
            b"r1",
            b"plot-holdout-1",
            "48001",
            50,
            70.0,
            vec![sample_survivor(
                10.0,
                11.0,
                90.0,
                50,
                DbhProtocol::FiaBreastHeight4_5Ft,
            )],
        );
        let bad_corpus = sample_corpus("NSVB-2023", vec![overlap_row], manifest.manifest_digest);
        let err = check_holdout_lineage(&bad_corpus, &manifest).unwrap_err();
        assert_eq!(err.code(), REF_717);
        assert_eq!(err.exit().0, 3);
        assert_eq!(
            build_mortality_design(&bad_corpus, Some(&manifest))
                .unwrap_err()
                .code(),
            REF_717
        );
        assert_eq!(
            build_growth_design(
                &bad_corpus,
                Some(&manifest),
                None,
                HeightChangeRule::ExplicitCovariate
            )
            .unwrap_err()
            .code(),
            REF_717
        );

        // Candidate registration check also refuses 717.
        let mut cand_lineages = BTreeSet::new();
        cand_lineages.insert(Digest32::derive("fit/test/lineage", b"plot-holdout-2"));
        assert_eq!(
            check_candidate_training_lineage(&cand_lineages, &manifest)
                .unwrap_err()
                .code(),
            REF_717
        );

        // Disjoint lineage passes.
        let ok_row = sample_row(
            b"r2",
            b"plot-train-only",
            "48001",
            50,
            70.0,
            vec![sample_survivor(
                10.0,
                11.0,
                90.0,
                50,
                DbhProtocol::FiaBreastHeight4_5Ft,
            )],
        );
        let ok_corpus = sample_corpus("NSVB-2023", vec![ok_row], manifest.manifest_digest);
        check_holdout_lineage(&ok_corpus, &manifest).unwrap();
        let design = build_growth_design(
            &ok_corpus,
            Some(&manifest),
            None,
            HeightChangeRule::ExplicitCovariate,
        )
        .unwrap();
        assert_eq!(design.stems.len(), 1);
    }

    #[test]
    fn mixed_volume_edition_refuses_258() {
        let manifest = sample_manifest("NSVB-2023", &[b"holdout-a"]);
        let row = sample_row(
            b"r1",
            b"train-a",
            "48001",
            50,
            70.0,
            vec![sample_survivor(
                10.0,
                11.0,
                90.0,
                50,
                DbhProtocol::FiaBreastHeight4_5Ft,
            )],
        );
        let corpus_old = sample_corpus("LEGACY-VOL-2010", vec![row.clone()], manifest.manifest_digest);
        let corpus_new = sample_corpus("NSVB-2023", vec![row], manifest.manifest_digest);

        // Joining corpus with mismatched manifest edition refuses 258.
        let err = build_growth_design(
            &corpus_old,
            Some(&manifest),
            None,
            HeightChangeRule::ExplicitCovariate,
        )
        .unwrap_err();
        assert_eq!(err.code(), REF_258);
        assert_eq!(err.exit().0, 6);

        // Joining two corpora with different volume_edition refuses 258.
        assert_eq!(
            check_corpora_volume_edition(&[corpus_old, corpus_new.clone()])
                .unwrap_err()
                .code(),
            REF_258
        );

        // Joining corpus with mismatched taper card edition refuses 258.
        let wrong_taper = TaperCard {
            card_ref: CardRef(Digest32::derive("fit/test", b"taper")),
            volume_edition: "LEGACY-VOL-2010".to_owned(),
            reference_height_ft: 4.5,
            slope_per_ft: -0.01,
        }
        .validated()
        .unwrap();
        assert_eq!(
            build_growth_design(
                &corpus_new,
                Some(&manifest),
                Some(&wrong_taper),
                HeightChangeRule::ExplicitCovariate,
            )
            .unwrap_err()
            .code(),
            REF_258
        );
    }

    #[test]
    fn remper_nonpositive_refused() {
        let manifest = sample_manifest("NSVB-2023", &[b"holdout-a"]);
        let row_zero = sample_row(
            b"r0",
            b"train-0",
            "48001",
            0,
            70.0,
            vec![sample_survivor(
                10.0,
                10.5,
                90.0,
                50,
                DbhProtocol::FiaBreastHeight4_5Ft,
            )],
        );
        let row_neg = sample_row(
            b"rn",
            b"train-n",
            "48001",
            -10,
            70.0,
            vec![sample_survivor(
                10.0,
                10.5,
                90.0,
                50,
                DbhProtocol::FiaBreastHeight4_5Ft,
            )],
        );
        let c0 = sample_corpus("NSVB-2023", vec![row_zero], manifest.manifest_digest);
        let cn = sample_corpus("NSVB-2023", vec![row_neg], manifest.manifest_digest);
        assert_eq!(
            build_growth_design(&c0, None, None, HeightChangeRule::ExplicitCovariate)
                .unwrap_err()
                .code(),
            REF_218
        );
        assert_eq!(
            build_growth_design(&cn, None, None, HeightChangeRule::ExplicitCovariate)
                .unwrap_err()
                .code(),
            REF_218
        );
        assert_eq!(build_mortality_design(&c0, None).unwrap_err().code(), REF_218);
    }

    #[test]
    fn unmapped_height_protocol_without_taper_refuses_113() {
        // 5.5 ft = 1.6764 m without a declared taper card refuses 113; with card succeeds at 0.99.
        let h_5_5_ft = DbhProtocol::ExceptionalHeight {
            height_m: qty(5.5 * METRES_PER_FOOT, FIA_UNIT_METRES),
        };
        let row = sample_row(
            b"rh",
            b"train-h",
            "48001",
            50,
            70.0,
            vec![sample_survivor(10.0, 10.9, 90.0, 50, h_5_5_ft)],
        );
        let corpus = sample_corpus("NSVB-2023", vec![row], Digest32([0x22; 32]));
        let err = build_growth_design(
            &corpus,
            None,
            None,
            HeightChangeRule::ExplicitCovariate,
        )
        .unwrap_err();
        assert_eq!(err.code(), REF_113);
        assert_eq!(err.exit().0, 3);

        let taper = TaperCard {
            card_ref: CardRef(Digest32::derive("fit/test", b"taper-55")),
            volume_edition: "NSVB-2023".to_owned(),
            reference_height_ft: 4.5,
            slope_per_ft: -0.01,
        }
        .validated()
        .unwrap();
        let design = build_growth_design(
            &corpus,
            None,
            Some(&taper),
            HeightChangeRule::ExplicitCovariate,
        )
        .unwrap();
        assert_eq!(design.stems.len(), 1);
        assert!(design.stems[0].height_changed);
        assert!((design.stems[0].taper_scale_1 - 0.99).abs() < 1e-12);
    }

    #[test]
    fn fs05_taper_card_normalization() {
        use crate::fit::recovery::{
            CHI2_4_CRIT, Probe, RECOVER_KERNEL_WORD, RecoveryDgp, report,
        };
        use fforest_core::kernelctl::{DeterminismClass, KernelCtl, NeverCancel, WorkBudget};
        use fforest_core::rand::PhiloxKey;
        use fforest_core::time::ForestTime;

        // 1) Same Probe (3) corpus WITHOUT a declared taper card refuses FFOREST-REF-113.
        let corpus0 = RecoveryDgp::new(Probe::Height).simulate(0).unwrap();
        let err = build_growth_design(
            &corpus0,
            None,
            None,
            HeightChangeRule::ExplicitCovariate,
        )
        .unwrap_err();
        assert_eq!(err.code(), REF_113);
        assert_eq!(err.exit().0, 3);

        // 2) With the declared −1%/ft taper card (latent side, ExplicitCovariate), W_g <= 9.7156
        //    holds on at least 9 of replicates 0–9.
        static NC: NeverCancel = NeverCancel;
        let ctl = KernelCtl {
            seed: PhiloxKey {
                seed: 1,
                kernel: RECOVER_KERNEL_WORD,
                tile: 0,
            },
            now: ForestTime::from_micros(1_780_272_000_000_000),
            budget: WorkBudget {
                stand_years: 0,
                solver_iters: 100,
            },
            determinism: DeterminismClass::BitwisePortable,
            cancel: &NC,
        };
        let mut recovered_count = 0usize;
        for r in 0u32..10 {
            let rep = report(Probe::Height, r, &ctl).unwrap();
            assert!(
                rep.growth_fit.converged,
                "height probe rep {r} did not converge"
            );
            if rep.w_g <= CHI2_4_CRIT {
                recovered_count += 1;
            }
        }
        assert!(
            recovered_count >= 9,
            "expected >= 9/10 height-probe reps with W_g <= {CHI2_4_CRIT}, got {recovered_count}"
        );
    }

    #[test]
    fn design_independent_of_pair_order() {
        use crate::fit::MortalityEstimand;
        use crate::fit::contract::ProductionEstimator;
        use crate::fit::eiv::{D0Domain, EivConfig, EndpointLaw, fit_latent_endpoint};
        use crate::fit::mortality::fit_cloglog;
        use fforest_core::data_contract::CensoringRecord;
        use fforest_core::kernelctl::{DeterminismClass, KernelCtl, NeverCancel, WorkBudget};
        use fforest_core::lift::det;
        use fforest_core::rand::{PhiloxKey, draw_u64};
        use fforest_core::time::ForestTime;
        use fforest_core::units::{Interval, Known, Ratio, UnknownWhy};

        // Construct a 6-county, 30-pair corpus with both survivors (incl. nonpositive increments)
        // and interval-detected mortality, then permute `pairs` 64 times via Philox and assert
        // bit-identical GrowthFit and MortalityFit estimates.
        let mut rows = Vec::new();
        let beta = [0.60, 0.85, -0.006, 0.015];
        for i in 0..30usize {
            let county = format!("48{:03}", 1 + (i % 6) * 2);
            let ba = 55.0 + ((i * 11) % 85) as f64;
            let si = 60.0 + ((i * 7) % 24) as f64;
            let remper_tenths = 45 + (i % 3) as i64 * 5;
            let remper_y = (remper_tenths as f64) / 10.0;
            let mut stems = Vec::new();
            for t in 0..4usize {
                let d0 = 6.5 + ((i + t * 3) % 9) as f64;
                let zeta = if (i + t) % 2 == 0 { 0.15 } else { -0.15 };
                let dds = det::exp(
                    beta[0] + beta[1] * det::ln(d0) + beta[2] * ba + beta[3] * si + zeta,
                );
                let d1 = EndpointLaw::RecoverDgp.eval_d1(d0, remper_y, dds);
                let d1_r = (d1 * 10.0).round() / 10.0;
                let mut st = sample_survivor(
                    d0,
                    if t == 3 && i % 5 == 0 { d0 - 0.1 } else { d1_r },
                    ba,
                    remper_tenths,
                    DbhProtocol::FiaBreastHeight4_5Ft,
                );
                if t == 0 && i % 4 == 0 {
                    st.status = FiaTreeStatus::Dead;
                    st.dbh = Known::Unknown(UnknownWhy::Unrecorded);
                    let r = Ratio::new(remper_tenths, 10).unwrap();
                    st.at_risk_y = Interval::new(Ratio::new(0, 1).unwrap(), r).unwrap();
                    st.censoring = CensoringRecord::IntervalDetected {
                        lo_y: Ratio::new(0, 1).unwrap(),
                        hi_y: r,
                    };
                }
                stems.push(st);
            }
            rows.push(sample_row(
                &[i as u8],
                &[i as u8],
                &county,
                remper_tenths,
                si,
                stems,
            ));
        }

        let base_corpus = sample_corpus("NSVB-2023", rows.clone(), Digest32([0x33; 32]));
        let cfg = EivConfig {
            estimator: ProductionEstimator::LatentEndpointEiv {
                meas_sd_in: 0.15,
                rounding_in: 0.1,
            },
            law: EndpointLaw::RecoverDgp,
            d0_domain: D0Domain::RECOVER_DEFAULT,
        };
        static NC: NeverCancel = NeverCancel;
        let ctl = KernelCtl {
            seed: PhiloxKey {
                seed: 7,
                kernel: 1001,
                tile: 0,
            },
            now: ForestTime::from_micros(1_780_272_000_000_000),
            budget: WorkBudget {
                stand_years: 0,
                solver_iters: 100,
            },
            determinism: DeterminismClass::BitwisePortable,
            cancel: &NC,
        };
        let mort_est = MortalityEstimand::IndependentCensoring {
            assumption: "order-invariance check".to_owned(),
        };

        let base_gd =
            build_growth_design(&base_corpus, None, None, HeightChangeRule::ExplicitCovariate)
                .unwrap();
        let base_md = build_mortality_design(&base_corpus, None).unwrap();
        let base_gf = fit_latent_endpoint(&base_gd, &cfg, &ctl).unwrap();
        let base_mf = fit_cloglog(&base_md, &mort_est, &ctl).unwrap();
        assert!(base_gf.converged && base_mf.converged);

        let perm_key = PhiloxKey {
            seed: 0xDEAD_BEEF_CAFE_BABE,
            kernel: 1001,
            tile: 42,
        };
        for case in 0u64..64 {
            let mut permuted = rows.clone();
            // Deterministic Fisher–Yates shuffle driven by Philox.
            for k in (1..permuted.len()).rev() {
                let r = draw_u64(&perm_key, case * 64 + k as u64);
                let j = (r as usize) % (k + 1);
                permuted.swap(k, j);
            }
            let c = sample_corpus("NSVB-2023", permuted, Digest32([0x33; 32]));
            let gd = build_growth_design(&c, None, None, HeightChangeRule::ExplicitCovariate)
                .unwrap();
            let md = build_mortality_design(&c, None).unwrap();
            let gf = fit_latent_endpoint(&gd, &cfg, &ctl).unwrap();
            let mf = fit_cloglog(&md, &mort_est, &ctl).unwrap();

            for idx in 0..4 {
                assert_eq!(
                    gf.beta[idx].to_bits(),
                    base_gf.beta[idx].to_bits(),
                    "case {case} growth beta[{idx}] not bit-identical"
                );
            }
            assert_eq!(gf.sigma_zeta.to_bits(), base_gf.sigma_zeta.to_bits());
            for idx in 0..3 {
                assert_eq!(
                    mf.alpha[idx].to_bits(),
                    base_mf.alpha[idx].to_bits(),
                    "case {case} mortality alpha[{idx}] not bit-identical"
                );
            }
        }
    }
}

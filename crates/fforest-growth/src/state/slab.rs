//! Packed tree lists in canonical (realization, particle, stand, record) order.

#[cfg(test)]
mod batch_tests;

use super::types::{
    ListKey, ORIGIN_BASE_YEAR, ORIGIN_MAX_YEAR, PackedDefect, RecordStage, StandMeta, StandViewMut,
    StateError, VACANT_REC_ID, canon_f32, default_slack, packed_origin_tag,
};
use fforest_core::data_contract::{PackedDamage, SpeciesCode};
use fforest_core::ids::{Digest32, RealizationIdx, StandId, StandSliceRef};
use fforest_core::lift::hash::{ContentHash, DomainHasher};
use fforest_core::refusal::{REF_218, Refusal};
use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct TreeListKey {
    pub realization: u32,
    pub particle: u8,
    pub stand: StandId,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TreeOrigin {
    Planted,
    Natural,
    Ingrowth,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PackedOrigin(u16);

impl PackedOrigin {
    pub fn new(origin: TreeOrigin, cohort: u16) -> Result<Self, SlabError> {
        if cohort >= (1 << 14) {
            return Err(SlabError::CohortOutOfRange(cohort));
        }
        let tag = match origin {
            TreeOrigin::Planted => 0,
            TreeOrigin::Natural => 1,
            TreeOrigin::Ingrowth => 2,
        };
        Ok(Self((tag << 14) | cohort))
    }

    pub fn cohort(self) -> u16 {
        self.0 & 0x3fff
    }

    pub fn origin(self) -> TreeOrigin {
        match self.0 >> 14 {
            0 => TreeOrigin::Planted,
            1 => TreeOrigin::Natural,
            _ => TreeOrigin::Ingrowth,
        }
    }

    /// Raw packed `u16` (`bits 15..=14` = origin tag, `bits 13..=0` = cohort offset).
    pub const fn raw(self) -> u16 {
        self.0
    }

    /// Two-bit origin tag (`0` Planted, `1` Natural, `2` Ingrowth; `3` invalid).
    pub const fn tag_bits(self) -> u16 {
        self.0 >> 14
    }

    /// Decode a raw packed origin, refusing tag `3` with `FFOREST-REF-218` (`B3D-WP-05a-07`).
    #[allow(clippy::result_large_err)]
    pub fn from_raw(raw: u16) -> Result<Self, Refusal> {
        if (raw >> 14) == 3 {
            return Err(
                Refusal::at(REF_218, "growth.state.packed_origin.reserved_tag")
                    .expect("registered REF_218"),
            );
        }
        Ok(Self(raw))
    }

    /// Pack `(origin, calendar_year)` storing `calendar_year - 1900` in bits `13..=0`
    /// (`Planted 2027 = 0x007F`, `Ingrowth 2027 = 0x807F`; `B3D-WP-05a-07`).
    #[allow(clippy::result_large_err)]
    pub fn from_year(origin: TreeOrigin, calendar_year: u16) -> Result<Self, Refusal> {
        if !(ORIGIN_BASE_YEAR..=ORIGIN_MAX_YEAR).contains(&calendar_year) {
            return Err(
                Refusal::at(REF_218, "growth.state.packed_origin.year_range")
                    .expect("registered REF_218"),
            );
        }
        let tag = packed_origin_tag(origin);
        Ok(Self((tag << 14) | (calendar_year - ORIGIN_BASE_YEAR)))
    }

    /// Calendar year `1900 + cohort()` for offsets encoded via [`Self::from_year`].
    pub const fn calendar_year(self) -> u16 {
        ORIGIN_BASE_YEAR + (self.0 & 0x3fff)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TreeRecord {
    pub rec_id: u32,
    pub species: u16,
    pub origin: PackedOrigin,
    pub dbh_in: f32,
    pub ht_ft: f32,
    pub tpa: f32,
    pub cr_pct: u8,
    pub defect: u16,
    pub damage: u32,
}

impl TreeRecord {
    pub(crate) fn slice_digest(records: &[Self]) -> ContentHash {
        let mut h = DomainHasher::new("FFOREST-GROWTH-STAND-RECORDS-1");
        hash_records(records.iter().copied(), &mut h);
        h.finalize()
    }
}

fn hash_records(records: impl ExactSizeIterator<Item = TreeRecord>, h: &mut DomainHasher) {
    h.update(&(records.len() as u32).to_le_bytes());
    for row in records {
        h.update(&row.rec_id.to_le_bytes());
        h.update(&row.species.to_le_bytes());
        h.update(&row.origin.0.to_le_bytes());
        h.update(&row.dbh_in.to_le_bytes());
        h.update(&row.ht_ft.to_le_bytes());
        h.update(&row.tpa.to_le_bytes());
        h.update(&[row.cr_pct]);
        h.update(&row.defect.to_le_bytes());
        h.update(&row.damage.to_le_bytes());
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SlabError {
    DuplicateList(TreeListKey),
    UnknownList(TreeListKey),
    DuplicateRecord(TreeListKey, u32),
    InvalidRecord(TreeListKey, u32, &'static str),
    OpeningChanged(TreeListKey),
    RecordRosterMismatch(TreeListKey),
    CohortOutOfRange(u16),
    TooManyRecords,
}

#[derive(Clone, Debug, PartialEq)]
struct Columns {
    rec_id: Vec<u32>,
    species: Vec<SpeciesCode>,
    origin: Vec<PackedOrigin>,
    dbh_in: Vec<f32>,
    ht_ft: Vec<f32>,
    tpa: Vec<f32>,
    cr_pct: Vec<u8>,
    defect: Vec<PackedDefect>,
    damage: Vec<PackedDamage>,
}

/// Borrowed columns always have the same length and stable record ordering.
#[derive(Clone, Copy)]
pub struct StandView<'a> {
    rec_id: &'a [u32],
    species: &'a [SpeciesCode],
    origin: &'a [PackedOrigin],
    dbh_in: &'a [f32],
    ht_ft: &'a [f32],
    tpa: &'a [f32],
    cr_pct: &'a [u8],
    defect: &'a [PackedDefect],
    damage: &'a [PackedDamage],
}

impl Columns {
    fn with_capacity(n: usize) -> Self {
        Self {
            rec_id: Vec::with_capacity(n),
            species: Vec::with_capacity(n),
            origin: Vec::with_capacity(n),
            dbh_in: Vec::with_capacity(n),
            ht_ft: Vec::with_capacity(n),
            tpa: Vec::with_capacity(n),
            cr_pct: Vec::with_capacity(n),
            defect: Vec::with_capacity(n),
            damage: Vec::with_capacity(n),
        }
    }

    fn push(&mut self, row: TreeRecord) {
        self.rec_id.push(row.rec_id);
        self.species.push(SpeciesCode(row.species));
        self.origin.push(row.origin);
        self.dbh_in.push(row.dbh_in);
        self.ht_ft.push(row.ht_ft);
        self.tpa.push(row.tpa);
        self.cr_pct.push(row.cr_pct);
        self.defect.push(PackedDefect(row.defect));
        self.damage.push(PackedDamage(row.damage));
    }

    fn push_vacant(&mut self, count: usize) {
        self.rec_id.resize(self.rec_id.len() + count, VACANT_REC_ID);
        self.species
            .resize(self.species.len() + count, SpeciesCode(0));
        self.origin
            .resize(self.origin.len() + count, PackedOrigin(0));
        self.dbh_in.resize(self.dbh_in.len() + count, 0.0);
        self.ht_ft.resize(self.ht_ft.len() + count, 0.0);
        self.tpa.resize(self.tpa.len() + count, 0.0);
        self.cr_pct.resize(self.cr_pct.len() + count, 0);
        self.defect
            .resize(self.defect.len() + count, PackedDefect(0));
        self.damage
            .resize(self.damage.len() + count, PackedDamage(0));
    }

    #[allow(clippy::too_many_arguments)]
    fn push_typed(
        &mut self,
        rec_id: u32,
        species: SpeciesCode,
        origin: PackedOrigin,
        dbh_in: f32,
        ht_ft: f32,
        tpa: f32,
        cr_pct: u8,
        defect: PackedDefect,
        damage: PackedDamage,
    ) {
        self.rec_id.push(rec_id);
        self.species.push(species);
        self.origin.push(origin);
        self.dbh_in.push(dbh_in);
        self.ht_ft.push(ht_ft);
        self.tpa.push(tpa);
        self.cr_pct.push(cr_pct);
        self.defect.push(defect);
        self.damage.push(damage);
    }

    fn clear(&mut self) {
        self.rec_id.clear();
        self.species.clear();
        self.origin.clear();
        self.dbh_in.clear();
        self.ht_ft.clear();
        self.tpa.clear();
        self.cr_pct.clear();
        self.defect.clear();
        self.damage.clear();
    }

    fn view(&self, start: usize, end: usize) -> StandView<'_> {
        StandView {
            rec_id: &self.rec_id[start..end],
            species: &self.species[start..end],
            origin: &self.origin[start..end],
            dbh_in: &self.dbh_in[start..end],
            ht_ft: &self.ht_ft[start..end],
            tpa: &self.tpa[start..end],
            cr_pct: &self.cr_pct[start..end],
            defect: &self.defect[start..end],
            damage: &self.damage[start..end],
        }
    }
}

fn live_len(rec_ids: &[u32]) -> usize {
    rec_ids
        .iter()
        .position(|&id| id == VACANT_REC_ID)
        .unwrap_or(rec_ids.len())
}

impl StandView<'_> {
    pub(crate) fn hash_records(&self, h: &mut DomainHasher) {
        hash_records(self.records(), h);
    }

    pub(crate) fn record_digest(&self) -> ContentHash {
        let mut h = DomainHasher::new("FFOREST-GROWTH-STAND-RECORDS-1");
        self.hash_records(&mut h);
        h.finalize()
    }

    pub fn record_ids(&self) -> &[u32] {
        self.rec_id
    }

    pub fn diameters_in(&self) -> &[f32] {
        self.dbh_in
    }

    pub fn heights_ft(&self) -> &[f32] {
        self.ht_ft
    }

    pub fn trees_per_acre(&self) -> &[f32] {
        self.tpa
    }

    pub fn origins(&self) -> &[PackedOrigin] {
        self.origin
    }

    fn row(&self, i: usize) -> TreeRecord {
        TreeRecord {
            rec_id: self.rec_id[i],
            species: self.species[i].0,
            origin: self.origin[i],
            dbh_in: self.dbh_in[i],
            ht_ft: self.ht_ft[i],
            tpa: self.tpa[i],
            cr_pct: self.cr_pct[i],
            defect: self.defect[i].0,
            damage: self.damage[i].0,
        }
    }

    pub fn records(&self) -> impl ExactSizeIterator<Item = TreeRecord> + '_ {
        (0..self.rec_id.len()).map(move |i| self.row(i))
    }

    /// BAL is in record order and excludes *all* records tied at the focal DBH.
    pub fn density(&self) -> StandDensity {
        self.density_in_order(&self.descending_size())
    }

    pub(crate) fn descending_size(&self) -> Vec<usize> {
        let mut by_size: Vec<_> = (0..self.rec_id.len()).collect();
        by_size
            .sort_unstable_by(|&i, &j| self.dbh_in[j].total_cmp(&self.dbh_in[i]).then(i.cmp(&j)));
        by_size
    }

    pub(crate) fn density_in_order(&self, by_size: &[usize]) -> StandDensity {
        let mut result = StandDensity {
            trees_per_acre: 0.0,
            basal_area_ft2_ac: 0.0,
            larger_basal_area_ft2_ac: vec![0.0; by_size.len()],
        };
        for group in by_size.chunk_by(|&i, &j| self.dbh_in[i] == self.dbh_in[j]) {
            let larger = result.basal_area_ft2_ac;
            for &i in group {
                let dbh = f64::from(self.dbh_in[i]);
                let tpa = f64::from(self.tpa[i]);
                result.trees_per_acre += tpa;
                result.larger_basal_area_ft2_ac[i] = larger;
                result.basal_area_ft2_ac += (std::f64::consts::PI / 576.0) * dbh * dbh * tpa;
            }
        }
        result
    }
}

#[derive(Debug, PartialEq)]
pub struct StandDensity {
    pub trees_per_acre: f64,
    pub basal_area_ft2_ac: f64,
    pub larger_basal_area_ft2_ac: Vec<f64>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct WorldTreeSlab {
    keys: Vec<TreeListKey>,
    offsets: Vec<u32>,
    columns: Columns,
}

/// Kernel-owned replacement; public projection reports are not commit inputs.
pub(crate) struct RecordReplacement {
    pub key: TreeListKey,
    pub opening: ContentHash,
    pub records: Vec<TreeRecord>,
}

/// All validation and allocation precede this token. Its exclusive slab borrow
/// prevents a changed opening between validation and the infallible commit.
pub(crate) struct PreparedRecordBatch<'a> {
    slab: &'a mut WorldTreeSlab,
    replacements: Vec<(usize, Vec<TreeRecord>)>,
    closing: Vec<ContentHash>,
}

impl PreparedRecordBatch<'_> {
    /// Digests in canonical list order, ready before any live record is written.
    pub(crate) fn closing(&self) -> &[ContentHash] {
        &self.closing
    }

    /// No allocation, validation, cancellation poll or fallible operation may
    /// follow the first write. Dropping the token instead leaves the slab intact.
    pub(crate) fn commit(self) {
        for (start, records) in self.replacements {
            for (i, row) in records.into_iter().enumerate() {
                let i = start + i;
                self.slab.columns.species[i] = SpeciesCode(row.species);
                self.slab.columns.origin[i] = row.origin;
                self.slab.columns.dbh_in[i] = row.dbh_in;
                self.slab.columns.ht_ft[i] = row.ht_ft;
                self.slab.columns.tpa[i] = row.tpa;
                self.slab.columns.cr_pct[i] = row.cr_pct;
                self.slab.columns.defect[i] = PackedDefect(row.defect);
                self.slab.columns.damage[i] = PackedDamage(row.damage);
            }
        }
    }
}

fn prepare(
    lists: &mut [(TreeListKey, Vec<TreeRecord>)],
    mut count: usize,
) -> Result<usize, SlabError> {
    lists.sort_unstable_by(|a, b| a.0.cmp(&b.0));
    if let Some(pair) = lists.windows(2).find(|p| p[0].0 == p[1].0) {
        return Err(SlabError::DuplicateList(pair[0].0.clone()));
    }
    for (key, rows) in lists {
        count = count
            .checked_add(rows.len())
            .ok_or(SlabError::TooManyRecords)?;
        u32::try_from(count).map_err(|_| SlabError::TooManyRecords)?;
        rows.sort_unstable_by_key(|r| r.rec_id);
        let mut prev = None;
        for row in rows {
            if prev == Some(row.rec_id) {
                return Err(SlabError::DuplicateRecord(key.clone(), row.rec_id));
            }
            prev = Some(row.rec_id);
            for (field, v) in [
                ("dbh_in", &mut row.dbh_in),
                ("ht_ft", &mut row.ht_ft),
                ("tpa", &mut row.tpa),
            ] {
                if !v.is_finite() || *v < 0.0 {
                    return Err(SlabError::InvalidRecord(key.clone(), row.rec_id, field));
                }
                if *v == 0.0 {
                    *v = 0.0; // canonicalize negative zero
                }
            }
            if row.cr_pct > 100 {
                return Err(SlabError::InvalidRecord(key.clone(), row.rec_id, "cr_pct"));
            }
        }
    }
    Ok(count)
}

impl WorldTreeSlab {
    /// Each roster entry is explicit, including a stand with no live records.
    pub fn new(mut lists: Vec<(TreeListKey, Vec<TreeRecord>)>) -> Result<Self, SlabError> {
        let count = prepare(&mut lists, 0)?;
        let mut slab = Self {
            keys: Vec::with_capacity(lists.len()),
            offsets: vec![0],
            columns: Columns::with_capacity(count),
        };
        for (key, records) in lists {
            slab.keys.push(key);
            for row in records {
                slab.columns.push(row);
            }
            slab.offsets.push(slab.columns.rec_id.len() as u32);
        }
        Ok(slab)
    }

    pub fn keys(&self) -> &[TreeListKey] {
        &self.keys
    }

    pub fn stand(&self, key: &TreeListKey) -> Option<StandView<'_>> {
        let index = self.keys.binary_search(key).ok()?;
        Some(self.view_at(index))
    }

    fn view_at(&self, index: usize) -> StandView<'_> {
        let start = self.offsets[index] as usize;
        let cap_end = self.offsets[index + 1] as usize;
        let live = live_len(&self.columns.rec_id[start..cap_end]);
        self.columns.view(start, start + live)
    }

    /// Internal commit for a staged physical step. The complete roster and all
    /// values are checked before the first write; zero-TPA records stay present.
    /// Only the affected list is copied, and offsets and other lists do not move.
    pub(crate) fn replace_records(
        &mut self,
        key: &TreeListKey,
        opening: ContentHash,
        records: Vec<TreeRecord>,
    ) -> Result<ContentHash, SlabError> {
        let staged = self.prepare_record_batch(vec![RecordReplacement {
            key: key.clone(),
            opening,
            records,
        }])?;
        let closing = staged.closing()[0];
        staged.commit();
        Ok(closing)
    }

    /// Validate every affected opening and replacement before exposing a commit
    /// token. Roster equality proves all final column indices are in bounds and
    /// keeps offsets, record identities and unaffected lists unchanged.
    pub(crate) fn prepare_record_batch(
        &mut self,
        mut replacements: Vec<RecordReplacement>,
    ) -> Result<PreparedRecordBatch<'_>, SlabError> {
        replacements.sort_unstable_by(|a, b| a.key.cmp(&b.key));
        if let Some(pair) = replacements.windows(2).find(|p| p[0].key == p[1].key) {
            return Err(SlabError::DuplicateList(pair[0].key.clone()));
        }
        let mut ready = Vec::with_capacity(replacements.len());
        let mut closing = Vec::with_capacity(replacements.len());
        for replacement in replacements {
            let index = self
                .keys
                .binary_search(&replacement.key)
                .map_err(|_| SlabError::UnknownList(replacement.key.clone()))?;
            let prior = self.view_at(index);
            if prior.record_digest() != replacement.opening {
                return Err(SlabError::OpeningChanged(replacement.key));
            }
            let mut list = [(replacement.key, replacement.records)];
            prepare(&mut list, 0)?;
            let [(key, records)] = list;
            if prior
                .record_ids()
                .iter()
                .copied()
                .ne(records.iter().map(|row| row.rec_id))
            {
                return Err(SlabError::RecordRosterMismatch(key));
            }
            closing.push(TreeRecord::slice_digest(&records));
            ready.push((self.offsets[index] as usize, records));
        }
        Ok(PreparedRecordBatch {
            slab: self,
            replacements: ready,
            closing,
        })
    }

    /// Merge new cohorts in one sequential rebuild. A late ID collision leaves
    /// all lists intact, including earlier lists in this batch.
    pub fn add_records(
        &mut self,
        mut additions: Vec<(TreeListKey, Vec<TreeRecord>)>,
    ) -> Result<(), SlabError> {
        let old_count: usize = (0..self.keys.len())
            .map(|i| self.live_count(i as u32).unwrap_or(0))
            .sum();
        let count = prepare(&mut additions, old_count)?;
        for (key, _) in &additions {
            if self.keys.binary_search(key).is_err() {
                return Err(SlabError::UnknownList(key.clone()));
            }
        }
        if count == old_count {
            return Ok(());
        }
        let mut columns = Columns::with_capacity(count);
        let mut offsets = vec![0];
        let mut updates = additions.into_iter().peekable();
        for (index, key) in self.keys.iter().enumerate() {
            let view = self.view_at(index);
            let mut prior = view.records().peekable();
            if updates.peek().is_some_and(|(k, _)| k == key) {
                let (_, fresh) = updates.next().expect("matched next list");
                for row in fresh {
                    while let Some(old) = prior.peek() {
                        match old.rec_id.cmp(&row.rec_id) {
                            Ordering::Less => columns.push(prior.next().expect("peeked record")),
                            Ordering::Equal => {
                                return Err(SlabError::DuplicateRecord(key.clone(), row.rec_id));
                            }
                            Ordering::Greater => break,
                        }
                    }
                    columns.push(row);
                }
            }
            for row in prior {
                columns.push(row);
            }
            offsets.push(columns.rec_id.len() as u32);
        }
        self.columns = columns;
        self.offsets = offsets;
        Ok(())
    }

    /// Local, domain-separated content identity. Includes empty rosters and
    /// packed category codes; excludes capacities and staging history.
    pub fn digest(&self) -> ContentHash {
        let mut h = DomainHasher::new("FFOREST-GROWTH-TREE-SLAB-1");
        h.update(&(self.keys.len() as u64).to_le_bytes());
        for (i, key) in self.keys.iter().enumerate() {
            h.update(&key.realization.to_le_bytes());
            h.update(&[key.particle]);
            let name = key.stand.as_str().as_bytes();
            h.update(&(name.len() as u64).to_le_bytes());
            h.update(name);
            let view = self.view_at(i);
            view.hash_records(&mut h);
        }
        h.finalize()
    }

    /// Empty slab ready to be passed as the `into` destination of [`Self::rebuild`].
    pub fn empty() -> Self {
        Self {
            keys: Vec::new(),
            offsets: vec![0],
            columns: Columns::with_capacity(0),
        }
    }

    /// Construct from strictly canonically ordered `(ListKey, RecordStage)` lists with default
    /// per-list slack `max(1, floor(live / 8))` (`B3D-WP-05a-07`, INV-GROW-17, BD-150).
    pub fn from_lists(lists: Vec<(ListKey, RecordStage)>) -> Result<Self, StateError> {
        Self::from_lists_slack_fn(lists, default_slack)
    }

    /// Construct from strictly canonically ordered lists with a fixed trailing slack per list
    /// (`0` for compact encoding / zero vacant slots).
    pub fn from_lists_with_slack(
        lists: Vec<(ListKey, RecordStage)>,
        slack: usize,
    ) -> Result<Self, StateError> {
        Self::from_lists_slack_fn(lists, |_| slack)
    }

    fn from_lists_slack_fn(
        lists: Vec<(ListKey, RecordStage)>,
        slack_for: impl Fn(usize) -> usize,
    ) -> Result<Self, StateError> {
        let mut prev_key: Option<&ListKey> = None;
        let mut total_cap = 0usize;
        for (li, (key, stage)) in lists.iter().enumerate() {
            if let Some(prev) = prev_key {
                match prev.cmp(key) {
                    Ordering::Less => {}
                    Ordering::Equal => return Err(StateError::DuplicateListKey(key.clone())),
                    Ordering::Greater => {
                        return Err(StateError::NonCanonicalListOrder {
                            prev: prev.clone(),
                            next: key.clone(),
                        });
                    }
                }
            }
            prev_key = Some(key);
            validate_stage(li, stage, true)?;
            let slice_cap = stage
                .len()
                .checked_add(slack_for(stage.len()))
                .ok_or(StateError::RecordCountOverflow)?;
            total_cap = total_cap
                .checked_add(slice_cap)
                .ok_or(StateError::RecordCountOverflow)?;
            u32::try_from(total_cap).map_err(|_| StateError::RecordCountOverflow)?;
        }
        let mut keys = Vec::with_capacity(lists.len());
        let mut offsets = Vec::with_capacity(lists.len() + 1);
        offsets.push(0);
        let mut columns = Columns::with_capacity(total_cap);
        for (key, stage) in lists {
            let live = stage.len();
            let slack = slack_for(live);
            keys.push(TreeListKey {
                realization: key.r.0,
                particle: key.j,
                stand: key.stand,
            });
            for i in 0..live {
                columns.push_typed(
                    stage.rec_id[i],
                    stage.species[i],
                    stage.origin[i],
                    canon_f32(stage.dbh_in[i]),
                    canon_f32(stage.ht_ft[i]),
                    canon_f32(stage.tpa[i]),
                    stage.cr_pct[i],
                    stage.defect[i],
                    stage.damage[i],
                );
            }
            if slack > 0 {
                columns.push_vacant(slack);
            }
            offsets.push(columns.rec_id.len() as u32);
        }
        Ok(Self {
            keys,
            offsets,
            columns,
        })
    }

    /// CSR slice offsets (`len == list_count() + 1`, starts at `0`, monotone nondecreasing,
    /// final entry equals total column capacity including trailing vacant slots).
    pub fn list_offsets(&self) -> &[u32] {
        &self.offsets
    }

    /// Number of tree lists in this slab.
    pub fn list_count(&self) -> usize {
        self.keys.len()
    }

    /// Live record count for `list` (index of first vacant `u32::MAX` slot; `B3D-WP-05a-07`).
    pub fn live_count(&self, list: u32) -> Option<usize> {
        let idx = list as usize;
        let start = *self.offsets.get(idx)? as usize;
        let cap_end = *self.offsets.get(idx + 1)? as usize;
        Some(live_len(&self.columns.rec_id[start..cap_end]))
    }

    /// Raw `rec_id` slice for `list` including any trailing vacant `u32::MAX` slots.
    pub fn raw_rec_ids(&self, list: u32) -> Option<&[u32]> {
        let idx = list as usize;
        let start = *self.offsets.get(idx)? as usize;
        let cap_end = *self.offsets.get(idx + 1)? as usize;
        Some(&self.columns.rec_id[start..cap_end])
    }

    /// Raw `tpa` slice for `list` including any trailing vacant `0.0` slots.
    pub fn raw_tpa(&self, list: u32) -> Option<&[f32]> {
        let idx = list as usize;
        let start = *self.offsets.get(idx)? as usize;
        let cap_end = *self.offsets.get(idx + 1)? as usize;
        Some(&self.columns.tpa[start..cap_end])
    }

    /// Pointer to the start of `list`'s `dbh_in` buffer (for zero-copy borrow verification).
    pub fn dbh_in_ptr(&self, list: u32) -> Option<*const f32> {
        let start = *self.offsets.get(list as usize)? as usize;
        Some(self.columns.dbh_in[start..].as_ptr())
    }

    /// Zero-copy mutable borrow of the live records in `list` (`BD-150`, §14.4).
    /// Slice lengths stay fixed during a step; new cohorts append to `staged`.
    pub fn stand_view_mut<'a>(
        &'a mut self,
        list: u32,
        meta: &'a mut StandMeta,
        staged: &'a mut RecordStage,
    ) -> Result<StandViewMut<'a>, StateError> {
        let idx = list as usize;
        if idx >= self.keys.len() {
            return Err(StateError::UnknownListIndex(list));
        }
        let start = self.offsets[idx] as usize;
        let cap_end = self.offsets[idx + 1] as usize;
        let live = live_len(&self.columns.rec_id[start..cap_end]);
        let end = start + live;
        Ok(StandViewMut {
            meta,
            rec_id: &self.columns.rec_id[start..end],
            species: &self.columns.species[start..end],
            origin: &self.columns.origin[start..end],
            dbh_in: &mut self.columns.dbh_in[start..end],
            ht_ft: &mut self.columns.ht_ft[start..end],
            tpa: &mut self.columns.tpa[start..end],
            cr_pct: &mut self.columns.cr_pct[start..end],
            defect: &mut self.columns.defect[start..end],
            damage: &mut self.columns.damage[start..end],
            staged,
        })
    }

    /// Sequential one-pass rebuild into a second buffer `into`, merging `staged` additions and
    /// dropping only records explicitly listed in `removed` (`tpa == 0` stays live unless listed;
    /// `ADR-GROW-12`, `INV-GROW-17`, `BD-150`). Uses [`default_slack`] on `into`.
    pub fn rebuild(
        &self,
        staged: &[(u32, RecordStage)],
        removed: &[(u32, u32)],
        into: &mut WorldTreeSlab,
    ) -> Result<(), StateError> {
        self.rebuild_with_slack_fn(staged, removed, into, default_slack)
    }

    /// Like [`Self::rebuild`] with an explicit fixed trailing slack per list.
    pub fn rebuild_with_slack(
        &self,
        staged: &[(u32, RecordStage)],
        removed: &[(u32, u32)],
        into: &mut WorldTreeSlab,
        slack: usize,
    ) -> Result<(), StateError> {
        self.rebuild_with_slack_fn(staged, removed, into, |_| slack)
    }

    fn rebuild_with_slack_fn(
        &self,
        staged: &[(u32, RecordStage)],
        removed: &[(u32, u32)],
        into: &mut WorldTreeSlab,
        slack_for: impl Fn(usize) -> usize,
    ) -> Result<(), StateError> {
        let mut removals: BTreeMap<usize, BTreeSet<u32>> = BTreeMap::new();
        for &(list, rec_id) in removed {
            let idx = list as usize;
            if idx >= self.keys.len() {
                return Err(StateError::UnknownListIndex(list));
            }
            removals.entry(idx).or_default().insert(rec_id);
        }

        // Group staged records by list index and sort by rec_id, rejecting duplicate rec_ids.
        let mut additions: BTreeMap<usize, Vec<(u32, usize, usize)>> = BTreeMap::new();
        for (si, (list, stage)) in staged.iter().enumerate() {
            let idx = *list as usize;
            if idx >= self.keys.len() {
                return Err(StateError::UnknownListIndex(*list));
            }
            validate_stage(idx, stage, false)?;
            let entry = additions.entry(idx).or_default();
            for (ri, &id) in stage.rec_id.iter().enumerate() {
                entry.push((id, si, ri));
            }
        }
        for (&idx, rows) in &mut additions {
            rows.sort_by_key(|&(id, _, _)| id);
            if let Some(pair) = rows.windows(2).find(|w| w[0].0 == w[1].0) {
                return Err(StateError::DuplicateRecordId {
                    list: idx,
                    rec_id: pair[0].0,
                });
            }
        }

        // Pre-validate total capacity and collisions against surviving live records so `into` is
        // untouched on error.
        let mut total_cap = 0usize;
        for idx in 0..self.keys.len() {
            let start = self.offsets[idx] as usize;
            let cap_end = self.offsets[idx + 1] as usize;
            let live = live_len(&self.columns.rec_id[start..cap_end]);
            let rem = removals.get(&idx);
            let add = additions.get(&idx);
            let mut surviving = 0usize;
            for &id in &self.columns.rec_id[start..start + live] {
                if rem.is_some_and(|set| set.contains(&id)) {
                    continue;
                }
                if add.is_some_and(|rows| rows.binary_search_by_key(&id, |r| r.0).is_ok()) {
                    return Err(StateError::DuplicateRecordId {
                        list: idx,
                        rec_id: id,
                    });
                }
                surviving += 1;
            }
            let added_len = add.map_or(0, Vec::len);
            let new_live = surviving
                .checked_add(added_len)
                .ok_or(StateError::RecordCountOverflow)?;
            let new_cap = new_live
                .checked_add(slack_for(new_live))
                .ok_or(StateError::RecordCountOverflow)?;
            total_cap = total_cap
                .checked_add(new_cap)
                .ok_or(StateError::RecordCountOverflow)?;
            u32::try_from(total_cap).map_err(|_| StateError::RecordCountOverflow)?;
        }

        // One sequential write pass into `into`'s buffers.
        into.keys.clear();
        into.keys.extend(self.keys.iter().cloned());
        into.offsets.clear();
        into.offsets.reserve(self.keys.len() + 1);
        into.offsets.push(0);
        into.columns.clear();

        for idx in 0..self.keys.len() {
            let start = self.offsets[idx] as usize;
            let cap_end = self.offsets[idx + 1] as usize;
            let live = live_len(&self.columns.rec_id[start..cap_end]);
            let rem = removals.get(&idx);
            let add_rows = additions.get(&idx).map_or(&[][..], Vec::as_slice);
            let mut old_i = start;
            let old_end = start + live;
            let mut add_i = 0usize;
            let written_before = into.columns.rec_id.len();

            while old_i < old_end || add_i < add_rows.len() {
                if old_i < old_end && rem.is_some_and(|s| s.contains(&self.columns.rec_id[old_i])) {
                    old_i += 1;
                    continue;
                }
                let take_old = match (old_i < old_end, add_i < add_rows.len()) {
                    (true, false) => true,
                    (false, true) => false,
                    (true, true) => self.columns.rec_id[old_i] < add_rows[add_i].0,
                    (false, false) => unreachable!(),
                };
                if take_old {
                    into.columns.push_typed(
                        self.columns.rec_id[old_i],
                        self.columns.species[old_i],
                        self.columns.origin[old_i],
                        canon_f32(self.columns.dbh_in[old_i]),
                        canon_f32(self.columns.ht_ft[old_i]),
                        canon_f32(self.columns.tpa[old_i]),
                        self.columns.cr_pct[old_i],
                        self.columns.defect[old_i],
                        self.columns.damage[old_i],
                    );
                    old_i += 1;
                } else {
                    let (_, si, ri) = add_rows[add_i];
                    let st = &staged[si].1;
                    into.columns.push_typed(
                        st.rec_id[ri],
                        st.species[ri],
                        st.origin[ri],
                        canon_f32(st.dbh_in[ri]),
                        canon_f32(st.ht_ft[ri]),
                        canon_f32(st.tpa[ri]),
                        st.cr_pct[ri],
                        st.defect[ri],
                        st.damage[ri],
                    );
                    add_i += 1;
                }
            }
            let new_live = into.columns.rec_id.len() - written_before;
            let slack = slack_for(new_live);
            if slack > 0 {
                into.columns.push_vacant(slack);
            }
            into.offsets.push(into.columns.rec_id.len() as u32);
        }
        Ok(())
    }

    /// Try inserting `staged` into `list`'s existing trailing slack in place without reallocating;
    /// returns `Ok(true)` if it fit (keeping canonical `rec_id` order), `Ok(false)` if a
    /// [`Self::rebuild`] into a second buffer is required (`ADR-GROW-12`).
    pub fn try_merge_in_slack(
        &mut self,
        list: u32,
        staged: &RecordStage,
    ) -> Result<bool, StateError> {
        let idx = list as usize;
        if idx >= self.keys.len() {
            return Err(StateError::UnknownListIndex(list));
        }
        validate_stage(idx, staged, false)?;
        if staged.is_empty() {
            return Ok(true);
        }
        let start = self.offsets[idx] as usize;
        let cap_end = self.offsets[idx + 1] as usize;
        let cap = cap_end - start;
        let live = live_len(&self.columns.rec_id[start..cap_end]);
        let new_live = live
            .checked_add(staged.len())
            .ok_or(StateError::RecordCountOverflow)?;
        if new_live > cap {
            return Ok(false);
        }
        let mut merged = Vec::with_capacity(new_live);
        for i in start..start + live {
            merged.push((
                self.columns.rec_id[i],
                self.columns.species[i],
                self.columns.origin[i],
                canon_f32(self.columns.dbh_in[i]),
                canon_f32(self.columns.ht_ft[i]),
                canon_f32(self.columns.tpa[i]),
                self.columns.cr_pct[i],
                self.columns.defect[i],
                self.columns.damage[i],
            ));
        }
        for i in 0..staged.len() {
            merged.push((
                staged.rec_id[i],
                staged.species[i],
                staged.origin[i],
                canon_f32(staged.dbh_in[i]),
                canon_f32(staged.ht_ft[i]),
                canon_f32(staged.tpa[i]),
                staged.cr_pct[i],
                staged.defect[i],
                staged.damage[i],
            ));
        }
        merged.sort_by_key(|r| r.0);
        if let Some(pair) = merged.windows(2).find(|w| w[0].0 == w[1].0) {
            return Err(StateError::DuplicateRecordId {
                list: idx,
                rec_id: pair[0].0,
            });
        }
        for (k, r) in merged.into_iter().enumerate() {
            let dst = start + k;
            self.columns.rec_id[dst] = r.0;
            self.columns.species[dst] = r.1;
            self.columns.origin[dst] = r.2;
            self.columns.dbh_in[dst] = r.3;
            self.columns.ht_ft[dst] = r.4;
            self.columns.tpa[dst] = r.5;
            self.columns.cr_pct[dst] = r.6;
            self.columns.defect[dst] = r.7;
            self.columns.damage[dst] = r.8;
        }
        Ok(true)
    }

    /// Encode this slab using the frozen `WorldTreeSlab` v1 binary layout (`B3D-WP-05a-06`):
    /// `u16le` version `1`, `u32le` list count, then per list in canonical `(r, j, stand)` order:
    /// `u32le r`, `u8 j`, `u32le stand_len + utf8`, `u32le live`, followed by the 9 live-record
    /// columns (`rec_id`, `species`, `origin`, `dbh_in`, `ht_ft`, `tpa`, `cr_pct`, `defect`,
    /// `damage`). Offsets, vacant slots, and capacity are omitted; `-0.0` normalizes to `+0.0`;
    /// non-finite floats or invalid tag `3` refuse `FFOREST-REF-218` (exit 8).
    #[allow(clippy::result_large_err)]
    pub fn encode_v1(&self) -> Result<Vec<u8>, Refusal> {
        let list_count = u32::try_from(self.keys.len())
            .map_err(|_| refusal_218("growth.state.v1.list_count"))?;
        let mut out = Vec::new();
        out.extend_from_slice(&1u16.to_le_bytes());
        out.extend_from_slice(&list_count.to_le_bytes());
        for idx in 0..self.keys.len() {
            self.encode_list_v1(idx, &mut out)?;
        }
        Ok(out)
    }

    /// Encode one list using the one-list `WorldTreeSlab` v1 binary layout (`B3D-WP-05a-06`).
    #[allow(clippy::result_large_err)]
    pub fn encode_single_list_v1(&self, list: u32) -> Result<Vec<u8>, Refusal> {
        let idx = list as usize;
        if idx >= self.keys.len() {
            return Err(refusal_218("growth.state.v1.list_index"));
        }
        let mut out = Vec::new();
        out.extend_from_slice(&1u16.to_le_bytes());
        out.extend_from_slice(&1u32.to_le_bytes());
        self.encode_list_v1(idx, &mut out)?;
        Ok(out)
    }

    #[allow(clippy::result_large_err)]
    fn encode_list_v1(&self, idx: usize, out: &mut Vec<u8>) -> Result<(), Refusal> {
        let key = &self.keys[idx];
        let start = self.offsets[idx] as usize;
        let cap_end = self.offsets[idx + 1] as usize;
        let live = live_len(&self.columns.rec_id[start..cap_end]);
        let end = start + live;
        let stand_bytes = key.stand.as_str().as_bytes();
        let stand_len = u32::try_from(stand_bytes.len())
            .map_err(|_| refusal_218("growth.state.v1.stand_len"))?;
        let live_u32 =
            u32::try_from(live).map_err(|_| refusal_218("growth.state.v1.live_count"))?;

        out.extend_from_slice(&key.realization.to_le_bytes());
        out.push(key.particle);
        out.extend_from_slice(&stand_len.to_le_bytes());
        out.extend_from_slice(stand_bytes);
        out.extend_from_slice(&live_u32.to_le_bytes());

        for &id in &self.columns.rec_id[start..end] {
            if id == VACANT_REC_ID {
                return Err(refusal_218("growth.state.v1.vacant_in_live"));
            }
            out.extend_from_slice(&id.to_le_bytes());
        }
        for &sp in &self.columns.species[start..end] {
            out.extend_from_slice(&sp.0.to_le_bytes());
        }
        for &orig in &self.columns.origin[start..end] {
            if orig.tag_bits() == 3 {
                return Err(refusal_218("growth.state.v1.origin_tag"));
            }
            out.extend_from_slice(&orig.0.to_le_bytes());
        }
        for (slice, loc) in [
            (&self.columns.dbh_in[start..end], "growth.state.v1.dbh_in"),
            (&self.columns.ht_ft[start..end], "growth.state.v1.ht_ft"),
            (&self.columns.tpa[start..end], "growth.state.v1.tpa"),
        ] {
            for &v in slice {
                if !v.is_finite() || v < 0.0 {
                    return Err(refusal_218(loc));
                }
                out.extend_from_slice(&canon_f32(v).to_bits().to_le_bytes());
            }
        }
        for &cr in &self.columns.cr_pct[start..end] {
            if cr > 100 {
                return Err(refusal_218("growth.state.v1.cr_pct"));
            }
            out.push(cr);
        }
        for &def in &self.columns.defect[start..end] {
            out.extend_from_slice(&def.0.to_le_bytes());
        }
        for &dmg in &self.columns.damage[start..end] {
            out.extend_from_slice(&dmg.0.to_le_bytes());
        }
        Ok(())
    }

    /// Decode a `WorldTreeSlab` v1 buffer with **no slack** (`B3D-WP-05a-06`).
    /// Unknown version, short or trailing bytes, invalid UTF-8 / `StandId`, tag `3` origin,
    /// non-finite/negative floats, `cr_pct > 100`, or non-canonical ordering refuse
    /// `FFOREST-REF-218` (exit 8).
    #[allow(clippy::result_large_err)]
    pub fn decode_v1(bytes: &[u8]) -> Result<Self, Refusal> {
        let mut cursor = 0usize;
        let take = |c: &mut usize, n: usize| -> Result<&[u8], Refusal> {
            let end = c
                .checked_add(n)
                .ok_or_else(|| refusal_218("growth.state.v1.truncated"))?;
            let slice = bytes
                .get(*c..end)
                .ok_or_else(|| refusal_218("growth.state.v1.truncated"))?;
            *c = end;
            Ok(slice)
        };
        let version = u16::from_le_bytes(take(&mut cursor, 2)?.try_into().expect("2"));
        if version != 1 {
            return Err(refusal_218("growth.state.v1.version"));
        }
        let list_count = u32::from_le_bytes(take(&mut cursor, 4)?.try_into().expect("4")) as usize;
        // Minimum bytes per list header = 4 (r) + 1 (j) + 4 (stand_len) + 4 (live) = 13.
        if list_count.saturating_mul(13) > bytes.len().saturating_sub(cursor) {
            return Err(refusal_218("growth.state.v1.truncated"));
        }
        let mut lists = Vec::with_capacity(list_count);
        for _ in 0..list_count {
            let r = u32::from_le_bytes(take(&mut cursor, 4)?.try_into().expect("4"));
            let j = take(&mut cursor, 1)?[0];
            let stand_len =
                u32::from_le_bytes(take(&mut cursor, 4)?.try_into().expect("4")) as usize;
            let stand_raw = take(&mut cursor, stand_len)?;
            let stand_str = std::str::from_utf8(stand_raw)
                .map_err(|_| refusal_218("growth.state.v1.stand_utf8"))?;
            let stand = StandId::new(stand_str)
                .map_err(|_| refusal_218("growth.state.v1.stand_id"))?;
            let live = u32::from_le_bytes(take(&mut cursor, 4)?.try_into().expect("4")) as usize;
            // Each live record consumes exactly 27 bytes across the 9 columns.
            if live.saturating_mul(27) > bytes.len().saturating_sub(cursor) {
                return Err(refusal_218("growth.state.v1.truncated"));
            }
            let mut stage = RecordStage::with_capacity(live);
            for _ in 0..live {
                stage
                    .rec_id
                    .push(u32::from_le_bytes(take(&mut cursor, 4)?.try_into().expect("4")));
            }
            for _ in 0..live {
                stage.species.push(SpeciesCode(u16::from_le_bytes(
                    take(&mut cursor, 2)?.try_into().expect("2"),
                )));
            }
            for _ in 0..live {
                let raw = u16::from_le_bytes(take(&mut cursor, 2)?.try_into().expect("2"));
                stage.origin.push(PackedOrigin::from_raw(raw)?);
            }
            for _ in 0..live {
                let v = f32::from_bits(u32::from_le_bytes(
                    take(&mut cursor, 4)?.try_into().expect("4"),
                ));
                if !v.is_finite() || v < 0.0 {
                    return Err(refusal_218("growth.state.v1.dbh_in"));
                }
                stage.dbh_in.push(canon_f32(v));
            }
            for _ in 0..live {
                let v = f32::from_bits(u32::from_le_bytes(
                    take(&mut cursor, 4)?.try_into().expect("4"),
                ));
                if !v.is_finite() || v < 0.0 {
                    return Err(refusal_218("growth.state.v1.ht_ft"));
                }
                stage.ht_ft.push(canon_f32(v));
            }
            for _ in 0..live {
                let v = f32::from_bits(u32::from_le_bytes(
                    take(&mut cursor, 4)?.try_into().expect("4"),
                ));
                if !v.is_finite() || v < 0.0 {
                    return Err(refusal_218("growth.state.v1.tpa"));
                }
                stage.tpa.push(canon_f32(v));
            }
            for &cr in take(&mut cursor, live)? {
                if cr > 100 {
                    return Err(refusal_218("growth.state.v1.cr_pct"));
                }
                stage.cr_pct.push(cr);
            }
            for _ in 0..live {
                stage.defect.push(PackedDefect(u16::from_le_bytes(
                    take(&mut cursor, 2)?.try_into().expect("2"),
                )));
            }
            for _ in 0..live {
                stage.damage.push(PackedDamage(u32::from_le_bytes(
                    take(&mut cursor, 4)?.try_into().expect("4"),
                )));
            }
            lists.push((
                ListKey {
                    r: RealizationIdx(r),
                    j,
                    stand,
                },
                stage,
            ));
        }
        if cursor != bytes.len() {
            return Err(refusal_218("growth.state.v1.trailing"));
        }
        Self::from_lists_with_slack(lists, 0).map_err(|e| e.to_refusal())
    }

    /// Canonical BLAKE3 `derive_key("WorldTreeSlab")` digest over the v1 binary encoding
    /// (`B3D-WP-05a-06`, `INV-GROW-17`). Ignores slack, offsets, and rebuild history.
    #[allow(clippy::result_large_err)]
    pub fn digest_v1(&self) -> Result<Digest32, Refusal> {
        Ok(Digest32::derive("WorldTreeSlab", &self.encode_v1()?))
    }

    /// Canonical `StandSliceRef` = `derive_key("WorldTreeSlab")` over the one-list v1 encoding
    /// of `list` (`B3D-WP-05a-06`, §15.4 `RegimeColumn.terminal_state`).
    #[allow(clippy::result_large_err)]
    pub fn slice_digest(&self, list: u32) -> Result<StandSliceRef, Refusal> {
        Ok(StandSliceRef(Digest32::derive(
            "WorldTreeSlab",
            &self.encode_single_list_v1(list)?,
        )))
    }
}

fn refusal_218(locator: &str) -> Refusal {
    Refusal::at(REF_218, locator).expect("registered REF_218")
}

fn validate_stage(
    list: usize,
    stage: &RecordStage,
    require_sorted: bool,
) -> Result<(), StateError> {
    validate_view(list, stage_view(stage), require_sorted)
}

fn stage_view(stage: &RecordStage) -> StandView<'_> {
    StandView {
        rec_id: &stage.rec_id,
        species: &stage.species,
        origin: &stage.origin,
        dbh_in: &stage.dbh_in,
        ht_ft: &stage.ht_ft,
        tpa: &stage.tpa,
        cr_pct: &stage.cr_pct,
        defect: &stage.defect,
        damage: &stage.damage,
    }
}

impl StandViewMut<'_> {
    /// The complete stand a rebuild would observe before any explicit drops.
    /// Zero-weight rows retain their identity. Check both rosters without
    /// changing the addition order in the caller's stage.
    pub(crate) fn closing_records(&self) -> Result<Vec<TreeRecord>, StateError> {
        let live = StandView {
            rec_id: self.rec_id,
            species: self.species,
            origin: self.origin,
            dbh_in: self.dbh_in,
            ht_ft: self.ht_ft,
            tpa: self.tpa,
            cr_pct: self.cr_pct,
            defect: self.defect,
            damage: self.damage,
        };
        let pending = stage_view(self.staged);
        validate_view(0, live, true)?;
        validate_view(0, pending, false)?;
        let mut records: Vec<_> = live.records().chain(pending.records()).collect();
        if !self.staged.is_empty() {
            records.sort_unstable_by_key(|r| r.rec_id);
            if let Some(pair) = records.windows(2).find(|p| p[0].rec_id == p[1].rec_id) {
                return Err(StateError::DuplicateRecordId {
                    list: 0,
                    rec_id: pair[0].rec_id,
                });
            }
        }
        Ok(records)
    }
}

fn validate_view(
    list: usize,
    stage: StandView<'_>,
    require_sorted: bool,
) -> Result<(), StateError> {
    let n = stage.rec_id.len();
    if stage.species.len() != n
        || stage.origin.len() != n
        || stage.dbh_in.len() != n
        || stage.ht_ft.len() != n
        || stage.tpa.len() != n
        || stage.cr_pct.len() != n
        || stage.defect.len() != n
        || stage.damage.len() != n
    {
        return Err(StateError::ColumnLengthMismatch);
    }
    let mut prev: Option<u32> = None;
    for i in 0..n {
        let id = stage.rec_id[i];
        if id == VACANT_REC_ID {
            return Err(StateError::ReservedVacantRecId { list });
        }
        if require_sorted && let Some(p) = prev {
            match p.cmp(&id) {
                Ordering::Less => {}
                Ordering::Equal => {
                    return Err(StateError::DuplicateRecordId { list, rec_id: id });
                }
                Ordering::Greater => {
                    return Err(StateError::NonCanonicalRecordOrder {
                        list,
                        prev: p,
                        next: id,
                    });
                }
            }
        }
        prev = Some(id);
        if stage.origin[i].tag_bits() == 3 {
            return Err(StateError::InvalidOriginTag(stage.origin[i].raw()));
        }
        for (field, v) in [
            ("dbh_in", stage.dbh_in[i]),
            ("ht_ft", stage.ht_ft[i]),
            ("tpa", stage.tpa[i]),
        ] {
            if !v.is_finite() {
                return Err(StateError::NonFiniteValue {
                    list,
                    rec_id: id,
                    field,
                });
            }
            if v < 0.0 {
                return Err(StateError::NegativeValue {
                    list,
                    rec_id: id,
                    field,
                });
            }
        }
        if stage.cr_pct[i] > 100 {
            return Err(StateError::InvalidCrownRatio {
                list,
                rec_id: id,
                cr_pct: stage.cr_pct[i],
            });
        }
    }
    Ok(())
}

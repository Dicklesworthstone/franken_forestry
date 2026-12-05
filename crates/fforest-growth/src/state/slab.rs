//! Packed tree lists in canonical (realization, particle, stand, record) order.

#[cfg(test)]
mod batch_tests;

use fforest_core::ids::StandId;
use fforest_core::lift::hash::{ContentHash, DomainHasher};
use std::cmp::Ordering;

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

struct Columns {
    rec_id: Vec<u32>,
    species: Vec<u16>,
    origin: Vec<PackedOrigin>,
    dbh_in: Vec<f32>,
    ht_ft: Vec<f32>,
    tpa: Vec<f32>,
    cr_pct: Vec<u8>,
    defect: Vec<u16>,
    damage: Vec<u32>,
}

/// Borrowed columns always have the same length and stable record ordering.
#[derive(Clone, Copy)]
pub struct StandView<'a> {
    rec_id: &'a [u32],
    species: &'a [u16],
    origin: &'a [PackedOrigin],
    dbh_in: &'a [f32],
    ht_ft: &'a [f32],
    tpa: &'a [f32],
    cr_pct: &'a [u8],
    defect: &'a [u16],
    damage: &'a [u32],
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
        self.species.push(row.species);
        self.origin.push(row.origin);
        self.dbh_in.push(row.dbh_in);
        self.ht_ft.push(row.ht_ft);
        self.tpa.push(row.tpa);
        self.cr_pct.push(row.cr_pct);
        self.defect.push(row.defect);
        self.damage.push(row.damage);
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

    fn row(&self, i: usize) -> TreeRecord {
        TreeRecord {
            rec_id: self.rec_id[i],
            species: self.species[i],
            origin: self.origin[i],
            dbh_in: self.dbh_in[i],
            ht_ft: self.ht_ft[i],
            tpa: self.tpa[i],
            cr_pct: self.cr_pct[i],
            defect: self.defect[i],
            damage: self.damage[i],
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
                self.slab.columns.species[i] = row.species;
                self.slab.columns.origin[i] = row.origin;
                self.slab.columns.dbh_in[i] = row.dbh_in;
                self.slab.columns.ht_ft[i] = row.ht_ft;
                self.slab.columns.tpa[i] = row.tpa;
                self.slab.columns.cr_pct[i] = row.cr_pct;
                self.slab.columns.defect[i] = row.defect;
                self.slab.columns.damage[i] = row.damage;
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
        self.columns.view(
            self.offsets[index] as usize,
            self.offsets[index + 1] as usize,
        )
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
        let old_count = self.columns.rec_id.len();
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
}

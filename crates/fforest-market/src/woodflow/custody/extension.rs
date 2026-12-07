//! Checked cumulative custody across an already closed physical boundary.

use super::*;

struct ComparisonBudget {
    limit: u64,
    used: u64,
}

impl ComparisonBudget {
    fn new(limit: u64) -> Result<Self, HaulError> {
        WorkBudget::new(limit)?;
        Ok(Self { limit, used: 0 })
    }

    fn charge(&mut self, count: usize) -> Result<(), HaulError> {
        self.used = self
            .used
            .checked_add(count as u64)
            .filter(|used| *used <= self.limit)
            .ok_or_else(|| limit("custody.extension.work"))?;
        Ok(())
    }

    fn lot(&mut self, lot: &CustodyLot) -> Result<(), HaulError> {
        self.charge(1 + lot.cohorts.len() + lot.tickets.len())
    }

    fn event(&mut self, event: &CustodyEvent) -> Result<(), HaulError> {
        self.charge(1)?;
        match &event.action {
            CustodyAction::Split { children, .. } => {
                self.charge(children.len())?;
                for child in children {
                    self.charge(child.cohorts.as_ref().map_or(0, Vec::len))?;
                }
            }
            CustodyAction::Merge { lots, .. } => self.charge(lots.len())?,
            _ => {}
        }
        Ok(())
    }

    fn receipt(&mut self, bytes: &[u8]) -> Result<(), HaulError> {
        self.charge(1 + bytes.len().div_ceil(64))
    }
}

fn changed(field: &str, detail: &str) -> HaulError {
    HaulError::new(218, field, detail)
}

impl CustodyState {
    /// Check an immutable cumulative continuation after `previous.at()`.
    /// Every original source, ingress fence, event, exit and retired identity
    /// survives exactly. New physical effects must occur strictly after the
    /// closed boundary; every new origin must enter through a checked harvest
    /// adapter, so reseeding a later opening cannot introduce extra stock.
    ///
    /// Private construction and the adapters' per-origin conservation make the
    /// retained origin/history prefixes a physical ancestry proof. This does
    /// not establish ownership, route authority or independent-root uniqueness.
    /// No state is changed, and its canonical bytes remain unchanged.
    ///
    /// Returns comparison work: custody rows, nested cohort/ticket/child rows,
    /// and 64-byte blocks of retained ingress records. Existing constructor
    /// limits bound each row and record; exhaustion refuses without a result.
    pub fn check_replay_extension(
        &self,
        previous: &Self,
        work_limit: u64,
    ) -> Result<u64, HaulError> {
        let mut work = ComparisonBudget::new(work_limit)?;
        work.charge(1)?;
        if self.context.world != previous.context.world {
            return Err(world_error());
        }
        if self.context != previous.context {
            return Err(HaulError::new(
                107,
                "custody.extension.context",
                "continuation changed the complete physical quantity coordinate",
            ));
        }
        if self.at < previous.at || self.as_of < previous.as_of {
            return Err(HaulError::new(
                210,
                "custody.extension.time",
                "physical and availability boundaries cannot move backwards",
            ));
        }
        if evidence::meet(&self.evidence, &previous.evidence) != self.evidence {
            return Err(changed(
                "custody.extension.evidence",
                "continuation cannot strengthen its inherited evidence",
            ));
        }
        if self.history.len() < previous.history.len() || self.exits.len() < previous.exits.len() {
            return Err(changed(
                "custody.extension.history",
                "continuation omitted an original custody event or exit",
            ));
        }
        for (old, new) in previous.history.iter().zip(&self.history) {
            work.event(old)?;
            work.event(new)?;
            if old != new {
                return Err(changed(
                    "custody.extension.history",
                    "continuation must retain the complete original event prefix",
                ));
            }
        }
        for event in &self.history[previous.history.len()..] {
            work.event(event)?;
            if event.at <= previous.at {
                return Err(HaulError::new(
                    210,
                    "custody.extension.event",
                    "new custody events must occur strictly after the closed boundary",
                ));
            }
        }
        for (old, new) in previous.exits.iter().zip(&self.exits) {
            work.lot(&old.lot)?;
            work.lot(&new.lot)?;
            if old != new {
                return Err(changed(
                    "custody.extension.exits",
                    "continuation changed an original delivered or disposed exit",
                ));
            }
        }
        for id in &previous.seen_lots {
            work.charge(1)?;
            if !self.seen_lots.contains(id) {
                return Err(changed(
                    "custody.extension.identities",
                    "continuation forgot a previously used lot identity",
                ));
            }
        }
        for id in &previous.seen_events {
            work.charge(1)?;
            if !self.seen_events.contains(id) {
                return Err(changed(
                    "custody.extension.identities",
                    "continuation forgot a previously applied event identity",
                ));
            }
        }
        for (id, old) in &previous.origins {
            work.lot(old)?;
            let new = self.origins.get(id).ok_or_else(|| {
                changed(
                    "custody.extension.origins",
                    "continuation omitted an original source lot",
                )
            })?;
            work.lot(new)?;
            if old != new {
                return Err(changed(
                    "custody.extension.origins",
                    "continuation changed an original source quantity, identity, clock or evidence",
                ));
            }
        }

        let mut additions = BTreeSet::new();
        for (id, old) in &previous.harvest_receipts {
            work.receipt(old.p8_bytes())?;
            if self.harvest_receipts.get(id) != Some(old) {
                return Err(changed(
                    "custody.extension.harvest",
                    "continuation changed or omitted an original harvest ingress",
                ));
            }
        }
        for (id, receipt) in &self.harvest_receipts {
            work.charge(1)?;
            if previous.harvest_receipts.contains_key(id) {
                continue;
            }
            if receipt.cut_at <= previous.at {
                return Err(HaulError::new(
                    210,
                    "custody.extension.harvest",
                    "new harvest ingress must follow the closed boundary, including waste-only cuts",
                ));
            }
            for lot in &receipt.lots {
                work.charge(1)?;
                if !additions.insert(*lot) {
                    return Err(changed(
                        "custody.extension.harvest",
                        "a new source lot entered through more than one harvest ingress",
                    ));
                }
            }
        }
        for (id, old) in &previous.harvest_admissions {
            work.receipt(old.p8_bytes())?;
            if self.harvest_admissions.get(id) != Some(old) {
                return Err(changed(
                    "custody.extension.harvest",
                    "continuation changed or omitted an original harvest stock admission",
                ));
            }
        }
        for (id, receipt) in &self.harvest_admissions {
            work.charge(1)?;
            if previous.harvest_admissions.contains_key(id) {
                continue;
            }
            if receipt.cut_at() <= previous.at {
                return Err(HaulError::new(
                    210,
                    "custody.extension.harvest",
                    "new harvest stock admission must follow the closed boundary",
                ));
            }
            for line in receipt.lines() {
                work.charge(1)?;
                if let Some(lot) = line.lot()
                    && !additions.insert(lot)
                {
                    return Err(changed(
                        "custody.extension.harvest",
                        "a new source lot entered through more than one harvest admission",
                    ));
                }
            }
        }
        for (id, lot) in &self.origins {
            work.charge(1)?;
            if previous.origins.contains_key(id) {
                continue;
            }
            if lot.created_at <= previous.at {
                return Err(HaulError::new(
                    210,
                    "custody.extension.origins",
                    "new original stock must be created strictly after the closed boundary",
                ));
            }
            if !additions.remove(id) {
                return Err(changed(
                    "custody.extension.origins",
                    "new stock requires a retained checked harvest ingress, not a replacement opening",
                ));
            }
        }
        if !additions.is_empty() {
            return Err(changed(
                "custody.extension.harvest",
                "new harvest ingresses must cover exactly the newly admitted original lots",
            ));
        }
        Ok(work.used)
    }
}

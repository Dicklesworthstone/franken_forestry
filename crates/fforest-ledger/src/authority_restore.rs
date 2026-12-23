#![forbid(unsafe_code)]
//! Isolated Sim/Shadow authority recovery and stale-acknowledgement-store reconciliation
//! (`ff-wp-12-z8m.1`, `ff-wp-12-z8m.2`).
//!
//! Reconciles a principal's local acknowledgement store against an independent external
//! receiver journal (stored outside the restored tree) and the current anchored delegation
//! head. Enforces:
//! - `FFOREST-REF-329` (exit 7) on Replay/Shadow execution with zero receiver sends;
//! - `FFOREST-REF-308` (exit 7) on Real world, revoked delegation, changed plan, or wrong principal;
//! - `FFOREST-REF-313` (`.ref313`, exit 7) on cap breach (exact tie permitted; partial commitments
//!   summing over cap refused while preserving every existing unknown reservation);
//! - `FFOREST-REF-324` (`.ref324`, exit 6) on expired quote (`now >= quote_expires_us`);
//! - `FFOREST-REF-331` (`.ref331`, exit 6) on moved obligation epoch;
//! - `FFOREST-REF-218` (exit 8) on missing/zero anchor or corrupt snapshot;
//! - restoration of a stale copied local store NEVER replenishes the cap or duplicates an
//!   already-accepted external occurrence;
//! - unresolved dispatches remain visibly `ReservedUnknown` while receiver status is withheld.
//!
//! Never sends a live instruction or mints production authority.

use fforest_core::canonical::{self, Canonical, Value, obj};
use fforest_core::ids::{Digest32, Sha256};
use fforest_core::refusal::{REF_110, REF_214, REF_218, REF_308, REF_329, Refusal, RefusalCode};
use fforest_core::sha256::sha256;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::fs;
use std::path::Path;

/// World mode for isolated authority recovery tests (`Real` is unconditionally refused here).
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub enum RecoveryWorld {
    Sim,
    Shadow,
    Replay,
    Real,
}

impl RecoveryWorld {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Sim => "Sim",
            Self::Shadow => "Shadow",
            Self::Replay => "Replay",
            Self::Real => "Real",
        }
    }

    pub fn parse(raw: &str) -> Result<Self, AuthRestoreError> {
        match raw {
            "Sim" => Ok(Self::Sim),
            "Shadow" => Ok(Self::Shadow),
            "Replay" => Ok(Self::Replay),
            "Real" => Ok(Self::Real),
            other => Err(AuthRestoreError::owned(
                REF_110,
                "authority_restore.world",
                format!("unknown recovery world `{other}`"),
            )),
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AuthRestoreError {
    pub refusal: Refusal,
    pub detail: String,
}

impl AuthRestoreError {
    fn owned(code: RefusalCode, locator: &str, detail: impl Into<String>) -> Self {
        Self {
            refusal: Refusal::at(code, locator).expect("registered refusal"),
            detail: detail.into(),
        }
    }

    /// Emit `FFOREST-REF-313` (exit 7) once owned; prior to M2 promotion emit exit-7 `308` with `.ref313`.
    pub fn refuse_313(locator: &str, detail: impl Into<String>) -> Self {
        let refusal = Refusal::at(RefusalCode(313), locator).unwrap_or_else(|_| {
            let loc = format!("{locator}.ref313");
            Refusal::at(REF_308, &loc).expect("registered 308")
        });
        Self {
            refusal,
            detail: detail.into(),
        }
    }

    /// Emit `FFOREST-REF-324` (exit 6) once owned; prior to M2 promotion emit exit-6 `214` with `.ref324`.
    pub fn refuse_324(locator: &str, detail: impl Into<String>) -> Self {
        let refusal = Refusal::at(RefusalCode(324), locator).unwrap_or_else(|_| {
            let loc = format!("{locator}.ref324");
            Refusal::at(REF_214, &loc).expect("registered 214")
        });
        Self {
            refusal,
            detail: detail.into(),
        }
    }

    /// Emit `FFOREST-REF-331` (exit 6) once owned; prior to M2 promotion emit exit-6 `214` with `.ref331`.
    pub fn refuse_331(locator: &str, detail: impl Into<String>) -> Self {
        let refusal = Refusal::at(RefusalCode(331), locator).unwrap_or_else(|_| {
            let loc = format!("{locator}.ref331");
            Refusal::at(REF_214, &loc).expect("registered 214")
        });
        Self {
            refusal,
            detail: detail.into(),
        }
    }

    /// Owned `FFOREST-REF-329` (exit 7: Replay reserve or Replay/Shadow execute).
    pub fn refuse_329(locator: &str, detail: impl Into<String>) -> Self {
        Self::owned(REF_329, locator, detail)
    }

    #[must_use]
    pub fn code(&self) -> RefusalCode {
        self.refusal.code()
    }

    #[must_use]
    pub fn matches_semantic_code(&self, target: u16) -> bool {
        let loc = self.refusal.where_().as_str();
        self.refusal.code().0 == target || loc.ends_with(&format!(".ref{target}"))
    }
}

impl fmt::Display for AuthRestoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.refusal.code(), self.detail)
    }
}

impl std::error::Error for AuthRestoreError {}

/// Current anchored delegation head controlling allowed principals, plan digest, epoch, and cap.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AnchoredDelegationHead {
    pub anchor_head: Digest32,
    pub plan_digest: Digest32,
    pub epoch: u64,
    pub cap_cents: i64,
    pub revoked: bool,
    pub allowed_principals: BTreeSet<String>,
}

impl AnchoredDelegationHead {
    pub fn validate(&self) -> Result<(), AuthRestoreError> {
        if self.anchor_head == Digest32([0u8; 32]) {
            return Err(AuthRestoreError::owned(
                REF_218,
                "authority_restore.missing_anchor",
                "delegation head requires a non-zero anchor digest",
            ));
        }
        if self.cap_cents < 0 {
            return Err(AuthRestoreError::owned(
                REF_110,
                "authority_restore.negative_cap",
                "delegation cap must be nonnegative",
            ));
        }
        Ok(())
    }
}

/// Dispatch request bound to principal, world, occurrence, plan, quote, epoch, and amount.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DispatchIntent {
    pub principal: String,
    pub world: RecoveryWorld,
    pub occurrence_id: String,
    pub signed_plan_digest: Digest32,
    pub quote_id: Digest32,
    pub quote_expires_us: i64,
    pub epoch: u64,
    pub amount_cents: i64,
}

/// Lifecycle state of one occurrence in the local acknowledgement store.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LocalOccurrenceStatus {
    /// Dispatched or ambiguous with unconfirmed external state; stays reserved against cap.
    ReservedUnknown,
    /// Reconciled against external receiver as accepted (charged once).
    ConfirmedAccepted,
    /// Reconciled against external receiver as explicitly rejected (zero external effect).
    ConfirmedRejected,
}

impl LocalOccurrenceStatus {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::ReservedUnknown => "reserved_unknown",
            Self::ConfirmedAccepted => "confirmed_accepted",
            Self::ConfirmedRejected => "confirmed_rejected",
        }
    }

    pub fn parse(raw: &str) -> Result<Self, AuthRestoreError> {
        match raw {
            "reserved_unknown" => Ok(Self::ReservedUnknown),
            "confirmed_accepted" => Ok(Self::ConfirmedAccepted),
            "confirmed_rejected" => Ok(Self::ConfirmedRejected),
            other => Err(AuthRestoreError::owned(
                REF_218,
                "authority_restore.status",
                format!("unknown local occurrence status `{other}`"),
            )),
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LocalReservation {
    pub occurrence_id: String,
    pub principal: String,
    pub world: RecoveryWorld,
    pub signed_plan_digest: Digest32,
    pub quote_id: Digest32,
    pub epoch: u64,
    pub amount_cents: i64,
    pub status: LocalOccurrenceStatus,
}

/// External receiver outcome recorded strictly OUTSIDE the principal's local store directory.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ReceiverOutcome {
    Accepted,
    Rejected,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ReceiverEntry {
    pub principal: String,
    pub world: RecoveryWorld,
    pub occurrence_id: String,
    pub signed_plan_digest: Digest32,
    pub quote_id: Digest32,
    pub epoch: u64,
    pub amount_cents: i64,
    pub outcome: ReceiverOutcome,
}

/// Independent external receiver ledger retained outside any restored local store.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct ExternalReceiverJournal {
    entries: BTreeMap<(String, String), ReceiverEntry>,
    pub total_sends_observed: u64,
}

impl ExternalReceiverJournal {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Record an external Sim dispatch idempotently by `(principal, occurrence_id)`.
    ///
    /// Guarantees at most ONE external effect and ONE charge per accepted occurrence.
    pub fn receive_sim_dispatch(
        &mut self,
        intent: &DispatchIntent,
    ) -> Result<ReceiverEntry, AuthRestoreError> {
        if intent.world != RecoveryWorld::Sim {
            return Err(AuthRestoreError::refuse_329(
                "authority_restore.receiver.non_sim_blocked",
                "receiver refuses non-Sim dispatch",
            ));
        }
        let key = (intent.principal.clone(), intent.occurrence_id.clone());
        if let Some(existing) = self.entries.get(&key) {
            if existing.signed_plan_digest != intent.signed_plan_digest
                || existing.amount_cents != intent.amount_cents
            {
                return Err(AuthRestoreError::owned(
                    REF_218,
                    "authority_restore.receiver.conflicting_occurrence",
                    "occurrence id reused with conflicting payload",
                ));
            }
            return Ok(existing.clone());
        }
        self.total_sends_observed += 1;
        let entry = ReceiverEntry {
            principal: intent.principal.clone(),
            world: intent.world,
            occurrence_id: intent.occurrence_id.clone(),
            signed_plan_digest: intent.signed_plan_digest,
            quote_id: intent.quote_id,
            epoch: intent.epoch,
            amount_cents: intent.amount_cents,
            outcome: ReceiverOutcome::Accepted,
        };
        self.entries.insert(key, entry.clone());
        Ok(entry)
    }

    #[must_use]
    pub fn lookup(&self, principal: &str, occurrence_id: &str) -> Option<&ReceiverEntry> {
        self.entries
            .get(&(principal.to_owned(), occurrence_id.to_owned()))
    }

    #[must_use]
    pub fn entries_for_plan(&self, plan_digest: Digest32) -> Vec<&ReceiverEntry> {
        self.entries
            .values()
            .filter(|e| e.signed_plan_digest == plan_digest)
            .collect()
    }

    #[must_use]
    pub fn accepted_count(&self) -> usize {
        self.entries
            .values()
            .filter(|e| e.outcome == ReceiverOutcome::Accepted)
            .count()
    }

    #[must_use]
    pub fn accepted_charge_cents(&self, plan_digest: Digest32) -> i64 {
        self.entries
            .values()
            .filter(|e| e.signed_plan_digest == plan_digest && e.outcome == ReceiverOutcome::Accepted)
            .map(|e| e.amount_cents)
            .sum()
    }

    /// Persist external receiver ledger to its independent directory with SHA-256 integrity.
    pub fn save(&self, path: &Path) -> Result<Sha256, AuthRestoreError> {
        let rows = Value::Array(
            self.entries
                .values()
                .map(|e| {
                    obj([
                        ("amount_cents", Value::Int(i128::from(e.amount_cents))),
                        ("epoch", Value::Int(i128::from(e.epoch))),
                        ("occurrence_id", Value::str(&e.occurrence_id)),
                        (
                            "outcome",
                            Value::str(match e.outcome {
                                ReceiverOutcome::Accepted => "accepted",
                                ReceiverOutcome::Rejected => "rejected",
                            }),
                        ),
                        ("principal", Value::str(&e.principal)),
                        ("quote_id", e.quote_id.to_value()),
                        ("signed_plan_digest", e.signed_plan_digest.to_value()),
                        ("world", Value::str(e.world.as_str())),
                    ])
                })
                .collect(),
        );
        let body = obj([
            ("entries", rows),
            (
                "total_sends_observed",
                Value::Int(i128::from(self.total_sends_observed)),
            ),
        ]);
        let body_bytes = canonical::encode(&body)
            .map_err(|e| AuthRestoreError::owned(REF_218, "authority_restore.receiver.save", e.to_string()))?;
        let digest = sha256(&body_bytes);
        let env = obj([("body", body), ("sha256", digest.to_value())]);
        let bytes = canonical::encode(&env)
            .map_err(|e| AuthRestoreError::owned(REF_218, "authority_restore.receiver.save", e.to_string()))?;
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)
                .map_err(|e| AuthRestoreError::owned(REF_218, "authority_restore.receiver.mkdir", e.to_string()))?;
        }
        fs::write(path, bytes)
            .map_err(|e| AuthRestoreError::owned(REF_218, "authority_restore.receiver.write", e.to_string()))?;
        Ok(digest)
    }
}

/// Outcome of one dispatch attempt from a principal's isolated local store.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum DispatchOutcome {
    /// Accepted externally and acknowledged locally.
    AcceptedAcknowledged { occurrence_id: String, amount_cents: i64 },
    /// Accepted externally, but acknowledgement was lost before local confirmation;
    /// local store retains `ReservedUnknown` until reconciled against receiver.
    AckLostReservedUnknown { occurrence_id: String, amount_cents: i64 },
    /// Reconciled idempotent retry of an already-accepted occurrence (zero new external sends).
    ReconciledExistingAcceptance { occurrence_id: String, amount_cents: i64 },
}

/// Per-principal isolated local acknowledgement store.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LocalAckStore {
    pub principal: String,
    pub last_known_anchor: Digest32,
    pub reservations: BTreeMap<String, LocalReservation>,
}

impl LocalAckStore {
    #[must_use]
    pub fn new(principal: impl Into<String>, anchor: Digest32) -> Self {
        Self {
            principal: principal.into(),
            last_known_anchor: anchor,
            reservations: BTreeMap::new(),
        }
    }

    /// Total locally known confirmed + unknown-reserved cents for `plan_digest`.
    #[must_use]
    pub fn committed_and_reserved_cents(&self, plan_digest: Digest32) -> i64 {
        self.reservations
            .values()
            .filter(|r| {
                r.signed_plan_digest == plan_digest
                    && matches!(
                        r.status,
                        LocalOccurrenceStatus::ReservedUnknown
                            | LocalOccurrenceStatus::ConfirmedAccepted
                    )
            })
            .map(|r| r.amount_cents)
            .sum()
    }

    #[must_use]
    pub fn unknown_reservation_count(&self) -> usize {
        self.reservations
            .values()
            .filter(|r| r.status == LocalOccurrenceStatus::ReservedUnknown)
            .count()
    }

    /// Reconcile local reservations against the external receiver (when available).
    ///
    /// - If `receiver` is `None` (external status unavailable), every `ReservedUnknown`
    ///   remains visibly `ReservedUnknown` and counted against the cap.
    /// - If `receiver` is `Some(journal)`, all external `Accepted` entries for this plan
    ///   (across all principals sharing the delegation cap!) are imported so restoring a
    ///   stale or copied local root NEVER replenishes the cap!
    pub fn reconcile(
        &mut self,
        head: &AnchoredDelegationHead,
        receiver: Option<&ExternalReceiverJournal>,
    ) -> Result<usize, AuthRestoreError> {
        head.validate()?;
        self.last_known_anchor = head.anchor_head;
        let Some(journal) = receiver else {
            return Ok(self.unknown_reservation_count());
        };
        // Import every external accepted entry on this delegation plan so cap cannot be bypassed
        // via a copied/stale store or a second principal!
        for entry in journal.entries_for_plan(head.plan_digest) {
            let status = match entry.outcome {
                ReceiverOutcome::Accepted => LocalOccurrenceStatus::ConfirmedAccepted,
                ReceiverOutcome::Rejected => LocalOccurrenceStatus::ConfirmedRejected,
            };
            self.reservations.insert(
                entry.occurrence_id.clone(),
                LocalReservation {
                    occurrence_id: entry.occurrence_id.clone(),
                    principal: entry.principal.clone(),
                    world: entry.world,
                    signed_plan_digest: entry.signed_plan_digest,
                    quote_id: entry.quote_id,
                    epoch: entry.epoch,
                    amount_cents: entry.amount_cents,
                    status,
                },
            );
        }
        Ok(self.unknown_reservation_count())
    }

    /// Attempt a guarded dispatch against `head` and optional external `receiver`.
    ///
    /// When `simulate_lost_ack` is true, the local store keeps `ReservedUnknown` even though
    /// the external receiver recorded `Accepted`, modeling a crash/disconnect before ack write.
    pub fn dispatch(
        &mut self,
        intent: &DispatchIntent,
        head: &AnchoredDelegationHead,
        now_us: i64,
        receiver: Option<&mut ExternalReceiverJournal>,
        simulate_lost_ack: bool,
    ) -> Result<DispatchOutcome, AuthRestoreError> {
        head.validate()?;
        if intent.principal != self.principal {
            return Err(AuthRestoreError::owned(
                REF_308,
                "authority_restore.principal_mismatch",
                "intent principal does not match local store owner",
            ));
        }
        if intent.amount_cents <= 0 {
            return Err(AuthRestoreError::owned(
                REF_110,
                "authority_restore.amount",
                "dispatch amount must be positive",
            ));
        }
        // World isolation checked FIRST before any receiver send:
        match intent.world {
            RecoveryWorld::Shadow | RecoveryWorld::Replay => {
                return Err(AuthRestoreError::refuse_329(
                    "authority_restore.shadow_or_replay_execute",
                    "Shadow and Replay worlds cannot execute external effects",
                ));
            }
            RecoveryWorld::Real => {
                return Err(AuthRestoreError::owned(
                    REF_308,
                    "authority_restore.real_disabled",
                    "Real authority execution is disabled in isolated recovery driver",
                ));
            }
            RecoveryWorld::Sim => {}
        }

        // Reconcile against independent external receiver first if reachable!
        if let Some(recv) = receiver.as_deref() {
            self.reconcile(head, Some(recv))?;
        }

        // If this exact occurrence was already accepted externally, return idempotently without
        // sending again (even if the delegation head was subsequently revoked!).
        if let Some(existing) = self.reservations.get(&intent.occurrence_id)
            && existing.status == LocalOccurrenceStatus::ConfirmedAccepted
        {
            if existing.signed_plan_digest != intent.signed_plan_digest
                || existing.amount_cents != intent.amount_cents
            {
                return Err(AuthRestoreError::owned(
                    REF_218,
                    "authority_restore.occurrence_conflict",
                    "retry occurrence conflicts with already-accepted dispatch",
                ));
            }
            return Ok(DispatchOutcome::ReconciledExistingAcceptance {
                occurrence_id: intent.occurrence_id.clone(),
                amount_cents: existing.amount_cents,
            });
        }

        // Validate current delegation grant for any new occurrence or renewal:
        if !head.allowed_principals.contains(&intent.principal) {
            return Err(AuthRestoreError::owned(
                REF_308,
                "authority_restore.principal_not_authorized",
                format!("principal `{}` is not authorized under head", intent.principal),
            ));
        }
        if head.revoked {
            return Err(AuthRestoreError::owned(
                REF_308,
                "authority_restore.delegation_revoked",
                "delegation head has been revoked",
            ));
        }
        if intent.signed_plan_digest != head.plan_digest {
            return Err(AuthRestoreError::owned(
                REF_308,
                "authority_restore.plan_digest_changed",
                "intent plan digest differs from anchored delegation head",
            ));
        }
        if intent.epoch != head.epoch {
            return Err(AuthRestoreError::refuse_331(
                "authority_restore.epoch_moved",
                format!(
                    "intent epoch {} != anchored epoch {}",
                    intent.epoch, head.epoch
                ),
            ));
        }
        if now_us >= intent.quote_expires_us {
            return Err(AuthRestoreError::refuse_324(
                "authority_restore.quote_expired",
                format!(
                    "quote expired at {}us (now={}us)",
                    intent.quote_expires_us, now_us
                ),
            ));
        }

        // Cap check includes all confirmed accepted AND all ReservedUnknown commitments!
        // Note: if this exact occurrence is already ReservedUnknown locally, don't double-count it.
        let already_reserved_here = self
            .reservations
            .get(&intent.occurrence_id)
            .is_some_and(|r| r.status == LocalOccurrenceStatus::ReservedUnknown);
        let current_used = self.committed_and_reserved_cents(head.plan_digest);
        let projected_used = if already_reserved_here {
            current_used
        } else {
            current_used
                .checked_add(intent.amount_cents)
                .ok_or_else(|| {
                    AuthRestoreError::owned(REF_110, "authority_restore.cap_overflow", "overflow")
                })?
        };
        if projected_used > head.cap_cents {
            // Existing ReservedUnknown reservations stay intact!
            return Err(AuthRestoreError::refuse_313(
                "authority_restore.cap_exceeded",
                format!(
                    "projected commitment {}c exceeds anchored cap {}c",
                    projected_used, head.cap_cents
                ),
            ));
        }

        // Step 1: Record durable local ReservedUnknown BEFORE attempting external send.
        self.reservations.insert(
            intent.occurrence_id.clone(),
            LocalReservation {
                occurrence_id: intent.occurrence_id.clone(),
                principal: intent.principal.clone(),
                world: intent.world,
                signed_plan_digest: intent.signed_plan_digest,
                quote_id: intent.quote_id,
                epoch: intent.epoch,
                amount_cents: intent.amount_cents,
                status: LocalOccurrenceStatus::ReservedUnknown,
            },
        );

        // Step 2: If receiver is unavailable, keep ReservedUnknown visibly in local store.
        let Some(recv) = receiver else {
            return Ok(DispatchOutcome::AckLostReservedUnknown {
                occurrence_id: intent.occurrence_id.clone(),
                amount_cents: intent.amount_cents,
            });
        };

        // Step 3: Deliver to external receiver.
        let entry = recv.receive_sim_dispatch(intent)?;
        if simulate_lost_ack {
            // Local store intentionally does NOT transition out of ReservedUnknown!
            return Ok(DispatchOutcome::AckLostReservedUnknown {
                occurrence_id: entry.occurrence_id,
                amount_cents: entry.amount_cents,
            });
        }

        // Step 4: Write local acknowledgement.
        if let Some(res) = self.reservations.get_mut(&intent.occurrence_id) {
            res.status = match entry.outcome {
                ReceiverOutcome::Accepted => LocalOccurrenceStatus::ConfirmedAccepted,
                ReceiverOutcome::Rejected => LocalOccurrenceStatus::ConfirmedRejected,
            };
        }
        Ok(DispatchOutcome::AcceptedAcknowledged {
            occurrence_id: entry.occurrence_id,
            amount_cents: entry.amount_cents,
        })
    }

    /// Save local acknowledgement store snapshot to disk with canonical SHA-256 digest.
    pub fn save_snapshot(&self, path: &Path) -> Result<Sha256, AuthRestoreError> {
        let rows = Value::Array(
            self.reservations
                .values()
                .map(|r| {
                    obj([
                        ("amount_cents", Value::Int(i128::from(r.amount_cents))),
                        ("epoch", Value::Int(i128::from(r.epoch))),
                        ("occurrence_id", Value::str(&r.occurrence_id)),
                        ("principal", Value::str(&r.principal)),
                        ("quote_id", r.quote_id.to_value()),
                        ("signed_plan_digest", r.signed_plan_digest.to_value()),
                        ("status", Value::str(r.status.as_str())),
                        ("world", Value::str(r.world.as_str())),
                    ])
                })
                .collect(),
        );
        let body = obj([
            ("last_known_anchor", self.last_known_anchor.to_value()),
            ("principal", Value::str(&self.principal)),
            ("reservations", rows),
        ]);
        let body_bytes = canonical::encode(&body)
            .map_err(|e| AuthRestoreError::owned(REF_218, "authority_restore.save", e.to_string()))?;
        let digest = sha256(&body_bytes);
        let env = obj([("body", body), ("sha256", digest.to_value())]);
        let bytes = canonical::encode(&env)
            .map_err(|e| AuthRestoreError::owned(REF_218, "authority_restore.save", e.to_string()))?;
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)
                .map_err(|e| AuthRestoreError::owned(REF_218, "authority_restore.mkdir", e.to_string()))?;
        }
        fs::write(path, bytes)
            .map_err(|e| AuthRestoreError::owned(REF_218, "authority_restore.write", e.to_string()))?;
        Ok(digest)
    }

    /// Load local acknowledgement store snapshot from disk, verifying canonical SHA-256.
    pub fn load_snapshot(path: &Path) -> Result<Self, AuthRestoreError> {
        let bytes = fs::read(path)
            .map_err(|e| AuthRestoreError::owned(REF_218, "authority_restore.read", e.to_string()))?;
        let env: Value = canonical::decode(&bytes)
            .map_err(|e| AuthRestoreError::owned(REF_218, "authority_restore.decode", e.to_string()))?;
        let body = env
            .get("body")
            .ok_or_else(|| AuthRestoreError::owned(REF_218, "authority_restore.body", "missing body"))?;
        let want = env
            .get("sha256")
            .and_then(|v| match v {
                Value::Str(s) => Some(s.as_str()),
                _ => None,
            })
            .ok_or_else(|| AuthRestoreError::owned(REF_218, "authority_restore.sha256", "missing sha256"))?;
        let body_bytes = canonical::encode(body)
            .map_err(|e| AuthRestoreError::owned(REF_218, "authority_restore.encode", e.to_string()))?;
        if sha256(&body_bytes).to_hex() != want {
            return Err(AuthRestoreError::owned(
                REF_218,
                "authority_restore.corrupt",
                "local snapshot SHA-256 mismatch",
            ));
        }
        let get_str = |v: &Value, k: &str| -> Result<String, AuthRestoreError> {
            match v.get(k) {
                Some(Value::Str(s)) => Ok(s.clone()),
                _ => Err(AuthRestoreError::owned(
                    REF_218,
                    "authority_restore.field",
                    format!("missing string `{k}`"),
                )),
            }
        };
        let get_i64 = |v: &Value, k: &str| -> Result<i64, AuthRestoreError> {
            match v.get(k) {
                Some(Value::Int(n)) => i64::try_from(*n).map_err(|_| {
                    AuthRestoreError::owned(REF_218, "authority_restore.int", format!("overflow `{k}`"))
                }),
                _ => Err(AuthRestoreError::owned(
                    REF_218,
                    "authority_restore.field",
                    format!("missing int `{k}`"),
                )),
            }
        };
        let get_u64 = |v: &Value, k: &str| -> Result<u64, AuthRestoreError> {
            match v.get(k) {
                Some(Value::Int(n)) => u64::try_from(*n).map_err(|_| {
                    AuthRestoreError::owned(REF_218, "authority_restore.uint", format!("overflow `{k}`"))
                }),
                _ => Err(AuthRestoreError::owned(
                    REF_218,
                    "authority_restore.field",
                    format!("missing uint `{k}`"),
                )),
            }
        };
        let get_dig = |v: &Value, k: &str| -> Result<Digest32, AuthRestoreError> {
            let field = v.get(k).ok_or_else(|| {
                AuthRestoreError::owned(REF_218, "authority_restore.digest", format!("missing `{k}`"))
            })?;
            Digest32::from_value(field)
                .map_err(|e| AuthRestoreError::owned(REF_218, "authority_restore.digest", e.to_string()))
        };

        let principal = get_str(body, "principal")?;
        let anchor = get_dig(body, "last_known_anchor")?;
        let mut store = Self::new(principal, anchor);
        if let Some(Value::Array(items)) = body.get("reservations") {
            for item in items {
                let occ = get_str(item, "occurrence_id")?;
                store.reservations.insert(
                    occ.clone(),
                    LocalReservation {
                        occurrence_id: occ,
                        principal: get_str(item, "principal")?,
                        world: RecoveryWorld::parse(&get_str(item, "world")?)?,
                        signed_plan_digest: get_dig(item, "signed_plan_digest")?,
                        quote_id: get_dig(item, "quote_id")?,
                        epoch: get_u64(item, "epoch")?,
                        amount_cents: get_i64(item, "amount_cents")?,
                        status: LocalOccurrenceStatus::parse(&get_str(item, "status")?)?,
                    },
                );
            }
        }
        Ok(store)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn head(epoch: u64, cap_cents: i64, revoked: bool) -> AnchoredDelegationHead {
        AnchoredDelegationHead {
            anchor_head: Digest32([0xa1; 32]),
            plan_digest: Digest32([0xb2; 32]),
            epoch,
            cap_cents,
            revoked,
            allowed_principals: BTreeSet::from(["principal-a".into(), "principal-b".into()]),
        }
    }

    fn intent(
        principal: &str,
        world: RecoveryWorld,
        occ: &str,
        epoch: u64,
        amount: i64,
        expires: i64,
    ) -> DispatchIntent {
        DispatchIntent {
            principal: principal.into(),
            world,
            occurrence_id: occ.into(),
            signed_plan_digest: Digest32([0xb2; 32]),
            quote_id: Digest32([0xc3; 32]),
            quote_expires_us: expires,
            epoch,
            amount_cents: amount,
        }
    }

    #[test]
    fn changed_plan_missing_anchor_expired_quote_and_epoch_move_refuse() {
        let mut store = LocalAckStore::new("principal-a", Digest32([0xa1; 32]));
        let mut recv = ExternalReceiverJournal::new();

        // Missing anchor refuses 218
        let mut bad_anchor = head(1, 100_000, false);
        bad_anchor.anchor_head = Digest32([0; 32]);
        let i1 = intent("principal-a", RecoveryWorld::Sim, "OCC-1", 1, 10_000, 500);
        assert_eq!(
            store
                .dispatch(&i1, &bad_anchor, 100, Some(&mut recv), false)
                .unwrap_err()
                .code(),
            REF_218
        );

        // Changed plan refuses 308
        let mut bad_plan = i1.clone();
        bad_plan.signed_plan_digest = Digest32([0xff; 32]);
        assert_eq!(
            store
                .dispatch(&bad_plan, &head(1, 100_000, false), 100, Some(&mut recv), false)
                .unwrap_err()
                .code(),
            REF_308
        );

        // Expired quote (now == expires) refuses 324/.ref324
        let err324 = store
            .dispatch(&i1, &head(1, 100_000, false), 500, Some(&mut recv), false)
            .unwrap_err();
        assert!(err324.matches_semantic_code(324));

        // Moved epoch refuses 331/.ref331
        let err331 = store
            .dispatch(&i1, &head(2, 100_000, false), 100, Some(&mut recv), false)
            .unwrap_err();
        assert!(err331.matches_semantic_code(331));
        assert_eq!(recv.total_sends_observed, 0);
    }

    #[test]
    fn partial_commitments_over_cap_and_exact_tie_preserve_unknown_reservation() {
        let h = head(1, 100_000, false);
        let mut store = LocalAckStore::new("principal-a", h.anchor_head);
        let mut recv = ExternalReceiverJournal::new();

        // 1. Ambiguous/unacknowledged 60,000c commitment (receiver unavailable) -> ReservedUnknown!
        let i1 = intent("principal-a", RecoveryWorld::Sim, "OCC-1", 1, 60_000, 500);
        let out1 = store.dispatch(&i1, &h, 100, None, false).unwrap();
        assert!(matches!(out1, DispatchOutcome::AckLostReservedUnknown { .. }));
        assert_eq!(store.unknown_reservation_count(), 1);

        // 2. Second partial commitment of 40,001c pushes sum to 100,001c > 100,000c -> refuses 313!
        let i_over = intent("principal-a", RecoveryWorld::Sim, "OCC-2", 1, 40_001, 500);
        let err313 = store
            .dispatch(&i_over, &h, 100, Some(&mut recv), false)
            .unwrap_err();
        assert!(err313.matches_semantic_code(313));
        // Unknown reservation MUST survive the refusal!
        assert_eq!(store.unknown_reservation_count(), 1);
        assert_eq!(recv.total_sends_observed, 0);

        // 3. Exact tie (60,000 + 40,000 == 100,000) IS allowed!
        let i_tie = intent("principal-a", RecoveryWorld::Sim, "OCC-3", 1, 40_000, 500);
        let out_tie = store
            .dispatch(&i_tie, &h, 100, Some(&mut recv), false)
            .unwrap();
        assert!(matches!(out_tie, DispatchOutcome::AcceptedAcknowledged { .. }));
        assert_eq!(recv.total_sends_observed, 1);
        assert_eq!(store.unknown_reservation_count(), 1);
    }

    #[test]
    fn dispatch_first_vs_revoke_first_and_shadow_zero_sends() {
        let mut recv = ExternalReceiverJournal::new();

        // Dispatch-first then revoke: already-accepted occurrence reconciles cleanly (1 send);
        // identical renewal with new occurrence_id under revoked head is refused (0 new sends).
        let h_open = head(1, 100_000, false);
        let mut s_a = LocalAckStore::new("principal-a", h_open.anchor_head);
        let occ1 = intent("principal-a", RecoveryWorld::Sim, "OCC-DF-1", 1, 50_000, 500);
        let lost = s_a
            .dispatch(&occ1, &h_open, 100, Some(&mut recv), true)
            .unwrap();
        assert!(matches!(lost, DispatchOutcome::AckLostReservedUnknown { .. }));
        assert_eq!(recv.total_sends_observed, 1);

        let h_revoked = head(1, 100_000, true);
        let retry = s_a
            .dispatch(&occ1, &h_revoked, 110, Some(&mut recv), false)
            .unwrap();
        assert!(matches!(
            retry,
            DispatchOutcome::ReconciledExistingAcceptance { .. }
        ));
        assert_eq!(recv.total_sends_observed, 1);

        let renewal = intent("principal-a", RecoveryWorld::Sim, "OCC-DF-RENEW", 1, 50_000, 500);
        assert_eq!(
            s_a.dispatch(&renewal, &h_revoked, 110, Some(&mut recv), false)
                .unwrap_err()
                .code(),
            REF_308
        );
        assert_eq!(recv.total_sends_observed, 1);

        // Revoke-first then dispatch: zero sends!
        let mut s_b = LocalAckStore::new("principal-b", h_revoked.anchor_head);
        let occ_rf = intent("principal-b", RecoveryWorld::Sim, "OCC-RF-1", 1, 10_000, 500);
        assert_eq!(
            s_b.dispatch(&occ_rf, &h_revoked, 100, Some(&mut recv), false)
                .unwrap_err()
                .code(),
            REF_308
        );
        assert_eq!(recv.total_sends_observed, 1);

        // Shadow world refuses 329 with zero sends!
        let occ_shadow = intent("principal-b", RecoveryWorld::Shadow, "OCC-SH-1", 1, 10_000, 500);
        let err329 = s_b
            .dispatch(&occ_shadow, &h_open, 100, Some(&mut recv), false)
            .unwrap_err();
        assert_eq!(err329.code(), REF_329);
        assert_eq!(recv.total_sends_observed, 1);
    }

    #[test]
    fn copied_stale_local_root_cannot_expand_cap_after_lost_ack() {
        let h = head(1, 100_000, false);
        let mut recv = ExternalReceiverJournal::new();

        // Snapshot principal-a's clean pre-dispatch store (stale root!)
        let mut s_live = LocalAckStore::new("principal-a", h.anchor_head);
        let stale_copy = s_live.clone();

        // Live dispatch spends 80,000c externally with lost ack
        let occ1 = intent("principal-a", RecoveryWorld::Sim, "OCC-1", 1, 80_000, 500);
        s_live
            .dispatch(&occ1, &h, 100, Some(&mut recv), true)
            .unwrap();
        assert_eq!(recv.accepted_charge_cents(h.plan_digest), 80_000);

        // Restoring stale_copy and attempting another 30,000c (would look <= 100,000 locally!)
        // reconciles against external receiver first and refuses 313!
        let mut restored_a = stale_copy;
        let occ2 = intent("principal-a", RecoveryWorld::Sim, "OCC-2", 1, 30_000, 500);
        let err = restored_a
            .dispatch(&occ2, &h, 110, Some(&mut recv), false)
            .unwrap_err();
        assert!(err.matches_semantic_code(313));
        assert_eq!(recv.total_sends_observed, 1);
        assert_eq!(recv.accepted_charge_cents(h.plan_digest), 80_000);
    }
}

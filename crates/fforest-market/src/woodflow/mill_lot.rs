#![forbid(unsafe_code)]
//! Material-lot moisture conversion, split-delivery rounding residual reconciliation,
//! residue service single-counting (`FFOREST-REF-172`), shared-limit two-debtor settlement,
//! interrupt/reload persistence, and ending-rights reconciliation (`ff-wp-11-a07.2`, `.3`).
//!
//! Uses exact rational wet/dry moisture laws directly from `fforest_core::units::moisture`
//! (`dry_from_wet`, `wet_from_dry`, `oven_dry_from_green`), tracks water separately from
//! oven-dry mass, enforces one declared billing basis (never inventing board-foot factors),
//! checks per-lot and per-debtor debits/credits before aggregation, and refuses swapped
//! debtor proceeds even when consolidated net is unchanged.

use super::HaulError;
use fforest_core::canonical::{self, Canonical, Value, obj};
use fforest_core::ids::{Digest32, Sha256};
use fforest_core::refusal::{Refusal, RefusalCode};
use fforest_core::sha256::sha256;
use fforest_core::units::moisture::{dry_from_wet, oven_dry_from_green, wet_from_dry};
use fforest_core::units::{Mass, MassGreen, Qty, Ratio};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

/// Emit `FFOREST-REF-172` (`Residue double-counted`, exit 3) directly once promoted to owned;
/// prior to M2 promotion, emit owned exit-3 `FFOREST-REF-161` carrying `.ref172` in its locator.
pub fn refuse_172(locator: &str) -> Refusal {
    Refusal::at(RefusalCode(172), locator).unwrap_or_else(|_| {
        let fallback_loc = format!("{locator}.ref172");
        Refusal::at(RefusalCode(161), &fallback_loc).expect("registered 161")
    })
}

fn err_172(locator: &str, detail: impl Into<String>) -> HaulError {
    HaulError {
        refusal: refuse_172(locator),
        detail: detail.into(),
    }
}

/// Explicit moisture representation tag. Swapping wet and dry tags is detected and refused.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MoistureBasis {
    /// Wet basis: `water / green_total` in `[0, 1)`.
    WetBasis(Ratio),
    /// Dry basis: `water / oven_dry` in `[0, +inf)`.
    DryBasis(Ratio),
}

/// Declared physical billing basis for a mill lot. No board-foot conversion is invented.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub enum BillingBasis {
    GreenTonnes,
    OvenDryTonnes,
}

impl BillingBasis {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::GreenTonnes => "green_tonnes",
            Self::OvenDryTonnes => "oven_dry_tonnes",
        }
    }

    pub fn parse(raw: &str) -> Result<Self, HaulError> {
        match raw {
            "green_tonnes" => Ok(Self::GreenTonnes),
            "oven_dry_tonnes" => Ok(Self::OvenDryTonnes),
            other => Err(HaulError::new(
                107,
                "mill_lot.billing_basis",
                format!(
                    "undeclared or unsupported billing basis `{other}`; board-foot conversions are never invented"
                ),
            )),
        }
    }
}

/// Bound material-card metadata required on every lot admission.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MaterialCardRef {
    pub card_id: String,
    pub card_version: String,
    pub card_digest: Digest32,
    pub measurement_time_us: i64,
}

impl MaterialCardRef {
    pub fn validate(&self) -> Result<(), HaulError> {
        if self.card_id.trim().is_empty() || self.card_version.trim().is_empty() {
            return Err(HaulError::new(
                210,
                "mill_lot.material_card.missing",
                "material card id and version are required",
            ));
        }
        if self.card_digest == Digest32([0u8; 32]) {
            return Err(HaulError::new(
                210,
                "mill_lot.material_card.zero_digest",
                "material card digest must bind an admitted card",
            ));
        }
        Ok(())
    }
}

/// Exact rational physical mass breakdown tracking green, oven-dry, and evaporated water
/// separately under `fforest_core::units::moisture` laws.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct MaterialLotMass {
    pub green_tonnes: Ratio,
    pub oven_dry_tonnes: Ratio,
    pub water_tonnes: Ratio,
    pub mc_wb: Ratio,
    pub mc_db: Ratio,
    pub billing_basis: BillingBasis,
}

fn r_add(a: Ratio, b: Ratio) -> Result<Ratio, HaulError> {
    a.checked_add(b)
        .ok_or_else(|| HaulError::new(110, "mill_lot.ratio_add", "rational overflow"))
}

fn r_sub(a: Ratio, b: Ratio) -> Result<Ratio, HaulError> {
    a.checked_sub(b)
        .ok_or_else(|| HaulError::new(110, "mill_lot.ratio_sub", "rational overflow"))
}

fn r_mul(a: Ratio, b: Ratio) -> Result<Ratio, HaulError> {
    a.checked_mul(b)
        .ok_or_else(|| HaulError::new(110, "mill_lot.ratio_mul", "rational overflow"))
}

/// Exact HalfEven rounding of signed `num / den` (`den > 0`) to whole cents.
pub fn round_half_even_cents(num: i128, den: u128) -> Result<i64, HaulError> {
    if den == 0 {
        return Err(HaulError::new(110, "mill_lot.round", "zero denominator"));
    }
    let neg = num < 0;
    let abs_num = num.unsigned_abs();
    let q = abs_num / den;
    let r = abs_num % den;
    let twice_r = r.saturating_mul(2);
    let rounded = if twice_r > den || (twice_r == den && (q & 1) == 1) {
        q + 1
    } else {
        q
    };
    let signed = if neg {
        -i128::try_from(rounded)
            .map_err(|_| HaulError::new(110, "mill_lot.round", "cent overflow"))?
    } else {
        i128::try_from(rounded)
            .map_err(|_| HaulError::new(110, "mill_lot.round", "cent overflow"))?
    };
    i64::try_from(signed).map_err(|_| HaulError::new(110, "mill_lot.round", "cents exceed i64"))
}

impl MaterialLotMass {
    /// Construct from green tonnes and tagged wet- or dry-basis moisture content via core laws.
    pub fn from_green(
        green_tonnes: Ratio,
        moisture: MoistureBasis,
        billing_basis: BillingBasis,
    ) -> Result<Self, HaulError> {
        if green_tonnes <= Ratio::ZERO {
            return Err(HaulError::new(
                110,
                "mill_lot.green_tonnes",
                "green tonnage must be positive",
            ));
        }
        let (mc_wb, mc_db) = match moisture {
            MoistureBasis::WetBasis(wb) => {
                let db = dry_from_wet(wb)?;
                (wb, db)
            }
            MoistureBasis::DryBasis(db) => {
                let wb = wet_from_dry(db)?;
                (wb, db)
            }
        };
        let green_qty = Qty::<Mass, MassGreen, Ratio>::new(green_tonnes)?;
        let dry_qty = oven_dry_from_green(green_qty, mc_wb)?;
        let oven_dry_tonnes = dry_qty.value();
        let water_tonnes = r_sub(green_tonnes, oven_dry_tonnes)?;
        if r_add(oven_dry_tonnes, water_tonnes)? != green_tonnes {
            return Err(HaulError::new(
                165,
                "mill_lot.moisture_conservation",
                "oven-dry mass + water mass != green mass",
            ));
        }
        Ok(Self {
            green_tonnes,
            oven_dry_tonnes,
            water_tonnes,
            mc_wb,
            mc_db,
            billing_basis,
        })
    }

    /// Re-express this same physical lot on the other moisture basis and/or billing basis
    /// without altering oven-dry mass or water mass.
    pub fn re_express(&self, new_billing_basis: BillingBasis) -> Result<Self, HaulError> {
        let roundtrip_wb = wet_from_dry(self.mc_db)?;
        if roundtrip_wb != self.mc_wb {
            return Err(HaulError::new(
                165,
                "mill_lot.re_express",
                "moisture roundtrip violated exact rational identity",
            ));
        }
        let rebuilt = Self::from_green(
            self.green_tonnes,
            MoistureBasis::DryBasis(self.mc_db),
            new_billing_basis,
        )?;
        if rebuilt.oven_dry_tonnes != self.oven_dry_tonnes
            || rebuilt.water_tonnes != self.water_tonnes
        {
            return Err(HaulError::new(
                165,
                "mill_lot.re_express.mass",
                "re-expression altered dry or water mass",
            ));
        }
        Ok(rebuilt)
    }

    /// Check that an alternate basis claim preserves the exact oven-dry mass of this lot.
    /// Catches swapped wet/dry basis tags immediately.
    pub fn verify_equivalent_representation(&self, other: &Self) -> Result<(), HaulError> {
        if self.green_tonnes != other.green_tonnes
            || self.oven_dry_tonnes != other.oven_dry_tonnes
            || self.water_tonnes != other.water_tonnes
            || self.mc_wb != other.mc_wb
            || self.mc_db != other.mc_db
        {
            return Err(HaulError::new(
                107,
                "mill_lot.basis_mismatch",
                format!(
                    "moisture basis mismatch: expected dry={}/{} water={}/{}, got dry={}/{} water={}/{}",
                    self.oven_dry_tonnes.num(),
                    self.oven_dry_tonnes.den(),
                    self.water_tonnes.num(),
                    self.water_tonnes.den(),
                    other.oven_dry_tonnes.num(),
                    other.oven_dry_tonnes.den(),
                    other.water_tonnes.num(),
                    other.water_tonnes.den(),
                ),
            ));
        }
        Ok(())
    }

    /// Scale this lot by an exact positive fraction in `(0, 1]`, preserving moisture ratios.
    pub fn scale(&self, share: Ratio) -> Result<Self, HaulError> {
        if share <= Ratio::ZERO || share > Ratio::ONE {
            return Err(HaulError::new(
                110,
                "mill_lot.split_share",
                "split share must lie in (0, 1]",
            ));
        }
        let sub_green = r_mul(self.green_tonnes, share)?;
        Self::from_green(sub_green, MoistureBasis::WetBasis(self.mc_wb), self.billing_basis)
    }

    /// Billable quantity under the declared `billing_basis`.
    #[must_use]
    pub const fn billable_tonnes(&self) -> Ratio {
        match self.billing_basis {
            BillingBasis::GreenTonnes => self.green_tonnes,
            BillingBasis::OvenDryTonnes => self.oven_dry_tonnes,
        }
    }

    /// Exact billed cents at the single declared billing boundary (`HalfEven`).
    pub fn bill_cents(&self, unit_price_cents_per_billable_tonne: i64) -> Result<i64, HaulError> {
        if unit_price_cents_per_billable_tonne < 0 {
            return Err(HaulError::new(
                110,
                "mill_lot.unit_price",
                "unit price must be nonnegative",
            ));
        }
        let qty = self.billable_tonnes();
        let num = i128::from(qty.num()) * i128::from(unit_price_cents_per_billable_tonne);
        round_half_even_cents(num, u128::from(qty.den()))
    }
}

/// One split specification allocating a fraction of a parent lot to a debtor and delivery ID.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SplitPartSpec {
    pub delivery_id: String,
    pub debtor_id: String,
    pub share: Ratio,
}

/// Result of splitting a parent lot across one or more deliveries with single-boundary rounding
/// and explicit allocation of any cent rounding residual.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SplitBillingResult {
    pub whole_lot_cents: i64,
    pub rounding_residual_cents: i64,
    pub residual_target_delivery: String,
    pub parts: Vec<BilledDeliveryPart>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BilledDeliveryPart {
    pub delivery_id: String,
    pub debtor_id: String,
    pub mass: MaterialLotMass,
    pub line_rounded_cents: i64,
    pub allocated_residual_cents: i64,
    pub final_billed_cents: i64,
}

/// Split one parent lot across `specs` (fractions must sum to 1), verify exact dry-mass and
/// water conservation across all splits, compute whole-lot cents at the single billing
/// boundary, and allocate any line-rounding residual explicitly to `residual_target_delivery`.
pub fn split_and_bill_lot(
    parent: &MaterialLotMass,
    unit_price_cents: i64,
    specs: &[SplitPartSpec],
    residual_target_delivery: &str,
) -> Result<SplitBillingResult, HaulError> {
    if specs.is_empty() {
        return Err(HaulError::new(
            110,
            "mill_lot.split.empty",
            "at least one delivery part is required",
        ));
    }
    let mut share_sum = Ratio::ZERO;
    let mut green_sum = Ratio::ZERO;
    let mut dry_sum = Ratio::ZERO;
    let mut water_sum = Ratio::ZERO;
    let mut seen_ids = BTreeSet::new();
    let mut raw_parts = Vec::with_capacity(specs.len());
    let mut line_sum_cents = 0i64;

    for s in specs {
        if !seen_ids.insert(s.delivery_id.as_str()) {
            return Err(HaulError::new(
                160,
                "mill_lot.split.duplicate_delivery",
                format!("duplicate delivery id `{}`", s.delivery_id),
            ));
        }
        share_sum = r_add(share_sum, s.share)?;
        let sub = parent.scale(s.share)?;
        green_sum = r_add(green_sum, sub.green_tonnes)?;
        dry_sum = r_add(dry_sum, sub.oven_dry_tonnes)?;
        water_sum = r_add(water_sum, sub.water_tonnes)?;
        let line_cents = sub.bill_cents(unit_price_cents)?;
        line_sum_cents = line_sum_cents
            .checked_add(line_cents)
            .ok_or_else(|| HaulError::new(110, "mill_lot.split.sum", "cent overflow"))?;
        raw_parts.push((s, sub, line_cents));
    }

    if share_sum != Ratio::ONE
        || green_sum != parent.green_tonnes
        || dry_sum != parent.oven_dry_tonnes
        || water_sum != parent.water_tonnes
    {
        return Err(HaulError::new(
            165,
            "mill_lot.split.conservation",
            "split parts failed exact green/dry/water conservation",
        ));
    }

    let whole_lot_cents = parent.bill_cents(unit_price_cents)?;
    let residual = whole_lot_cents
        .checked_sub(line_sum_cents)
        .ok_or_else(|| HaulError::new(110, "mill_lot.split.residual", "residual overflow"))?;

    let mut target_found = false;
    let mut parts = Vec::with_capacity(raw_parts.len());
    let mut final_sum = 0i64;
    for (s, sub, line_cents) in raw_parts {
        let alloc = if s.delivery_id == residual_target_delivery {
            target_found = true;
            residual
        } else {
            0
        };
        let final_billed = line_cents
            .checked_add(alloc)
            .ok_or_else(|| HaulError::new(110, "mill_lot.split.final", "cent overflow"))?;
        final_sum = final_sum
            .checked_add(final_billed)
            .ok_or_else(|| HaulError::new(110, "mill_lot.split.final_sum", "cent overflow"))?;
        parts.push(BilledDeliveryPart {
            delivery_id: s.delivery_id.clone(),
            debtor_id: s.debtor_id.clone(),
            mass: sub,
            line_rounded_cents: line_cents,
            allocated_residual_cents: alloc,
            final_billed_cents: final_billed,
        });
    }

    if residual != 0 && !target_found {
        return Err(HaulError::new(
            165,
            "mill_lot.split.unallocated_residual",
            format!("nonzero rounding residual ({residual}c) has no valid target delivery"),
        ));
    }
    if final_sum != whole_lot_cents {
        return Err(HaulError::new(
            165,
            "mill_lot.split.reconcile",
            "allocated split sum disagrees with whole-lot billed cents",
        ));
    }

    Ok(SplitBillingResult {
        whole_lot_cents,
        rounding_residual_cents: residual,
        residual_target_delivery: residual_target_delivery.to_owned(),
        parts,
    })
}

/// Economic service claimed against a physical mill residue lot.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ResidueServiceRecord {
    pub residue_id: String,
    pub service_kind: String,
    pub debtor_id: String,
    pub amount_cents: i64,
    pub collected_cents: i64,
    pub owner_boundary: String,
}

/// One billed delivery invoice bound to lot, card, debtor, and owner boundary.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LotInvoiceRecord {
    pub lot_id: String,
    pub delivery_id: String,
    pub debtor_id: String,
    pub card: MaterialCardRef,
    pub mass: MaterialLotMass,
    pub billed_cents: i64,
    pub rounding_residual_cents: i64,
    pub collected_cents: i64,
    pub owner_boundary: String,
}

impl LotInvoiceRecord {
    #[must_use]
    pub const fn outstanding_cents(&self) -> i64 {
        self.billed_cents - self.collected_cents
    }
}

/// Ending-rights snapshot proving no sold output or spent credit reappears in terminal value.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EndingRightsSummary {
    pub owner_boundary: String,
    pub opening_dry_tonnes: Ratio,
    pub sold_dry_tonnes: Ratio,
    pub remaining_unsold_dry_tonnes: Ratio,
    pub evaporated_water_tonnes: Ratio,
    pub total_billed_cents: i64,
    pub total_collected_cents: i64,
    pub total_receivable_cents: i64,
    pub total_residue_billed_cents: i64,
    pub total_residue_collected_cents: i64,
    pub total_residue_receivable_cents: i64,
    pub shared_credit_limit_cents: i64,
    pub shared_credit_used_cents: i64,
    pub shared_credit_headroom_cents: i64,
    pub billed_by_debtor: BTreeMap<String, i64>,
    pub collected_by_debtor: BTreeMap<String, i64>,
    pub receivable_by_debtor: BTreeMap<String, i64>,
    pub consolidated_owner_net_cents: i64,
}

/// Stateful, serializable mill-lot settlement ledger enforcing:
/// - card presence & owner-boundary invariance,
/// - shared credit limit across multiple debtors,
/// - single-counting of residue economic services (`FFOREST-REF-172`),
/// - exact partial payment & restart persistence without double-counting,
/// - strict non-reappearance of sold mass or spent credit in ending rights.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MillSettlementLedger {
    pub owner_boundary: String,
    pub shared_credit_group: String,
    pub shared_credit_limit_cents: i64,
    pub opening_dry_tonnes: Ratio,
    pub invoices: BTreeMap<String, LotInvoiceRecord>,
    pub residue_services: BTreeMap<(String, String), ResidueServiceRecord>,
    pub applied_payments: BTreeSet<String>,
}

impl MillSettlementLedger {
    pub fn new(
        owner_boundary: impl Into<String>,
        shared_credit_group: impl Into<String>,
        shared_credit_limit_cents: i64,
        opening_dry_tonnes: Ratio,
    ) -> Result<Self, HaulError> {
        let owner_boundary = owner_boundary.into();
        let shared_credit_group = shared_credit_group.into();
        if owner_boundary.trim().is_empty() || shared_credit_group.trim().is_empty() {
            return Err(HaulError::new(
                110,
                "mill_lot.ledger.init",
                "owner_boundary and shared_credit_group must be non-empty",
            ));
        }
        if shared_credit_limit_cents < 0 || opening_dry_tonnes < Ratio::ZERO {
            return Err(HaulError::new(
                110,
                "mill_lot.ledger.init",
                "shared limit and opening dry tonnes must be nonnegative",
            ));
        }
        Ok(Self {
            owner_boundary,
            shared_credit_group,
            shared_credit_limit_cents,
            opening_dry_tonnes,
            invoices: BTreeMap::new(),
            residue_services: BTreeMap::new(),
            applied_payments: BTreeSet::new(),
        })
    }

    /// Current open receivables across all deliveries and residue services in the shared group.
    #[must_use]
    pub fn shared_credit_used_cents(&self) -> i64 {
        let inv_open: i64 = self.invoices.values().map(LotInvoiceRecord::outstanding_cents).sum();
        let res_open: i64 = self
            .residue_services
            .values()
            .map(|r| r.amount_cents - r.collected_cents)
            .sum();
        inv_open + res_open
    }

    #[must_use]
    pub fn shared_credit_headroom_cents(&self) -> i64 {
        self.shared_credit_limit_cents - self.shared_credit_used_cents()
    }

    pub fn sold_dry_tonnes(&self) -> Result<Ratio, HaulError> {
        let mut acc = Ratio::ZERO;
        for inv in self.invoices.values() {
            acc = r_add(acc, inv.mass.oven_dry_tonnes)?;
        }
        Ok(acc)
    }

    /// Admit one billed delivery invoice, enforcing card binding, owner boundary, dry-mass
    /// inventory ceiling (never oversell opening mass), and shared-debtor credit limit.
    pub fn admit_delivery_invoice(&mut self, record: LotInvoiceRecord) -> Result<(), HaulError> {
        record.card.validate()?;
        if record.owner_boundary != self.owner_boundary {
            return Err(HaulError::new(
                210,
                "mill_lot.owner_boundary",
                "delivery invoice crossed owner boundary",
            ));
        }
        if self.invoices.contains_key(&record.delivery_id) {
            return Err(HaulError::new(
                160,
                "mill_lot.invoice.duplicate",
                format!("delivery `{}` already invoiced", record.delivery_id),
            ));
        }
        if record.billed_cents < 0 || record.collected_cents < 0 || record.collected_cents > record.billed_cents {
            return Err(HaulError::new(
                110,
                "mill_lot.invoice.amounts",
                "invalid billed or collected amounts",
            ));
        }
        let next_sold = r_add(self.sold_dry_tonnes()?, record.mass.oven_dry_tonnes)?;
        if next_sold > self.opening_dry_tonnes {
            return Err(HaulError::new(
                165,
                "mill_lot.inventory.oversold",
                "delivered dry mass exceeds opening dry inventory",
            ));
        }
        let projected_used = self
            .shared_credit_used_cents()
            .checked_add(record.outstanding_cents())
            .ok_or_else(|| HaulError::new(110, "mill_lot.credit", "credit sum overflow"))?;
        if projected_used > self.shared_credit_limit_cents {
            return Err(HaulError::new(
                210,
                "mill_lot.shared_credit_limit",
                format!(
                    "shared credit limit exceeded: projected {}c > limit {}c",
                    projected_used, self.shared_credit_limit_cents
                ),
            ));
        }
        self.invoices.insert(record.delivery_id.clone(), record);
        Ok(())
    }

    /// Record an economic service against a residue lot.
    /// - Distinct `service_kind` values on the same `residue_id` ARE allowed.
    /// - Repeating `(residue_id, service_kind)` refuses `FFOREST-REF-172` (`.ref172`).
    pub fn claim_residue_service(
        &mut self,
        record: ResidueServiceRecord,
    ) -> Result<(), HaulError> {
        if record.owner_boundary != self.owner_boundary {
            return Err(HaulError::new(
                210,
                "mill_lot.residue.owner_boundary",
                "residue service crossed owner boundary",
            ));
        }
        if record.amount_cents <= 0 || record.collected_cents < 0 || record.collected_cents > record.amount_cents {
            return Err(HaulError::new(
                110,
                "mill_lot.residue.amount",
                "residue service amount must be positive",
            ));
        }
        let key = (record.residue_id.clone(), record.service_kind.clone());
        if self.residue_services.contains_key(&key) {
            return Err(err_172(
                "mill_lot.residue.duplicate_service",
                format!(
                    "economic service `{}` already claimed on residue `{}`",
                    record.service_kind, record.residue_id
                ),
            ));
        }
        let projected_used = self
            .shared_credit_used_cents()
            .checked_add(record.amount_cents - record.collected_cents)
            .ok_or_else(|| HaulError::new(110, "mill_lot.credit", "credit sum overflow"))?;
        if projected_used > self.shared_credit_limit_cents {
            return Err(HaulError::new(
                210,
                "mill_lot.shared_credit_limit",
                "residue receivable exceeds shared credit limit",
            ));
        }
        self.residue_services.insert(key, record);
        Ok(())
    }

    /// Apply an idempotent payment receipt against one delivery invoice for a specific debtor.
    /// Releases shared credit headroom exactly once per payment_id; wrong debtor refuses `210`.
    pub fn record_delivery_payment(
        &mut self,
        payment_id: &str,
        delivery_id: &str,
        debtor_id: &str,
        amount_cents: i64,
    ) -> Result<(), HaulError> {
        if payment_id.trim().is_empty() || amount_cents <= 0 {
            return Err(HaulError::new(
                110,
                "mill_lot.payment",
                "payment_id must be non-empty and amount positive",
            ));
        }
        if self.applied_payments.contains(payment_id) {
            return Err(HaulError::new(
                160,
                "mill_lot.payment.duplicate",
                format!("payment `{payment_id}` already applied"),
            ));
        }
        let inv = self.invoices.get_mut(delivery_id).ok_or_else(|| {
            HaulError::new(
                210,
                "mill_lot.payment.unknown_delivery",
                format!("unknown delivery `{delivery_id}`"),
            )
        })?;
        if inv.debtor_id != debtor_id {
            return Err(HaulError::new(
                210,
                "mill_lot.payment.wrong_debtor",
                format!(
                    "delivery `{delivery_id}` belongs to debtor `{}`, not `{debtor_id}`",
                    inv.debtor_id
                ),
            ));
        }
        if amount_cents > inv.outstanding_cents() {
            return Err(HaulError::new(
                165,
                "mill_lot.payment.overpayment",
                format!(
                    "payment {}c exceeds outstanding {}c on `{delivery_id}`",
                    amount_cents,
                    inv.outstanding_cents()
                ),
            ));
        }
        inv.collected_cents += amount_cents;
        self.applied_payments.insert(payment_id.to_owned());
        Ok(())
    }

    /// Compute the complete ending-rights summary reconciling physical mass, cash, receivables,
    /// residue credits, per-debtor balances, and shared credit headroom.
    pub fn ending_rights(&self) -> Result<EndingRightsSummary, HaulError> {
        let sold_dry = self.sold_dry_tonnes()?;
        let remaining_dry = r_sub(self.opening_dry_tonnes, sold_dry)?;
        let mut water_sum = Ratio::ZERO;
        let mut total_billed = 0i64;
        let mut total_collected = 0i64;
        let mut billed_by_debtor: BTreeMap<String, i64> = BTreeMap::new();
        let mut collected_by_debtor: BTreeMap<String, i64> = BTreeMap::new();
        let mut receivable_by_debtor: BTreeMap<String, i64> = BTreeMap::new();

        for inv in self.invoices.values() {
            water_sum = r_add(water_sum, inv.mass.water_tonnes)?;
            total_billed += inv.billed_cents;
            total_collected += inv.collected_cents;
            *billed_by_debtor.entry(inv.debtor_id.clone()).or_insert(0) += inv.billed_cents;
            *collected_by_debtor.entry(inv.debtor_id.clone()).or_insert(0) += inv.collected_cents;
            *receivable_by_debtor.entry(inv.debtor_id.clone()).or_insert(0) +=
                inv.outstanding_cents();
        }

        let mut total_res_billed = 0i64;
        let mut total_res_collected = 0i64;
        for r in self.residue_services.values() {
            total_res_billed += r.amount_cents;
            total_res_collected += r.collected_cents;
            *billed_by_debtor.entry(r.debtor_id.clone()).or_insert(0) += r.amount_cents;
            *collected_by_debtor.entry(r.debtor_id.clone()).or_insert(0) += r.collected_cents;
            *receivable_by_debtor.entry(r.debtor_id.clone()).or_insert(0) +=
                r.amount_cents - r.collected_cents;
        }

        let total_receivable = total_billed - total_collected;
        let total_res_receivable = total_res_billed - total_res_collected;
        let used = self.shared_credit_used_cents();
        let headroom = self.shared_credit_headroom_cents();
        let consolidated_owner_net = total_billed + total_res_billed;

        Ok(EndingRightsSummary {
            owner_boundary: self.owner_boundary.clone(),
            opening_dry_tonnes: self.opening_dry_tonnes,
            sold_dry_tonnes: sold_dry,
            remaining_unsold_dry_tonnes: remaining_dry,
            evaporated_water_tonnes: water_sum,
            total_billed_cents: total_billed,
            total_collected_cents: total_collected,
            total_receivable_cents: total_receivable,
            total_residue_billed_cents: total_res_billed,
            total_residue_collected_cents: total_res_collected,
            total_residue_receivable_cents: total_res_receivable,
            shared_credit_limit_cents: self.shared_credit_limit_cents,
            shared_credit_used_cents: used,
            shared_credit_headroom_cents: headroom,
            billed_by_debtor,
            collected_by_debtor,
            receivable_by_debtor,
            consolidated_owner_net_cents: consolidated_owner_net,
        })
    }

    /// Serialize canonical P-8 snapshot with integrity digest so interrupted settlement reloads cleanly.
    pub fn to_snapshot_bytes(&self) -> Result<(Vec<u8>, Sha256), HaulError> {
        let invoices_arr = Value::Array(
            self.invoices
                .values()
                .map(|inv| {
                    obj([
                        ("billed_cents", Value::Int(i128::from(inv.billed_cents))),
                        ("billing_basis", Value::str(inv.mass.billing_basis.as_str())),
                        ("card_digest", inv.card.card_digest.to_value()),
                        ("card_id", Value::str(&inv.card.card_id)),
                        ("card_version", Value::str(&inv.card.card_version)),
                        ("collected_cents", Value::Int(i128::from(inv.collected_cents))),
                        ("debtor_id", Value::str(&inv.debtor_id)),
                        ("delivery_id", Value::str(&inv.delivery_id)),
                        ("green_den", Value::Int(i128::from(inv.mass.green_tonnes.den()))),
                        ("green_num", Value::Int(i128::from(inv.mass.green_tonnes.num()))),
                        ("lot_id", Value::str(&inv.lot_id)),
                        ("mc_wb_den", Value::Int(i128::from(inv.mass.mc_wb.den()))),
                        ("mc_wb_num", Value::Int(i128::from(inv.mass.mc_wb.num()))),
                        (
                            "measurement_time_us",
                            Value::Int(i128::from(inv.card.measurement_time_us)),
                        ),
                        ("owner_boundary", Value::str(&inv.owner_boundary)),
                        (
                            "rounding_residual_cents",
                            Value::Int(i128::from(inv.rounding_residual_cents)),
                        ),
                    ])
                })
                .collect(),
        );
        let res_arr = Value::Array(
            self.residue_services
                .values()
                .map(|r| {
                    obj([
                        ("amount_cents", Value::Int(i128::from(r.amount_cents))),
                        ("collected_cents", Value::Int(i128::from(r.collected_cents))),
                        ("debtor_id", Value::str(&r.debtor_id)),
                        ("owner_boundary", Value::str(&r.owner_boundary)),
                        ("residue_id", Value::str(&r.residue_id)),
                        ("service_kind", Value::str(&r.service_kind)),
                    ])
                })
                .collect(),
        );
        let pays_arr = Value::Array(
            self.applied_payments
                .iter()
                .map(Value::str)
                .collect(),
        );
        let body = obj([
            ("applied_payments", pays_arr),
            ("invoices", invoices_arr),
            ("opening_dry_den", Value::Int(i128::from(self.opening_dry_tonnes.den()))),
            ("opening_dry_num", Value::Int(i128::from(self.opening_dry_tonnes.num()))),
            ("owner_boundary", Value::str(&self.owner_boundary)),
            ("residue_services", res_arr),
            ("shared_credit_group", Value::str(&self.shared_credit_group)),
            (
                "shared_credit_limit_cents",
                Value::Int(i128::from(self.shared_credit_limit_cents)),
            ),
        ]);
        let body_bytes = canonical::encode(&body)?;
        let digest = sha256(&body_bytes);
        let envelope = obj([("body", body), ("sha256", digest.to_value())]);
        let bytes = canonical::encode(&envelope)?;
        Ok((bytes, digest))
    }

    /// Reload a persisted snapshot from canonical P-8 bytes, verifying SHA-256 integrity first.
    pub fn from_snapshot_bytes(bytes: &[u8]) -> Result<Self, HaulError> {
        let env: Value = canonical::decode(bytes)?;
        let body = env
            .get("body")
            .ok_or_else(|| HaulError::new(218, "mill_lot.snapshot.body", "missing body"))?;
        let want_hex = env
            .get("sha256")
            .and_then(|v| match v {
                Value::Str(s) => Some(s.as_str()),
                _ => None,
            })
            .ok_or_else(|| HaulError::new(218, "mill_lot.snapshot.sha256", "missing sha256"))?;
        let body_bytes = canonical::encode(body)?;
        if sha256(&body_bytes).to_hex() != want_hex {
            return Err(HaulError::new(
                218,
                "mill_lot.snapshot.corrupt",
                "snapshot SHA-256 mismatch",
            ));
        }
        let get_str = |v: &Value, k: &str| -> Result<String, HaulError> {
            match v.get(k) {
                Some(Value::Str(s)) => Ok(s.clone()),
                _ => Err(HaulError::new(
                    218,
                    "mill_lot.snapshot.field",
                    format!("missing string field `{k}`"),
                )),
            }
        };
        let get_i64 = |v: &Value, k: &str| -> Result<i64, HaulError> {
            match v.get(k) {
                Some(Value::Int(n)) => i64::try_from(*n).map_err(|_| {
                    HaulError::new(218, "mill_lot.snapshot.int", format!("int overflow `{k}`"))
                }),
                _ => Err(HaulError::new(
                    218,
                    "mill_lot.snapshot.field",
                    format!("missing int field `{k}`"),
                )),
            }
        };
        let get_u64 = |v: &Value, k: &str| -> Result<u64, HaulError> {
            match v.get(k) {
                Some(Value::Int(n)) => u64::try_from(*n).map_err(|_| {
                    HaulError::new(218, "mill_lot.snapshot.uint", format!("uint overflow `{k}`"))
                }),
                _ => Err(HaulError::new(
                    218,
                    "mill_lot.snapshot.field",
                    format!("missing uint field `{k}`"),
                )),
            }
        };

        let opening_dry = Ratio::from_parts(
            get_i64(body, "opening_dry_num")?,
            get_u64(body, "opening_dry_den")?,
        )?;
        let mut ledger = Self::new(
            get_str(body, "owner_boundary")?,
            get_str(body, "shared_credit_group")?,
            get_i64(body, "shared_credit_limit_cents")?,
            opening_dry,
        )?;

        if let Some(Value::Array(items)) = body.get("invoices") {
            for item in items {
                let green = Ratio::from_parts(
                    get_i64(item, "green_num")?,
                    get_u64(item, "green_den")?,
                )?;
                let mc_wb = Ratio::from_parts(
                    get_i64(item, "mc_wb_num")?,
                    get_u64(item, "mc_wb_den")?,
                )?;
                let basis = BillingBasis::parse(&get_str(item, "billing_basis")?)?;
                let mass = MaterialLotMass::from_green(green, MoistureBasis::WetBasis(mc_wb), basis)?;
                let card_digest = Digest32::from_value(item.get("card_digest").ok_or_else(|| {
                    HaulError::new(218, "mill_lot.snapshot.card_digest", "missing card_digest")
                })?)?;
                let rec = LotInvoiceRecord {
                    lot_id: get_str(item, "lot_id")?,
                    delivery_id: get_str(item, "delivery_id")?,
                    debtor_id: get_str(item, "debtor_id")?,
                    card: MaterialCardRef {
                        card_id: get_str(item, "card_id")?,
                        card_version: get_str(item, "card_version")?,
                        card_digest,
                        measurement_time_us: get_i64(item, "measurement_time_us")?,
                    },
                    mass,
                    billed_cents: get_i64(item, "billed_cents")?,
                    rounding_residual_cents: get_i64(item, "rounding_residual_cents")?,
                    collected_cents: get_i64(item, "collected_cents")?,
                    owner_boundary: get_str(item, "owner_boundary")?,
                };
                ledger.admit_delivery_invoice(rec)?;
            }
        }

        if let Some(Value::Array(items)) = body.get("residue_services") {
            for item in items {
                let rec = ResidueServiceRecord {
                    residue_id: get_str(item, "residue_id")?,
                    service_kind: get_str(item, "service_kind")?,
                    debtor_id: get_str(item, "debtor_id")?,
                    amount_cents: get_i64(item, "amount_cents")?,
                    collected_cents: get_i64(item, "collected_cents")?,
                    owner_boundary: get_str(item, "owner_boundary")?,
                };
                ledger.claim_residue_service(rec)?;
            }
        }

        if let Some(Value::Array(items)) = body.get("applied_payments") {
            for item in items {
                if let Value::Str(p) = item {
                    ledger.applied_payments.insert(p.clone());
                }
            }
        }

        Ok(ledger)
    }
}

/// First mismatch detected by per-lot / per-debtor debit-credit reconciliation.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ReconciliationMismatch {
    pub scope: String,
    pub field: String,
    pub expected: String,
    pub observed: String,
}

impl fmt::Display for ReconciliationMismatch {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "scope `{}` field `{}` mismatch: expected={} observed={}",
            self.scope, self.field, self.expected, self.observed
        )
    }
}

impl std::error::Error for ReconciliationMismatch {}

/// Independent per-lot and per-debtor debit/credit reconciliation.
///
/// Checks per-delivery lot-to-debtor joins AND per-debtor totals BEFORE comparing
/// consolidated owner net, so swapping equal proceeds between two debtors is caught
/// immediately even when aggregate owner net is unchanged.
pub fn reconcile_lot_and_debtor_ledger(
    expected: &MillSettlementLedger,
    observed: &MillSettlementLedger,
) -> Result<EndingRightsSummary, ReconciliationMismatch> {
    if expected.invoices.len() != observed.invoices.len() {
        return Err(ReconciliationMismatch {
            scope: "invoices".into(),
            field: "count".into(),
            expected: expected.invoices.len().to_string(),
            observed: observed.invoices.len().to_string(),
        });
    }
    for (del_id, exp) in &expected.invoices {
        let Some(obs) = observed.invoices.get(del_id) else {
            return Err(ReconciliationMismatch {
                scope: format!("delivery:{del_id}"),
                field: "presence".into(),
                expected: "present".into(),
                observed: "missing".into(),
            });
        };
        if exp.debtor_id != obs.debtor_id {
            return Err(ReconciliationMismatch {
                scope: format!("delivery:{del_id}"),
                field: "debtor_id".into(),
                expected: exp.debtor_id.clone(),
                observed: obs.debtor_id.clone(),
            });
        }
        if exp.mass.oven_dry_tonnes != obs.mass.oven_dry_tonnes {
            return Err(ReconciliationMismatch {
                scope: format!("delivery:{del_id}"),
                field: "oven_dry_tonnes".into(),
                expected: format!(
                    "{}/{}",
                    exp.mass.oven_dry_tonnes.num(),
                    exp.mass.oven_dry_tonnes.den()
                ),
                observed: format!(
                    "{}/{}",
                    obs.mass.oven_dry_tonnes.num(),
                    obs.mass.oven_dry_tonnes.den()
                ),
            });
        }
        if exp.billed_cents != obs.billed_cents {
            return Err(ReconciliationMismatch {
                scope: format!("delivery:{del_id}"),
                field: "billed_cents".into(),
                expected: exp.billed_cents.to_string(),
                observed: obs.billed_cents.to_string(),
            });
        }
        if exp.collected_cents != obs.collected_cents {
            return Err(ReconciliationMismatch {
                scope: format!("delivery:{del_id}"),
                field: "collected_cents".into(),
                expected: exp.collected_cents.to_string(),
                observed: obs.collected_cents.to_string(),
            });
        }
    }

    let exp_sum = expected.ending_rights().map_err(|e| ReconciliationMismatch {
        scope: "expected".into(),
        field: "ending_rights".into(),
        expected: "ok".into(),
        observed: e.to_string(),
    })?;
    let obs_sum = observed.ending_rights().map_err(|e| ReconciliationMismatch {
        scope: "observed".into(),
        field: "ending_rights".into(),
        expected: "ok".into(),
        observed: e.to_string(),
    })?;

    for (debtor, exp_billed) in &exp_sum.billed_by_debtor {
        let obs_billed = obs_sum.billed_by_debtor.get(debtor).copied().unwrap_or(0);
        if *exp_billed != obs_billed {
            return Err(ReconciliationMismatch {
                scope: format!("debtor:{debtor}"),
                field: "debtor_billed_cents".into(),
                expected: exp_billed.to_string(),
                observed: obs_billed.to_string(),
            });
        }
        let exp_coll = exp_sum.collected_by_debtor.get(debtor).copied().unwrap_or(0);
        let obs_coll = obs_sum.collected_by_debtor.get(debtor).copied().unwrap_or(0);
        if exp_coll != obs_coll {
            return Err(ReconciliationMismatch {
                scope: format!("debtor:{debtor}"),
                field: "debtor_collected_cents".into(),
                expected: exp_coll.to_string(),
                observed: obs_coll.to_string(),
            });
        }
        let exp_rec = exp_sum.receivable_by_debtor.get(debtor).copied().unwrap_or(0);
        let obs_rec = obs_sum.receivable_by_debtor.get(debtor).copied().unwrap_or(0);
        if exp_rec != obs_rec {
            return Err(ReconciliationMismatch {
                scope: format!("debtor:{debtor}"),
                field: "debtor_receivable_cents".into(),
                expected: exp_rec.to_string(),
                observed: obs_rec.to_string(),
            });
        }
    }

    if exp_sum != obs_sum {
        return Err(ReconciliationMismatch {
            scope: "consolidated".into(),
            field: "ending_rights_summary".into(),
            expected: format!("{exp_sum:?}"),
            observed: format!("{obs_sum:?}"),
        });
    }
    Ok(obs_sum)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_card() -> MaterialCardRef {
        MaterialCardRef {
            card_id: "MAT-LOBLOLLY-SAW".into(),
            card_version: "v1".into(),
            card_digest: Digest32([0x5a; 32]),
            measurement_time_us: 1_800_000_000_000_000,
        }
    }

    #[test]
    fn twelve_green_tonnes_at_25pct_wet_equals_9_dry_and_one_third_dry_basis() {
        let wet = MaterialLotMass::from_green(
            Ratio::new(12, 1).unwrap(),
            MoistureBasis::WetBasis(Ratio::new(1, 4).unwrap()),
            BillingBasis::OvenDryTonnes,
        )
        .unwrap();
        assert_eq!(wet.oven_dry_tonnes, Ratio::new(9, 1).unwrap());
        assert_eq!(wet.water_tonnes, Ratio::new(3, 1).unwrap());
        assert_eq!(wet.mc_db, Ratio::new(1, 3).unwrap());

        let dry = MaterialLotMass::from_green(
            Ratio::new(12, 1).unwrap(),
            MoistureBasis::DryBasis(Ratio::new(1, 3).unwrap()),
            BillingBasis::GreenTonnes,
        )
        .unwrap();
        wet.verify_equivalent_representation(&dry).unwrap();

        // Equivalent prices: $100/dry t == $75/green t -> both bill $900.00 exactly!
        assert_eq!(wet.bill_cents(10_000).unwrap(), 90_000);
        assert_eq!(dry.bill_cents(7_500).unwrap(), 90_000);

        // Swapped basis tag (25% mislabeled as DryBasis(1/4)) yields 9.6 dry t -> REFUSED!
        let swapped = MaterialLotMass::from_green(
            Ratio::new(12, 1).unwrap(),
            MoistureBasis::DryBasis(Ratio::new(1, 4).unwrap()),
            BillingBasis::OvenDryTonnes,
        )
        .unwrap();
        assert!(wet.verify_equivalent_representation(&swapped).is_err());
    }

    #[test]
    fn split_rounding_residual_and_permutation_conservation() {
        // 12 green t @ 25% wb = 9 dry t; at $111.11/dry t -> 9 * 11_111 = 99_999 cents.
        // Wait: test a 3-way equal split of 10 dry t @ $1.00/dry t = 1_000 cents!
        // 3 * round(1000/3) = 3 * 333 = 999 cents -> explicit +1 cent residual!
        let lot = MaterialLotMass::from_green(
            Ratio::new(40, 3).unwrap(),
            MoistureBasis::WetBasis(Ratio::new(1, 4).unwrap()),
            BillingBasis::OvenDryTonnes,
        )
        .unwrap();
        assert_eq!(lot.oven_dry_tonnes, Ratio::new(10, 1).unwrap());

        let specs = vec![
            SplitPartSpec {
                delivery_id: "DEL-A".into(),
                debtor_id: "DEBTOR-1".into(),
                share: Ratio::new(1, 3).unwrap(),
            },
            SplitPartSpec {
                delivery_id: "DEL-B".into(),
                debtor_id: "DEBTOR-1".into(),
                share: Ratio::new(1, 3).unwrap(),
            },
            SplitPartSpec {
                delivery_id: "DEL-C".into(),
                debtor_id: "DEBTOR-2".into(),
                share: Ratio::new(1, 3).unwrap(),
            },
        ];
        let res = split_and_bill_lot(&lot, 100, &specs, "DEL-A").unwrap();
        assert_eq!(res.whole_lot_cents, 1_000);
        assert_eq!(res.rounding_residual_cents, 1);
        assert_eq!(res.parts[0].final_billed_cents, 334);
        assert_eq!(res.parts[1].final_billed_cents, 333);
        assert_eq!(res.parts[2].final_billed_cents, 333);
        assert_eq!(
            res.parts.iter().map(|p| p.final_billed_cents).sum::<i64>(),
            1_000
        );
    }

    #[test]
    fn residue_distinct_services_allowed_and_repeated_service_refuses_172() {
        let mut ledger =
            MillSettlementLedger::new("OWNER-SABINE", "GROUP-MILL", 500_000, Ratio::new(30, 1).unwrap())
                .unwrap();
        // Distinct services on the SAME residue lot are allowed:
        ledger
            .claim_residue_service(ResidueServiceRecord {
                residue_id: "RES-01".into(),
                service_kind: "chip_furnish".into(),
                debtor_id: "DEBTOR-A".into(),
                amount_cents: 12_000,
                collected_cents: 0,
                owner_boundary: "OWNER-SABINE".into(),
            })
            .unwrap();
        ledger
            .claim_residue_service(ResidueServiceRecord {
                residue_id: "RES-01".into(),
                service_kind: "bark_hog_fuel".into(),
                debtor_id: "DEBTOR-B".into(),
                amount_cents: 4_500,
                collected_cents: 0,
                owner_boundary: "OWNER-SABINE".into(),
            })
            .unwrap();

        // Repeated economic service on RES-01 refuses 172 (or .ref172 adapter)
        let err = ledger
            .claim_residue_service(ResidueServiceRecord {
                residue_id: "RES-01".into(),
                service_kind: "chip_furnish".into(),
                debtor_id: "DEBTOR-A".into(),
                amount_cents: 12_000,
                collected_cents: 0,
                owner_boundary: "OWNER-SABINE".into(),
            })
            .unwrap_err();
        let loc = err.refusal.where_().as_str();
        assert!(
            err.code() == RefusalCode(172) || (err.code() == RefusalCode(161) && loc.ends_with(".ref172")),
            "expected 172 or .ref172 adapter, got {} ({loc})",
            err.code()
        );
    }

    #[test]
    fn missing_card_and_swapped_debtor_proceeds_caught_even_with_equal_total() {
        let mut bad_card = sample_card();
        bad_card.card_id.clear();
        assert!(bad_card.validate().is_err());

        let mass = MaterialLotMass::from_green(
            Ratio::new(12, 1).unwrap(),
            MoistureBasis::WetBasis(Ratio::new(1, 4).unwrap()),
            BillingBasis::OvenDryTonnes,
        )
        .unwrap();

        let make_ledger = |pay_a: i64, pay_b: i64| {
            let mut l = MillSettlementLedger::new(
                "OWNER-1",
                "GRP-1",
                250_000,
                Ratio::new(20, 1).unwrap(),
            )
            .unwrap();
            l.admit_delivery_invoice(LotInvoiceRecord {
                lot_id: "LOT-1".into(),
                delivery_id: "DEL-1".into(),
                debtor_id: "DEBTOR-A".into(),
                card: sample_card(),
                mass,
                billed_cents: 90_000,
                rounding_residual_cents: 0,
                collected_cents: 0,
                owner_boundary: "OWNER-1".into(),
            })
            .unwrap();
            l.admit_delivery_invoice(LotInvoiceRecord {
                lot_id: "LOT-2".into(),
                delivery_id: "DEL-2".into(),
                debtor_id: "DEBTOR-B".into(),
                card: sample_card(),
                mass,
                billed_cents: 90_000,
                rounding_residual_cents: 0,
                collected_cents: 0,
                owner_boundary: "OWNER-1".into(),
            })
            .unwrap();
            l.record_delivery_payment("PAY-1", "DEL-1", "DEBTOR-A", pay_a)
                .unwrap();
            l.record_delivery_payment("PAY-2", "DEL-2", "DEBTOR-B", pay_b)
                .unwrap();
            l
        };

        let expected = make_ledger(60_000, 30_000);
        // Same consolidated collected total (90_000), same consolidated net (180_000),
        // but proceeds swapped across DEBTOR-A and DEBTOR-B!
        let swapped = make_ledger(30_000, 60_000);
        assert_eq!(
            expected.ending_rights().unwrap().total_collected_cents,
            swapped.ending_rights().unwrap().total_collected_cents
        );
        let mismatch = reconcile_lot_and_debtor_ledger(&expected, &swapped)
            .expect_err("swapped proceeds across debtors must fail lot/debtor join");
        assert_eq!(mismatch.scope, "delivery:DEL-1");
        assert_eq!(mismatch.field, "collected_cents");
    }
}

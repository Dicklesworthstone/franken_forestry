//! Candidate replay for frozen minimized `FMT-ADVCASE-1` fixtures (§35.5, BD-735,
//! LEAD DECISIONS B3D-WP-08-17, B3D-WP-08-19).
//!
//! This is the ONLY module inside `testpit::adversarial` that executes K4/S0 candidate mechanisms:
//! - `KA-ADV-TIED` against BD-650 (`crate::monitors::drift::DriftMonitor`);
//! - `KA-ADV-MOISTURE` against BD-032 (`fforest_core::units::moisture::dry_from_wet`) and
//!   BD-049 (`fforest_core::units::apply_card_interval`).
//!
//! (`KA-ADV-STALE` links S1 `fforest-ledger` in `tests/adversarial_stale.rs`, and BD-270 witness /
//! `InvalidMechanism` gate checks live in `crate::gates::adv_witness` respecting `gates -> testpit`.)

use crate::monitors::drift::{
    DriftLimits, DriftMonitor, DriftObservation, DriftRegistration, RandomnessKind,
    RankProofAdmission, draw_rank, fixture_key,
};
use crate::monitors::forestry::{MonitorKind, NullBasis, NullContract};
use fforest_core::canonical::{self, Canonical, Value};
use fforest_core::data_contract::LicenceTier;
use fforest_core::ids::{
    CardId, CodeClassId, CodeId, Digest32, MethodEditionId, RegionId, Sha256, StudyId, Url,
};
use fforest_core::money::wide::{WideFrac, WorkBudget};
use fforest_core::refusal::{REF_218, REF_240, Refusal};
use fforest_core::snapshot::DocRef;
use fforest_core::time::SeasonMask;
use fforest_core::units::{
    AxisBound, AxisKey, BasisSet, CardBinding, CardForm, CardSupport, ConversionCard,
    EvidenceClass, ExactQty, MeasUnit, MeasurandId, MeasuredQty, MemCardBook, QuantityKind, Ratio,
    UnitRegistry, ValidityBox, apply_card_interval, moisture::dry_from_wet,
};

fn r218(loc: &str) -> Refusal {
    Refusal::at(REF_218, loc).expect("built-in 218")
}

fn r240(loc: &str) -> Refusal {
    Refusal::at(REF_240, loc).expect("built-in 240")
}

/// Summary of replaying `KA-ADV-TIED` against BD-650's `DriftMonitor`.
#[derive(Clone, Debug, PartialEq)]
pub struct TiedReplaySummary {
    pub steps_replayed: usize,
    pub crossed_at_20: bool,
    pub mean_upper_at_20: f64,
    pub final_lo_at_20: u32,
    pub final_hi_at_20: u32,
    pub audit_digests_count: usize,
}

/// Replay `KA-ADV-TIED` minimized stream (`{"stream":[0,0,...,0]}`) on BD-650's `DriftMonitor`.
pub fn replay_ka_adv_tied(minimized_bytes: &[u8]) -> Result<TiedReplaySummary, Refusal> {
    let val = canonical::decode(minimized_bytes).map_err(|_| r218("adversarial.replay.tied.p8"))?;
    let stream_arr = val
        .get("stream")
        .and_then(Value::as_array)
        .ok_or_else(|| r218("adversarial.replay.tied.stream"))?;
    if stream_arr.len() < 20 {
        return Err(r218("adversarial.replay.tied.len"));
    }

    let study = StudyId(Digest32([0x51; 32]));
    let segment = Digest32([0x52; 32]);
    let monitor = Digest32([0x53; 32]);
    let alpha = Ratio::new(1, 100).expect("1/100");
    let contract = NullContract {
        monitor: MonitorKind::Drift,
        basis: NullBasis::RankExchangeability,
        order_and_scope: Digest32([0x54; 32]),
        filtration: Digest32([0x55; 32]),
        predictable_bets: Digest32([0x56; 32]),
        moment_or_exchangeability: Digest32([0x57; 32]),
        missingness: Digest32([0x58; 32]),
        randomization: Digest32([0x59; 32]),
        dependence: Digest32([0x5a; 32]),
        validity_review: None,
        alpha: Some(alpha),
    };
    let reg = DriftRegistration {
        study,
        segment,
        monitor,
        epoch: 1,
        first_ordinal: 0,
        alpha,
        allocation: Digest32([0x5b; 32]),
        randomness: RandomnessKind::PhiloxFixture,
    };
    let mut dm = DriftMonitor::new(
        reg,
        contract,
        RankProofAdmission::DiagnosticOnly,
        DriftLimits::default(),
    )
    .map_err(|_| r240("adversarial.replay.tied.monitor_init"))?;

    let mut final_lo = 0u32;
    let mut final_hi = 0u32;
    let mut audits = 0usize;

    for (idx, elem) in stream_arr.iter().enumerate() {
        let residual = f64::from_value(elem).map_err(|_| r218("adversarial.replay.tied.elem"))?;
        let ordinal = idx as u32;
        let (_n, lo, hi) = dm
            .tie_range(residual)
            .map_err(|_| r240("adversarial.replay.tied.tie_range"))?;
        let fkey = fixture_key(study, segment, 1, ordinal)
            .map_err(|_| r240("adversarial.replay.tied.fixture_key"))?;
        let mut word_idx = 0u64;
        let mut iter = std::iter::from_fn(|| {
            let w = fkey.word(word_idx);
            word_idx += 1;
            Some(w)
        });
        let draw =
            draw_rank(lo, hi, &mut iter, 64).map_err(|_| r240("adversarial.replay.tied.draw"))?;
        let settlement = Digest32::derive("KA-ADV-TIED/settlement", &ordinal.to_le_bytes());
        let step = dm
            .advance(
                ordinal,
                settlement,
                DriftObservation::Residual(residual),
                &draw.consumed,
            )
            .map_err(|_| r240("adversarial.replay.tied.advance"))?;
        if let Some(audit) = step.record.audit {
            let _ = audit
                .digest()
                .map_err(|_| r218("adversarial.replay.tied.audit_digest"))?;
            audits += 1;
        }
        if idx + 1 == 20 {
            final_lo = lo;
            final_hi = hi;
        }
    }

    Ok(TiedReplaySummary {
        steps_replayed: stream_arr.len(),
        crossed_at_20: dm.crossed(),
        mean_upper_at_20: *dm.mean().hi(),
        final_lo_at_20: final_lo,
        final_hi_at_20: final_hi,
        audit_digests_count: audits,
    })
}

/// Summary of replaying `KA-ADV-MOISTURE` against BD-032 `dry_from_wet` and BD-049
/// `apply_card_interval`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MoistureReplaySummary {
    pub dry_lo: Ratio,
    pub dry_hi: Ratio,
    pub squared_lo: WideFrac,
    pub squared_hi: WideFrac,
    pub affine_lo: WideFrac,
    pub affine_hi: WideFrac,
    pub affine_half_width: WideFrac,
}

/// Replay `KA-ADV-MOISTURE` minimized input against real BD-032 (`dry_from_wet`) and
/// BD-049 (`apply_card_interval`).
pub fn replay_ka_adv_moisture(minimized_bytes: &[u8]) -> Result<MoistureReplaySummary, Refusal> {
    let val =
        canonical::decode(minimized_bytes).map_err(|_| r218("adversarial.replay.moisture.p8"))?;
    let wet_lo = Ratio::from_value(
        val.get("wet_lo")
            .ok_or_else(|| r218("adversarial.replay.moisture.wet_lo"))?,
    )
    .map_err(|_| r218("adversarial.replay.moisture.wet_lo"))?;
    let wet_hi = Ratio::from_value(
        val.get("wet_hi")
            .ok_or_else(|| r218("adversarial.replay.moisture.wet_hi"))?,
    )
    .map_err(|_| r218("adversarial.replay.moisture.wet_hi"))?;

    let dry_lo = dry_from_wet(wet_lo).map_err(|_| r240("adversarial.replay.moisture.dry_lo"))?;
    let dry_hi = dry_from_wet(wet_hi).map_err(|_| r240("adversarial.replay.moisture.dry_hi"))?;

    let registry = UnitRegistry::embedded().map_err(|_| r240("adversarial.replay.units"))?;
    let u = MeasUnit(21);
    let m_from = MeasurandId::new(
        QuantityKind::Dimensionless,
        MethodEditionId::new("adv.moisture.in").expect("id"),
        BasisSet::new(),
    )
    .expect("measurand");
    let m_to = MeasurandId::new(
        QuantityKind::Dimensionless,
        MethodEditionId::new("adv.moisture.out").expect("id"),
        BasisSet::new(),
    )
    .expect("measurand");
    let support = CardSupport {
        species_group: CodeId::new("pine").expect("code"),
        product: None,
        region: RegionId::new("us-se").expect("region"),
        diameter_class: None,
        season: SeasonMask::ALL_YEAR,
        mill: None,
    };
    let valid_box = ValidityBox::new(vec![(
        AxisKey::Code(CodeClassId::new("species").expect("class")),
        AxisBound::Codes([CodeId::new("pine").expect("code")].into_iter().collect()),
    )])
    .expect("box");
    let doc = DocRef::ReferenceOnly {
        sha256: Sha256([0x44; 32]),
        locator: Url::parse("urn:fforest:adv:moisture").expect("url"),
        licence: LicenceTier::T1PublicDomain,
    };

    let sq_card = ConversionCard::new(
        CardId::new("adv-moisture-squared").expect("id"),
        m_from.clone(),
        m_to.clone(),
        support.clone(),
        CardForm::Table(vec![
            (ExactQty::new(9, 0, u), ExactQty::new(81, 0, u)),
            (ExactQty::new(10, 0, u), ExactQty::new(100, 0, u)),
            (ExactQty::new(11, 0, u), ExactQty::new(121, 0, u)),
        ]),
        None,
        EvidenceClass::Derived,
        valid_box.clone(),
        doc.clone(),
    )
    .map_err(|_| r240("adversarial.replay.moisture.sq_card"))?;
    let sq_binding = CardBinding::new(&sq_card, u, u, &registry)
        .map_err(|_| r240("adversarial.replay.moisture.sq_binding"))?;
    let mut book = MemCardBook::new();
    book.insert(sq_card.clone());
    let mut work = WorkBudget::default();
    let sq_lo_in =
        MeasuredQty::from_exact(ExactQty::new(9, 0, u), m_from.clone(), &registry, &mut work)
            .map_err(|_| r240("adversarial.replay.moisture.sq_lo"))?;
    let sq_hi_in =
        MeasuredQty::from_exact(ExactQty::new(11, 0, u), m_from.clone(), &registry, &mut work)
            .map_err(|_| r240("adversarial.replay.moisture.sq_hi"))?;
    let sq_img = apply_card_interval(
        &sq_card,
        &sq_lo_in,
        &sq_hi_in,
        &sq_binding,
        &book,
        &registry,
        &mut work,
    )
    .map_err(|_| r240("adversarial.replay.moisture.sq_eval"))?;

    let aff_card = ConversionCard::new(
        CardId::new("adv-moisture-affine").expect("id"),
        m_from.clone(),
        m_to,
        support,
        CardForm::Table(vec![
            (ExactQty::new(95, 0, u), ExactQty::new(240, 0, u)),
            (ExactQty::new(105, 0, u), ExactQty::new(260, 0, u)),
        ]),
        None,
        EvidenceClass::Derived,
        valid_box,
        doc,
    )
    .map_err(|_| r240("adversarial.replay.moisture.aff_card"))?;
    let aff_binding = CardBinding::new(&aff_card, u, u, &registry)
        .map_err(|_| r240("adversarial.replay.moisture.aff_binding"))?;
    book.insert(aff_card.clone());
    let aff_lo_in =
        MeasuredQty::from_exact(ExactQty::new(95, 0, u), m_from.clone(), &registry, &mut work)
            .map_err(|_| r240("adversarial.replay.moisture.aff_lo"))?;
    let aff_hi_in =
        MeasuredQty::from_exact(ExactQty::new(105, 0, u), m_from, &registry, &mut work)
            .map_err(|_| r240("adversarial.replay.moisture.aff_hi"))?;
    let aff_img = apply_card_interval(
        &aff_card,
        &aff_lo_in,
        &aff_hi_in,
        &aff_binding,
        &book,
        &registry,
        &mut work,
    )
    .map_err(|_| r240("adversarial.replay.moisture.aff_eval"))?;

    let half_width = aff_img
        .upper()
        .sub(aff_img.lower(), &mut work)
        .and_then(|span| span.div(&WideFrac::integer(2), &mut work))
        .map_err(|_| r240("adversarial.replay.moisture.half_width"))?;

    Ok(MoistureReplaySummary {
        dry_lo,
        dry_hi,
        squared_lo: sq_img.lower().clone(),
        squared_hi: sq_img.upper().clone(),
        affine_lo: aff_img.lower().clone(),
        affine_hi: aff_img.upper().clone(),
        affine_half_width: half_width,
    })
}

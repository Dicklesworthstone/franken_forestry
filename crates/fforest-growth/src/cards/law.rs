//! §32.5 Wood-moisture law analogues (Eq. 4-5, Eq. 4-9, Eq. 5-3) and `LawCompleteness`
//! (BD-450; INV-CARD-3, B3D-WP-14-15, B3D-WP-14-16).
//!
//! All card-bound evaluations check completeness (`532`), moisture dry-basis convention (`531`),
//! parameter domain guards (`532`), and validity-box ∩ equation-domain intersection (`533`).
//! Eq. 5-3 uses `fforest_core::lift::det::pow` (L-02) so every output is `BitwisePortable`.

use std::fmt;

use fforest_core::lift::det;
use fforest_core::refusal::{REF_531, REF_532, REF_533, Refusal};
use fforest_core::units::MoistureBasis;

use super::reader::{
    CardBasis, CardClaim, CardCorpus, CardValue, Pack, SpeciesId, basis_of, make_refusal,
};
use super::twins::{twin_for_species, upstream_card};

/// Typed dry-bulb temperature in degrees Celsius (INV-UNIT-1).
#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
pub struct TempCelsius(pub f64);

/// Typed fractional relative humidity in `(0, 1)` (INV-UNIT-1).
#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
pub struct RelativeHumidity(pub f64);

/// Typed dry-basis wood moisture content in percent (e.g. `12.0` = 12%, INV-UNIT-1).
#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
pub struct DryMoisturePct(pub f64);

/// Typed physical property magnitude on a consistent unit basis for Eq. 5-3 (INV-UNIT-1).
#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
pub struct PropertyValue(pub f64);

/// §32.10 wood-moisture handbook equations.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum WoodEquation {
    Eq4_5,
    Eq4_9,
    Eq5_3,
}

impl WoodEquation {
    pub const ALL: [Self; 3] = [Self::Eq4_5, Self::Eq4_9, Self::Eq5_3];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Eq4_5 => "Eq4_5",
            Self::Eq4_9 => "Eq4_9",
            Self::Eq5_3 => "Eq5_3",
        }
    }

    /// Exact required property names sorted bytewise (B3D-WP-14-15).
    pub const fn required_properties(self) -> &'static [&'static str] {
        match self {
            Self::Eq4_5 => REQUIRED_EQ4_5,
            Self::Eq4_9 => REQUIRED_EQ4_9,
            Self::Eq5_3 => REQUIRED_EQ5_3,
        }
    }
}

impl fmt::Display for WoodEquation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Exact 13 Hailwood-Horrobin EMC coefficients sorted bytewise (B3D-WP-14-15).
pub const REQUIRED_EQ4_5: &[&str] = &[
    "wood_emc_hailwood_horrobin_k1_constant",
    "wood_emc_hailwood_horrobin_k1_per_celsius",
    "wood_emc_hailwood_horrobin_k1_per_celsius_squared",
    "wood_emc_hailwood_horrobin_k2_constant",
    "wood_emc_hailwood_horrobin_k2_per_celsius",
    "wood_emc_hailwood_horrobin_k2_per_celsius_squared",
    "wood_emc_hailwood_horrobin_k_constant",
    "wood_emc_hailwood_horrobin_k_per_celsius",
    "wood_emc_hailwood_horrobin_k_per_celsius_squared",
    "wood_emc_hailwood_horrobin_numerator",
    "wood_emc_hailwood_horrobin_w_constant",
    "wood_emc_hailwood_horrobin_w_per_celsius",
    "wood_emc_hailwood_horrobin_w_per_celsius_squared",
];

/// Exact 2 Eq. 4-9 shrinkage claims sorted bytewise (B3D-WP-14-15).
pub const REQUIRED_EQ4_9: &[&str] = &[
    "fiber_saturation_moisture_content",
    "volumetric_shrinkage_green_to_ovendry",
];

/// Exact 3 Eq. 5-3 bending-modulus moisture-adjustment claims sorted bytewise (B3D-WP-14-15).
pub const REQUIRED_EQ5_3: &[&str] = &[
    "modulus_of_elasticity_bending",
    "moisture_law_green_bending_modulus",
    "moisture_law_intersection_moisture_content",
];

/// §32.10 completeness summary for one `(species, equation)` pair (INV-CARD-3).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LawCompleteness {
    pub equation: WoodEquation,
    pub species: SpeciesId,
    pub present: Vec<String>,
    pub missing: Vec<String>,
}

impl LawCompleteness {
    pub fn is_complete(&self) -> bool {
        self.missing.is_empty()
    }
}

fn sanitize(raw: &str) -> String {
    raw.chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | ',' | ':' | '=') {
                c
            } else {
                '_'
            }
        })
        .collect()
}

fn ref_532(eq: WoodEquation, pack_id: &str, missing: &[String], twin_id: Option<&str>) -> Refusal {
    let missing_csv = missing.join(",");
    let loc = match twin_id {
        Some(tid) => format!(
            "card/law={}/pack={}/missing={}/twin={}",
            eq.as_str(),
            sanitize(pack_id),
            sanitize(&missing_csv),
            sanitize(tid)
        ),
        None => format!(
            "card/law={}/pack={}/missing={}",
            eq.as_str(),
            sanitize(pack_id),
            sanitize(&missing_csv)
        ),
    };
    make_refusal(REF_532, &loc)
}

fn ref_533(eq: WoodEquation, pack_id: &str, nearest: &str, extend: &str) -> Refusal {
    let loc = format!(
        "card/law={}/pack={}/nearest={}/extend={}",
        eq.as_str(),
        sanitize(pack_id),
        sanitize(nearest),
        sanitize(extend)
    );
    make_refusal(REF_533, &loc)
}

fn resolve_pack<'a>(corpus: &'a CardCorpus, pack: &str) -> Result<&'a Pack, Refusal> {
    if let Some(p) = corpus.pack_any(pack) {
        return Ok(p);
    }
    // Falls back to upstream_card to produce canonical 537 with twin id if present.
    upstream_card(corpus, pack)
}

fn scalar_si(claim: &CardClaim, eq: WoodEquation, pack_id: &str) -> Result<f64, Refusal> {
    match &claim.value {
        CardValue::Scalar(q) => Ok(q.si),
        CardValue::Curve { .. } => {
            Err(ref_532(eq, pack_id, std::slice::from_ref(&claim.property), None))
        }
    }
}

fn require_dry_basis_moisture(corpus: &CardCorpus, pack: &Pack) -> Result<(), Refusal> {
    match basis_of(pack, "moisture_content", &corpus.conventions)? {
        CardBasis::Moisture(MoistureBasis::DryBasis) => Ok(()),
        _ => Err(make_refusal(
            REF_531,
            &format!("card/pack={}/key=moisture_content", sanitize(&pack.pack_id)),
        )),
    }
}

/// Required-claim check for one `(pack, equation)`. Never refuses for incompleteness;
/// returns `present` and `missing` sorted bytewise over exact B3D-WP-14-15 names.
pub fn law_completeness(
    corpus: &CardCorpus,
    pack: &str,
    eq: WoodEquation,
) -> Result<LawCompleteness, Refusal> {
    let p = resolve_pack(corpus, pack)?;
    let mut present = Vec::new();
    let mut missing = Vec::new();
    for &req in eq.required_properties() {
        if p.claim_by_property(req).is_some() {
            present.push(req.to_owned());
        } else {
            missing.push(req.to_owned());
        }
    }
    Ok(LawCompleteness {
        equation: eq,
        species: p.pack_id.clone(),
        present,
        missing,
    })
}

/// Eq. 4-5 Hailwood-Horrobin equilibrium moisture content.
/// `temp`: temperature in °C; `rh`: fractional relative humidity in `(0, 1)`.
/// Returns `M` in dry-basis percent.
pub fn emc_eq4_5(
    corpus: &CardCorpus,
    emc_pack: &str,
    temp: TempCelsius,
    rh: RelativeHumidity,
) -> Result<f64, Refusal> {
    let t_c = temp.0;
    let h = rh.0;
    let p = resolve_pack(corpus, emc_pack)?;
    let comp = law_completeness(corpus, &p.pack_id, WoodEquation::Eq4_5)?;
    if !comp.is_complete() {
        let twin_id = (!p.is_twin)
            .then(|| twin_for_species(corpus, &p.pack_id).map(|t| t.pack_id.as_str()))
            .flatten();
        return Err(ref_532(
            WoodEquation::Eq4_5,
            &p.pack_id,
            &comp.missing,
            twin_id,
        ));
    }

    // Intersect temperature (K) and relative_humidity (1) validity across all 13 coefficients.
    let mut t_lo = f64::NEG_INFINITY;
    let mut t_hi = f64::INFINITY;
    let mut h_lo = 0.0_f64;
    let mut h_hi = 1.0_f64;
    for &req in REQUIRED_EQ4_5 {
        let c = p.claim_by_property(req).expect("checked complete");
        if let Some(&(lo, hi, _, _)) = c.validity_ranges.get("temperature") {
            t_lo = t_lo.max(lo);
            t_hi = t_hi.min(hi);
        }
        if let Some(&(lo, hi, _, _)) = c.validity_ranges.get("relative_humidity") {
            h_lo = h_lo.max(lo);
            h_hi = h_hi.min(hi);
        }
    }

    let t_k = t_c + 273.15;
    if !t_c.is_finite()
        || !h.is_finite()
        || t_lo > t_hi
        || h_lo > h_hi
        || t_k < t_lo
        || t_k > t_hi
        || h < h_lo
        || h > h_hi
        || h <= 0.0
        || h >= 1.0
    {
        let nearest_t_c = (t_k.clamp(t_lo, t_hi)) - 273.15;
        let nearest_h = h.clamp(h_lo, h_hi);
        let nearest = format!("T_C={nearest_t_c:.4},h={nearest_h:.4}");
        return Err(ref_533(
            WoodEquation::Eq4_5,
            &p.pack_id,
            &nearest,
            "UA-FSIM-6",
        ));
    }

    let get = |name: &str| -> Result<f64, Refusal> {
        let c = p.claim_by_property(name).expect("checked complete");
        scalar_si(c, WoodEquation::Eq4_5, &p.pack_id)
    };
    let num = get("wood_emc_hailwood_horrobin_numerator")?;
    let w = get("wood_emc_hailwood_horrobin_w_constant")?
        + get("wood_emc_hailwood_horrobin_w_per_celsius")? * t_c
        + get("wood_emc_hailwood_horrobin_w_per_celsius_squared")? * t_c * t_c;
    let k = get("wood_emc_hailwood_horrobin_k_constant")?
        + get("wood_emc_hailwood_horrobin_k_per_celsius")? * t_c
        + get("wood_emc_hailwood_horrobin_k_per_celsius_squared")? * t_c * t_c;
    let k1 = get("wood_emc_hailwood_horrobin_k1_constant")?
        + get("wood_emc_hailwood_horrobin_k1_per_celsius")? * t_c
        + get("wood_emc_hailwood_horrobin_k1_per_celsius_squared")? * t_c * t_c;
    let k2 = get("wood_emc_hailwood_horrobin_k2_constant")?
        + get("wood_emc_hailwood_horrobin_k2_per_celsius")? * t_c
        + get("wood_emc_hailwood_horrobin_k2_per_celsius_squared")? * t_c * t_c;

    let kh = k * h;
    if !(w > 0.0 && kh < 1.0) {
        return Err(ref_533(
            WoodEquation::Eq4_5,
            &p.pack_id,
            &format!("T_C={t_c:.4},h={h:.4}"),
            "UA-FSIM-6",
        ));
    }
    let k1_kh = k1 * kh;
    let k1_k2_kh2 = k1 * k2 * kh * kh;
    let denom = 1.0 + k1_kh + k1_k2_kh2;
    if !denom.is_finite() || denom <= 0.0 {
        return Err(ref_533(
            WoodEquation::Eq4_5,
            &p.pack_id,
            &format!("T_C={t_c:.4},h={h:.4}"),
            "UA-FSIM-6",
        ));
    }
    let m = (num / w) * (kh / (1.0 - kh) + (k1_kh + 2.0 * k1_k2_kh2) / denom);
    if !m.is_finite() || m < 0.0 {
        return Err(ref_533(
            WoodEquation::Eq4_5,
            &p.pack_id,
            &format!("T_C={t_c:.4},h={h:.4}"),
            "UA-FSIM-6",
        ));
    }
    Ok(m)
}

/// Eq. 4-9 volumetric shrinkage below fibre saturation `M_fs`.
/// `moisture`: dry-basis percent. Returns `(S fraction of green volume, V / V_green)`.
pub fn shrinkage_eq4_9(
    corpus: &CardCorpus,
    pack: &str,
    moisture: DryMoisturePct,
) -> Result<(f64, f64), Refusal> {
    let m = moisture.0;
    let p = resolve_pack(corpus, pack)?;
    let comp = law_completeness(corpus, &p.pack_id, WoodEquation::Eq4_9)?;
    if !comp.is_complete() {
        let twin_id = (!p.is_twin)
            .then(|| twin_for_species(corpus, &p.pack_id).map(|t| t.pack_id.as_str()))
            .flatten();
        return Err(ref_532(
            WoodEquation::Eq4_9,
            &p.pack_id,
            &comp.missing,
            twin_id,
        ));
    }
    require_dry_basis_moisture(corpus, p)?;

    let s0_claim = p
        .claim_by_property("volumetric_shrinkage_green_to_ovendry")
        .expect("checked complete");
    let mfs_claim = p
        .claim_by_property("fiber_saturation_moisture_content")
        .expect("checked complete");

    let s0 = scalar_si(s0_claim, WoodEquation::Eq4_9, &p.pack_id)?;
    let mfs_frac = scalar_si(mfs_claim, WoodEquation::Eq4_9, &p.pack_id)?;
    let mfs = mfs_frac * 100.0;

    if !(0.0..1.0).contains(&s0) {
        return Err(ref_532(
            WoodEquation::Eq4_9,
            &p.pack_id,
            &["volumetric_shrinkage_green_to_ovendry".to_owned()],
            None,
        ));
    }
    if !mfs.is_finite() || mfs <= 0.0 {
        return Err(ref_532(
            WoodEquation::Eq4_9,
            &p.pack_id,
            &["fiber_saturation_moisture_content".to_owned()],
            None,
        ));
    }

    let mut lo = 0.0_f64;
    let mut hi = mfs;
    for claim in [s0_claim, mfs_claim] {
        if let Some(&(c_lo, c_hi, _, _)) = claim.validity_ranges.get("moisture_content") {
            lo = lo.max(c_lo * 100.0);
            hi = hi.min(c_hi * 100.0);
        }
    }
    if !m.is_finite() || lo > hi || m < lo || m > hi {
        let nearest = if m.is_finite() { m.clamp(lo, hi) } else { lo };
        return Err(ref_533(
            WoodEquation::Eq4_9,
            &p.pack_id,
            &format!("M={nearest:.4}pct"),
            &p.pack_id,
        ));
    }

    let s = if m == mfs {
        0.0
    } else {
        s0 * (1.0 - m / mfs)
    };
    let v_ratio = 1.0 - s;
    Ok((s, v_ratio))
}

/// Eq. 5-3 bending-modulus moisture adjustment on a pinned or twin card.
/// `moisture`: dry-basis percent. Returns `P(M)` in Pa (SI).
pub fn property_eq5_3(
    corpus: &CardCorpus,
    pack: &str,
    moisture: DryMoisturePct,
) -> Result<f64, Refusal> {
    let m = moisture.0;
    let p = resolve_pack(corpus, pack)?;
    let comp = law_completeness(corpus, &p.pack_id, WoodEquation::Eq5_3)?;
    if !comp.is_complete() {
        let twin_id = (!p.is_twin)
            .then(|| twin_for_species(corpus, &p.pack_id).map(|t| t.pack_id.as_str()))
            .flatten();
        return Err(ref_532(
            WoodEquation::Eq5_3,
            &p.pack_id,
            &comp.missing,
            twin_id,
        ));
    }
    require_dry_basis_moisture(corpus, p)?;

    let p12_claim = p
        .claim_by_property("modulus_of_elasticity_bending")
        .expect("checked complete");
    let pg_claim = p
        .claim_by_property("moisture_law_green_bending_modulus")
        .expect("checked complete");
    let mp_claim = p
        .claim_by_property("moisture_law_intersection_moisture_content")
        .expect("checked complete");

    let p12 = scalar_si(p12_claim, WoodEquation::Eq5_3, &p.pack_id)?;
    let pg = scalar_si(pg_claim, WoodEquation::Eq5_3, &p.pack_id)?;
    let mp = scalar_si(mp_claim, WoodEquation::Eq5_3, &p.pack_id)? * 100.0;

    if !p12.is_finite() || p12 <= 0.0 {
        return Err(ref_532(
            WoodEquation::Eq5_3,
            &p.pack_id,
            &["modulus_of_elasticity_bending".to_owned()],
            None,
        ));
    }
    if !pg.is_finite() || pg <= 0.0 {
        return Err(ref_532(
            WoodEquation::Eq5_3,
            &p.pack_id,
            &["moisture_law_green_bending_modulus".to_owned()],
            None,
        ));
    }
    if !mp.is_finite() || mp <= 12.0 {
        return Err(ref_532(
            WoodEquation::Eq5_3,
            &p.pack_id,
            &["moisture_law_intersection_moisture_content".to_owned()],
            None,
        ));
    }

    // Reference-point binding: P_12's 12% moisture validity binds M = 12, not every query M.
    if let Some(&(r_lo, r_hi, _, _)) = p12_claim.validity_ranges.get("moisture_content") {
        let r_lo_pct = r_lo * 100.0;
        let r_hi_pct = r_hi * 100.0;
        if 12.0 < r_lo_pct - 1e-12 || 12.0 > r_hi_pct + 1e-12 {
            return Err(ref_532(
                WoodEquation::Eq5_3,
                &p.pack_id,
                &["modulus_of_elasticity_bending".to_owned()],
                None,
            ));
        }
    }

    // Intersect P_g and M_p moisture validity boxes (admits M >= M_p only if P_g validity admits it).
    let mut lo = 0.0_f64;
    let mut hi = mp;
    let mut pg_admits_above_mp = false;
    if let Some(&(pg_lo, pg_hi, _, _)) = pg_claim.validity_ranges.get("moisture_content") {
        let pg_lo_pct = pg_lo * 100.0;
        let pg_hi_pct = pg_hi * 100.0;
        lo = lo.max(pg_lo_pct);
        if pg_hi_pct > mp {
            pg_admits_above_mp = true;
            hi = pg_hi_pct;
        } else {
            hi = hi.min(pg_hi_pct);
        }
    }
    if let Some(&(mp_lo, mp_hi, _, _)) = mp_claim.validity_ranges.get("moisture_content") {
        let mp_lo_pct = mp_lo * 100.0;
        let mp_hi_pct = mp_hi * 100.0;
        lo = lo.max(mp_lo_pct);
        if !pg_admits_above_mp {
            hi = hi.min(mp_hi_pct);
        }
    }

    if !m.is_finite() || lo > hi || m < lo || m > hi {
        let nearest = if m.is_finite() { m.clamp(lo, hi) } else { lo };
        return Err(ref_533(
            WoodEquation::Eq5_3,
            &p.pack_id,
            &format!("M={nearest:.4}pct"),
            "UA-FSIM-3",
        ));
    }

    if m >= mp {
        return Ok(pg);
    }
    Ok(moisture_adjusted_property(
        PropertyValue(p12),
        PropertyValue(pg),
        DryMoisturePct(mp),
        DryMoisturePct(m),
    ))
}

/// Explicit Eq. 5-3 evaluation: `P(M) = P_12 * (P_12 / P_g)^((12 - M) / (M_p - 12))`.
/// Uses `fforest_core::lift::det::pow` (L-02) for cross-ISA bitwise determinism.
pub fn moisture_adjusted_property(
    p12: PropertyValue,
    pg: PropertyValue,
    mp: DryMoisturePct,
    moisture: DryMoisturePct,
) -> f64 {
    let (p12, pg, mp, m) = (p12.0, pg.0, mp.0, moisture.0);
    if m == 12.0 {
        return p12;
    }
    let exponent = (12.0 - m) / (mp - 12.0);
    p12 * det::pow(p12 / pg, exponent)
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use fforest_core::assurance::CardPin;
    use fforest_core::card_conventions::load_card_conventions;
    use fforest_core::refusal::{REF_531, REF_532, REF_533, row as refusal_row};
    use fforest_core::units::MoistureBasis;

    use super::*;
    use crate::cards::embedded_corpus;
    use crate::cards::reader::{
        ACTIVE_FF_SIM_REV, CardBasis, CardConvention, PackSource, parse_pack, read_pinned,
    };

    fn load_corpus() -> CardCorpus {
        let pin = CardPin::from_p8(embedded_corpus::CARDPIN_JSON).expect("cardpin");
        let files = embedded_corpus::pinned_file_map();
        let convs = load_card_conventions(embedded_corpus::CARD_CONVENTIONS_TOML).expect("convs");
        read_pinned(&pin, &files, &convs).expect("read_pinned")
    }

    fn load_corpus_with_loblolly_conv_and_twins() -> CardCorpus {
        let mut corpus = load_corpus();
        corpus.conventions.push(CardConvention {
            pack: "pine-loblolly-fpl-gtr282".to_owned(),
            axis: "moisture_content".to_owned(),
            basis: CardBasis::Moisture(MoistureBasis::DryBasis),
            citation: "pine-loblolly-fpl-gtr282/manifest.tsv:26".to_owned(),
        });
        let convs = load_card_conventions(embedded_corpus::CARD_CONVENTIONS_TOML).expect("convs");
        for &(twin_id, manifest, props) in embedded_corpus::TWIN_PACKS {
            let mut src = BTreeMap::new();
            src.insert("properties.tsv".to_owned(), props.to_vec());
            corpus.insert_twin(twin_id, manifest, &src, &convs).unwrap();
        }
        corpus
    }

    #[test]
    fn sitka_eq5_3_12_18_24_full_precision_and_display() {
        let corpus = load_corpus();
        let p12 = property_eq5_3(&corpus, "spruce-sitka-fpl-gtr282", DryMoisturePct(12.0)).unwrap();
        let p18 = property_eq5_3(&corpus, "spruce-sitka-fpl-gtr282", DryMoisturePct(18.0)).unwrap();
        let p24 = property_eq5_3(&corpus, "spruce-sitka-fpl-gtr282", DryMoisturePct(24.0)).unwrap();

        assert_eq!(p12, 10_800.0e6);
        let rel18 = ((p18 / 1e6) - 9813.452474636008).abs() / 9813.452474636008;
        let rel24 = ((p24 / 1e6) - 8917.023099253665).abs() / 8917.023099253665;
        assert!(rel18 <= 1e-12, "rel18={rel18}");
        assert!(rel24 <= 1e-12, "rel24={rel24}");

        // Display three decimals in MPa.
        assert_eq!(format!("{:.3}", p12 / 1e6), "10800.000");
        assert_eq!(format!("{:.3}", p18 / 1e6), "9813.452");
        assert_eq!(format!("{:.3}", p24 / 1e6), "8917.023");

        // Bit-equal to lift::det::pow composed directly.
        let manual = 10_800.0e6 * det::pow(10_800.0e6 / 8_500.0e6, (12.0 - 18.0) / (27.0 - 12.0));
        assert_eq!(p18.to_bits(), manual.to_bits());

        // Above M_p outside P_g validity refuses 533 (M = 28).
        let err =
            property_eq5_3(&corpus, "spruce-sitka-fpl-gtr282", DryMoisturePct(28.0)).unwrap_err();
        assert_eq!(err.code(), REF_533);
        assert_eq!(err.exit().0, 3);
        assert!(err.where_().as_str().contains("nearest=M=27"));
    }

    #[test]
    fn emc_eq4_5_known_answer_and_guards() {
        let corpus = load_corpus();
        let pack = "wood-emc-hailwood-horrobin-fpl-gtr282";
        let m = emc_eq4_5(&corpus, pack, TempCelsius(21.1), RelativeHumidity(0.65)).unwrap();
        let rel = (m - 11.958481095521307).abs() / 11.958481095521307;
        assert!(rel <= 1e-12, "rel={rel} m={m}");
        assert_eq!(format!("{m:.4}"), "11.9585");

        // Outside temperature (271.15 K < 271.95 K) and RH (0.04, 0.96) refuse 533.
        assert_eq!(
            emc_eq4_5(&corpus, pack, TempCelsius(-2.0), RelativeHumidity(0.65))
                .unwrap_err()
                .code(),
            REF_533
        );
        assert_eq!(
            emc_eq4_5(&corpus, pack, TempCelsius(21.1), RelativeHumidity(0.04))
                .unwrap_err()
                .code(),
            REF_533
        );
        assert_eq!(
            emc_eq4_5(&corpus, pack, TempCelsius(21.1), RelativeHumidity(0.96))
                .unwrap_err()
                .code(),
            REF_533
        );

        // Missing coefficient refuses 532.
        let mut missing_corpus = corpus.clone();
        missing_corpus
            .packs
            .get_mut(pack)
            .unwrap()
            .claims
            .retain(|c| c.property != "wood_emc_hailwood_horrobin_k2_per_celsius");
        let err = emc_eq4_5(
            &missing_corpus,
            pack,
            TempCelsius(21.1),
            RelativeHumidity(0.65),
        )
        .unwrap_err();
        assert_eq!(err.code(), REF_532);
        assert!(
            err.where_()
                .as_str()
                .contains("wood_emc_hailwood_horrobin_k2_per_celsius")
        );
    }

    #[test]
    fn loblolly_eq4_9_known_answer_and_eq5_3_532() {
        let corpus = load_corpus_with_loblolly_conv_and_twins();
        let (s, vr) =
            shrinkage_eq4_9(&corpus, "pine-loblolly-fpl-gtr282", DryMoisturePct(15.0)).unwrap();
        assert!((s - 0.0615).abs() / 0.0615 <= 1e-12);
        assert!((vr - 0.9385).abs() / 0.9385 <= 1e-12);

        // Exact zero at M = M_fs.
        let (s0, vr0) =
            shrinkage_eq4_9(&corpus, "pine-loblolly-fpl-gtr282", DryMoisturePct(30.0)).unwrap();
        assert_eq!(s0, 0.0);
        assert_eq!(vr0, 1.0);

        // Above M_fs refuses 533.
        assert_eq!(
            shrinkage_eq4_9(&corpus, "pine-loblolly-fpl-gtr282", DryMoisturePct(31.0))
                .unwrap_err()
                .code(),
            REF_533
        );

        // Loblolly Eq. 4-9 complete, Eq. 5-3 incomplete.
        let c49 = law_completeness(&corpus, "pine-loblolly-fpl-gtr282", WoodEquation::Eq4_9).unwrap();
        assert!(c49.is_complete());
        let c53 = law_completeness(&corpus, "pine-loblolly-fpl-gtr282", WoodEquation::Eq5_3).unwrap();
        assert!(!c53.is_complete());
        assert_eq!(
            c53.missing,
            vec![
                "moisture_law_green_bending_modulus",
                "moisture_law_intersection_moisture_content"
            ]
        );

        // With twin present, 532 detail names BOTH missing claims sorted bytewise AND twin id!
        let err_with_twin =
            property_eq5_3(&corpus, "pine-loblolly-fpl-gtr282", DryMoisturePct(18.0)).unwrap_err();
        assert_eq!(err_with_twin.code(), REF_532);
        assert_eq!(err_with_twin.exit().0, 3);
        let loc = err_with_twin.where_().as_str();
        assert!(loc.contains(
            "missing=moisture_law_green_bending_modulus,moisture_law_intersection_moisture_content"
        ));
        assert!(loc.contains("twin=pine-loblolly-fpl-gtr282-twin"));

        // Without twin, 532 names only the missing claims.
        let mut no_twins = corpus.clone();
        no_twins.twins.clear();
        let err_no_twin =
            property_eq5_3(&no_twins, "pine-loblolly-fpl-gtr282", DryMoisturePct(18.0)).unwrap_err();
        assert_eq!(err_no_twin.code(), REF_532);
        assert!(!err_no_twin.where_().as_str().contains("twin="));
    }

    #[test]
    fn hickory_and_gtr190_spellings_do_not_count_and_required_sets_exact() {
        let corpus = load_corpus();
        assert_eq!(WoodEquation::Eq4_5.required_properties().len(), 13);
        assert_eq!(WoodEquation::Eq4_9.required_properties().len(), 2);
        assert_eq!(WoodEquation::Eq5_3.required_properties().len(), 3);
        for eq in WoodEquation::ALL {
            let req = eq.required_properties();
            assert!(req.windows(2).all(|w| w[0].as_bytes() < w[1].as_bytes()));
        }

        let teak = law_completeness(&corpus, "teak-fpl-gtr190", WoodEquation::Eq5_3).unwrap();
        assert!(
            teak.missing
                .contains(&"modulus_of_elasticity_bending".to_owned())
        );
        let hickory =
            law_completeness(&corpus, "stick-hickory-shagbark-fpl-gtr282", WoodEquation::Eq5_3)
                .unwrap();
        assert_eq!(hickory.species, "stick-hickory-shagbark-fpl-gtr282");
        assert!(
            hickory
                .missing
                .contains(&"moisture_law_green_bending_modulus".to_owned())
        );
    }

    #[test]
    fn white_ash_and_explicit_identity_and_convention_removed_531() {
        let p8 = moisture_adjusted_property(
            PropertyValue(103_000.0),
            PropertyValue(66_000.0),
            DryMoisturePct(24.0),
            DryMoisturePct(8.0),
        );
        assert!((p8 - 119_500.0).abs() < 50.0, "p8={p8}");
        assert_eq!(
            moisture_adjusted_property(
                PropertyValue(103_000.0),
                PropertyValue(66_000.0),
                DryMoisturePct(24.0),
                DryMoisturePct(12.0),
            ),
            103_000.0
        );

        let mut corpus = load_corpus();
        corpus.conventions.clear();
        let err =
            property_eq5_3(&corpus, "spruce-sitka-fpl-gtr282", DryMoisturePct(18.0)).unwrap_err();
        assert_eq!(err.code(), REF_531);
        assert_eq!(err.exit().0, 3);
    }

    #[test]
    fn parameter_guards_refuse_532() {
        let m = "frankensim.matdb-manifest.v3\npack_id\tguard-fpl-gtr282\nredistribution\tpermitted\tUS Gov\ncitation\tTable 1\nlicense\tWork-of-the-US-Government-Public-Use-Permitted\nsource\tprimary\tproperties.tsv\tmaterial-tsv-v1\naxis\tmoisture_content\tmoisture_content\tmoisture-dry-mass\n";
        let make_corpus = |props: &str| {
            let mut src = BTreeMap::new();
            src.insert("properties.tsv".to_owned(), props.as_bytes().to_vec());
            let pack = parse_pack(
                m.as_bytes(),
                &src,
                PackSource::upstream(
                    ACTIVE_FF_SIM_REV,
                    "data/matdb/seed-v1/guard-fpl-gtr282/manifest.tsv",
                    BTreeMap::new(),
                ),
                &[],
            )
            .unwrap();
            let mut corpus = load_corpus();
            corpus.packs.insert(pack.pack_id.clone(), pack);
            corpus
        };

        // P_12 <= 0, P_g <= 0, M_p == 12 each refuse 532.
        for (p12, pg, mp) in [("0", "8500", "27"), ("10800", "-1", "27"), ("10800", "8500", "12")] {
            let props = format!(
                "frankensim.matdb-source.v1\nobservation\to1\tspec\tTable 5-3a\t-\n\
                scalar\tc1\to1\tmodulus_of_elasticity_bending\t{p12}\tMPa\tconstant\nuncertainty\tc1\tunstated\t-\t-\t-\t-\n\
                scalar\tc2\to1\tmoisture_law_green_bending_modulus\t{pg}\tMPa\tconstant\nuncertainty\tc2\tunstated\t-\t-\t-\t-\n\
                scalar\tc3\to1\tmoisture_law_intersection_moisture_content\t{mp}\t%\tconstant\nuncertainty\tc3\tunstated\t-\t-\t-\t-\n"
            );
            let c = make_corpus(&props);
            assert_eq!(
                property_eq5_3(&c, "guard-fpl-gtr282", DryMoisturePct(12.0))
                    .unwrap_err()
                    .code(),
                REF_532
            );
        }

        // S_0 == 1.0 (100%) and M_fs == 0 refuse 532.
        for (s0, mfs) in [("100", "30"), ("12.3", "0")] {
            let props = format!(
                "frankensim.matdb-source.v1\nobservation\to1\tspec\tTable 4-3\t-\n\
                scalar\tc1\to1\tvolumetric_shrinkage_green_to_ovendry\t{s0}\t%\tconstant\nuncertainty\tc1\tunstated\t-\t-\t-\t-\n\
                scalar\tc2\to1\tfiber_saturation_moisture_content\t{mfs}\t%\tconstant\nuncertainty\tc2\tunstated\t-\t-\t-\t-\n"
            );
            let c = make_corpus(&props);
            assert_eq!(
                shrinkage_eq4_9(&c, "guard-fpl-gtr282", DryMoisturePct(0.0))
                    .unwrap_err()
                    .code(),
                REF_532
            );
        }
    }

    #[test]
    fn properties_monotone_linear_partition_and_bitwise_determinism() {
        let corpus = load_corpus_with_loblolly_conv_and_twins();

        // Eq. 5-3 monotone decreasing on [0, M_p) when P12 > Pg.
        let mut prev = f64::INFINITY;
        for m in 0..27 {
            let val =
                property_eq5_3(&corpus, "spruce-sitka-fpl-gtr282", DryMoisturePct(m as f64))
                    .unwrap();
            assert!(val < prev);
            prev = val;
        }

        // Eq. 4-9 linear in M.
        let (s1, _) =
            shrinkage_eq4_9(&corpus, "pine-loblolly-fpl-gtr282", DryMoisturePct(5.0)).unwrap();
        let (s2, _) =
            shrinkage_eq4_9(&corpus, "pine-loblolly-fpl-gtr282", DryMoisturePct(20.0)).unwrap();
        let expected_diff = 0.123 * (20.0 - 5.0) / 30.0;
        assert!(((s1 - s2) - expected_diff).abs() / expected_diff <= 1e-12);

        // Eq. 4-5 monotone increasing in h.
        let mut prev_emc = -1.0;
        for step in 1..=18 {
            let h = 0.05 * (step as f64);
            let val = emc_eq4_5(
                &corpus,
                "wood-emc-hailwood-horrobin-fpl-gtr282",
                TempCelsius(20.0),
                RelativeHumidity(h),
            )
            .unwrap();
            assert!(val > prev_emc);
            prev_emc = val;
        }

        // Completeness present/missing partition.
        for pack in corpus.packs.keys() {
            for eq in WoodEquation::ALL {
                let comp = law_completeness(&corpus, pack, eq).unwrap();
                let mut combined = comp.present.clone();
                combined.extend(comp.missing.iter().cloned());
                combined.sort();
                let expected: Vec<String> =
                    eq.required_properties().iter().map(|s| (*s).to_owned()).collect();
                assert_eq!(combined, expected);
            }
        }

        // Pure Send + Sync and bitwise-identical across independent corpus instances (zero
        // `std::thread::spawn` in K0 per `xtask check-caps` / INV-CX-1).
        fn assert_send_sync<T: Send + Sync>() {}
        assert_send_sync::<CardCorpus>();
        let c1 = corpus.clone();
        let c2 = corpus.clone();
        let r1 = (
            property_eq5_3(&c1, "spruce-sitka-fpl-gtr282", DryMoisturePct(18.0))
                .unwrap()
                .to_bits(),
            emc_eq4_5(
                &c1,
                "wood-emc-hailwood-horrobin-fpl-gtr282",
                TempCelsius(21.1),
                RelativeHumidity(0.65),
            )
            .unwrap()
            .to_bits(),
        );
        let r2 = (
            property_eq5_3(&c2, "spruce-sitka-fpl-gtr282", DryMoisturePct(18.0))
                .unwrap()
                .to_bits(),
            emc_eq4_5(
                &c2,
                "wood-emc-hailwood-horrobin-fpl-gtr282",
                TempCelsius(21.1),
                RelativeHumidity(0.65),
            )
            .unwrap()
            .to_bits(),
        );
        assert_eq!(r1, r2);
    }

    #[test]
    fn app_i_532_fields_complete() {
        let r = refusal_row(REF_532).expect("532 row");
        assert_eq!(r.exit.0, 3);
        assert!(!r.retryable);
        assert_eq!(r.retry_after_s, None);
        assert_eq!(r.fix_cmd, None);
        assert!(!r.fix_hint.is_empty());
        assert_eq!(r.docs.as_str(), "robot-docs#FFOREST-REF-532");
    }
}

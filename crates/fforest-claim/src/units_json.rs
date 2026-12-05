//! Pure K0 P-8 JSON read functions backing the six M0 `fforest units *` read leaves
//! (§8.7, BD-049; `units_map_json` is built by BD-050 on `derive`/`map`).
//!
//! No I/O, no clock, no network (INV-CX-1): callers pass resolved claims, cards,
//! bases, rates, and calendars; each function emits canonical P-8 JSON bytes.

use crate::claim::Claim;
use fforest_core::canonical::{self, Canonical, Value, obj};
use fforest_core::ids::{CodeId, RegionId};
use fforest_core::money::{FaUnitRef, MoneyBasis, RateClaim};
use fforest_core::refusal::{REF_218, Refusal};
use fforest_core::time::{GrowthCalendar, ReportingCalendar, SeasonMask, SiteCalendar};
use fforest_core::units::{
    BasisTag, ConstantRow, ConversionCard, MeasurandId, ProductClass,
};

fn p8_err() -> Refusal {
    Refusal::at(REF_218, "units_json.encode").expect("registered 218")
}

/// Optional filter for [`units_cards_json`] matching `--support`.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct CardSupportFilter {
    pub species_group: Option<CodeId>,
    pub product: Option<ProductClass>,
    pub region: Option<RegionId>,
    pub season: Option<SeasonMask>,
    pub mill: Option<String>,
}

impl CardSupportFilter {
    fn matches(&self, card: &ConversionCard) -> bool {
        let sup = card.support();
        if let Some(ref sp) = self.species_group
            && &sup.species_group != sp
        {
            return false;
        }
        if let Some(prod) = self.product
            && sup.product != Some(prod)
        {
            return false;
        }
        if let Some(ref reg) = self.region
            && &sup.region != reg
        {
            return false;
        }
        if let Some(mask) = self.season {
            // Filter season must be covered by the card's supported season mask.
            if (sup.season.0 & mask.0) != mask.0 {
                return false;
            }
        }
        if let Some(ref mill) = self.mill
            && sup.mill.as_deref() != Some(mill.as_str())
        {
            return false;
        }
        true
    }
}

/// Calendar target for [`units_calendar_show_json`] (`--site` or `--source`).
#[derive(Clone, Copy, Debug)]
pub enum CalendarShowRef<'a> {
    Site(&'a SiteCalendar),
    Source(&'a ReportingCalendar),
    Growth(&'a GrowthCalendar),
}

/// Read function backing `fforest units show <claim>`.
/// Returns P-8 JSON with measurand, unit, bases, QtySpec scale, and any log-scale
/// rule edition and merchandising spec declared in the claim's basis set.
pub fn units_show_json(claim: &Claim) -> Result<Vec<u8>, Refusal> {
    let mut rule = Value::Null;
    let mut merch = Value::Null;
    for tag in claim.qty.bases.iter() {
        match tag {
            BasisTag::Rule(id) => rule = id.to_value(),
            BasisTag::Merch(id) => merch = id.to_value(),
            _ => {}
        }
    }
    let val = obj([
        ("bases", claim.qty.bases.to_value()),
        ("claim_id", claim.id.to_value()),
        ("measurand", claim.measurand.to_value()),
        ("merch", merch),
        ("rule", rule),
        ("scale", claim.qty.scale.to_value()),
        ("unit", claim.qty.unit.to_value()),
    ]);
    canonical::to_bytes(&val).map_err(|_| p8_err())
}

/// Read function backing `fforest units cards --from <m> --to <m> [--support ...]`.
/// Lists every registered conversion card matching `(from, to)` and optional
/// `support_filter` (sorted by `CardId`) plus any supplied definitional constants
/// from `registries/units.toml`.
pub fn units_cards_json(
    from: &MeasurandId,
    to: &MeasurandId,
    support_filter: Option<&CardSupportFilter>,
    cards: &[ConversionCard],
    constants: &[ConstantRow],
) -> Result<Vec<u8>, Refusal> {
    let mut matched: Vec<&ConversionCard> = cards
        .iter()
        .filter(|c| {
            c.from() == from
                && c.to() == to
                && support_filter.is_none_or(|f| f.matches(c))
        })
        .collect();
    matched.sort_by(|a, b| a.id().cmp(b.id()));

    let card_vals: Vec<Value> = matched
        .into_iter()
        .map(|c| {
            obj([
                ("card_ref", c.card_ref().to_value()),
                ("evidence", c.evidence().to_value()),
                ("from", c.from().to_value()),
                ("id", c.id().to_value()),
                ("support", c.support().to_value()),
                ("to", c.to().to_value()),
                ("validity", c.validity().to_value()),
            ])
        })
        .collect();

    let mut const_sorted: Vec<&ConstantRow> = constants.iter().collect();
    const_sorted.sort_by(|a, b| a.id.cmp(&b.id));
    let const_vals: Vec<Value> = const_sorted
        .into_iter()
        .map(|r| {
            obj([
                ("factor", r.factor.to_value()),
                ("from", r.from.to_value()),
                ("id", Value::str(r.id.clone())),
                ("rule_edition", r.rule_edition.to_value()),
                ("to", r.to.to_value()),
            ])
        })
        .collect();

    let val = obj([
        ("cards", Value::Array(card_vals)),
        ("constants", Value::Array(const_vals)),
        ("from", from.to_value()),
        ("to", to.to_value()),
    ]);
    canonical::to_bytes(&val).map_err(|_| p8_err())
}

/// Read function backing `fforest units money show <claim> --basis`.
/// Emits canonical P-8 JSON with the claim's money unit (`FaUnitRef`) and
/// resolved `MoneyBasis` (level, tax, financing, content-addressed `basis_id`).
pub fn units_money_show_json(
    claim: &Claim,
    unit: &FaUnitRef,
    basis: &MoneyBasis,
) -> Result<Vec<u8>, Refusal> {
    let basis_id = basis.id().map_err(|_| p8_err())?;
    let val = obj([
        ("basis", basis.to_value()),
        ("basis_id", basis_id.to_value()),
        ("claim_id", claim.id.to_value()),
        ("unit", unit.to_value()),
    ]);
    canonical::to_bytes(&val).map_err(|_| p8_err())
}

/// Read function backing `fforest units money rate show <rate>`.
/// Emits canonical P-8 JSON with rate value, basis id, optional resolved basis,
/// `valuation_at`, compounding, day count, and source.
pub fn units_money_rate_show_json(
    rate: &RateClaim,
    resolved_basis: Option<&MoneyBasis>,
) -> Result<Vec<u8>, Refusal> {
    let basis_val = match resolved_basis {
        Some(b) => b.to_value(),
        None => Value::Null,
    };
    let val = obj([
        ("basis", basis_val),
        ("rate", rate.to_value()),
    ]);
    canonical::to_bytes(&val).map_err(|_| p8_err())
}

/// Read function backing `fforest units time show <claim>`.
/// Emits canonical P-8 JSON with the claim's `TemporalStamp` (valid, collected,
/// available, recorded, vintage).
pub fn units_time_show_json(claim: &Claim) -> Result<Vec<u8>, Refusal> {
    let val = obj([
        ("claim_id", claim.id.to_value()),
        ("time", claim.time.to_value()),
    ]);
    canonical::to_bytes(&val).map_err(|_| p8_err())
}

/// Read function backing `fforest units calendar show --site|--source`.
/// Emits canonical P-8 JSON with zone rules ref & day boundary (site), or
/// source & period rule (reporting), or region & year boundary (growth).
pub fn units_calendar_show_json(cal: CalendarShowRef<'_>) -> Result<Vec<u8>, Refusal> {
    let val = match cal {
        CalendarShowRef::Site(s) => obj([
            ("calendar", s.to_value()),
            ("kind", Value::str("site")),
        ]),
        CalendarShowRef::Source(r) => obj([
            ("calendar", r.to_value()),
            ("kind", Value::str("source")),
        ]),
        CalendarShowRef::Growth(g) => obj([
            ("calendar", g.to_value()),
            ("kind", Value::str("growth")),
        ]),
    };
    canonical::to_bytes(&val).map_err(|_| p8_err())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::claim::{Claim, EvidenceClass, TransformCap, tests::sample_draft};
    use fforest_core::canonical::{from_bytes, to_bytes};
    use fforest_core::data_contract::LicenceTier;
    use fforest_core::ids::{
        CardId, CodeClassId, CodeId, MethodEditionId, RegionId, Sha256, SourceId, Url,
    };
    use fforest_core::money::{
        Compounding, DayCount, Financing, MoneyBasis, PriceLevel, RateClaim, RateSource, TaxBasis,
    };
    use fforest_core::snapshot::DocRef;
    use fforest_core::time::{
        DayOffset, DayOfYear, ForestTime, GrowthCalendar, PeriodRule, ReportingCalendar,
        SeasonMask, SiteCalendar, ZoneRulesRef,
    };
    use fforest_core::units::{
        AxisBound, AxisKey, BasisSet, BasisTag, CardForm, CardSupport, ConversionCard, ExactQty,
        MeasUnit, MeasurandId, MerchSpecId, QuantityKind, Ratio, RuleEditionId, ValidityBox,
    };

    fn assert_p8_canonical(bytes: &[u8]) -> Value {
        let v: Value = from_bytes(bytes).expect("valid P-8 JSON");
        assert_eq!(to_bytes(&v).unwrap(), bytes, "not canonical P-8");
        v
    }

    fn sample_claim(unit: MeasUnit, extra_bases: &[BasisTag]) -> Claim {
        let mut draft = sample_draft(unit);
        for b in extra_bases {
            draft.qty.bases.insert(b.clone());
        }
        let cap = TransformCap::derived(draft.provenance.transform(), EvidenceClass::Derived, true);
        Claim::new(draft, &[], cap).unwrap()
    }

    fn sample_card(id: &str, from: MeasurandId, to: MeasurandId, region: &str) -> ConversionCard {
        ConversionCard::new(
            CardId(id.into()),
            from,
            to,
            CardSupport {
                species_group: CodeId("pine".into()),
                product: None,
                region: RegionId(region.into()),
                diameter_class: None,
                season: SeasonMask::ALL_YEAR,
                mill: None,
            },
            CardForm::Constant(ExactQty::new(1, 0, MeasUnit(21))),
            None,
            EvidenceClass::Derived,
            ValidityBox::new(vec![(
                AxisKey::Code(CodeClassId("species".into())),
                AxisBound::Codes([CodeId("pine".into())].into_iter().collect()),
            )])
            .unwrap(),
            DocRef::ReferenceOnly {
                sha256: Sha256([0x11; 32]),
                locator: Url::parse("urn:test:card").unwrap(),
                licence: LicenceTier::T1PublicDomain,
            },
        )
        .unwrap()
    }

    #[test]
    fn units_show_json_golden() {
        let claim = sample_claim(
            MeasUnit(16),
            &[
                BasisTag::Rule(RuleEditionId("doyle.v1".into())),
                BasisTag::Merch(MerchSpecId("logs.16ft".into())),
            ],
        );
        let bytes = units_show_json(&claim).unwrap();
        let v = assert_p8_canonical(&bytes);
        assert_eq!(v.get("rule").and_then(Value::as_str), Some("doyle.v1"));
        assert_eq!(v.get("merch").and_then(Value::as_str), Some("logs.16ft"));
        assert_eq!(v.get("unit"), Some(&Value::Int(16)));
        assert_eq!(v.get("scale"), Some(&Value::Int(0)));
        assert!(v.get("measurand").is_some());
        assert!(v.get("bases").is_some());
    }

    #[test]
    fn units_cards_json_golden() {
        let from = MeasurandId::new(
            QuantityKind::Mass,
            MethodEditionId("scale.v1".into()),
            [BasisTag::Green].into_iter().collect::<BasisSet>(),
        )
        .unwrap();
        let to = MeasurandId::new(
            QuantityKind::Mass,
            MethodEditionId("scale.v1".into()),
            [BasisTag::OvenDry].into_iter().collect::<BasisSet>(),
        )
        .unwrap();

        // Empty case
        let empty_bytes = units_cards_json(&from, &to, None, &[], &[]).unwrap();
        let ev = assert_p8_canonical(&empty_bytes);
        assert_eq!(ev.get("cards"), Some(&Value::Array(vec![])));
        assert_eq!(ev.get("constants"), Some(&Value::Array(vec![])));

        // Two-card case (sorted by CardId) + constant + region filter
        let c_b = sample_card("card-b", from.clone(), to.clone(), "us-se");
        let c_a = sample_card("card-a", from.clone(), to.clone(), "us-nw");
        let constant = ConstantRow {
            id: "ft-to-m".into(),
            from: MeasUnit(6),
            to: MeasUnit(5),
            factor: Ratio::new(381, 1250).unwrap(),
            rule_edition: None,
        };
        let two_bytes =
            units_cards_json(
                &from,
                &to,
                None,
                &[c_b.clone(), c_a.clone()],
                std::slice::from_ref(&constant),
            )
                .unwrap();
        let tv = assert_p8_canonical(&two_bytes);
        let Value::Array(arr) = tv.get("cards").unwrap() else {
            panic!("cards array");
        };
        assert_eq!(arr.len(), 2);
        assert_eq!(arr[0].get("id").and_then(Value::as_str), Some("card-a"));
        assert_eq!(arr[1].get("id").and_then(Value::as_str), Some("card-b"));

        let filter = CardSupportFilter {
            region: Some(RegionId("us-se".into())),
            ..Default::default()
        };
        let filt_bytes =
            units_cards_json(&from, &to, Some(&filter), &[c_b, c_a], &[constant]).unwrap();
        let fv = assert_p8_canonical(&filt_bytes);
        let Value::Array(farr) = fv.get("cards").unwrap() else {
            panic!("filtered cards array");
        };
        assert_eq!(farr.len(), 1);
        assert_eq!(farr[0].get("id").and_then(Value::as_str), Some("card-b"));
    }

    #[test]
    fn units_money_show_json_golden() {
        let claim = sample_claim(MeasUnit(21), &[]);
        let unit = FaUnitRef {
            code: "USD".into(),
            version: 1,
        };
        let basis = MoneyBasis {
            level: PriceLevel::Nominal,
            tax: TaxBasis::PreTax,
            financing: Financing::Unlevered,
        };
        let bytes = units_money_show_json(&claim, &unit, &basis).unwrap();
        let v = assert_p8_canonical(&bytes);
        assert_eq!(
            v.get("basis_id").and_then(Value::as_str),
            Some(basis.id().unwrap().0.to_hex().as_str())
        );
        assert!(v.get("unit").is_some());
        assert!(v.get("basis").is_some());
    }

    #[test]
    fn units_money_rate_show_json_golden() {
        let basis = MoneyBasis {
            level: PriceLevel::Nominal,
            tax: TaxBasis::PreTax,
            financing: Financing::Unlevered,
        };
        let rate = RateClaim {
            value: Ratio::new(7, 100).unwrap(),
            basis: basis.id().unwrap(),
            valuation_at: ForestTime::from_micros(1_750_000_000_000_000),
            compounding: Compounding::Annual,
            day_count: DayCount::Act365Fixed,
            source: RateSource::OwnerHurdle,
        };
        let bytes = units_money_rate_show_json(&rate, Some(&basis)).unwrap();
        let v = assert_p8_canonical(&bytes);
        assert!(v.get("basis").is_some());
        let rate_v = v.get("rate").unwrap();
        assert_eq!(rate_v.get("value").and_then(Value::as_str), Some("7/100"));
        assert_eq!(
            rate_v.get("compounding").and_then(Value::as_str),
            Some("Annual")
        );
    }

    #[test]
    fn units_time_show_json_golden() {
        let claim = sample_claim(MeasUnit(11), &[]);
        let bytes = units_time_show_json(&claim).unwrap();
        let v = assert_p8_canonical(&bytes);
        let tv = v.get("time").unwrap();
        assert!(tv.get("valid").is_some());
        assert!(tv.get("available").is_some());
        assert!(tv.get("recorded").is_some());
        assert!(tv.get("collected").is_some());
        assert!(tv.get("vintage").is_some());
    }

    #[test]
    fn units_calendar_show_json_golden() {
        // Site calendar
        let site = SiteCalendar::new(
            ZoneRulesRef::new("2025b", "America/New_York").unwrap(),
            DayOffset::new(4 * 3600).unwrap(),
        )
        .unwrap();
        let s_bytes = units_calendar_show_json(CalendarShowRef::Site(&site)).unwrap();
        let sv = assert_p8_canonical(&s_bytes);
        assert_eq!(sv.get("kind").and_then(Value::as_str), Some("site"));
        let sc = sv.get("calendar").unwrap();
        assert_eq!(sc.get("day_boundary"), Some(&Value::Int(14_400)));
        assert_eq!(
            sc.get("zone").and_then(|z| z.get("tzdata_release")).and_then(Value::as_str),
            Some("2025b")
        );

        // Source reporting calendar
        let rep = ReportingCalendar::new(SourceId("ttpt".into()), PeriodRule::Bimonthly).unwrap();
        let r_bytes = units_calendar_show_json(CalendarShowRef::Source(&rep)).unwrap();
        let rv = assert_p8_canonical(&r_bytes);
        assert_eq!(rv.get("kind").and_then(Value::as_str), Some("source"));
        let rc = rv.get("calendar").unwrap();
        assert_eq!(rc.get("source").and_then(Value::as_str), Some("ttpt"));
        assert_eq!(rc.get("periods").and_then(Value::as_str), Some("Bimonthly"));

        // Growth calendar
        let grow = GrowthCalendar::new(DayOfYear::new(3, 1).unwrap(), RegionId("us-se".into()))
            .unwrap();
        let g_bytes = units_calendar_show_json(CalendarShowRef::Growth(&grow)).unwrap();
        let gv = assert_p8_canonical(&g_bytes);
        assert_eq!(gv.get("kind").and_then(Value::as_str), Some("growth"));
    }
}

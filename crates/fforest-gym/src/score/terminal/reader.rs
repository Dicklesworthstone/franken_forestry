//! Strict FMT-CAPPROG-1 supplied-recipe decoding. Loaded claims are re-admitted.
use super::*;
use fforest_core::{
    canonical::{self, Canonical, Value},
    ids::{EvidenceRef, LandbaseId, ScenarioDrawId, StandId, SupportRef, WorldKind},
    money::{FaUnitRef, MoneyBasisId, RateClaim, Rounding},
    time::GrowthCalendar,
    units::EvidenceClass,
};
use fforest_market::value::{CashBasis, dcf::DcfBasis};

fn bad() -> TerminalError {
    invalid(
        218,
        "terminal.codec",
        "invalid typed supplied valuation record",
    )
}
fn fields(value: &Value, names: &[&str]) -> Result<(), TerminalError> {
    canonical::require_fields(value, names)
        .map(|_| ())
        .map_err(|_| bad())
}
fn get<'a>(value: &'a Value, name: &str) -> Result<&'a Value, TerminalError> {
    value.get(name).ok_or_else(bad)
}
fn read<T: Canonical>(value: &Value, name: &str) -> Result<T, TerminalError> {
    T::from_value(get(value, name)?).map_err(|_| bad())
}
fn source(value: &Value) -> Result<ValueSource, TerminalError> {
    fields(value, &["reference", "class"])?;
    Ok(ValueSource {
        reference: read::<EvidenceRef>(value, "reference")?,
        class: read::<EvidenceClass>(value, "class")?,
    })
}
fn list(value: &Value) -> Result<TreeListKey, TerminalError> {
    fields(value, &["realization", "particle", "stand"])?;
    Ok(TreeListKey {
        realization: read(value, "realization")?,
        particle: read(value, "particle")?,
        stand: read::<StandId>(value, "stand")?,
    })
}
fn physical(value: &Value) -> Result<StepContext, TerminalError> {
    fields(value, &["world", "landbase", "calendar", "from", "list"])?;
    Ok(StepContext {
        world: read::<WorldKind>(value, "world")?,
        landbase: read::<LandbaseId>(value, "landbase")?,
        calendar: read::<GrowthCalendar>(value, "calendar")?,
        from: read::<ForestTime>(value, "from")?,
        list: list(get(value, "list")?)?,
    })
}

pub(super) fn frozen(
    ctl: &KernelCtl<'_>,
    bytes: &[u8],
    bases: &MoneyBasisBook,
    scales: &FaUnitScales,
    work_limit: u64,
) -> Result<FrozenEpisodeValuation, TerminalError> {
    ctl.meter().checkpoint()?;
    if bytes.len() > MAX_TERMINAL_RECORD_BYTES {
        return Err(invalid(
            624,
            "terminal.codec",
            "record exceeds its byte ceiling",
        ));
    }
    let value = canonical::decode(bytes).map_err(|_| bad())?;
    fields(
        &value,
        &[
            "format",
            "version",
            "kind",
            "scope",
            "world",
            "support",
            "unit",
            "basis",
            "draw",
            "rights",
            "rate",
            "rate_source",
            "rate_available_at",
            "endpoint_source",
            "endpoint_available_at",
            "rounding",
            "carry",
            "source",
            "known_at",
            "stands",
        ],
    )?;
    if read::<String>(&value, "format")? != "FMT-CAPPROG-1"
        || read::<u16>(&value, "version")? != 1
        || read::<String>(&value, "kind")? != "SuppliedEpisodeValuation"
    {
        return Err(bad());
    }
    let known_at = read::<ForestTime>(&value, "known_at")?;
    if known_at > ctl.now {
        return Err(invalid(
            108,
            "terminal.codec",
            "stored recipe was unavailable at restoration",
        ));
    }
    let carry = match get(&value, "carry")?.as_str() {
        Some("Included") => CarryTreatment::Included,
        Some("Excluded") => CarryTreatment::Excluded,
        _ => return Err(bad()),
    };
    let endpoint = OperatingCashEndpoint {
        basis: DcfBasis {
            world: read::<WorldKind>(&value, "world")?,
            cash: CashBasis {
                support: read::<SupportRef>(&value, "support")?,
                per: None,
            },
            unit: read::<FaUnitRef>(&value, "unit")?,
            money: read::<MoneyBasisId>(&value, "basis")?,
        },
        draw: read::<ScenarioDrawId>(&value, "draw")?,
        rights: read::<Vec<RightsBundleRef>>(&value, "rights")?,
        rate: read::<RateClaim>(&value, "rate")?,
        rate_source: source(get(&value, "rate_source")?)?,
        rate_available_at: read::<ForestTime>(&value, "rate_available_at")?,
        source: source(get(&value, "endpoint_source")?)?,
        available_at: read::<ForestTime>(&value, "endpoint_available_at")?,
        rounding: read::<Rounding>(&value, "rounding")?,
    };
    let rows = get(&value, "stands")?.as_array().ok_or_else(bad)?;
    if rows.is_empty() || rows.len() > MAX_TERMINAL_STANDS {
        return Err(invalid(624, "terminal.codec", "invalid stand roster bound"));
    }
    let mut remaining = ctl.budget;
    let mut stands = Vec::with_capacity(rows.len());
    for row in rows {
        ctl.meter().checkpoint()?;
        fields(
            row,
            &[
                "list",
                "supported_species",
                "physical_context",
                "rights",
                "table",
                "table_record",
                "regeneration",
            ],
        )?;
        let table_bytes = canonical::encode(get(row, "table_record")?).map_err(|_| bad())?;
        let table_ctl = KernelCtl {
            now: known_at,
            budget: remaining,
            ..*ctl
        };
        let table =
            FrozenContinuation::from_p8(&table_ctl, &table_bytes, bases, scales, work_limit)?;
        remaining = table.remaining_budget();
        if table.digest() != read::<Digest32>(row, "table")? {
            return Err(bad());
        }
        let regeneration = get(row, "regeneration")?;
        let regeneration_cost = if *regeneration == Value::Null {
            None
        } else {
            fields(regeneration, &["amount", "source", "known_at"])?;
            Some(FrozenRegenerationCost {
                amount: read::<Money>(regeneration, "amount")?,
                source: source(get(regeneration, "source")?)?,
                known_at: read::<ForestTime>(regeneration, "known_at")?,
            })
        };
        stands.push(StandContinuation {
            list: list(get(row, "list")?)?,
            physical_context: physical(get(row, "physical_context")?)?,
            supported_species: read::<Vec<u16>>(row, "supported_species")?,
            rights: read::<Vec<RightsBundleRef>>(row, "rights")?,
            table,
            regeneration_cost,
        });
    }
    let freeze_ctl = KernelCtl {
        now: known_at,
        budget: remaining,
        ..*ctl
    };
    let restored = FrozenEpisodeValuation::new(
        &freeze_ctl,
        endpoint,
        carry,
        stands,
        source(get(&value, "source")?)?,
        known_at,
        bases,
        scales,
    )?;
    if restored.p8_bytes() != bytes {
        return Err(bad());
    }
    ctl.meter().checkpoint()?;
    Ok(restored)
}

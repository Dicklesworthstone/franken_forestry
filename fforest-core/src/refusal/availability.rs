//! Fixed numeric context for G-TIME-2. No caller-supplied prose or command
//! enters a refusal; decoding recomputes both teaching fields from its locator.
use super::{Locator, REF_108, RefusalCode, RefusalError, invalid};
use crate::ids::LedgerCell;
use crate::time::{ForestTime, RecordRef, TimeBounds};

const PREFIX: &str = "temporal/availability/";

pub(super) fn locator(
    record: &RecordRef,
    available: &TimeBounds,
    decision: ForestTime,
) -> Result<String, RefusalError> {
    if available.lo > available.hi || available.hi <= decision {
        return Err(invalid(
            "available",
            "lookahead requires ordered bounds ending after the decision",
        ));
    }
    Ok(format!(
        "{PREFIX}{}/{}/{}/{}/{}",
        record.cell.get(),
        record.seq,
        available.lo.as_micros(),
        available.hi.as_micros(),
        decision.as_micros(),
    ))
}

pub(super) fn teaching(
    code: RefusalCode,
    where_: &Locator,
) -> Result<Option<(String, String)>, RefusalError> {
    if code != REF_108 {
        return Ok(None);
    }
    let Some(tail) = where_.as_str().strip_prefix(PREFIX) else {
        return Ok(None);
    };
    let fields: Vec<_> = tail.split('/').collect();
    if fields.len() != 5 {
        return Err(invalid("where", "invalid availability context"));
    }
    fn parse<T: std::str::FromStr + ToString>(text: &str) -> Result<T, RefusalError> {
        let parsed = text
            .parse::<T>()
            .map_err(|_| invalid("where", "invalid availability number"))?;
        if parsed.to_string() != text {
            return Err(invalid("where", "noncanonical availability number"));
        }
        Ok(parsed)
    }
    let cell: u16 = parse(fields[0])?;
    LedgerCell::new(cell).map_err(|_| invalid("where", "unknown availability cell"))?;
    let seq: u64 = parse(fields[1])?;
    let lo: i64 = parse(fields[2])?;
    let hi: i64 = parse(fields[3])?;
    let decision: i64 = parse(fields[4])?;
    if lo > hi || hi <= decision {
        return Err(invalid(
            "where",
            "availability context does not establish lookahead",
        ));
    }
    Ok(Some((
        format!(
            "Record cell {cell} seq {seq} has available bounds [{lo}, {hi}] after decision {decision} (UTC microseconds)."
        ),
        format!(
            "Condition only on inputs with available.hi <= t_dec; t_dec = {decision}, earliest admissible decision = {hi} (UTC microseconds)."
        ),
    )))
}

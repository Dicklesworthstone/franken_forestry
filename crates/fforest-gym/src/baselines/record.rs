//! Supplied exact micro-basket identities, separate from a frozen slate or M2 certificate.
use super::*;
use fforest_core::canonical::{self, Canonical, Value, obj};

fn digest(kind: &'static str, value: Value) -> Result<Digest32, ScheduleError> {
    let record = obj([
        ("kind", Value::str(kind)),
        ("version", 1u16.to_value()),
        ("body", value),
    ]);
    let bytes = canonical::encode(&record).map_err(|_| ScheduleError::Encoding)?;
    fforest_core::cas::root(&bytes).map_err(|_| ScheduleError::Encoding)
}

pub(super) fn problem(input: &BasketProblem) -> Result<Digest32, ScheduleError> {
    let periods = input
        .periods
        .iter()
        .map(|p| {
            obj([
                ("opening", p.opening.to_value()),
                ("minimum_m3", p.minimum_m3.to_value()),
                ("maximum_m3", p.maximum_m3.to_value()),
            ])
        })
        .collect();
    let stands = input
        .stands
        .iter()
        .map(|s| {
            let cuts = s
                .cuts
                .iter()
                .map(|c| {
                    obj([
                        ("period", c.period.to_value()),
                        ("merchantable_m3", c.merchantable_m3.to_value()),
                        ("incremental_pv_cents", c.incremental_pv_cents.to_value()),
                    ])
                })
                .collect();
            obj([
                ("stand", Value::str(s.stand.as_str())),
                ("age_min", s.window.min_y.to_value()),
                ("age_max", s.window.max_y.to_value()),
                (
                    "replant",
                    s.replant.map_or(Value::Null, |(species, tpa)| {
                        obj([("species", species.0.to_value()), ("tpa", tpa.to_value())])
                    }),
                ),
                ("cuts", Value::Array(cuts)),
            ])
        })
        .collect();
    let neighbors = input
        .neighbors
        .iter()
        .map(|e| {
            obj([
                ("left", Value::str(e.left.as_str())),
                ("right", Value::str(e.right.as_str())),
                ("minimum_periods", e.minimum_periods.to_value()),
            ])
        })
        .collect();
    digest(
        "MicroBasketProblem",
        obj([
            ("source", input.source.to_value()),
            ("available_at", input.available_at.to_value()),
            ("usd_basis", input.usd_basis.to_value()),
            ("periods", Value::Array(periods)),
            ("max_flow_change_m3", input.max_flow_change_m3.to_value()),
            ("stands", Value::Array(stands)),
            ("neighbors", Value::Array(neighbors)),
        ]),
    )
}

pub(super) fn solution(
    problem: Digest32,
    chosen: &[Option<u8>],
    totals: &[u64],
    pv: i128,
    examined: u64,
    feasible: u64,
) -> Result<Digest32, ScheduleError> {
    digest(
        "MicroBasketSolution",
        obj([
            ("problem", problem.to_value()),
            (
                "choices",
                Value::Array(chosen.iter().map(Canonical::to_value).collect()),
            ),
            (
                "period_totals_m3",
                Value::Array(totals.iter().map(Canonical::to_value).collect()),
            ),
            ("incremental_pv_cents", pv.to_value()),
            ("examined", examined.to_value()),
            ("feasible", feasible.to_value()),
        ]),
    )
}

pub(super) fn state(schedule: Digest32, next: u8) -> Result<Digest32, ScheduleError> {
    digest(
        "MicroBasketControllerState",
        obj([
            ("schedule", schedule.to_value()),
            ("next_period", next.to_value()),
        ]),
    )
}

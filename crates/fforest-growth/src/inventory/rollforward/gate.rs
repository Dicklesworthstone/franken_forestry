//! `GATE-GROW-ROLL-01` biological-capital roll-forward known-answer gate (`BD-165`, §14.8,
//! `ADR-GROW-08`, `INV-GROW-2`, `INV-GROW-13`, `B3D-WP-05a-80`, `-81`, `-82`, `-85`, `-98`, `-99`,
//! `B3D-WP-00-13`, `B3D-LEAD-18d`).
//!
//! Pure `BitwisePortable` K1 gate module:
//! - Deterministic `GATE-GROW-ROLL-01/v1` world generator (`10_000` realized worlds: 1–8 stands,
//!   age classes `U{0..=40}`, all 6 `ProductClass` values, 1–4 chained periods of `U{1..=5}` years,
//!   scale-6 mantissas up to `10^15`, product reclass in >= 50% of worlds, age-class moves, signed
//!   remeasurement, and `HarvestBooking`s with occasional `supersedes`).
//! - Three planted booking defects (`P1` unbooked 250 ft³ Sawlog harvest, `P2` unbooked 80 ft³
//!   damage split into 50 Sawlog mortality + 30 Pulpwood `reclass_in`, `P3` double-booked 250 ft³
//!   Sawlog removal) that pass `conservation_check` (`701`) with untouched model flows and return
//!   `FFOREST-REF-711` (exit 3) from `verify_commit` (`3/3` required).
//! - Control `C1` (`2e-6` relative witness residual) returning `FFOREST-REF-701` (exit 8) from
//!   `conservation_check` before `verify_commit`, kept strictly distinct from `711` and `101`.

use super::{
    BookedFlow, CellWitness, CommitResidual, HarvestBooking, MAX_FLOW_MANTISSA,
    ROLLFORWARD_SCALE, ROLLFORWARD_SCALE_FACTOR, RemeasureInput, RollForward,
    UNIT_ACRE, UNIT_ROLLFORWARD_VOLUME, WitnessScalar, conservation_check,
    default_rollforward_rounding, inspect_commit_residuals, quantize_rollforward_term,
    roll_forward, verify_commit,
};
use crate::inventory::{AgeProductCell, PRODUCTS};
use crate::state::{Period, product_index};
use fforest_core::canonical::{self, Canonical, Value, obj};
use fforest_core::ids::{Digest32, EvidenceCutId, StandId};
use fforest_core::rand::{self, PhiloxKey};
use fforest_core::refusal::{REF_101, REF_218, REF_701, REF_711, Refusal};
use fforest_core::time::{CivilDate, ForestTime};
use fforest_core::units::{ExactQty, ProductClass};
use std::collections::BTreeMap;

/// Frozen seed-root domain string for `GATE-GROW-ROLL-01` (`B3D-WP-05a-49`, `-99`).
pub const GATE_ROLL_SEED_DOMAIN: &str = "GATE-GROW-ROLL-01/v1";

/// Kernel salt word for `GATE-GROW-ROLL-01` deterministic `Philox4x32-10` draws.
pub const GATE_ROLL_KERNEL_WORD: u32 = 0x524F_4C31; // "ROL1"

/// Required clean realized worlds for `GATE-GROW-ROLL-01` (`10^4`, §14.8).
pub const GATE_ROLL_WORLD_COUNT: u32 = 10_000;

/// Frozen P-8 JSON bytes for planted case P1 (`crates/fforest-growth/tests/fixtures/gate_roll/`).
pub const P1_FIXTURE_JSON: &str =
    include_str!("../../../tests/fixtures/gate_roll/p1_unbooked_harvest.json");

/// Frozen P-8 JSON bytes for planted case P2 (`crates/fforest-growth/tests/fixtures/gate_roll/`).
pub const P2_FIXTURE_JSON: &str =
    include_str!("../../../tests/fixtures/gate_roll/p2_unbooked_mortality_reclass.json");

/// Frozen P-8 JSON bytes for planted case P3 (`crates/fforest-growth/tests/fixtures/gate_roll/`).
pub const P3_FIXTURE_JSON: &str =
    include_str!("../../../tests/fixtures/gate_roll/p3_double_booked_removal.json");

/// Frozen P-8 JSON bytes for control case C1 (`crates/fforest-growth/tests/fixtures/gate_roll/`).
pub const C1_FIXTURE_JSON: &str =
    include_str!("../../../tests/fixtures/gate_roll/c1_residual_701.json");

fn ref_218(locator: &str) -> Refusal {
    Refusal::at(REF_218, locator).expect("registered REF_218")
}

/// Deterministic `SeedRoot` bytes (`derive_key("FFOREST-SEEDROOT-1")`) for `GATE-GROW-ROLL-01/v1`
/// or a named case suffix `GATE-GROW-ROLL-01/v1/<case>` (`B3D-WP-05a-49`).
pub fn gate_roll_seed_domain(case_suffix: Option<&str>) -> String {
    match case_suffix {
        None => GATE_ROLL_SEED_DOMAIN.to_owned(),
        Some(c) => format!("{GATE_ROLL_SEED_DOMAIN}/{c}"),
    }
}

/// 32-byte deterministic seed root digest for `GATE-GROW-ROLL-01/v1` (or case suffix).
pub fn gate_roll_seed_root(case_suffix: Option<&str>) -> Digest32 {
    let domain = gate_roll_seed_domain(case_suffix);
    rand::seed_root(&domain, GATE_ROLL_KERNEL_WORD).0
}

/// Canonical P-8 JSON specification of the frozen `GATE-GROW-ROLL-01` world generator (`B3D-WP-05a-99`).
#[allow(clippy::result_large_err)]
pub fn frozen_generator_spec_p8() -> Result<Vec<u8>, Refusal> {
    let doc = obj([
        ("age_class_max", 40u64.to_value()),
        ("age_class_min", 0u64.to_value()),
        ("max_flow_mantissa", (MAX_FLOW_MANTISSA as u64).to_value()),
        ("period_years_max", 5u64.to_value()),
        ("period_years_min", 1u64.to_value()),
        ("periods_max", 4u64.to_value()),
        ("periods_min", 1u64.to_value()),
        ("products", 6u64.to_value()),
        ("reclass_world_fraction_num", 1u64.to_value()),
        ("reclass_world_fraction_den", 2u64.to_value()),
        ("scale", u64::from(ROLLFORWARD_SCALE).to_value()),
        ("seed_domain", Value::str(GATE_ROLL_SEED_DOMAIN)),
        ("seed_root", gate_roll_seed_root(None).to_value()),
        ("stands_max", 8u64.to_value()),
        ("stands_min", 1u64.to_value()),
        ("world_count", u64::from(GATE_ROLL_WORLD_COUNT).to_value()),
    ]);
    canonical::encode(&doc).map_err(|_| ref_218("growth.gate_roll.generator_spec_encode"))
}

/// Domain-separated BLAKE3 digest of the frozen P-8 generator specification.
#[allow(clippy::result_large_err)]
pub fn frozen_generator_digest() -> Result<Digest32, Refusal> {
    let bytes = frozen_generator_spec_p8()?;
    Ok(Digest32::derive(GATE_ROLL_SEED_DOMAIN, &bytes))
}

/// Domain-separated BLAKE3 digests of the four frozen P-8 fixture files (`P1`, `P2`, `P3`, `C1`).
pub fn frozen_fixture_digests() -> [(&'static str, Digest32); 4] {
    [
        (
            "p1_unbooked_harvest",
            Digest32::derive(GATE_ROLL_SEED_DOMAIN, P1_FIXTURE_JSON.trim().as_bytes()),
        ),
        (
            "p2_unbooked_mortality_reclass",
            Digest32::derive(GATE_ROLL_SEED_DOMAIN, P2_FIXTURE_JSON.trim().as_bytes()),
        ),
        (
            "p3_double_booked_removal",
            Digest32::derive(GATE_ROLL_SEED_DOMAIN, P3_FIXTURE_JSON.trim().as_bytes()),
        ),
        (
            "c1_residual_701",
            Digest32::derive(GATE_ROLL_SEED_DOMAIN, C1_FIXTURE_JSON.trim().as_bytes()),
        ),
    ]
}

fn ts(year: i32, month: u8, day: u8) -> ForestTime {
    ForestTime::from_civil(CivilDate::new(year, month, day).expect("valid civil date"), 0)
        .expect("representable ForestTime")
}

fn make_cell(stand: &str, age_class: u8, product: ProductClass) -> AgeProductCell {
    AgeProductCell::new(StandId::new(stand).expect("stand"), age_class, product).expect("cell")
}

fn q6(mantissa: i128) -> ExactQty {
    ExactQty::new(mantissa, ROLLFORWARD_SCALE, UNIT_ROLLFORWARD_VOLUME)
}

fn q_units(units: i128) -> ExactQty {
    ExactQty::new(
        units * ROLLFORWARD_SCALE_FACTOR,
        ROLLFORWARD_SCALE,
        UNIT_ROLLFORWARD_VOLUME,
    )
}

fn acres_one() -> ExactQty {
    ExactQty::new(1, 0, UNIT_ACRE)
}

fn case_digest(case_tag: &str, item: &str) -> Digest32 {
    let payload = format!("{case_tag}/{item}");
    Digest32::derive(GATE_ROLL_SEED_DOMAIN, payload.as_bytes())
}

fn next_u64(key: &PhiloxKey, ctr: &mut u64) -> u64 {
    let w = rand::draw(key, *ctr);
    *ctr += 1;
    u64::from(w[0]) | (u64::from(w[1]) << 32)
}

/// Summary statistics recorded from executing one deterministic realized world `i` (`1..=10_000`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WorldOutcome {
    pub world_index: u32,
    pub stands: usize,
    pub periods: usize,
    pub rows_verified: usize,
    pub max_age_class: u8,
    pub max_mantissa: i128,
    pub has_product_reclass: bool,
    pub has_age_class_move: bool,
    pub has_remeasure: bool,
    pub has_superseding_booking: bool,
    pub world_digest: Digest32,
}

/// Deterministically generate and verify world `world_index` (`1..=world_count`) using ONLY
/// `BD-164`'s public API (`conservation_check`, `roll_forward`, `verify_commit`).
#[allow(clippy::result_large_err)]
pub fn run_generated_world(world_index: u32) -> Result<WorldOutcome, Refusal> {
    if world_index == 0 {
        return Err(ref_218("growth.gate_roll.world_index_zero"));
    }
    let root = gate_roll_seed_root(None);
    let seed_lo = u64::from_le_bytes(root.0[0..8].try_into().expect("8 bytes"));
    let seed_hi = u64::from_le_bytes(root.0[8..16].try_into().expect("8 bytes"));
    let key = PhiloxKey {
        seed: seed_lo ^ seed_hi.rotate_left((world_index % 63) + 1) ^ u64::from(world_index),
        kernel: GATE_ROLL_KERNEL_WORD,
        tile: world_index,
    };
    let mut ctr = 0u64;

    let n_stands = 1 + (next_u64(&key, &mut ctr) % 8) as usize;
    let n_periods = 1 + (next_u64(&key, &mut ctr) % 4) as usize;
    let do_reclass = world_index.is_multiple_of(2);
    let do_age_move = n_periods >= 2 && world_index.is_multiple_of(3);
    let do_remeasure = world_index.is_multiple_of(5);
    let do_supersede = world_index.is_multiple_of(4);

    // Starting age classes strictly in U{0..=40} (`B3D-WP-05a-99`).
    let mut stand_classes: Vec<u8> = (0..n_stands)
        .map(|_| (next_u64(&key, &mut ctr) % 41) as u8)
        .collect();

    let mut prior_rows: Vec<RollForward> = Vec::new();
    let mut year_cursor = 2026i32;
    let mut total_rows = 0usize;
    let mut max_age_class = 0u8;
    let mut max_mantissa = 0i128;
    let mut observed_reclass = false;
    let mut observed_age_move = false;
    let mut observed_remeasure = false;
    let mut observed_supersede = false;
    let mut hash_buf = Vec::new();
    let rounding = default_rollforward_rounding();

    for p_idx in 0..n_periods {
        let years = 1 + (next_u64(&key, &mut ctr) % 5) as u8;
        let p_from = ts(year_cursor, 1, 1);
        let period = Period::new(p_from, years)
            .map_err(|_| ref_218("growth.gate_roll.invalid_period"))?;
        let mid_at = ts(year_cursor, 6, 15);
        year_cursor += i32::from(years);

        if p_idx > 0 && do_age_move {
            for cls in &mut stand_classes {
                if *cls < 40 {
                    *cls += 1;
                    observed_age_move = true;
                }
            }
        }

        let mut prior_sp: BTreeMap<(String, usize), i128> = BTreeMap::new();
        for pr in &prior_rows {
            if pr.closing.mantissa > 0 {
                prior_sp.insert(
                    (
                        pr.cell.stand.as_str().to_owned(),
                        product_index(pr.cell.product),
                    ),
                    pr.closing.mantissa,
                );
            }
        }

        let mut witnesses = Vec::with_capacity(n_stands * PRODUCTS.len());
        let mut harvests = Vec::new();
        let mut remeasures = Vec::new();

        for (s_i, &age_cls) in stand_classes.iter().enumerate() {
            max_age_class = max_age_class.max(age_cls);
            let s_name = format!("W{world_index}-S{s_i}");

            let mut stand_open = [0i128; 6];
            for (prod_i, &_prod) in PRODUCTS.iter().enumerate() {
                stand_open[prod_i] = if p_idx == 0 {
                    // Span scale-6 mantissas up to 10^15 while staying safely below f64 2^52 exactness
                    // for large-stock cases and small/medium stocks across all 10^4 worlds.
                    let cap: u64 = if world_index.is_multiple_of(64) && prod_i == 0 {
                        400_000_000_000_000 // up to 4e14 at scale 6
                    } else {
                        8_000_000_000
                    };
                    50_000_000 + (next_u64(&key, &mut ctr) % cap) as i128
                } else {
                    *prior_sp.get(&(s_name.clone(), prod_i)).unwrap_or(&0)
                };
            }

            // Paired product reclassification Pulpwood (3) -> Sawlog (0) when enabled.
            let paired_rc = if do_reclass && stand_open[3] > 2_000_000 {
                let raw = 1_000_000 + (next_u64(&key, &mut ctr) % 20_000_000) as i128;
                raw.min(stand_open[3] / 4)
            } else {
                0
            };
            if paired_rc > 0 {
                observed_reclass = true;
            }

            for (prod_i, &prod) in PRODUCTS.iter().enumerate() {
                let c = make_cell(&s_name, age_cls, prod);
                let open_m = stand_open[prod_i];
                let acc_m = (next_u64(&key, &mut ctr) % 400_000_000) as i128;
                let avail = open_m + acc_m;
                let mort_m = ((next_u64(&key, &mut ctr) % 80_000_000) as i128).min(avail / 4);
                let (rin_m, rout_m) = if prod_i == 0 {
                    (paired_rc, 0)
                } else if prod_i == 3 {
                    (0, paired_rc)
                } else {
                    (0, 0)
                };
                let rem_cap = (avail - mort_m - rout_m) / 3;
                let rem_m = if rem_cap > 0 {
                    ((next_u64(&key, &mut ctr) % 150_000_000) as i128).min(rem_cap)
                } else {
                    0
                };
                let close_m = open_m + acc_m - mort_m - rem_m + rin_m - rout_m;

                let to_f = |m: i128| (m as f64) / (ROLLFORWARD_SCALE_FACTOR as f64);
                let w = [
                    to_f(open_m),
                    to_f(acc_m),
                    to_f(mort_m),
                    to_f(rem_m),
                    to_f(rin_m),
                    to_f(rout_m),
                    to_f(close_m),
                ];

                let (q_rem, _) = quantize_rollforward_term(
                    WitnessScalar(w[3]),
                    UNIT_ROLLFORWARD_VOLUME,
                    Some(&rounding),
                )?;
                let (q_close, _) = quantize_rollforward_term(
                    WitnessScalar(w[6]),
                    UNIT_ROLLFORWARD_VOLUME,
                    Some(&rounding),
                )?;

                witnesses.push(CellWitness {
                    cell: c.clone(),
                    period,
                    w,
                });

                if q_rem.mantissa > 0 {
                    let s1 = case_digest(
                        "worlds",
                        &format!("w{world_index}-p{p_idx}-s{s_i}-pr{prod_i}-1"),
                    );
                    if do_supersede && prod_i == 0 {
                        let s2 = case_digest(
                            "worlds",
                            &format!("w{world_index}-p{p_idx}-s{s_i}-pr{prod_i}-2"),
                        );
                        harvests.push(HarvestBooking {
                            cell: c.clone(),
                            at: mid_at,
                            quantity: q6(q_rem.mantissa + 5_000_000),
                            source: s1,
                            supersedes: None,
                        });
                        harvests.push(HarvestBooking {
                            cell: c.clone(),
                            at: mid_at,
                            quantity: q_rem,
                            source: s2,
                            supersedes: Some(s1),
                        });
                        observed_supersede = true;
                    } else {
                        harvests.push(HarvestBooking {
                            cell: c.clone(),
                            at: mid_at,
                            quantity: q_rem,
                            source: s1,
                            supersedes: None,
                        });
                    }
                }

                if do_remeasure && p_idx == 0 && prod_i == 0 && q_close.mantissa > 10_000_000 {
                    let delta = if world_index.is_multiple_of(10) {
                        -3_000_000
                    } else {
                        3_000_000
                    };
                    remeasures.push(RemeasureInput {
                        cell: c,
                        at: mid_at,
                        prior_cut: EvidenceCutId(case_digest("worlds", "cut-0")),
                        new_cut: EvidenceCutId(case_digest("worlds", "cut-1")),
                        prior_closing: q_close,
                        new_closing: q6(q_close.mantissa + delta),
                    });
                    observed_remeasure = true;
                }
            }
        }

        // Strict BD-165 pipeline: conservation_check -> roll_forward -> verify_commit.
        conservation_check(&witnesses)?;
        let (rows, _) = roll_forward(
            &prior_rows,
            &witnesses,
            acres_one(),
            &harvests,
            &remeasures,
            &[],
        )?;
        verify_commit(&rows)?;

        for row in &rows {
            for qty in [
                row.opening,
                row.growth,
                row.mortality,
                row.harvest,
                row.remeasure,
                row.reclass_in,
                row.reclass_out,
                row.closing,
            ] {
                max_mantissa = max_mantissa.max(qty.mantissa.abs());
            }
            hash_buf.extend_from_slice(&row.opening.mantissa.to_le_bytes());
            hash_buf.extend_from_slice(&row.closing.mantissa.to_le_bytes());
            hash_buf.extend_from_slice(&row.reclass_in.mantissa.to_le_bytes());
            hash_buf.extend_from_slice(&row.reclass_out.mantissa.to_le_bytes());
        }
        total_rows += rows.len();
        prior_rows = rows;
    }

    let world_digest = Digest32::derive(GATE_ROLL_SEED_DOMAIN, &hash_buf);
    Ok(WorldOutcome {
        world_index,
        stands: n_stands,
        periods: n_periods,
        rows_verified: total_rows,
        max_age_class,
        max_mantissa,
        has_product_reclass: observed_reclass,
        has_age_class_move: observed_age_move,
        has_remeasure: observed_remeasure,
        has_superseding_booking: observed_supersede,
        world_digest,
    })
}

/// Evaluation outcome of one planted `FFOREST-REF-711` defect (`P1`, `P2`, or `P3`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlantedCaseOutcome {
    pub case_name: &'static str,
    pub conservation_ok: bool,
    pub model_flows_equal_clean: bool,
    pub refusal_code: u16,
    pub exit_code: u8,
    pub named_cell: String,
    pub residuals: Vec<CommitResidual>,
    pub passed: bool,
}

impl PlantedCaseOutcome {
    fn to_p8_value(&self) -> Value {
        let res_vals = Value::Array(
            self.residuals
                .iter()
                .map(|r| {
                    obj([
                        ("age_class", u64::from(r.cell.age_class).to_value()),
                        ("product", r.cell.product.to_value()),
                        (
                            "residual_mantissa",
                            Value::str(r.residual_mantissa.to_string()),
                        ),
                        ("stand", r.cell.stand.to_value()),
                    ])
                })
                .collect(),
        );
        obj([
            ("case", Value::str(self.case_name)),
            ("conservation_ok", self.conservation_ok.to_value()),
            ("exit_code", u64::from(self.exit_code).to_value()),
            (
                "model_flows_equal_clean",
                self.model_flows_equal_clean.to_value(),
            ),
            ("named_cell", Value::str(&self.named_cell)),
            ("passed", self.passed.to_value()),
            ("refusal_code", u64::from(self.refusal_code).to_value()),
            ("residuals", res_vals),
        ])
    }
}

/// Evaluation outcome of control `C1` (`FFOREST-REF-701` exit 8 before `verify_commit`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ControlC1Outcome {
    pub case_name: &'static str,
    pub refusal_code: u16,
    pub exit_code: u8,
    pub reached_verify_commit: bool,
    pub passed: bool,
}

impl ControlC1Outcome {
    fn to_p8_value(&self) -> Value {
        obj([
            ("case", Value::str(self.case_name)),
            ("exit_code", u64::from(self.exit_code).to_value()),
            ("passed", self.passed.to_value()),
            (
                "reached_verify_commit",
                self.reached_verify_commit.to_value(),
            ),
            ("refusal_code", u64::from(self.refusal_code).to_value()),
        ])
    }
}

fn json_str<'a>(val: &'a Value, key: &str, loc: &str) -> Result<&'a str, Refusal> {
    val.get(key)
        .and_then(Value::as_str)
        .ok_or_else(|| ref_218(loc))
}

fn json_i128(val: &Value, key: &str, loc: &str) -> Result<i128, Refusal> {
    val.get(key)
        .and_then(Value::as_int)
        .ok_or_else(|| ref_218(loc))
}

fn json_witness7(val: &Value, key: &str, loc: &str) -> Result<[f64; 7], Refusal> {
    let arr = match val.get(key) {
        Some(Value::Array(items)) if items.len() == 7 => items,
        _ => return Err(ref_218(loc)),
    };
    let mut out = [0.0_f64; 7];
    for (slot, item) in out.iter_mut().zip(arr.iter()) {
        *slot = match item {
            Value::Int(n) => *n as f64,
            Value::Float(f) => *f,
            _ => return Err(ref_218(loc)),
        };
    }
    Ok(out)
}

fn json_acres(val: &Value, loc: &str) -> Result<ExactQty, Refusal> {
    let mantissa = json_i128(val, "acres_mantissa", loc)?;
    let scale = u8::try_from(json_i128(val, "acres_scale", loc)?).map_err(|_| ref_218(loc))?;
    Ok(ExactQty::new(mantissa, scale, UNIT_ACRE))
}

fn json_period(val: &Value, loc: &str) -> Result<(i32, Period), Refusal> {
    let year = i32::try_from(json_i128(val, "period_from_year", loc)?).map_err(|_| ref_218(loc))?;
    let years = u8::try_from(json_i128(val, "period_years", loc)?).map_err(|_| ref_218(loc))?;
    let period = Period::new(ts(year, 1, 1), years).map_err(|_| ref_218(loc))?;
    Ok((year, period))
}

/// Evaluate planted case **P1** from canonical P-8 fixture JSON: realized Sawlog harvest with its
/// `HarvestBooking` removed (`B3D-WP-05a-99`, residual `-250` -> `FFOREST-REF-711` exit 3).
#[allow(clippy::result_large_err)]
pub fn evaluate_planted_p1_from_json(fixture_json: &str) -> Result<PlantedCaseOutcome, Refusal> {
    let fx = canonical::decode(fixture_json.trim().as_bytes())
        .map_err(|_| ref_218("growth.gate_roll.p1.fixture_decode"))?;
    let stand = json_str(&fx, "stand", "growth.gate_roll.p1.stand")?;
    let (year, p) = json_period(&fx, "growth.gate_roll.p1.period")?;
    let acres = json_acres(&fx, "growth.gate_roll.p1.acres")?;
    let w = json_witness7(&fx, "witness", "growth.gate_roll.p1.witness")?;
    let expected_code = u16::try_from(json_i128(&fx, "expected_code", "growth.gate_roll.p1.code")?)
        .map_err(|_| ref_218("growth.gate_roll.p1.code"))?;
    let expected_exit = u8::try_from(json_i128(&fx, "expected_exit", "growth.gate_roll.p1.exit")?)
        .map_err(|_| ref_218("growth.gate_roll.p1.exit"))?;
    let expected_res_units =
        json_i128(&fx, "expected_residual_units", "growth.gate_roll.p1.expected_residual")?;
    let clean_harvest_units = -expected_res_units;

    let saw = make_cell(stand, 4, ProductClass::Sawlog);
    let cw = CellWitness {
        cell: saw.clone(),
        period: p,
        w,
    };
    let clean_booking = HarvestBooking {
        cell: saw.clone(),
        at: ts(year, 6, 1),
        quantity: q_units(clean_harvest_units),
        source: case_digest("p1", "harvest-250"),
        supersedes: None,
    };

    let conservation_ok = conservation_check(std::slice::from_ref(&cw)).is_ok();
    let (clean_rows, _) = roll_forward(
        &[],
        std::slice::from_ref(&cw),
        acres,
        &[clean_booking],
        &[],
        &[],
    )?;
    verify_commit(&clean_rows)?;

    // Planted P1: remove the HarvestBooking, leave model witness untouched.
    let (planted_rows, _) = roll_forward(&[], &[cw], acres, &[], &[], &[])?;
    let model_flows_equal_clean = clean_rows.len() == planted_rows.len()
        && clean_rows
            .iter()
            .zip(planted_rows.iter())
            .all(|(c, pl)| c.growth == pl.growth && c.mortality == pl.mortality);

    let residuals = inspect_commit_residuals(&planted_rows);
    let err = verify_commit(&planted_rows)
        .err()
        .ok_or_else(|| ref_218("growth.gate_roll.p1.unexpected_pass"))?;
    let expected_res = expected_res_units * ROLLFORWARD_SCALE_FACTOR;
    let passed = conservation_ok
        && model_flows_equal_clean
        && err.code() == REF_711
        && err.code().0 == expected_code
        && err.code() != REF_701
        && err.code() != REF_101
        && err.exit().0 == expected_exit
        && residuals.len() == 1
        && residuals[0].cell == saw
        && residuals[0].residual_mantissa == expected_res;

    Ok(PlantedCaseOutcome {
        case_name: "p1_unbooked_harvest",
        conservation_ok,
        model_flows_equal_clean,
        refusal_code: err.code().0,
        exit_code: err.exit().0,
        named_cell: err.where_().as_str().to_owned(),
        residuals,
        passed,
    })
}

/// Evaluate planted case **P1** using the frozen embedded `p1_unbooked_harvest.json` fixture.
#[allow(clippy::result_large_err)]
pub fn evaluate_planted_p1() -> Result<PlantedCaseOutcome, Refusal> {
    evaluate_planted_p1_from_json(P1_FIXTURE_JSON)
}

/// Evaluate planted case **P2** from canonical P-8 fixture JSON: damage event kills Sawlog stock
/// split into Sawlog mortality + Pulpwood degrade; removing the Sawlog mortality and Pulpwood
/// `reclass_in` bookings leaves residuals on both cells (`FFOREST-REF-711` exit 3).
#[allow(clippy::result_large_err)]
pub fn evaluate_planted_p2_from_json(fixture_json: &str) -> Result<PlantedCaseOutcome, Refusal> {
    let fx = canonical::decode(fixture_json.trim().as_bytes())
        .map_err(|_| ref_218("growth.gate_roll.p2.fixture_decode"))?;
    let stand = json_str(&fx, "stand", "growth.gate_roll.p2.stand")?;
    let (year, p) = json_period(&fx, "growth.gate_roll.p2.period")?;
    let acres = json_acres(&fx, "growth.gate_roll.p2.acres")?;
    let saw_w = json_witness7(&fx, "sawlog_witness", "growth.gate_roll.p2.sawlog_witness")?;
    let pulp_w = json_witness7(&fx, "pulpwood_witness", "growth.gate_roll.p2.pulpwood_witness")?;
    let dmg_mort = json_i128(&fx, "damage_mortality_units", "growth.gate_roll.p2.dmg_mort")?;
    let dmg_rc = json_i128(&fx, "damage_reclass_units", "growth.gate_roll.p2.dmg_rc")?;
    let saw_obs_close = json_i128(
        &fx,
        "sawlog_observed_closing_units",
        "growth.gate_roll.p2.saw_obs_close",
    )?;
    let pulp_obs_close = json_i128(
        &fx,
        "pulpwood_observed_closing_units",
        "growth.gate_roll.p2.pulp_obs_close",
    )?;
    let expected_code = u16::try_from(json_i128(&fx, "expected_code", "growth.gate_roll.p2.code")?)
        .map_err(|_| ref_218("growth.gate_roll.p2.code"))?;
    let expected_exit = u8::try_from(json_i128(&fx, "expected_exit", "growth.gate_roll.p2.exit")?)
        .map_err(|_| ref_218("growth.gate_roll.p2.exit"))?;
    let expected_saw_res = json_i128(
        &fx,
        "expected_sawlog_residual_units",
        "growth.gate_roll.p2.saw_res",
    )?;
    let expected_pulp_res = json_i128(
        &fx,
        "expected_pulpwood_residual_units",
        "growth.gate_roll.p2.pulp_res",
    )?;

    let saw = make_cell(stand, 4, ProductClass::Sawlog);
    let pulp = make_cell(stand, 4, ProductClass::Pulpwood);

    let witnesses = vec![
        CellWitness {
            cell: saw.clone(),
            period: p,
            w: saw_w,
        },
        CellWitness {
            cell: pulp.clone(),
            period: p,
            w: pulp_w,
        },
    ];
    let conservation_ok = conservation_check(&witnesses).is_ok();

    let damage_clean = vec![
        BookedFlow {
            cell: saw.clone(),
            at: ts(year, 7, 1),
            quantity: q_units(dmg_mort),
            source: case_digest("p2", "damage-mort-50"),
            to: None,
        },
        BookedFlow {
            cell: saw.clone(),
            at: ts(year, 7, 1),
            quantity: q_units(dmg_rc),
            source: case_digest("p2", "damage-degrade-30"),
            to: Some(ProductClass::Pulpwood),
        },
    ];

    // Independently observed post-disturbance closing stocks.
    let (mut clean_rows, _) = roll_forward(&[], &witnesses, acres, &[], &[], &damage_clean)?;
    for r in &mut clean_rows {
        if r.cell == saw {
            r.closing = q_units(saw_obs_close);
        } else if r.cell == pulp {
            r.closing = q_units(pulp_obs_close);
        }
    }
    verify_commit(&clean_rows)?;

    // Planted P2: identical clean witnesses (model flows untouched!), keep observed post-disturbance
    // closings and Sawlog reclass_out, omit Sawlog damage mortality and Pulpwood reclass_in bookings.
    let (base_model_rows, _) = roll_forward(&[], &witnesses, acres, &[], &[], &[])?;
    let mut planted_rows = base_model_rows.clone();
    for r in &mut planted_rows {
        if r.cell == saw {
            r.reclass_out = q_units(dmg_rc);
            r.closing = q_units(saw_obs_close);
        } else if r.cell == pulp {
            r.closing = q_units(pulp_obs_close);
        }
    }

    // Compare model flows (gross accretion and background mortality before damage bookings).
    let model_flows_equal_clean = base_model_rows.len() == planted_rows.len()
        && base_model_rows
            .iter()
            .zip(planted_rows.iter())
            .all(|(m, pl)| m.growth == pl.growth && m.mortality == pl.mortality)
        && clean_rows
            .iter()
            .zip(planted_rows.iter())
            .all(|(c, pl)| c.growth == pl.growth);

    let residuals = inspect_commit_residuals(&planted_rows);
    let err = verify_commit(&planted_rows)
        .err()
        .ok_or_else(|| ref_218("growth.gate_roll.p2.unexpected_pass"))?;
    let saw_res = residuals
        .iter()
        .find(|r| r.cell == saw)
        .map(|r| r.residual_mantissa);
    let pulp_res = residuals
        .iter()
        .find(|r| r.cell == pulp)
        .map(|r| r.residual_mantissa);
    let passed = conservation_ok
        && model_flows_equal_clean
        && err.code() == REF_711
        && err.code().0 == expected_code
        && err.code() != REF_701
        && err.code() != REF_101
        && err.exit().0 == expected_exit
        && saw_res == Some(expected_saw_res * ROLLFORWARD_SCALE_FACTOR)
        && pulp_res == Some(expected_pulp_res * ROLLFORWARD_SCALE_FACTOR);

    Ok(PlantedCaseOutcome {
        case_name: "p2_unbooked_mortality_reclass",
        conservation_ok,
        model_flows_equal_clean,
        refusal_code: err.code().0,
        exit_code: err.exit().0,
        named_cell: err.where_().as_str().to_owned(),
        residuals,
        passed,
    })
}

/// Evaluate planted case **P2** using the frozen embedded `p2_unbooked_mortality_reclass.json`.
#[allow(clippy::result_large_err)]
pub fn evaluate_planted_p2() -> Result<PlantedCaseOutcome, Refusal> {
    evaluate_planted_p2_from_json(P2_FIXTURE_JSON)
}

/// Evaluate planted case **P3** from canonical P-8 fixture JSON: one realized-cut `HarvestBooking`
/// (same source, `supersedes = None`) presented twice (`FFOREST-REF-711` exit 3).
#[allow(clippy::result_large_err)]
pub fn evaluate_planted_p3_from_json(fixture_json: &str) -> Result<PlantedCaseOutcome, Refusal> {
    let fx = canonical::decode(fixture_json.trim().as_bytes())
        .map_err(|_| ref_218("growth.gate_roll.p3.fixture_decode"))?;
    let stand = json_str(&fx, "stand", "growth.gate_roll.p3.stand")?;
    let (year, p) = json_period(&fx, "growth.gate_roll.p3.period")?;
    let acres = json_acres(&fx, "growth.gate_roll.p3.acres")?;
    let w = json_witness7(&fx, "witness", "growth.gate_roll.p3.witness")?;
    let harvest_units = json_i128(&fx, "harvest_units", "growth.gate_roll.p3.harvest_units")?;
    let expected_code = u16::try_from(json_i128(&fx, "expected_code", "growth.gate_roll.p3.code")?)
        .map_err(|_| ref_218("growth.gate_roll.p3.code"))?;
    let expected_exit = u8::try_from(json_i128(&fx, "expected_exit", "growth.gate_roll.p3.exit")?)
        .map_err(|_| ref_218("growth.gate_roll.p3.exit"))?;
    let expected_res_units =
        json_i128(&fx, "expected_residual_units", "growth.gate_roll.p3.expected_residual")?;

    let saw = make_cell(stand, 4, ProductClass::Sawlog);
    let cw = CellWitness {
        cell: saw.clone(),
        period: p,
        w,
    };
    let hb = HarvestBooking {
        cell: saw.clone(),
        at: ts(year, 6, 1),
        quantity: q_units(harvest_units),
        source: case_digest("p3", "harvest-250"),
        supersedes: None,
    };

    let conservation_ok = conservation_check(std::slice::from_ref(&cw)).is_ok();
    let (clean_rows, _) = roll_forward(
        &[],
        std::slice::from_ref(&cw),
        acres,
        std::slice::from_ref(&hb),
        &[],
        &[],
    )?;
    verify_commit(&clean_rows)?;

    // Planted P3: present identical booking twice without supersedes.
    let (planted_rows, _) = roll_forward(&[], &[cw], acres, &[hb.clone(), hb], &[], &[])?;
    let model_flows_equal_clean = clean_rows.len() == planted_rows.len()
        && clean_rows
            .iter()
            .zip(planted_rows.iter())
            .all(|(c, pl)| c.growth == pl.growth && c.mortality == pl.mortality);

    let residuals = inspect_commit_residuals(&planted_rows);
    let err = verify_commit(&planted_rows)
        .err()
        .ok_or_else(|| ref_218("growth.gate_roll.p3.unexpected_pass"))?;
    let expected_res = expected_res_units * ROLLFORWARD_SCALE_FACTOR;
    let passed = conservation_ok
        && model_flows_equal_clean
        && err.code() == REF_711
        && err.code().0 == expected_code
        && err.code() != REF_701
        && err.code() != REF_101
        && err.exit().0 == expected_exit
        && residuals.len() == 1
        && residuals[0].cell == saw
        && residuals[0].residual_mantissa == expected_res;

    Ok(PlantedCaseOutcome {
        case_name: "p3_double_booked_removal",
        conservation_ok,
        model_flows_equal_clean,
        refusal_code: err.code().0,
        exit_code: err.exit().0,
        named_cell: err.where_().as_str().to_owned(),
        residuals,
        passed,
    })
}

/// Evaluate planted case **P3** using the frozen embedded `p3_double_booked_removal.json`.
#[allow(clippy::result_large_err)]
pub fn evaluate_planted_p3() -> Result<PlantedCaseOutcome, Refusal> {
    evaluate_planted_p3_from_json(P3_FIXTURE_JSON)
}

/// Evaluate control case **C1** from canonical P-8 fixture JSON: `f64` cell witness off relative
/// returns `FFOREST-REF-701` (exit 8) from `conservation_check` before `verify_commit`, never
/// `711`, never `101`.
#[allow(clippy::result_large_err)]
pub fn evaluate_control_c1_from_json(fixture_json: &str) -> Result<ControlC1Outcome, Refusal> {
    let fx = canonical::decode(fixture_json.trim().as_bytes())
        .map_err(|_| ref_218("growth.gate_roll.c1.fixture_decode"))?;
    let stand = json_str(&fx, "stand", "growth.gate_roll.c1.stand")?;
    let (_, p) = json_period(&fx, "growth.gate_roll.c1.period")?;
    let acres = json_acres(&fx, "growth.gate_roll.c1.acres")?;
    let w = json_witness7(&fx, "witness", "growth.gate_roll.c1.witness")?;
    let expected_code = u16::try_from(json_i128(&fx, "expected_code", "growth.gate_roll.c1.code")?)
        .map_err(|_| ref_218("growth.gate_roll.c1.code"))?;
    let expected_exit = u8::try_from(json_i128(&fx, "expected_exit", "growth.gate_roll.c1.exit")?)
        .map_err(|_| ref_218("growth.gate_roll.c1.exit"))?;

    let saw = make_cell(stand, 4, ProductClass::Sawlog);
    let cw = CellWitness {
        cell: saw,
        period: p,
        w,
    };
    let err = conservation_check(std::slice::from_ref(&cw))
        .err()
        .ok_or_else(|| ref_218("growth.gate_roll.c1.unexpected_pass"))?;
    let rf_err = roll_forward(&[], &[cw], acres, &[], &[], &[])
        .err()
        .ok_or_else(|| ref_218("growth.gate_roll.c1.rf_unexpected_pass"))?;
    let passed = err.code() == REF_701
        && err.code().0 == expected_code
        && err.exit().0 == expected_exit
        && rf_err.code() == REF_701
        && rf_err.exit().0 == expected_exit
        && err.code() != REF_711
        && err.code() != REF_101;
    Ok(ControlC1Outcome {
        case_name: "c1_residual_701",
        refusal_code: err.code().0,
        exit_code: err.exit().0,
        reached_verify_commit: false,
        passed,
    })
}

/// Evaluate control case **C1** using the frozen embedded `c1_residual_701.json` fixture.
#[allow(clippy::result_large_err)]
pub fn evaluate_control_c1() -> Result<ControlC1Outcome, Refusal> {
    evaluate_control_c1_from_json(C1_FIXTURE_JSON)
}

/// Deterministic gate verdict for `GATE-GROW-ROLL-01` (`BD-165`: no `Indeterminate` outcome).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RollGateVerdict {
    Pass,
    Fail,
}

impl RollGateVerdict {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Pass => "Pass",
            Self::Fail => "Fail",
        }
    }
}

/// Complete `GATE-GROW-ROLL-01` execution report (`world_count` worlds + `P1..P3` + `C1`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GateRollReport {
    pub seed_domain: String,
    pub seed_root: Digest32,
    pub generator_digest: Digest32,
    pub world_set_digest: Digest32,
    pub world_count: u32,
    pub identities_passed: u32,
    pub total_rows_verified: u64,
    pub planted: [PlantedCaseOutcome; 3],
    pub planted_passed: u32,
    pub control_c1: ControlC1Outcome,
    pub verdict: RollGateVerdict,
}

impl GateRollReport {
    /// Encode canonical P-8 JSON results object printed on stdout by `gate_grow_roll_01` (`BD-165`).
    #[allow(clippy::result_large_err)]
    pub fn to_p8_results_json(&self) -> Result<String, Refusal> {
        let fixture_digests = frozen_fixture_digests();
        let fx_vals = Value::Array(
            fixture_digests
                .iter()
                .map(|(name, d)| obj([("digest", d.to_value()), ("fixture", Value::str(*name))]))
                .collect(),
        );
        let planted_vals = Value::Array(self.planted.iter().map(|p| p.to_p8_value()).collect());
        let doc = obj([
            ("control_c1", self.control_c1.to_p8_value()),
            ("fixture_digests", fx_vals),
            ("generator_digest", self.generator_digest.to_value()),
            ("identities_passed", u64::from(self.identities_passed).to_value()),
            ("planted", planted_vals),
            ("planted_passed", u64::from(self.planted_passed).to_value()),
            ("seed_domain", Value::str(&self.seed_domain)),
            ("seed_root", self.seed_root.to_value()),
            ("total_rows_verified", self.total_rows_verified.to_value()),
            ("verdict", Value::str(self.verdict.as_str())),
            ("world_count", u64::from(self.world_count).to_value()),
            ("world_set_digest", self.world_set_digest.to_value()),
        ]);
        let bytes = canonical::encode(&doc).map_err(|_| ref_218("growth.gate_roll.p8_encode"))?;
        String::from_utf8(bytes).map_err(|_| ref_218("growth.gate_roll.p8_utf8"))
    }
}

/// Run `GATE-GROW-ROLL-01` across `world_count` realized worlds plus `P1`, `P2`, `P3`, and `C1`.
#[allow(clippy::result_large_err)]
pub fn run_gate_roll(world_count: u32) -> Result<GateRollReport, Refusal> {
    let generator_digest = frozen_generator_digest()?;
    let seed_root = gate_roll_seed_root(None);

    let mut identities_passed = 0u32;
    let mut total_rows_verified = 0u64;
    let mut world_digests = Vec::with_capacity((world_count as usize) * 32);

    for idx in 1..=world_count {
        let outcome = run_generated_world(idx)?;
        identities_passed += 1;
        total_rows_verified += outcome.rows_verified as u64;
        world_digests.extend_from_slice(&outcome.world_digest.0);
    }
    let world_set_digest = Digest32::derive(GATE_ROLL_SEED_DOMAIN, &world_digests);

    let p1 = evaluate_planted_p1()?;
    let p2 = evaluate_planted_p2()?;
    let p3 = evaluate_planted_p3()?;
    let planted_passed = u32::from(p1.passed) + u32::from(p2.passed) + u32::from(p3.passed);
    let control_c1 = evaluate_control_c1()?;

    let verdict = if identities_passed == world_count && planted_passed == 3 && control_c1.passed {
        RollGateVerdict::Pass
    } else {
        RollGateVerdict::Fail
    };

    Ok(GateRollReport {
        seed_domain: GATE_ROLL_SEED_DOMAIN.to_owned(),
        seed_root,
        generator_digest,
        world_set_digest,
        world_count,
        identities_passed,
        total_rows_verified,
        planted: [p1, p2, p3],
        planted_passed,
        control_c1,
        verdict,
    })
}

/// `GATE-GROW-ROLL-01` ignored gate test (`BD-165`, §14.8):
/// `xtask gate record GATE-GROW-ROLL-01 -- cargo test -p fforest-growth --release -- --ignored gate_grow_roll_01`
#[cfg(test)]
#[test]
#[ignore]
pub fn gate_grow_roll_01() {
    let report = run_gate_roll(GATE_ROLL_WORLD_COUNT).expect("GATE-GROW-ROLL-01 execution");
    let results_json = report.to_p8_results_json().expect("P-8 results JSON");
    let fixture_digests = frozen_fixture_digests();
    let measure = obj([
        (
            "controls",
            Value::Array(vec![Value::Array(vec![
                Value::str("c1_residual_701"),
                701u64.to_value(),
                u64::from(report.control_c1.refusal_code).to_value(),
                u64::from(report.control_c1.exit_code).to_value(),
                fixture_digests[3].1.to_value(),
            ])]),
        ),
        (
            "inputs",
            Value::Array(vec![
                Value::str("crates/fforest-growth/src/inventory/rollforward/mod.rs"),
                Value::str("crates/fforest-growth/src/inventory/rollforward/gate.rs"),
                Value::str("crates/fforest-growth/tests/fixtures/gate_roll/p1_unbooked_harvest.json"),
                Value::str("crates/fforest-growth/tests/fixtures/gate_roll/p2_unbooked_mortality_reclass.json"),
                Value::str("crates/fforest-growth/tests/fixtures/gate_roll/p3_double_booked_removal.json"),
                Value::str("crates/fforest-growth/tests/fixtures/gate_roll/c1_residual_701.json"),
            ]),
        ),
        ("n", (u64::from(report.world_count) + 3).to_value()),
        ("n_eff", Value::Null),
        (
            "results",
            Value::Array(vec![
                Value::Array(vec![
                    Value::str("generator_and_seed"),
                    Value::str(format!(
                        "generator={} seed_root={} world_set={}",
                        report.generator_digest.to_hex(),
                        report.seed_root.to_hex(),
                        report.world_set_digest.to_hex(),
                    )),
                    true.to_value(),
                ]),
                Value::Array(vec![
                    Value::str("identities"),
                    Value::str(format!(
                        "{}/{} rows={}",
                        report.identities_passed, report.world_count, report.total_rows_verified
                    )),
                    (report.identities_passed == report.world_count).to_value(),
                ]),
                Value::Array(vec![
                    Value::str("planted_711"),
                    Value::str(format!("{}/3", report.planted_passed)),
                    (report.planted_passed == 3).to_value(),
                ]),
            ]),
        ),
        ("synthetic", true.to_value()),
        (
            "thresholds",
            Value::Array(vec![
                Value::Array(vec![
                    Value::str("identities"),
                    Value::str("10000/10000"),
                ]),
                Value::Array(vec![Value::str("planted_711"), Value::str("3/3")]),
                Value::Array(vec![
                    Value::str("control_c1"),
                    Value::str("FFOREST-REF-701 exit 8 before verify_commit"),
                ]),
            ]),
        ),
    ]);
    let measure_bytes = canonical::encode(&measure).expect("canonical measure");
    println!("GATE_MEASURE_JSON:{}", String::from_utf8(measure_bytes).expect("utf8"));
    println!("{results_json}");

    assert_eq!(report.identities_passed, GATE_ROLL_WORLD_COUNT);
    assert_eq!(report.planted_passed, 3);
    assert!(report.control_c1.passed);
    assert_eq!(report.verdict, RollGateVerdict::Pass);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gate_roll_planted_unbooked_harvest_711() {
        let out = evaluate_planted_p1().unwrap();
        assert!(out.passed, "{out:?}");
        assert_eq!(out.refusal_code, 711);
        assert_eq!(out.exit_code, 3);
        assert!(out.named_cell.contains("sawlog"), "{}", out.named_cell);
        assert_eq!(out.residuals.len(), 1);
        assert_eq!(
            out.residuals[0].residual_mantissa,
            -250 * ROLLFORWARD_SCALE_FACTOR
        );
    }

    #[test]
    fn gate_roll_planted_unbooked_mortality_reclass_711() {
        let out = evaluate_planted_p2().unwrap();
        assert!(out.passed, "{out:?}");
        assert_eq!(out.refusal_code, 711);
        assert_eq!(out.exit_code, 3);
        let saw = out
            .residuals
            .iter()
            .find(|r| r.cell.product == ProductClass::Sawlog)
            .expect("sawlog residual");
        let pulp = out
            .residuals
            .iter()
            .find(|r| r.cell.product == ProductClass::Pulpwood)
            .expect("pulpwood residual");
        assert_eq!(saw.residual_mantissa, -50 * ROLLFORWARD_SCALE_FACTOR);
        assert_eq!(pulp.residual_mantissa, 30 * ROLLFORWARD_SCALE_FACTOR);
    }

    #[test]
    fn gate_roll_planted_double_booked_removal_711() {
        let out = evaluate_planted_p3().unwrap();
        assert!(out.passed, "{out:?}");
        assert_eq!(out.refusal_code, 711);
        assert_eq!(out.exit_code, 3);
        assert_eq!(out.residuals.len(), 1);
        assert_eq!(
            out.residuals[0].residual_mantissa,
            250 * ROLLFORWARD_SCALE_FACTOR
        );
    }

    #[test]
    fn gate_roll_plants_touch_bookings_only() {
        let p1 = evaluate_planted_p1().unwrap();
        let p2 = evaluate_planted_p2().unwrap();
        let p3 = evaluate_planted_p3().unwrap();
        assert!(p1.model_flows_equal_clean);
        assert!(p2.model_flows_equal_clean);
        assert!(p3.model_flows_equal_clean);
    }

    #[test]
    fn gate_roll_superseding_booking_not_double() {
        let p = Period::new(ts(2026, 1, 1), 1).unwrap();
        let saw = make_cell("GATE-SUP", 4, ProductClass::Sawlog);
        let cw = CellWitness {
            cell: saw.clone(),
            period: p,
            w: [1000.0, 80.0, 20.0, 250.0, 0.0, 0.0, 810.0],
        };
        let s1 = case_digest("superseding", "booking-1");
        let s2 = case_digest("superseding", "booking-2");
        let h1 = HarvestBooking {
            cell: saw.clone(),
            at: ts(2026, 5, 1),
            quantity: q_units(300),
            source: s1,
            supersedes: None,
        };
        let h2 = HarvestBooking {
            cell: saw,
            at: ts(2026, 5, 15),
            quantity: q_units(250),
            source: s2,
            supersedes: Some(s1),
        };
        conservation_check(std::slice::from_ref(&cw)).unwrap();
        let (rows, _) = roll_forward(&[], &[cw], acres_one(), &[h1, h2], &[], &[]).unwrap();
        assert_eq!(rows[0].harvest, q_units(250));
        verify_commit(&rows).unwrap();
    }

    #[test]
    fn gate_roll_planted_never_701() {
        let p1 = evaluate_planted_p1().unwrap();
        let p2 = evaluate_planted_p2().unwrap();
        let p3 = evaluate_planted_p3().unwrap();
        for out in [p1, p2, p3] {
            assert!(out.conservation_ok, "{} failed conservation_check", out.case_name);
            assert_eq!(out.refusal_code, 711);
            assert_ne!(out.refusal_code, 701);
        }
    }

    #[test]
    fn gate_roll_control_701_not_711() {
        let c1 = evaluate_control_c1().unwrap();
        assert!(c1.passed, "{c1:?}");
        assert_eq!(c1.refusal_code, 701);
        assert_eq!(c1.exit_code, 8);
        assert!(!c1.reached_verify_commit);
    }

    #[test]
    fn gate_roll_worlds_deterministic() {
        let r1 = run_gate_roll(25).unwrap();
        let r2 = run_gate_roll(25).unwrap();
        assert_eq!(r1.generator_digest, r2.generator_digest);
        assert_eq!(r1.seed_root, r2.seed_root);
        assert_eq!(r1.world_set_digest, r2.world_set_digest);
        assert_eq!(r1.to_p8_results_json().unwrap(), r2.to_p8_results_json().unwrap());
    }

    #[test]
    fn gate_roll_generator_ranges() {
        let mut saw_age_move = false;
        let mut saw_remeasure = false;
        let mut saw_supersede = false;
        for i in 1..=100u32 {
            let w = run_generated_world(i).unwrap();
            assert!((1..=8).contains(&w.stands));
            assert!((1..=4).contains(&w.periods));
            assert!(w.max_age_class <= 40);
            assert!(w.max_mantissa <= MAX_FLOW_MANTISSA);
            saw_age_move |= w.has_age_class_move;
            saw_remeasure |= w.has_remeasure;
            saw_supersede |= w.has_superseding_booking;
        }
        assert!(saw_age_move, "expected age-class move in first 100 worlds");
        assert!(saw_remeasure, "expected signed remeasure in first 100 worlds");
        assert!(saw_supersede, "expected superseding booking in first 100 worlds");
    }

    #[test]
    fn gate_roll_worlds_carry_reclass() {
        let mut reclass_worlds = 0usize;
        for i in 1..=100u32 {
            let w = run_generated_world(i).unwrap();
            if w.has_product_reclass {
                reclass_worlds += 1;
            }
        }
        assert!(reclass_worlds >= 45, "reclass_worlds={reclass_worlds}");
    }

    #[test]
    fn gate_roll_small_run_exact() {
        let report = run_gate_roll(100).unwrap();
        assert_eq!(report.identities_passed, 100);
        assert_eq!(report.planted_passed, 3);
        assert!(report.control_c1.passed);
        assert_eq!(report.verdict, RollGateVerdict::Pass);
    }

    #[test]
    fn gate_roll_results_json_canonical() {
        let report = run_gate_roll(10).unwrap();
        let json = report.to_p8_results_json().unwrap();
        let val = canonical::decode(json.as_bytes()).expect("valid P-8 JSON");
        let reencoded = canonical::encode(&val).expect("re-encode P-8");
        assert_eq!(reencoded, json.as_bytes(), "results JSON must be P-8 canonical");
        for key in [
            "control_c1",
            "fixture_digests",
            "generator_digest",
            "identities_passed",
            "planted",
            "planted_passed",
            "seed_domain",
            "seed_root",
            "total_rows_verified",
            "verdict",
            "world_count",
            "world_set_digest",
        ] {
            assert!(val.get(key).is_some(), "missing field {key}");
        }
        // Verify all 4 embedded fixture files are themselves valid P-8 canonical JSON.
        for (name, raw) in [
            ("p1", P1_FIXTURE_JSON),
            ("p2", P2_FIXTURE_JSON),
            ("p3", P3_FIXTURE_JSON),
            ("c1", C1_FIXTURE_JSON),
        ] {
            let trimmed = raw.trim().as_bytes();
            let decoded = canonical::decode(trimmed).unwrap_or_else(|e| panic!("{name}: {e}"));
            let canonical_bytes = canonical::encode(&decoded).unwrap();
            assert_eq!(canonical_bytes, trimmed, "fixture {name} not P-8 canonical");
        }
    }

    #[test]
    fn gate_roll_evaluators_consume_frozen_fixtures() {
        // Mutating the embedded P1 fixture stand name propagates into the evaluated locator,
        // proving zero hardcoded duplication between frozen P-8 fixtures and gate evaluators.
        let renamed = P1_FIXTURE_JSON.replace("GATE-P1", "GATE-P1-MUT");
        let out = evaluate_planted_p1_from_json(&renamed).unwrap();
        assert!(out.passed, "{out:?}");
        assert!(out.named_cell.contains("GATE-P1-MUT"), "{}", out.named_cell);

        // Mutating expected_code to 701 causes passed == false.
        let wrong_code = P1_FIXTURE_JSON.replace("\"expected_code\":711", "\"expected_code\":701");
        let out_bad = evaluate_planted_p1_from_json(&wrong_code).unwrap();
        assert!(!out_bad.passed);
    }
}

//! BD-032 e2e probe: Qty/Basis/Moisture law, Ratio canonical text codec, FMT-UNITS-1 registry
//! validation, and untyped QtyValue refusal codes (105, 109, 210, 218).
//!
//! Pure S0 example: no `std::{fs,net,env,time}` (INV-CX-1).
//! Batch mode (empty stdin or `all`): runs all 8 S0 steps of `e2e/wp01_units.sh` and prints 8 JSON
//! lines (`step`, `input_sha256`, `expected`, `observed`, `verdict`, `exit_code`).
//! Single-step mode: `<op> <payload>` on stdin (`green_to_ovendry`, `combine`, `ratio_parse`,
//! `registry_validate`).
#![forbid(unsafe_code)]

use fforest_core::canonical::{self, Canonical};
use fforest_core::refusal::{REF_105, REF_109, REF_210, REF_218, Refusal};
use fforest_core::sha256::sha256;
use fforest_core::units::{
    BasisSet, BasisTag, Mass, MassGreen, MeasUnit, Qty, QtyValue, Ratio, UnitRegistry, UnitsError,
    moisture::oven_dry_from_green,
};
use std::io::{self, Read};
use std::process::ExitCode;

const PLANTED_SI_LOG_SCALE: &[u8] =
    include_bytes!("../tests/fixtures/units/si_on_log_scale.toml");

fn hex(bytes: &[u8]) -> String {
    sha256(bytes).to_string()
}

fn json_str(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn emit(
    step: &str,
    input: &[u8],
    expected: &str,
    observed: &str,
    pass: bool,
    exit_code: u8,
) -> bool {
    println!(
        "{{\"bead\":\"BD-032\",\"exit_code\":{exit_code},\"expected\":{},\"input_sha256\":{},\"observed\":{},\"step\":{},\"verdict\":{}}}",
        json_str(expected),
        json_str(&hex(input)),
        json_str(observed),
        json_str(step),
        json_str(if pass { "pass" } else { "fail" }),
    );
    pass
}

fn refusal_for(err: &UnitsError, locator: &str) -> (u16, u8, String) {
    let code = err.code().map_or(0, |c| c.0);
    let exit = match code {
        105 => Refusal::at(REF_105, locator).map_or(3, |r| r.exit().0),
        109 => Refusal::at(REF_109, locator).map_or(3, |r| r.exit().0),
        210 => Refusal::at(REF_210, locator).map_or(3, |r| r.exit().0),
        218 => Refusal::at(REF_218, locator).map_or(8, |r| r.exit().0),
        _ => 8,
    };
    (code, exit, format!("FFOREST-REF-{code} exit={exit}: {err}"))
}

fn run_batch() -> bool {
    let reg = UnitRegistry::embedded().expect("embedded FMT-UNITS-1 registry");
    let mut ok = true;

    // 1. green_to_ovendry on {"green":"1/1","mc_wb":"1/2"} -> "1/2"
    let in1 = br#"{"green":"1/1","mc_wb":"1/2"}"#;
    let g1 = Qty::<Mass, MassGreen, Ratio>::new(Ratio::ONE).unwrap();
    let od1 = oven_dry_from_green(g1, "1/2".parse::<Ratio>().unwrap()).unwrap();
    let obs1 = od1.value().to_string();
    ok &= emit(
        "green_to_ovendry_half",
        in1,
        "1/2",
        &obs1,
        obs1 == "1/2",
        0,
    );

    // 2. combine Green + OvenDry -> refusal 105, exit 3
    let a2 = QtyValue {
        v: 1.0,
        unit: MeasUnit(1),
        bases: [BasisTag::Green].into_iter().collect(),
    };
    let b2 = QtyValue {
        v: 1.0,
        unit: MeasUnit(1),
        bases: [BasisTag::OvenDry].into_iter().collect(),
    };
    let in2 = [
        canonical::to_bytes(&a2).unwrap(),
        b"+".to_vec(),
        canonical::to_bytes(&b2).unwrap(),
    ]
    .concat();
    let e2 = a2.checked_add(&b2, &reg).unwrap_err();
    let (c2, x2, obs2) = refusal_for(&e2, "units.combine");
    ok &= emit(
        "combine_green_ovendry_105",
        &in2,
        "FFOREST-REF-105 exit=3",
        &obs2,
        c2 == 105 && x2 == 3,
        x2,
    );

    // 3. ratio_parse "8/10" -> 218, exit 8
    let in3 = b"8/10";
    let e3 = "8/10".parse::<Ratio>().unwrap_err();
    let (c3, x3, obs3) = refusal_for(&e3, "units.ratio");
    ok &= emit(
        "ratio_parse_noncanonical_218",
        in3,
        "FFOREST-REF-218 exit=8",
        &obs3,
        c3 == 218 && x3 == 8,
        x3,
    );

    // 4. ratio_parse "-3/20" -> "-3/20", exit 0
    let in4 = b"-3/20";
    let r4 = "-3/20".parse::<Ratio>().unwrap();
    let obs4 = r4.to_string();
    ok &= emit(
        "ratio_parse_canonical_ok",
        in4,
        "-3/20",
        &obs4,
        obs4 == "-3/20",
        0,
    );

    // 5. registry_validate on embedded registry -> ok (21 seeded units including kg C, tC, tCO2e)
    let emb_bytes = include_bytes!("../../../registries/units.toml");
    let count5 = reg.units().count();
    let obs5 = format!(
        "ok units={count5} kg_c_si={:?} tc_si={:?} tco2e_si={:?}",
        reg.row(MeasUnit(18)).and_then(|r| r.si).map(|r| r.to_string()),
        reg.row(MeasUnit(19)).and_then(|r| r.si).map(|r| r.to_string()),
        reg.row(MeasUnit(20)).and_then(|r| r.si).map(|r| r.to_string()),
    );
    let pass5 = count5 == 21
        && reg.row(MeasUnit(18)).and_then(|r| r.si) == Some(Ratio::ONE)
        && reg.row(MeasUnit(19)).and_then(|r| r.si) == Some(Ratio::new(1000, 1).unwrap())
        && reg.row(MeasUnit(20)).is_some_and(|r| r.si.is_none());
    ok &= emit(
        "registry_validate_embedded",
        emb_bytes,
        "ok units=21 with Carbon kg C=1/1, tC=1000/1, tCO2e=none",
        &obs5,
        pass5,
        0,
    );

    // 6. registry_validate on planted si-on-log-scale fixture -> rejected naming row & field
    let e6 = UnitRegistry::parse(PLANTED_SI_LOG_SCALE).unwrap_err();
    let obs6 = format!("row={} field={} reason={}", e6.row, e6.field, e6.reason);
    ok &= emit(
        "registry_validate_planted_si_log_scale",
        PLANTED_SI_LOG_SCALE,
        "UnitsRegistryError row=unit[0] field=si",
        &obs6,
        e6.row == "unit[0]" && e6.field == "si",
        8,
    );

    // 10. combine lb + kg QtyValue -> refusal 109, exit 3
    let lb = QtyValue {
        v: 1.0,
        unit: MeasUnit(2),
        bases: [BasisTag::Green].into_iter().collect(),
    };
    let kg = QtyValue {
        v: 1.0,
        unit: MeasUnit(1),
        bases: [BasisTag::Green].into_iter().collect(),
    };
    let in10 = [
        canonical::to_bytes(&lb).unwrap(),
        b"+".to_vec(),
        canonical::to_bytes(&kg).unwrap(),
    ]
    .concat();
    let e10 = lb.checked_add(&kg, &reg).unwrap_err();
    let (c10, x10, obs10) = refusal_for(&e10, "units.combine");
    ok &= emit(
        "combine_lb_kg_109",
        &in10,
        "FFOREST-REF-109 exit=3",
        &obs10,
        c10 == 109 && x10 == 3,
        x10,
    );

    // 11. green_to_ovendry with mc_wb "1/1" -> 210, exit 3
    let in11 = br#"{"green":"1/1","mc_wb":"1/1"}"#;
    let e11 = oven_dry_from_green(g1, Ratio::ONE).unwrap_err();
    let (c11, x11, obs11) = refusal_for(&e11, "domain.mc_wb");
    ok &= emit(
        "green_to_ovendry_domain_210",
        in11,
        "FFOREST-REF-210 exit=3 at domain.mc_wb",
        &obs11,
        c11 == 210 && x11 == 3 && matches!(e11, UnitsError::Domain("domain.mc_wb")),
        x11,
    );

    // Bonus internal check: P-8 roundtrip on QtySpec & BasisSet.
    let spec = fforest_core::units::QtySpec {
        unit: MeasUnit(7),
        bases: [BasisTag::Green, BasisTag::OutsideBark]
            .into_iter()
            .collect::<BasisSet>(),
        scale: None,
    };
    let bytes = canonical::to_bytes(&spec).unwrap();
    let decoded = fforest_core::units::QtySpec::from_bytes(&bytes).unwrap();
    ok &= decoded == spec;

    ok
}

fn main() -> ExitCode {
    let mut input = String::new();
    let _ = io::stdin().read_to_string(&mut input);
    let trimmed = input.trim();
    if trimmed.is_empty() || trimmed == "all" {
        if run_batch() {
            return ExitCode::SUCCESS;
        }
        return ExitCode::from(8);
    }
    let (op, rest) = trimmed.split_once(' ').unwrap_or((trimmed, ""));
    let rest = rest.trim();
    match op {
        "ratio_parse" => match rest.parse::<Ratio>() {
            Ok(r) => {
                println!("{{\"ok\":\"{r}\"}}");
                ExitCode::SUCCESS
            }
            Err(e) => {
                let (code, exit, msg) = refusal_for(&e, "units.ratio");
                println!("{{\"refusal\":{code},\"message\":{}}}", json_str(&msg));
                ExitCode::from(exit)
            }
        },
        "registry_validate" => match UnitRegistry::parse(rest.as_bytes()) {
            Ok(reg) => {
                println!("{{\"ok\":true,\"units\":{}}}", reg.units().count());
                ExitCode::SUCCESS
            }
            Err(e) => {
                println!(
                    "{{\"error\":true,\"row\":{},\"field\":{},\"reason\":{}}}",
                    json_str(&e.row),
                    json_str(&e.field),
                    json_str(&e.reason)
                );
                ExitCode::from(8)
            }
        },
        _ => {
            eprintln!("units_probe: unknown op `{op}` (use empty/`all`, `ratio_parse`, or `registry_validate`)");
            ExitCode::from(2)
        }
    }
}

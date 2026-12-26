//! Pure stdin/stdout K1 probe backing `e2e/wp05_climate.sh` (`BD-170`, §14.4 3-PG-lite).
//! ZERO filesystem or environment access (K1 `s0k-io` capability discipline).
//!
//! Stdin protocol:
//! - Line 1: command header:
//!   - `multiplier --stationary --t <T> --r <r>`
//!   - `multiplier --card-stdin [--at-fit | --t <T> --r <r>] [--neutralize Climate]`
//!   - `sweep-r --card-stdin --t <T>`
//!   - `grid-digest --card-stdin`
//! - Remaining stdin (when `--card-stdin` is set): canonical P-8 `ThreePgLiteAssumedCard` JSON.

use std::io::{self, Read};
use std::process::ExitCode;

use fforest_growth::families::three_pg_lite::{
    ClimateYear, RelSoilWater, ThreePgLiteAssumedCard, f_theta, grid_digest_v1, try_multiplier,
};
use fforest_growth::families::{FluxAxis, StepOverride};

fn trim_payload(mut bytes: &[u8]) -> &[u8] {
    while let Some(rest) = bytes.strip_suffix(b"\n") {
        bytes = rest;
    }
    while let Some(rest) = bytes.strip_suffix(b"\r") {
        bytes = rest;
    }
    bytes
}

fn parse_flag_f64(parts: &[&str], flag: &str) -> Result<Option<f64>, String> {
    let Some(idx) = parts.iter().position(|&p| p == flag) else {
        return Ok(None);
    };
    let Some(raw) = parts.get(idx + 1) else {
        return Err(format!("missing value for {flag}"));
    };
    raw.parse::<f64>()
        .map(Some)
        .map_err(|_| format!("invalid float for {flag}: {raw}"))
}

fn parse_neutralize(parts: &[&str]) -> Result<Option<FluxAxis>, String> {
    let Some(idx) = parts.iter().position(|&p| p == "--neutralize") else {
        return Ok(None);
    };
    let Some(&axis) = parts.get(idx + 1) else {
        return Err("missing value for --neutralize".to_owned());
    };
    match axis {
        "Climate" => Ok(Some(FluxAxis::Climate)),
        "DiameterGrowth" => Ok(Some(FluxAxis::DiameterGrowth)),
        "HeightGrowth" => Ok(Some(FluxAxis::HeightGrowth)),
        "BackgroundMortality" => Ok(Some(FluxAxis::BackgroundMortality)),
        "MaxDensity" => Ok(Some(FluxAxis::MaxDensity)),
        "Ingrowth" => Ok(Some(FluxAxis::Ingrowth)),
        other => Err(format!("unsupported neutralize axis: {other}")),
    }
}

fn main() -> ExitCode {
    let mut buf = Vec::new();
    if io::stdin().read_to_end(&mut buf).is_err() {
        eprintln!("failed to read stdin");
        return ExitCode::from(2);
    }
    let split = buf.iter().position(|&b| b == b'\n').unwrap_or(buf.len());
    let Ok(header) = std::str::from_utf8(&buf[..split]) else {
        eprintln!("non-UTF8 command header");
        return ExitCode::from(2);
    };
    let payload = if split < buf.len() {
        trim_payload(&buf[split + 1..])
    } else {
        &[]
    };
    let parts: Vec<&str> = header.split_whitespace().collect();
    if parts.is_empty() {
        eprintln!("usage (stdin line 1): <multiplier|sweep-r|grid-digest> ...");
        return ExitCode::from(2);
    }

    match parts[0] {
        "multiplier" => {
            let stationary = parts.contains(&"--stationary");
            let at_fit = parts.contains(&"--at-fit");
            let t_opt = match parse_flag_f64(&parts, "--t") {
                Ok(v) => v,
                Err(msg) => {
                    eprintln!("{msg}");
                    return ExitCode::from(2);
                }
            };
            let r_opt = match parse_flag_f64(&parts, "--r") {
                Ok(v) => v,
                Err(msg) => {
                    eprintln!("{msg}");
                    return ExitCode::from(2);
                }
            };
            let neutralize = match parse_neutralize(&parts) {
                Ok(v) => v,
                Err(msg) => {
                    eprintln!("{msg}");
                    return ExitCode::from(2);
                }
            };

            if stationary {
                let Some(t) = t_opt else {
                    eprintln!("--stationary requires --t and --r");
                    return ExitCode::from(2);
                };
                let Some(r) = r_opt else {
                    eprintln!("--stationary requires --t and --r");
                    return ExitCode::from(2);
                };
                let yr = ClimateYear {
                    t_mean_c: t as f32,
                    r_theta: r as f32,
                };
                if let Err(err) = yr.validate() {
                    eprintln!("{} {}", err.code(), err.what());
                    return ExitCode::from(err.exit().0);
                }
                println!("1");
                return ExitCode::SUCCESS;
            }

            let card = match ThreePgLiteAssumedCard::from_p8(payload) {
                Ok(c) => c,
                Err(err) => {
                    eprintln!("{} {}", err.code(), err.what());
                    return ExitCode::from(err.exit().0);
                }
            };

            let yr = if at_fit {
                ClimateYear {
                    t_mean_c: card.params.fit.0 as f32,
                    r_theta: card.params.fit.1 as f32,
                }
            } else {
                let t = t_opt.unwrap_or(card.params.fit.0);
                let r = r_opt.unwrap_or(card.params.fit.1);
                ClimateYear {
                    t_mean_c: t as f32,
                    r_theta: r as f32,
                }
            };
            let ov = StepOverride {
                neutralize,
                ..StepOverride::default()
            };
            match try_multiplier(&card.params, &[yr], &ov) {
                Ok(m) => {
                    if m == 1.0 {
                        println!("1");
                    } else {
                        println!("{m:.17}");
                    }
                    ExitCode::SUCCESS
                }
                Err(err) => {
                    eprintln!("{} {}", err.code(), err.what());
                    ExitCode::from(err.exit().0)
                }
            }
        }
        "sweep-r" => {
            let t = match parse_flag_f64(&parts, "--t") {
                Ok(Some(v)) => v,
                Ok(None) => {
                    eprintln!("sweep-r requires --t <T>");
                    return ExitCode::from(2);
                }
                Err(msg) => {
                    eprintln!("{msg}");
                    return ExitCode::from(2);
                }
            };
            let card = match ThreePgLiteAssumedCard::from_p8(payload) {
                Ok(c) => c,
                Err(err) => {
                    eprintln!("{} {}", err.code(), err.what());
                    return ExitCode::from(err.exit().0);
                }
            };
            let ov = StepOverride::default();
            let mut prev_f = -1.0_f64;
            let mut prev_m = -1.0_f64;
            let mut monotone = true;
            for i in 0u32..=1000 {
                let r = f64::from(i) / 1000.0;
                let ft = f_theta(&card.params, RelSoilWater(r));
                let yr = ClimateYear {
                    t_mean_c: t as f32,
                    r_theta: r as f32,
                };
                let m = match try_multiplier(&card.params, &[yr], &ov) {
                    Ok(v) => v,
                    Err(err) => {
                        eprintln!("{} {}", err.code(), err.what());
                        return ExitCode::from(err.exit().0);
                    }
                };
                if !ft.is_finite() || ft < prev_f || m < prev_m {
                    monotone = false;
                    break;
                }
                prev_f = ft;
                prev_m = m;
            }
            if f_theta(&card.params, RelSoilWater(1.0)).to_bits() != 1.0_f64.to_bits() {
                monotone = false;
            }
            println!("monotone={monotone}");
            if monotone {
                ExitCode::SUCCESS
            } else {
                ExitCode::from(1)
            }
        }
        "grid-digest" => {
            let card = match ThreePgLiteAssumedCard::from_p8(payload) {
                Ok(c) => c,
                Err(err) => {
                    eprintln!("{} {}", err.code(), err.what());
                    return ExitCode::from(err.exit().0);
                }
            };
            match grid_digest_v1(&card.params) {
                Ok(dig) => {
                    println!("{}", dig.to_hex());
                    ExitCode::SUCCESS
                }
                Err(err) => {
                    eprintln!("{} {}", err.code(), err.what());
                    ExitCode::from(err.exit().0)
                }
            }
        }
        other => {
            eprintln!("unknown subcommand: {other}");
            ExitCode::from(2)
        }
    }
}

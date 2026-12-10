//! Pure stdin/stdout probe backing `e2e/wp05_cards.sh` (`BD-171`).
//! ZERO filesystem or environment access (K1 S0/K capability discipline).
//!
//! Stdin protocol:
//! - Line 1: `<cmd> [arg1] [arg2]` where `<cmd>` is one of:
//!   - `elicit-registry` (remaining stdin = FMT-ELICIT-1 TOML bytes)
//!   - `apply <TreatmentKind> <in_box|no_card>`
//!   - `elicit` (remaining stdin = FMT-ELICIT-1/record P-8 JSON bytes)
//!   - `bet-reg-1` (remaining stdin = P-8 JSON array of `BetReg1SourceRow`)

use fforest_core::canonical;
use fforest_core::ids::{
    Digest32, FamilyDigest, HostId, MemberId, PersonId, Principal, RoleId, SourceRef, SupportRef,
    TruthCommitment, WorldId, WorldKind,
};
use fforest_core::units::{EvidenceClass, Interval, Known};
use fforest_growth::cards::{
    BetReg1SourceRow, CardLineage, CardSet, ClimateClassSet, ElicitationRecord, GrowthValidity,
    InteractionRule, RegimeClassSet, ReleaseSupport, ResponseCard, ResponseCardEnvelope,
    ResponseForm, ResponseTarget, StandFacts, StandMetrics, TreatmentKind, applicable_card,
    attempt_upgrade_or_quarantine, decode_protocols_toml, evaluate_bet_reg_1,
};
use std::collections::BTreeSet;
use std::io::{self, Read};
use std::process::ExitCode;

const EMBEDDED_PROTOCOLS: &[u8] = include_bytes!("../../../registries/elicitation_protocols.toml");

fn fixture_validity() -> GrowthValidity {
    let mut regimes = BTreeSet::new();
    regimes.insert("fs1:loblolly-planted-coastal-plain".to_owned());
    let mut climate = BTreeSet::new();
    climate.insert("gulf-south-humid".to_owned());
    GrowthValidity {
        site_index: Interval::new(50.0, 90.0).unwrap(),
        age_y: Interval::new(0.0, 40.0).unwrap(),
        dbh_in_max: 24.0,
        ba_ft2_ac: Interval::new(0.0, 180.0).unwrap(),
        sdi_max: 450.0,
        release: ReleaseSupport::new(
            vec![(20, 10), (50, 25)],
            Digest32::derive("probe/bd171", b"release"),
        )
        .unwrap(),
        regimes: RegimeClassSet(regimes),
        climate: ClimateClassSet(climate),
        support: SupportRef(Digest32::derive("probe/bd171", b"support")),
    }
}

fn sim_world() -> WorldKind {
    WorldKind::Sim {
        world: WorldId(Digest32::derive("probe/bd171", b"world")),
        truth: TruthCommitment::new(
            FamilyDigest(Digest32::derive("probe/bd171", b"family")),
            Digest32::derive("probe/bd171", b"truth"),
            Vec::new(),
            HostId::new("sim-sealer").unwrap(),
        )
        .unwrap(),
    }
}

fn trim_trailing_newline(bytes: &[u8]) -> &[u8] {
    let mut out = bytes;
    while let Some(rest) = out.strip_suffix(b"\n") {
        out = rest;
    }
    while let Some(rest) = out.strip_suffix(b"\r") {
        out = rest;
    }
    out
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
        &buf[split + 1..]
    } else {
        &[]
    };
    let parts: Vec<&str> = header.split_whitespace().collect();
    if parts.is_empty() {
        eprintln!("usage (stdin line 1): <elicit-registry|apply|elicit|bet-reg-1> ...");
        return ExitCode::from(2);
    }

    match parts[0] {
        "elicit-registry" => match decode_protocols_toml(payload) {
            Ok(rows) => {
                let dig = rows[0].digest().expect("valid protocol digest");
                println!("{}", dig.to_hex());
                ExitCode::SUCCESS
            }
            Err(err) => {
                eprintln!("{} {}", err.code(), err.what());
                ExitCode::from(err.exit().0)
            }
        },
        "apply" => {
            if parts.len() < 3 {
                eprintln!("usage: apply <TreatmentKind> <in_box|no_card>");
                return ExitCode::from(2);
            }
            let Some(treatment) = TreatmentKind::from_name(parts[1]) else {
                eprintln!("unknown treatment {}", parts[1]);
                return ExitCode::from(2);
            };
            let stand_tag = parts[2];

            let fert_card = ResponseCard::new(
                TreatmentKind::FertilizeNP,
                ResponseTarget::TotalEffect,
                None,
                InteractionRule::AdditiveBand,
                ResponseForm::DdsMultiplierPath(vec![(0, 1.25), (4, 1.0)]),
                Interval::new(1.05, 1.35).unwrap(),
                8,
                None,
                fixture_validity(),
                SourceRef(Digest32::derive("probe/bd171", b"fert-fixture")),
                EvidenceClass::Assumed,
                None,
            )
            .unwrap();
            let entry = ResponseCardEnvelope::new(fert_card, CardLineage::Assumed, Vec::new())
                .unwrap()
                .into_entry()
                .unwrap();
            let cards = CardSet::new(vec![entry]).unwrap();

            let regime_class = match stand_tag {
                "in_box" => "fs1:loblolly-planted-coastal-plain".to_owned(),
                "no_card" => "fs2:coastal-douglas-fir".to_owned(),
                other => other.to_owned(),
            };
            let stand = StandFacts {
                metrics: StandMetrics {
                    site_index_ft: Known::Is(70.0),
                    age_y: Some(12),
                    max_dbh_in: 10.5,
                    ba_ft2_ac: 95.0,
                    sdi: 260.0,
                    regime_class,
                    climate_class: "gulf-south-humid".to_owned(),
                },
                removal: None,
                active_member: Some(MemberId::new("m-fia-sn").unwrap()),
                supports_counterfactual_covariates: true,
                dose: None,
                planting_entries: Vec::new(),
                years_since_treatment: 2,
                prior_applications: Vec::new(),
            };

            match applicable_card(treatment, &stand, &sim_world(), &cards) {
                Ok(choice) => {
                    println!(
                        "{{\"card_ref\":\"{}\",\"evidence\":\"{:?}\",\"central\":\"{:?}\"}}",
                        choice.card_ref.0.to_hex(),
                        choice.evidence,
                        choice.central_input
                    );
                    ExitCode::SUCCESS
                }
                Err(err) => {
                    eprintln!("{} {}", err.code(), err.what());
                    ExitCode::from(err.exit().0)
                }
            }
        }
        "elicit" => {
            let record = match ElicitationRecord::from_p8_bytes(trim_trailing_newline(payload)) {
                Ok(r) => r,
                Err(err) => {
                    eprintln!("{} {}", err.code(), err.what());
                    return ExitCode::from(err.exit().0);
                }
            };
            let protocols = decode_protocols_toml(EMBEDDED_PROTOCOLS).expect("embedded registry");
            let draft = ResponseCard::new(
                record.treatment,
                ResponseTarget::TotalEffect,
                record.dose.clone(),
                InteractionRule::AdditiveBand,
                ResponseForm::DdsMultiplierPath(vec![(0, 1.2), (4, 1.0)]),
                Interval::new(1.0, 1.3).unwrap(),
                6,
                None,
                fixture_validity(),
                SourceRef(Digest32::derive("probe/bd171", b"draft")),
                EvidenceClass::Assertion,
                None,
            )
            .unwrap();
            let (card_after, _, res) = attempt_upgrade_or_quarantine(&draft, &record, &protocols);
            match res {
                Ok(dig) => {
                    println!(
                        "{{\"evidence\":\"{:?}\",\"record_digest\":\"{}\"}}",
                        card_after.evidence,
                        dig.to_hex()
                    );
                    ExitCode::SUCCESS
                }
                Err(err) => {
                    eprintln!(
                        "{} {} evidence={:?}",
                        err.code(),
                        err.what(),
                        card_after.evidence
                    );
                    ExitCode::from(err.exit().0)
                }
            }
        }
        "bet-reg-1" => {
            let rows: Vec<BetReg1SourceRow> =
                match canonical::from_bytes(trim_trailing_newline(payload)) {
                    Ok(r) => r,
                    Err(err) => {
                        eprintln!("{err}");
                        return ExitCode::from(err.exit_code());
                    }
                };
            let author = Principal::Human {
                person: PersonId::new("alice-maintainer").unwrap(),
                role: RoleId::new("growth-maintainer").unwrap(),
            };
            match evaluate_bet_reg_1("bet-reg-1-probe", "2026-12-09", author, None, &rows) {
                Ok(entry) => {
                    println!("{}", entry.outcome.status.as_str());
                    ExitCode::SUCCESS
                }
                Err(err) => {
                    eprintln!("{} {}", err.code(), err.what());
                    ExitCode::from(err.exit().0)
                }
            }
        }
        other => {
            eprintln!("unknown subcommand {other}");
            ExitCode::from(2)
        }
    }
}

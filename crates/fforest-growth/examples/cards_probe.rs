//! Example CLI probe backing `e2e/wp05_cards.sh` (`BD-171`).
//!
//! Subcommands:
//! - `elicit-registry --file <path>`
//! - `apply --treatment <TreatmentKind> --stand <in_box|no_card>`
//! - `elicit --record <path>`
//! - `bet-reg-1 --sources <path>`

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
use std::env;
use std::fs;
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

fn flag_value(args: &[String], name: &str) -> Option<String> {
    args.windows(2)
        .find(|w| w[0] == name)
        .map(|w| w[1].clone())
}

fn strip_newline(bytes: &[u8]) -> &[u8] {
    bytes.strip_suffix(b"\n").unwrap_or(bytes)
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!("usage: cards_probe <elicit-registry|apply|elicit|bet-reg-1> ...");
        return ExitCode::from(2);
    }

    match args[1].as_str() {
        "elicit-registry" => {
            let Some(path) = flag_value(&args[2..], "--file") else {
                eprintln!("missing --file");
                return ExitCode::from(2);
            };
            let Ok(bytes) = fs::read(&path) else {
                eprintln!("failed to read {path}");
                return ExitCode::from(2);
            };
            match decode_protocols_toml(&bytes) {
                Ok(rows) => {
                    let dig = rows[0].digest().expect("valid protocol digest");
                    println!("{}", dig.to_hex());
                    ExitCode::SUCCESS
                }
                Err(err) => {
                    eprintln!("{} {}", err.code(), err.what());
                    ExitCode::from(err.exit().0)
                }
            }
        }
        "apply" => {
            let Some(t_name) = flag_value(&args[2..], "--treatment") else {
                eprintln!("missing --treatment");
                return ExitCode::from(2);
            };
            let Some(stand_tag) = flag_value(&args[2..], "--stand") else {
                eprintln!("missing --stand");
                return ExitCode::from(2);
            };
            let Some(treatment) = TreatmentKind::from_name(&t_name) else {
                eprintln!("unknown treatment {t_name}");
                return ExitCode::from(2);
            };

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

            let regime_class = match stand_tag.as_str() {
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
            let Some(path) = flag_value(&args[2..], "--record") else {
                eprintln!("missing --record");
                return ExitCode::from(2);
            };
            let Ok(raw) = fs::read(&path) else {
                eprintln!("failed to read {path}");
                return ExitCode::from(2);
            };
            let record = match ElicitationRecord::from_p8_bytes(strip_newline(&raw)) {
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
            let Some(path) = flag_value(&args[2..], "--sources") else {
                eprintln!("missing --sources");
                return ExitCode::from(2);
            };
            let Ok(raw) = fs::read(&path) else {
                eprintln!("failed to read {path}");
                return ExitCode::from(2);
            };
            let rows: Vec<BetReg1SourceRow> = match canonical::from_bytes(strip_newline(&raw)) {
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

//! Probe binary exercising `BD-703` (`FMT-PRODUCT-1` `registries/products.toml`) for `e2e/products_registry.sh`.

use fforest_core::ids::{Digest32, EvidenceRef, LotId, MethodEditionId, SpeciesId};
use fforest_core::money::wide::WorkBudget;
use fforest_core::units::{
    BasisSet, EvidenceClass, ExactQty, MeasUnit, MeasurandId, MeasuredQty, QuantityKind, Ratio,
    RuleEditionId, UnitRegistry,
};
use fforest_market::market::products::{LogFacts, ProductEvidence};
use fforest_market::market::products_toml::{
    ProductTomlRegistry, SingleSaleLedger, StaledCardKind, check_offer_treatment,
};
use std::env;
use std::fs;
use std::process;

const POLE_SAW_FIXTURE: &str = r#"
[[standard_edition]]
id = "ansi-05.1-2017"
family = "pole-grading"
source = "ANSI O5.1-2017"
evidence = "Assumed"

[[standard_edition]]
id = "awpa-u1-2022"
family = "preservative-treatment"
source = "AWPA U1-2022"
evidence = "Assumed"

[[standard_edition]]
id = "awpa-u1-2026"
family = "preservative-treatment"
source = "AWPA U1-2026"
evidence = "Assumed"

[[product_spec]]
id = "pine.pole.uc4b"
class = "Sawlog"
species = ["PINUS-TAEDA"]
min_sed_mm = 305
min_len_mm = 9144
quantity_unit = 3
evidence = "Assumed"

[product_spec.basis]
kind = "Mass"
method = "scale-v1"
bases = ["Green", "OutsideBark"]

[product_spec.material]
class = "Sawlog"
species = ["PINUS-TAEDA"]
min_sed_mm = 305
min_len_mm = 9144
max_sweep_mm_m = "4/1"
defect_limit = "1/50"

[product_spec.sku]
sku = "SKU-POLE-UC4B"
substitutions = ["SKU-SAW-STD"]

[product_spec.sku.use_spec]
edition = "awpa-u1-2026"
supersedes = "awpa-u1-2022"
treatment_use_cat = "UC4B"
penetration = "85%-sapwood"
acceptance = "AWPA-M2-pass"
certification = ["ansi-05.1-2017"]

[product_spec.sku.use_spec.retention]
mantissa = 96
scale = 1
unit = 23

[product_spec.sku.use_spec.retention.measurand]
kind = "Density"
method = "awpa-assay-zone-v1"
bases = []

[product_spec.sku.use_spec.scale_rule]
kind = "Mass"
method = "scale-v1"
bases = ["Green", "OutsideBark"]

[[product_spec]]
id = "pine.sawtimber.std"
class = "Sawlog"
species = ["PINUS-TAEDA"]
min_sed_mm = 305
min_len_mm = 4877
quantity_unit = 3
evidence = "Assumed"

[product_spec.basis]
kind = "Mass"
method = "scale-v1"
bases = ["Green", "OutsideBark"]

[product_spec.material]
class = "Sawlog"
species = ["PINUS-TAEDA"]
min_sed_mm = 305
min_len_mm = 4877
max_sweep_mm_m = "10/1"
defect_limit = "1/20"

[product_spec.sku]
sku = "SKU-SAW-STD"
substitutions = []

[product_spec.sku.use_spec]
edition = "ansi-05.1-2017"
certification = []

[product_spec.sku.use_spec.scale_rule]
kind = "Mass"
method = "scale-v1"
bases = ["Green", "OutsideBark"]
"#;

fn make_log(use_cat: &str, units: &UnitRegistry) -> LogFacts {
    let mut work = WorkBudget::new(10_000).expect("work budget");
    let ret_meas = MeasurandId::new(
        QuantityKind::Density,
        MethodEditionId::new("awpa-assay-zone-v1").unwrap(),
        BasisSet::new(),
    )
    .unwrap();
    let retention = Some(
        MeasuredQty::from_exact(ExactQty::new(100, 1, MeasUnit(23)), ret_meas, units, &mut work)
            .unwrap(),
    );
    LogFacts {
        species: SpeciesId::new("PINUS-TAEDA").unwrap(),
        sed_mm: 360,
        butt_dib_mm: 430,
        len_mm: 10_668,
        sweep_mm_m: Some(Ratio::new(2, 1).unwrap()),
        defect_fraction: Some(Ratio::new(1, 100).unwrap()),
        moisture: None,
        quality_edition: Some(RuleEditionId("awpa-u1-2026".to_owned())),
        visual_grade: None,
        structural_grade: None,
        treatment_use_cat: Some(use_cat.to_owned()),
        retention,
        penetration: Some("85%-sapwood".to_owned()),
        acceptance: Some("AWPA-M2-pass".to_owned()),
        certification: vec![RuleEditionId("ansi-05.1-2017".to_owned())],
        evidence: ProductEvidence {
            source: EvidenceRef {
                digest: Digest32([0x42; 32]),
            },
            class: EvidenceClass::Assumed,
        },
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!("usage: products_registry_probe <dump-digests|multi-qualify|double-sell|mismatch|supersede|subset> [path]");
        process::exit(2);
    }
    let units = UnitRegistry::embedded().expect("embedded UnitRegistry");
    match args[1].as_str() {
        "dump-digests" => {
            let path = args.get(2).map_or("registries/products.toml", String::as_str);
            let bytes = fs::read(path).expect("read products.toml");
            match ProductTomlRegistry::from_toml_bytes(path, &bytes, &units) {
                Ok(reg) => {
                    println!(
                        "{{\"manifest_digest\":\"{}\",\"rows\":{}}}",
                        reg.manifest_digest().to_hex(),
                        reg.rows().count()
                    );
                }
                Err(err) => {
                    println!("{{\"exit\":{},\"code\":\"FFOREST-REF-{}\"}}", err.exit, err.code.0);
                    process::exit(i32::from(err.exit));
                }
            }
        }
        "multi-qualify" => {
            let reg = ProductTomlRegistry::from_toml_bytes(
                "pole_saw.toml",
                POLE_SAW_FIXTURE.as_bytes(),
                &units,
            )
            .expect("parse pole_saw fixture");
            let log = make_log("UC4B", &units);
            let hits: Vec<&str> = reg.qualifies_all(&log).into_iter().map(|r| r.id.as_str()).collect();
            println!("{{\"qualified_count\":{},\"products\":{:?}}}", hits.len(), hits);
        }
        "double-sell" => {
            let reg = ProductTomlRegistry::from_toml_bytes(
                "pole_saw.toml",
                POLE_SAW_FIXTURE.as_bytes(),
                &units,
            )
            .expect("parse pole_saw fixture");
            let log = make_log("UC4B", &units);
            let mut ledger = SingleSaleLedger::new();
            let vol = Digest32([0x99; 32]);
            ledger
                .sell(
                    vol,
                    reg.get("pine.pole.uc4b").unwrap(),
                    &log,
                    "arc-pole",
                    LotId(Digest32([0x11; 32])),
                )
                .unwrap();
            match ledger.sell(
                vol,
                reg.get("pine.sawtimber.std").unwrap(),
                &log,
                "arc-saw",
                LotId(Digest32([0x22; 32])),
            ) {
                Ok(_) => process::exit(1),
                Err(err) => {
                    println!("{{\"exit\":{},\"code\":\"FFOREST-REF-{}\"}}", err.exit, err.code.0);
                    process::exit(i32::from(err.exit));
                }
            }
        }
        "mismatch" => {
            let reg = ProductTomlRegistry::from_toml_bytes(
                "pole_saw.toml",
                POLE_SAW_FIXTURE.as_bytes(),
                &units,
            )
            .expect("parse pole_saw fixture");
            let log = make_log("UC3B", &units);
            match check_offer_treatment(&log, reg.get("pine.pole.uc4b").unwrap(), Some("UC4B")) {
                Ok(_) => process::exit(1),
                Err(err) => {
                    println!("{{\"exit\":{},\"code\":\"FFOREST-REF-{}\"}}", err.exit, err.code.0);
                    process::exit(i32::from(err.exit));
                }
            }
        }
        "supersede" => {
            let reg = ProductTomlRegistry::from_toml_bytes(
                "pole_saw.toml",
                POLE_SAW_FIXTURE.as_bytes(),
                &units,
            )
            .expect("parse pole_saw fixture");
            match reg.check_card_edition_current(
                StaledCardKind::FixedOutletPrice,
                &RuleEditionId("awpa-u1-2022".to_owned()),
            ) {
                Ok(_) => process::exit(1),
                Err(err) => {
                    println!("{{\"exit\":{},\"code\":\"FFOREST-REF-{}\"}}", err.exit, err.code.0);
                    process::exit(i32::from(err.exit));
                }
            }
        }
        "subset" => {
            let bad = b"[[product_spec]]\nid = \"bad\"\nclass = \"Pulpwood\"\nbasis = { kind = \"Mass\" }\n";
            match ProductTomlRegistry::from_toml_bytes("planted_subset.toml", bad, &units) {
                Ok(_) => process::exit(1),
                Err(err) => {
                    println!("{{\"exit\":{},\"code\":\"FFOREST-REF-{}\"}}", err.exit, err.code.0);
                    process::exit(i32::from(err.exit));
                }
            }
        }
        other => {
            eprintln!("unknown subcommand: {other}");
            process::exit(2);
        }
    }
}

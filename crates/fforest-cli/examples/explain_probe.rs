#![forbid(unsafe_code)]
//! CLI probe backing `e2e/explain.sh` (`BD-811`, §29.8 `fforest explain <typed-id>`).

use std::collections::BTreeMap;
use std::process::ExitCode;

use fforest_cli::explain::{
    ExplainEngine, ExplainOutput, MemObjectIndex, ResolvedObject, TargetDispatchCall,
    TargetHandler, standard_explain_targets,
};
use fforest_core::canonical::{self, Value};
use fforest_core::ids::Digest32;
use fforest_core::refusal::Milestone;

const COMMITTED_IDS_TOML: &str = include_str!("../../../registries/ids.toml");

struct ProbeHandler(&'static str);

impl TargetHandler for ProbeHandler {
    fn call(&self, call: &TargetDispatchCall) -> ExplainOutput {
        let v = Value::object([
            ("arg_name", Value::str(call.arg_name.as_str())),
            ("id", Value::str(call.canonical_id.as_str())),
            ("verb", Value::str(self.0)),
        ]);
        ExplainOutput {
            stdout: canonical::encode(&v).expect("p8"),
            exit: 0,
            verb: self.0.to_owned(),
            refusal_code: None,
        }
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let input = args.first().map(String::as_str).unwrap_or("");
    let world = args.get(1).map(String::as_str).filter(|s| !s.is_empty());
    let mode = args.get(2).map(String::as_str).unwrap_or("");

    let mut extra = BTreeMap::new();
    extra.insert("robot-docs ceiling".to_owned(), Milestone::M1);
    extra.insert("plan show".to_owned(), Milestone::M2);
    extra.insert("schedule explain".to_owned(), Milestone::M2);
    extra.insert("decision inspect".to_owned(), Milestone::M2);

    let engine = match ExplainEngine::new(
        Milestone::M1,
        COMMITTED_IDS_TOML,
        standard_explain_targets(),
        extra,
    ) {
        Ok(e) => e,
        Err(out) => {
            println!("{}", String::from_utf8_lossy(&out.stdout));
            return ExitCode::from(out.exit);
        }
    };

    let mut handlers: BTreeMap<String, Box<dyn TargetHandler>> = BTreeMap::new();
    for name in [
        "claim why",
        "forest regime explain",
        "schedule explain",
        "decision inspect",
        "plan show",
        "effect show",
        "job status",
        "gym receipt show",
        "gym campaign status",
    ] {
        handlers.insert(name.to_owned(), Box::new(ProbeHandler(name)));
    }

    let mut idx = MemObjectIndex::default();
    if mode == "kind_mismatch" {
        idx.insert(ResolvedObject {
            digest: Digest32([0x55; 32]),
            kind_name: "ForecastId".to_owned(),
            cert_subkind: None,
        });
    } else if mode == "cert_non_plan" {
        idx.insert(ResolvedObject {
            digest: Digest32([0x66; 32]),
            kind_name: "CertRef".to_owned(),
            cert_subkind: Some("CalibrationCertificate".to_owned()),
        });
    } else if mode == "cert_plan" {
        idx.insert(ResolvedObject {
            digest: Digest32([0x44; 32]),
            kind_name: "CertRef".to_owned(),
            cert_subkind: Some("PlanCertificate".to_owned()),
        });
    }

    let out = engine.explain(input, world, &idx, &handlers);
    println!("{}", String::from_utf8_lossy(&out.stdout));
    ExitCode::from(out.exit)
}

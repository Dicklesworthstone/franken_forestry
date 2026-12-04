//! Pure stdin/stdout probe for `e2e/robust.sh` (BD-654, ADR-CLAIM-10, FMT-ROBUST-1).
//!
//! Zero filesystem, env, or capability-gated calls. Reads one canonical JSON
//! fixture from stdin and emits one canonical JSON response to stdout with
//! `case`, `verdict`, `exact_cancellation`, `lower`, `upper`, `cert_digest`,
//! `expression_digest`, `domain_digest`, `proof_digest`, `input_sha256`, `ok`.

use std::collections::BTreeMap;
use std::io::{self, Read};

use fforest_claim::claim::interval::{IntervalMetadata, IntervalScope};
use fforest_claim::claim::support::{SpatialSupport, Support, TemporalSupport};
use fforest_claim::robust::{
    AffineTerm, AffineTotal, ContrastRequest, ExactBoxInterval, FiniteMember, JointBoxDomain,
    Preferred, RobustnessOutcome, bound_contrast, bound_contrast_finite, normalize_contrast,
};
use fforest_core::canonical::{self, Value, obj};
use fforest_core::ids::{ClaimId, ClaimRef, Digest32, LandbaseId, StandId, TenantId, WorldKind};
use fforest_core::sha256::sha256;
use fforest_core::time::{ForestTime, TimeInterval};
use fforest_core::units::{BasisSet, ExactQty, MeasUnit, Ratio};

fn d(b: u8) -> Digest32 {
    Digest32([b; 32])
}

fn qty(m: i128) -> ExactQty {
    ExactQty::new(m, 0, MeasUnit(21))
}

fn r(n: i64, den: i64) -> Ratio {
    Ratio::new(n, den).unwrap()
}

fn make_term(dep_byte: u8, coef: Ratio) -> AffineTerm {
    let t0 = ForestTime::from_micros(1_700_000_000_000_000);
    let t1 = ForestTime::from_micros(1_700_086_400_000_000);
    AffineTerm {
        dep: d(dep_byte),
        claim_id: ClaimId(d(dep_byte)),
        realization: d(0x50),
        coef,
        unit: MeasUnit(21),
        bases: BasisSet::new(),
        world: WorldKind::Real {
            tenant: TenantId::new("tenant-a").unwrap(),
        },
        support: Support {
            space: SpatialSupport::Stand(StandId::new("ST-1").unwrap()),
            time: TemporalSupport::Instant(t0),
            landbase: Some(LandbaseId(d(0x21))),
            cluster: None,
        },
        timing: TimeInterval::new(t0, t1).unwrap(),
        expression_id: d(0x01),
    }
}

fn req() -> ContrastRequest {
    let t0 = ForestTime::from_micros(1_700_000_000_000_000);
    let t1 = ForestTime::from_micros(1_700_086_400_000_000);
    ContrastRequest {
        decision: d(0xa0),
        a: ClaimRef {
            id: ClaimId(d(0xa1)),
            assessment: Some(d(0xa2)),
        },
        b: ClaimRef {
            id: ClaimId(d(0xb1)),
            assessment: Some(d(0xb2)),
        },
        threshold: Ratio::ZERO,
        interval_metadata: IntervalMetadata {
            target: d(0xc1),
            population: d(0xc2),
            horizon: TimeInterval::new(t0, t1).unwrap(),
            conditioning: d(0xc3),
            method: d(0xc4),
            scope: IntervalScope::Marginal,
        },
    }
}

fn run_fixture(bytes: &[u8]) -> Value {
    let in_sha = sha256(bytes).to_hex();
    let trimmed = std::str::from_utf8(bytes).expect("utf8").trim();
    let val = canonical::decode(trimmed.as_bytes()).expect("canonical JSON fixture");
    let case = val
        .get("case")
        .and_then(Value::as_str)
        .expect("fixture must carry `case`");

    let (norm, outcome) = match case {
        "cancel_12u_10u" => {
            let u = make_term(0x11, Ratio::ONE);
            let a = AffineTotal::new(qty(12), vec![u.clone()]);
            let b = AffineTotal::new(qty(10), vec![u]);
            let norm = normalize_contrast(&a, &b).unwrap();
            let out =
                bound_contrast(&req(), &norm.expression, &JointBoxDomain::default(), true, true)
                    .unwrap();
            (norm, out)
        }
        "independent_uv" => {
            let u = make_term(0x11, Ratio::ONE);
            let v = make_term(0x22, Ratio::ONE);
            let a = AffineTotal::new(qty(12), vec![u]);
            let b = AffineTotal::new(qty(10), vec![v]);
            let norm = normalize_contrast(&a, &b).unwrap();
            let mut bounds = BTreeMap::new();
            bounds.insert(d(0x11), ExactBoxInterval::new(qty(0), qty(4)).unwrap());
            bounds.insert(d(0x22), ExactBoxInterval::new(qty(0), qty(4)).unwrap());
            let dom = JointBoxDomain::new(bounds).unwrap();
            let out = bound_contrast(&req(), &norm.expression, &dom, true, true).unwrap();
            (norm, out)
        }
        "joint_3_2u_2v" => {
            let u = make_term(0x11, r(2, 1));
            let v = make_term(0x22, r(2, 1));
            let a = AffineTotal::new(qty(3), vec![]);
            let b = AffineTotal::new(qty(0), vec![u, v]);
            let norm = normalize_contrast(&a, &b).unwrap();
            let mut bounds = BTreeMap::new();
            bounds.insert(d(0x11), ExactBoxInterval::new(qty(0), qty(1)).unwrap());
            bounds.insert(d(0x22), ExactBoxInterval::new(qty(0), qty(1)).unwrap());
            let dom = JointBoxDomain::new(bounds).unwrap();
            let out = bound_contrast(&req(), &norm.expression, &dom, true, true).unwrap();
            (norm, out)
        }
        "finite_domain" => {
            let u = make_term(0x11, Ratio::ONE);
            let a = AffineTotal::new(qty(5), vec![]);
            let b = AffineTotal::new(qty(0), vec![u]);
            let norm = normalize_contrast(&a, &b).unwrap();
            let members: Vec<FiniteMember> = [1_i128, 2, 3]
                .into_iter()
                .map(|x| {
                    let mut values = BTreeMap::new();
                    values.insert(d(0x11), qty(x));
                    FiniteMember {
                        values,
                        a_feasible: true,
                        b_feasible: true,
                    }
                })
                .collect();
            let out = bound_contrast_finite(&req(), &norm.expression, &members).unwrap();
            (norm, out)
        }
        "infeasible" => {
            let u = make_term(0x11, Ratio::ONE);
            let a = AffineTotal::new(qty(100), vec![]);
            let b = AffineTotal::new(qty(0), vec![u]);
            let norm = normalize_contrast(&a, &b).unwrap();
            let mut m0 = BTreeMap::new();
            m0.insert(d(0x11), qty(0));
            let mut m1 = BTreeMap::new();
            m1.insert(d(0x11), qty(1));
            let members = vec![
                FiniteMember {
                    values: m0,
                    a_feasible: true,
                    b_feasible: true,
                },
                FiniteMember {
                    values: m1,
                    a_feasible: false,
                    b_feasible: true,
                },
            ];
            let out = bound_contrast_finite(&req(), &norm.expression, &members).unwrap();
            (norm, out)
        }
        other => panic!("unknown robust_probe case `{other}`"),
    };

    let expr_digest = norm.expression.digest().unwrap().to_hex();
    match outcome {
        RobustnessOutcome::Certified {
            preferred,
            exact_cancellation,
            certificate,
            joint_domain,
            checked_proof,
            ..
        } => {
            let pref = match preferred {
                Preferred::A => "A",
                Preferred::B => "B",
            };
            obj([
                ("case", Value::str(case)),
                ("cert_digest", Value::str(certificate.digest().unwrap().to_hex())),
                ("domain_digest", Value::str(joint_domain.digest().unwrap().to_hex())),
                ("exact_cancellation", Value::Bool(exact_cancellation)),
                ("expression_digest", Value::str(expr_digest)),
                ("input_sha256", Value::str(in_sha)),
                ("lower", Value::str(checked_proof.lower.to_string())),
                ("ok", Value::Bool(true)),
                ("preferred", Value::str(pref)),
                ("proof_digest", Value::str(checked_proof.digest().unwrap().to_hex())),
                ("upper", Value::str(checked_proof.upper.to_string())),
                ("verdict", Value::str("Certified")),
            ])
        }
        RobustnessOutcome::Indeterminate {
            enclosure,
            bounding_cases,
            checked_proof,
            ..
        } => {
            let (lo_v, hi_v) = match enclosure {
                Some((l, h)) => (Value::str(l.to_string()), Value::str(h.to_string())),
                None => (Value::Null, Value::Null),
            };
            let proof_v = match checked_proof {
                Some(p) => Value::str(p.digest().unwrap().to_hex()),
                None => Value::Null,
            };
            obj([
                ("bounding_cases_count", Value::Int(bounding_cases.len() as i128)),
                ("case", Value::str(case)),
                ("cert_digest", Value::Null),
                ("expression_digest", Value::str(expr_digest)),
                ("input_sha256", Value::str(in_sha)),
                ("lower", lo_v),
                ("ok", Value::Bool(true)),
                ("proof_digest", proof_v),
                ("upper", hi_v),
                ("verdict", Value::str("Indeterminate")),
            ])
        }
    }
}

fn main() {
    let mut buf = Vec::new();
    io::stdin().read_to_end(&mut buf).expect("read stdin");
    let resp = run_fixture(&buf);
    let bytes = canonical::encode(&resp).expect("canonical JSON");
    println!("{}", String::from_utf8(bytes).unwrap());
}

#[cfg(test)]
mod robust_e2e_harness {
    use super::*;

    const FIX_CANCEL: &[u8] = include_bytes!("../../../tests/fixtures/robust/cancel_12u_10u.json");
    const FIX_INDEP: &[u8] = include_bytes!("../../../tests/fixtures/robust/independent_uv.json");
    const FIX_JOINT: &[u8] = include_bytes!("../../../tests/fixtures/robust/joint_3_2u_2v.json");
    const FIX_FINITE: &[u8] = include_bytes!("../../../tests/fixtures/robust/finite_domain.json");
    const FIX_INFEAS: &[u8] = include_bytes!("../../../tests/fixtures/robust/infeasible.json");

    #[test]
    fn robust_probe_all_fixtures() {
        let v1 = run_fixture(FIX_CANCEL);
        assert_eq!(v1.get("verdict").and_then(Value::as_str), Some("Certified"));
        assert_eq!(v1.get("exact_cancellation").and_then(Value::as_bool), Some(true));
        assert_eq!(v1.get("lower").and_then(Value::as_str), Some("2/1"));
        assert_eq!(v1.get("upper").and_then(Value::as_str), Some("2/1"));
        assert_eq!(
            v1.get("cert_digest").and_then(Value::as_str),
            Some("2dc758577f3b2be57a72175627f0ea3db6d906299c0b7dd2cbc9a6993f31a262")
        );

        let v2 = run_fixture(FIX_INDEP);
        assert_eq!(v2.get("verdict").and_then(Value::as_str), Some("Indeterminate"));
        assert_eq!(v2.get("lower").and_then(Value::as_str), Some("-2/1"));
        assert_eq!(v2.get("upper").and_then(Value::as_str), Some("6/1"));

        let v3 = run_fixture(FIX_JOINT);
        assert_eq!(v3.get("verdict").and_then(Value::as_str), Some("Indeterminate"));
        assert_eq!(v3.get("lower").and_then(Value::as_str), Some("-1/1"));
        assert_eq!(v3.get("upper").and_then(Value::as_str), Some("3/1"));
        assert_eq!(
            v3.get("proof_digest").and_then(Value::as_str),
            Some("3007cfa5be1a5f4c49f35b9afa952d83716f7a3d732bbbd7b77b9a7658d8a973")
        );

        let v4 = run_fixture(FIX_FINITE);
        assert_eq!(v4.get("verdict").and_then(Value::as_str), Some("Certified"));
        assert_eq!(v4.get("lower").and_then(Value::as_str), Some("2/1"));
        assert_eq!(v4.get("upper").and_then(Value::as_str), Some("4/1"));

        let v5 = run_fixture(FIX_INFEAS);
        assert_eq!(v5.get("verdict").and_then(Value::as_str), Some("Indeterminate"));
        assert_eq!(v5.get("cert_digest"), Some(&Value::Null));
    }
}

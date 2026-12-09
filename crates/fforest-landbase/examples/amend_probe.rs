//! Pure-stdin `INV-CX-1`-clean `BD-140` E2E probe.
//!
//! Protocol: single line on stdin naming one of the 15 `BD-140` steps (`golden_apply`,
//! `order_matters`, `new_id`, `base_unchanged`, `claims_superseded`, `stale_base`, `diff`,
//! `trailer_tamper`, `split_at_1pct`, `split_over_1pct`, `faceids_stable`,
//! `reclassify_no_evidence`, `reclassify_to_inferred`, `merge_formation_row`, `real_quarantine`).
//! Zero `std::fs` / `std::env` / `std::net` calls (`xtask check-caps` 516 clean).

#[path = "../tests/common/amend_base.rs"]
mod amend_base;

use std::collections::BTreeSet;
use std::io::{self, Read};
use std::process::ExitCode;

use amend_base::{
    build_amend_base, cell, ev_lcms, ev_owner_1, face_f7, golden_ops, refine_f7_inputs,
    split_s4_inputs,
};
use fforest_claim::claim::support::{AmendmentProof, SpatialSupport};
use fforest_core::authz::Label;
use fforest_core::canonical::{self, Value, obj};
use fforest_core::ids::{
    BaselineId, ClassCommitment, Digest32, FamilyDigest, HostId, LandbaseId, Principal, StandId,
    TenantId, TruthCommitment, WorldId, WorldKind,
};
use fforest_core::units::{Known, UnknownWhy};
use fforest_landbase::{
    AmendOp, AmendState, AmendmentBody, FaceId, Formation, OpeningKind, SplitChoice,
    SupersessionEntry, UnitChangeKind, UnitRef, apply, choose_split, diff, format_lbamend_toml,
    head_with_states, load, parse_lbamend_toml, validate_units,
};

fn sid(s: &str) -> StandId {
    StandId::new(s).expect("valid stand id")
}

fn sim_world() -> WorldKind {
    let d = Digest32([0x11; 32]);
    WorldKind::Sim {
        world: WorldId(d),
        truth: TruthCommitment::new(
            FamilyDigest(d),
            d,
            vec![ClassCommitment::new("wedge", d)],
            HostId::new("sealer-1").unwrap(),
        )
        .unwrap(),
    }
}

fn real_world() -> WorldKind {
    WorldKind::Real {
        tenant: TenantId::new("tenant-syn").unwrap(),
    }
}

fn origin() -> Principal {
    Principal::Baseline {
        id: BaselineId::new("amend-probe").unwrap(),
    }
}

fn emit(v: Value, code: u8) -> ExitCode {
    let bytes = canonical::encode(&v).expect("canonical probe JSON");
    println!("{}", String::from_utf8(bytes).expect("UTF-8"));
    ExitCode::from(code)
}

fn main() -> ExitCode {
    let mut raw = String::new();
    if io::stdin().read_to_string(&mut raw).is_err() {
        return emit(obj([("error", Value::str("stdin_read")), ("exit", Value::Int(8))]), 8);
    }
    let step = raw.lines().next().unwrap_or("").trim();
    let (base_sealed, base) = build_amend_base();
    let w = sim_world();

    match step {
        "golden_apply" => {
            let ops = golden_ops();
            let r1 = apply(&base, &ops, &[], None, &w).expect("apply 1");
            let body = AmendmentBody {
                base: *base.id(),
                ops,
            };
            let toml = format_lbamend_toml(&body);
            let parsed = parse_lbamend_toml(&toml).expect("parse toml");
            let r2 = apply(&base, &parsed.ops, &[], None, &w).expect("apply 2");
            let matches = r1.sealed.id == r2.sealed.id
                && r1.sealed.bytes == r2.sealed.bytes
                && parsed.ops_digest() == r1.amendment.ops_digest();
            emit(
                obj([
                    ("ops_digest", Value::str(r1.amendment.ops_digest().to_hex())),
                    ("result", Value::str(r1.sealed.id.0.to_hex())),
                    (
                        "verdict",
                        Value::str(if matches { "matches_golden" } else { "mismatch" }),
                    ),
                ]),
                if matches { 0 } else { 8 },
            )
        }
        "order_matters" => {
            let ops = golden_ops();
            let r1 = apply(&base, &ops, &[], None, &w).expect("apply orig");
            let mut swapped = ops;
            swapped.swap(1, 2);
            let r2 = apply(&base, &swapped, &[], None, &w).expect("apply swap");
            emit(
                obj([
                    ("differs", Value::Bool(r1.sealed.id != r2.sealed.id)),
                    ("orig", Value::str(r1.sealed.id.0.to_hex())),
                    ("swapped", Value::str(r2.sealed.id.0.to_hex())),
                ]),
                0,
            )
        }
        "new_id" => {
            let r = apply(
                &base,
                &[AmendOp::MergeStands(vec![sid("S1"), sid("S2")])],
                &[],
                None,
                &w,
            )
            .expect("merge");
            emit(
                obj([
                    ("base", Value::str(base.id().0.to_hex())),
                    ("new_id", Value::Bool(r.sealed.id != *base.id())),
                    ("result", Value::str(r.sealed.id.0.to_hex())),
                ]),
                0,
            )
        }
        "base_unchanged" => {
            let snapshot = base_sealed.bytes.clone();
            let _ = apply(
                &base,
                &[AmendOp::MergeStands(vec![sid("S1"), sid("S2")])],
                &[],
                None,
                &w,
            )
            .expect("merge");
            let reloaded = load(&base_sealed.bytes, base.id()).expect("reload");
            let ok = base_sealed.bytes == snapshot && reloaded.id() == base.id();
            emit(obj([("identical", Value::Bool(ok))]), 0)
        }
        "claims_superseded" => {
            let Known::Is(c_before) = base.area_gis_claim(
                UnitRef::Stand(sid("S1")),
                w.clone(),
                origin(),
                Label::public(),
            ) else {
                return emit(obj([("ok", Value::Bool(false))]), 8);
            };
            let b_before = fforest_claim::claim::codec::encode_v2(&c_before).unwrap();
            let r = apply(
                &base,
                &[AmendOp::MergeStands(vec![sid("S1"), sid("S2")])],
                &[],
                None,
                &w,
            )
            .expect("merge");
            let res_lb = load(&r.sealed.bytes, &r.sealed.id).expect("load");
            let Known::Is(c_after) = base.area_gis_claim(
                UnitRef::Stand(sid("S1")),
                w,
                origin(),
                Label::public(),
            ) else {
                return emit(obj([("ok", Value::Bool(false))]), 8);
            };
            let ok = fforest_claim::claim::codec::encode_v2(&c_after).unwrap() == b_before
                && AmendmentProof::unchanged(
                    &res_lb,
                    *base.id(),
                    *res_lb.id(),
                    &SpatialSupport::Stand(sid("S3")),
                ) == Known::Is(true)
                && AmendmentProof::unchanged(
                    &res_lb,
                    *base.id(),
                    *res_lb.id(),
                    &SpatialSupport::Stand(sid("S1")),
                ) == Known::Is(false)
                && AmendmentProof::unchanged(
                    &res_lb,
                    *base.id(),
                    LandbaseId(Digest32([0x99; 32])),
                    &SpatialSupport::Stand(sid("S3")),
                ) == Known::Unknown(UnknownWhy::NoEvidence);
            emit(obj([("ok", Value::Bool(ok))]), 0)
        }
        "stale_base" => {
            let step1 = apply(
                &base,
                &[AmendOp::MergeStands(vec![sid("S1"), sid("S2")])],
                &[],
                None,
                &w,
            )
            .expect("step1");
            let err = apply(
                &base,
                &[AmendOp::MergeStands(vec![sid("S3"), sid("S4")])],
                &[step1.amendment],
                None,
                &w,
            )
            .unwrap_err();
            let hint_ok = err.fix_hint().contains(&step1.sealed.id.0.to_hex());
            let code_s = err.code().to_string();
            let exit = err.exit().0;
            emit(
                obj([
                    ("code", Value::str(code_s)),
                    ("exit", Value::Int(i128::from(exit))),
                    ("hint_names_head", Value::Bool(hint_ok)),
                ]),
                exit,
            )
        }
        "diff" => {
            let ops = vec![
                AmendOp::MergeStands(vec![sid("S1"), sid("S2")]),
                AmendOp::ReclassifyOpening {
                    unit: UnitRef::Stand(sid("S3")),
                    kind: OpeningKind::VerifiedClearcut,
                    evidence: ev_owner_1(),
                },
            ];
            let r = apply(&base, &ops, &[], None, &w).expect("apply");
            let lb = load(&r.sealed.bytes, &r.sealed.id).expect("load");
            let d = diff(&base, &lb, std::slice::from_ref(&r.amendment));
            let changed: BTreeSet<String> = d
                .units
                .iter()
                .filter(|u| u.kind == UnitChangeKind::Changed)
                .map(|u| format!("{:?}", u.unit))
                .collect();
            let ok = d.path == vec![r.amendment.ops_digest()]
                && changed.len() == 3
                && d.harvest_units.iter().any(|h| {
                    h.stands == vec![sid("S1"), sid("S2")] && h.kind == UnitChangeKind::Added
                })
                && !d.rows.is_empty();
            emit(obj([("diff", d.to_p8_value()), ("ok", Value::Bool(ok))]), 0)
        }
        "trailer_tamper" => {
            let r = apply(
                &base,
                &[AmendOp::MergeStands(vec![sid("S1"), sid("S2")])],
                &[],
                None,
                &w,
            )
            .expect("merge");
            let mut bad = r.sealed.bytes.clone();
            let needle = b"\"result\":\"";
            let pos = bad.windows(needle.len()).position(|w| w == needle).unwrap() + needle.len();
            bad[pos] = if bad[pos] == b'0' { b'1' } else { b'0' };
            let err = load(&bad, &r.sealed.id).unwrap_err();
            let exit = err.exit().0;
            emit(
                obj([
                    ("code", Value::str(err.code().to_string())),
                    ("exit", Value::Int(i128::from(exit))),
                ]),
                exit,
            )
        }
        "split_at_1pct" => {
            let choice = choose_split(1_000_000, 1_010_000).expect("1% envelope");
            let tag = match choice {
                SplitChoice::Envelope { area_slack_cm2: 10_000 } => "Envelope",
                _ => "Unexpected",
            };
            emit(obj([("choice", Value::str(tag))]), 0)
        }
        "split_over_1pct" => {
            let choice = choose_split(1_000_000, 1_010_001).expect(">1% refine");
            let tag = match choice {
                SplitChoice::RefineFace => "RefineFace",
                _ => "Unexpected",
            };
            emit(obj([("choice", Value::str(tag))]), 0)
        }
        "faceids_stable" => {
            let (op, _, rec) = refine_f7_inputs(&base);
            let f7 = face_f7();
            let c1 = FaceId::new(cell(1, 1), 1).unwrap();
            let c2 = FaceId::new(cell(1, 1), 2).unwrap();
            let r = apply(&base, &[op], &[], Some(&rec), &w).expect("refine");
            let lb = load(&r.sealed.bytes, &r.sealed.id).expect("load");
            let after: BTreeSet<FaceId> = lb
                .tables()
                .atoms
                .iter()
                .flat_map(|g| g.atoms.iter().map(|a| FaceId::new(a.cell, a.idx).unwrap()))
                .collect();
            let ok = !after.contains(&f7)
                && after.contains(&c1)
                && after.contains(&c2)
                && after.contains(&FaceId::new(cell(0, 0), 0).unwrap())
                && after.contains(&FaceId::new(cell(0, 1), 0).unwrap())
                && after.contains(&FaceId::new(cell(1, 0), 0).unwrap());
            emit(obj([("ok", Value::Bool(ok))]), 0)
        }
        "reclassify_no_evidence" => {
            let err = apply(
                &base,
                &[AmendOp::ReclassifyOpening {
                    unit: UnitRef::Stand(sid("S3")),
                    kind: OpeningKind::VerifiedClearcut,
                    evidence: ev_lcms(),
                }],
                &[],
                None,
                &w,
            )
            .unwrap_err();
            let exit = err.exit().0;
            emit(
                obj([
                    ("code", Value::str(err.code().to_string())),
                    ("exit", Value::Int(i128::from(exit))),
                ]),
                exit,
            )
        }
        "reclassify_to_inferred" => {
            let r = apply(
                &base,
                &[AmendOp::ReclassifyOpening {
                    unit: UnitRef::Stand(sid("S3")),
                    kind: OpeningKind::VerifiedClearcut,
                    evidence: ev_owner_1(),
                }],
                &[],
                None,
                &w,
            )
            .expect("promote");
            let lb = load(&r.sealed.bytes, &r.sealed.id).expect("load");
            let err = apply(
                &lb,
                &[AmendOp::ReclassifyOpening {
                    unit: UnitRef::Stand(sid("S3")),
                    kind: OpeningKind::LcmsFastLossInferred,
                    evidence: ev_owner_1(),
                }],
                &[],
                None,
                &w,
            )
            .unwrap_err();
            let exit = err.exit().0;
            emit(
                obj([
                    ("code", Value::str(err.code().to_string())),
                    ("exit", Value::Int(i128::from(exit))),
                ]),
                exit,
            )
        }
        "merge_formation_row" => {
            let ops = vec![AmendOp::MergeStands(vec![sid("S1"), sid("S2")])];
            let r = apply(&base, &ops, &[], None, &w).expect("merge");
            let lb = load(&r.sealed.bytes, &r.sealed.id).expect("load");
            let merged: Vec<_> = lb
                .tables()
                .unit_formation
                .iter()
                .filter(|uf| {
                    uf.source
                        == Formation::MergeStands {
                            amendment: r.amendment.ops_digest(),
                        }
                })
                .collect();
            let ok = merged.len() == 1
                && validate_units(
                    &lb.tables().harvest_units,
                    &lb.tables().unit_formation,
                    &[sid("S1"), sid("S2"), sid("S3"), sid("S4")],
                )
                .is_ok();
            emit(obj([("ok", Value::Bool(ok))]), 0)
        }
        "real_quarantine" => {
            let (op, rec, _) = split_s4_inputs(&base);
            let r = apply(&base, &[op], &[], Some(&rec), &real_world()).expect("split real");
            let idx = vec![SupersessionEntry {
                amendment: r.amendment,
                state: r.state,
            }];
            let head_ok = head_with_states(&idx, base.id()) == *base.id();
            let s = match (r.state, head_ok) {
                (AmendState::Quarantined, true) => "Quarantined",
                _ => "Unexpected",
            };
            emit(obj([("state", Value::str(s))]), 0)
        }
        other => emit(
            obj([
                ("error", Value::str(format!("unknown step `{other}`"))),
                ("exit", Value::Int(8)),
            ]),
            8,
        ),
    }
}

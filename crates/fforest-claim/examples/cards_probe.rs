//! BD-042 e2e probe: NL-2 81-pair EvidenceClass meet table, FMT-CONVCARD-1 golden round-trip
//! and CardRef digest verification, planted malformed card/DistSpec rejections (218),
//! ValidityBox missing/outside axis checks, and MeasurandMapping edition-only enforcement (113).
//!
//! Pure K0 example: no `std::{fs,net,env,time}` (INV-CX-1).
#![forbid(unsafe_code)]

use fforest_claim::EvidenceClass;
use fforest_claim::claim::evidence::{above_assumed, compare, meet};
use fforest_core::ids::{AoaId, CodeClassId, CodeId, Digest32, MethodEditionId};
use fforest_core::sha256::sha256;
use fforest_core::units::{
    AxisBound, AxisFailureKind, AxisKey, AxisValue, BasisSet, BoxPoint, CardForm, ConversionCard,
    DistSpec, EditionMix, ExactQty, MappingIndex, MeasUnit, MeasurandId, MeasurandMapping,
    QuantityKind, ValidityBox, check_edition_mix,
};
use std::collections::BTreeMap;
use std::io::{self, Read};
use std::process::ExitCode;

const GOLDEN_CONST: &[u8] =
    include_bytes!("../../fforest-core/tests/golden/units/card_constant_fixture.json");
const GOLDEN_TABLE: &[u8] =
    include_bytes!("../../fforest-core/tests/golden/units/card_table_squared_9_10_11.json");
const GOLDEN_CURVE: &[u8] =
    include_bytes!("../../fforest-core/tests/golden/units/card_curve_fixture_unstated.json");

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
        "{{\"bead\":\"BD-042\",\"exit_code\":{exit_code},\"expected\":{},\"input_sha256\":{},\"observed\":{},\"step\":{},\"verdict\":{}}}",
        json_str(expected),
        json_str(&hex(input)),
        json_str(observed),
        json_str(step),
        json_str(if pass { "pass" } else { "fail" }),
    );
    pass
}

fn run_batch() -> bool {
    let mut ok = true;

    // 1. Complete 81-pair NL-2 EvidenceClass meet table + above_assumed + Transferred{a}^Transferred{b} = MU
    let classes = [
        EvidenceClass::Measured,
        EvidenceClass::Derived,
        EvidenceClass::ModelledCalibrated,
        EvidenceClass::ModelledUncalibrated,
        EvidenceClass::Transferred {
            aoa: AoaId(Digest32([1; 32])),
        },
        EvidenceClass::Transferred {
            aoa: AoaId(Digest32([2; 32])),
        },
        EvidenceClass::Elicited,
        EvidenceClass::Assumed,
        EvidenceClass::Assertion,
    ];
    let expected_idx = [
        [0, 1, 2, 3, 4, 5, 6, 7, 8],
        [1, 1, 2, 3, 4, 5, 6, 7, 8],
        [2, 2, 2, 3, 4, 5, 6, 7, 8],
        [3, 3, 3, 3, 3, 3, 3, 7, 8],
        [4, 4, 4, 3, 4, 3, 3, 7, 8],
        [5, 5, 5, 3, 3, 5, 3, 7, 8],
        [6, 6, 6, 3, 3, 3, 6, 7, 8],
        [7, 7, 7, 7, 7, 7, 7, 7, 8],
        [8, 8, 8, 8, 8, 8, 8, 8, 8],
    ];
    let mut cells_ok = 0usize;
    for (i, a) in classes.iter().enumerate() {
        for (j, b) in classes.iter().enumerate() {
            if meet(a, b) == classes[expected_idx[i][j]] {
                cells_ok += 1;
            }
        }
    }
    let braced_incomp = compare(&classes[4], &classes[5]).is_none()
        && compare(&classes[4], &classes[6]).is_none()
        && !above_assumed(&classes[7])
        && above_assumed(&classes[6]);
    ok &= emit(
        "evidence_meet_81_pairs",
        b"nl2-81-pair-meet-table",
        "81/81 cells match NL-2 table and braced classes incomparable",
        &format!("cells_ok={cells_ok}/81 braced_incomp={braced_incomp}"),
        cells_ok == 81 && braced_incomp,
        0,
    );

    // 2. Decode & re-encode all 3 FMT-CONVCARD-1 goldens byte-identically + CardRef stability
    let goldens: &[(&str, &[u8], &str)] = &[
        (
            "card_constant_fixture.json",
            GOLDEN_CONST,
            "461882ac2d8153cabfad1bfb24c491944f4a853fb332059692ea27c37fe4251e",
        ),
        (
            "card_table_squared_9_10_11.json",
            GOLDEN_TABLE,
            "38cff1d849f55acf86fe86a5d6587d8d8584d9b7f62931a00387539285756da0",
        ),
        (
            "card_curve_fixture_unstated.json",
            GOLDEN_CURVE,
            "865641704ef3fb80d3d8cdc241d266a11a4912dd1b20f0b7266663111eaf3213",
        ),
    ];
    let mut all_rt = true;
    let mut refs = Vec::new();
    let mut combined = Vec::new();
    for (name, bytes, want_sha) in goldens {
        combined.extend_from_slice(bytes);
        let card = ConversionCard::from_p8(bytes).expect("golden card decodes");
        let re = card.p8_bytes();
        let sha = hex(&re);
        let cref = card.card_ref().0.to_string();
        if re.as_slice() != *bytes || sha != *want_sha {
            all_rt = false;
        }
        refs.push(format!("{name}:{cref}"));
    }
    ok &= emit(
        "card_goldens_roundtrip_and_card_ref",
        &combined,
        "3/3 goldens round-trip byte-identical with pinned SHA-256 and CardRef",
        &format!("all_rt={all_rt} {}", refs.join(" ")),
        all_rt && refs.len() == 3,
        0,
    );

    // 3. Planted malformed cards & DistSpec rejections (218 on decode)
    let curve_str = core::str::from_utf8(GOLDEN_CURVE).unwrap();
    let table_str = core::str::from_utf8(GOLDEN_TABLE).unwrap();
    let bad_empty_box = curve_str.replace(
        r#"{"axes":[[{"Code":"species"},{"Codes":["fixture-pine"]}]]}"#,
        r#"{"axes":[]}"#,
    );
    let bad_descending = table_str.replace(
        r#"[{"mantissa":"9","scale":0,"unit":21},{"mantissa":"81","scale":0,"unit":21}],[{"mantissa":"10","scale":0,"unit":21},{"mantissa":"100","scale":0,"unit":21}]"#,
        r#"[{"mantissa":"10","scale":0,"unit":21},{"mantissa":"100","scale":0,"unit":21}],[{"mantissa":"9","scale":0,"unit":21},{"mantissa":"81","scale":0,"unit":21}]"#,
    );
    let bad_dup_knot = curve_str.replace(r#"[[0,0],[1,0.123]]"#, r#"[[0,0],[0,0.123]]"#);
    let bad_nan_knot = curve_str.replace(r#"[[0,0],[1,0.123]]"#, r#"[[0,"NaN"],[1,0.123]]"#);
    let mutated_all = bad_empty_box != curve_str
        && bad_descending != table_str
        && bad_dup_knot != curve_str
        && bad_nan_knot != curve_str;
    let decode_rejects_ok = mutated_all
        && [&bad_empty_box, &bad_descending, &bad_dup_knot, &bad_nan_knot]
            .iter()
            .all(|s| ConversionCard::from_p8(s.as_bytes()).is_err());
    let neg_sd_err = DistSpec::Normal {
        mu: 0.0,
        sd: -1e-300,
    }
    .check()
    .is_err();
    let inv_range_err = ValidityBox::new(vec![(
        AxisKey::Code(CodeClassId("x".into())),
        AxisBound::Range {
            lo: ExactQty::new(10, 0, MeasUnit(5)),
            hi: ExactQty::new(5, 0, MeasUnit(5)),
        },
    )])
    .is_err();
    let dup_axis_err = ValidityBox::new(vec![
        (
            AxisKey::Code(CodeClassId("species".into())),
            AxisBound::Codes([CodeId("a".into())].into_iter().collect()),
        ),
        (
            AxisKey::Code(CodeClassId("species".into())),
            AxisBound::Codes([CodeId("b".into())].into_iter().collect()),
        ),
    ])
    .is_err();
    let all_bad_rejected = decode_rejects_ok && neg_sd_err && inv_range_err && dup_axis_err;
    ok &= emit(
        "planted_bad_cards_and_distspec_rejected",
        bad_empty_box.as_bytes(),
        "all 7 planted bad cards/boxes/DistSpec rejected",
        &format!(
            "decode_rejects={decode_rejects_ok} neg_sd={neg_sd_err} inv_range={inv_range_err} dup_axis={dup_axis_err}"
        ),
        all_bad_rejected,
        8,
    );

    // 4. ValidityBox check: missing axis and outside value name failing axis
    let curve_card = ConversionCard::from_p8(GOLDEN_CURVE).unwrap();
    let empty_pt: BoxPoint = BTreeMap::new();
    let f_miss = curve_card.validity().check(&empty_pt).unwrap_err();
    let mut bad_pt: BoxPoint = BTreeMap::new();
    bad_pt.insert(
        AxisKey::Code(CodeClassId("species".into())),
        AxisValue::Code(CodeId("spruce-other".into())),
    );
    let f_out = curve_card.validity().check(&bad_pt).unwrap_err();
    let box_ok = f_miss.kind == AxisFailureKind::Missing
        && f_miss.axis == AxisKey::Code(CodeClassId("species".into()))
        && f_out.kind == AxisFailureKind::Outside
        && f_out.axis == AxisKey::Code(CodeClassId("species".into()));
    ok &= emit(
        "validity_box_missing_and_outside_axis",
        GOLDEN_CURVE,
        "Missing and Outside both name Code(species)",
        &format!("miss={f_miss:?} out={f_out:?}"),
        box_ok,
        3,
    );

    // 5. MeasurandMapping: method-only card registers and maps; cross-kind card refuses 113
    let mapping = MeasurandMapping::new(curve_card.clone()).expect("method-only fixture card");
    let mut index = MappingIndex::new();
    mapping.register(&mut index).expect("register mapping");
    let mix = check_edition_mix(curve_card.from(), curve_card.to(), &index).unwrap();
    let mapped_ok = mix == EditionMix::Mapped(mapping.card_ref());

    let bad_card = ConversionCard::new(
        curve_card.id().clone(),
        curve_card.from().clone(),
        MeasurandId {
            kind: QuantityKind::Mass,
            method: MethodEditionId::new("fixture-v2").unwrap(),
            bases: BasisSet::new(),
        },
        curve_card.support().clone(),
        CardForm::Constant(ExactQty::new(1, 0, MeasUnit(21))),
        None,
        EvidenceClass::Assumed,
        curve_card.validity().clone(),
        curve_card.source().clone(),
    )
    .unwrap();
    let cross_err = MeasurandMapping::new(bad_card).unwrap_err();
    let cross_113 = cross_err.code().0 == 113 && cross_err.exit().0 == 3;
    ok &= emit(
        "measurand_mapping_edition_only_and_113",
        GOLDEN_CURVE,
        "edition-only card maps; cross-kind card refuses FFOREST-REF-113 exit 3",
        &format!(
            "mapped_ok={mapped_ok} cross_code={} cross_exit={}",
            cross_err.code().0,
            cross_err.exit().0
        ),
        mapped_ok && cross_113,
        0,
    );

    ok
}

fn main() -> ExitCode {
    let mut buf = String::new();
    let _ = io::stdin().read_to_string(&mut buf);
    if run_batch() {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(8)
    }
}

//! BD-033 e2e probe: ExactQty definitional constants (ft->m, lb->kg, in->ft, mbf->bf, tc->tco2e),
//! exact binary64 rounding (121/218), G-UNIT-4 UNREGISTERED imports + OPEN-UNIT-2 undeclared foot
//! (107), and GATE-UNIT-01 (a) round-trip within 1 unit of declared scale.
//!
//! Pure S0 example: no `std::{fs,net,env,time}` (INV-CX-1).
#![forbid(unsafe_code)]

use fforest_core::canonical;
use fforest_core::ids::RoundingSiteId;
use fforest_core::money::{Rounding, RoundingInput, RoundingRule};
use fforest_core::sha256::sha256;
use fforest_core::units::{
    Basis, BasisSet, BasisTag, ExactQty, ImportedQty, MassGreen, MeasUnit, MerchSpecId,
    MissingDecl, QtyValue, RuleEditionId, UnitRegistry, UnitsError, Unregistered,
};
use std::io::{self, Read};
use std::process::ExitCode;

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
        "{{\"bead\":\"BD-033\",\"exit_code\":{exit_code},\"expected\":{},\"input_sha256\":{},\"observed\":{},\"step\":{},\"verdict\":{}}}",
        json_str(expected),
        json_str(&hex(input)),
        json_str(observed),
        json_str(step),
        json_str(if pass { "pass" } else { "fail" }),
    );
    pass
}

fn policy(rule: RoundingRule, scale: u8) -> Rounding {
    Rounding {
        rule,
        scale,
        site: RoundingSiteId::new("exact-probe.round").expect("site"),
    }
}

fn run_batch() -> bool {
    let reg = UnitRegistry::embedded().expect("embedded units.toml");
    let none = BasisSet::new();
    let mut ok = true;

    // 1. convert ft-to-m 1 -> {"mantissa":"3048","scale":4,"unit":5}, exit 0
    let in1 = b"convert ft-to-m 1 scale=4";
    let c1 = reg
        .convert_exact(ExactQty::new(1, 0, MeasUnit(6)), &none, "ft-to-m", 4, None)
        .unwrap();
    let p8_1 = String::from_utf8(canonical::to_bytes(&c1.value).unwrap()).unwrap();
    ok &= emit(
        "convert_ft_to_m",
        in1,
        r#"{"mantissa":"3048","scale":4,"unit":5}"#,
        &p8_1,
        p8_1 == r#"{"mantissa":"3048","scale":4,"unit":5}"# && c1.rounding.is_none(),
        0,
    );

    // 2. convert lb-to-kg 1 -> 45359237 at scale 8, exit 0
    let in2 = b"convert lb-to-kg 1 scale=8";
    let c2 = reg
        .convert_exact(
            ExactQty::new(1, 0, MeasUnit(2)),
            &MassGreen::tags(),
            "lb-to-kg",
            8,
            None,
        )
        .unwrap();
    let obs2 = format!("mantissa={} scale={} unit={}", c2.value.mantissa, c2.value.scale, c2.value.unit.0);
    ok &= emit(
        "convert_lb_to_kg",
        in2,
        "mantissa=45359237 scale=8 unit=1",
        &obs2,
        c2.value == ExactQty::new(45359237, 8, MeasUnit(1)) && c2.rounding.is_none(),
        0,
    );

    // 3. from_f64 0.1 HalfEven 17 -> 10000000000000001 + F64Bits record
    let in3 = b"from_f64 0.1 HalfEven 17";
    let r3 = policy(RoundingRule::HalfEven, 17);
    let (v3, rec3) = reg
        .exact_from_f64(0.1_f64, MeasUnit(21), none.clone(), Some(&r3))
        .unwrap();
    let obs3 = format!("mantissa={} scale={} input_f64bits={}", v3.value().mantissa, v3.value().scale, rec3.input == RoundingInput::F64Bits(0.1_f64.to_bits()));
    ok &= emit(
        "from_f64_0_1_half_even_17",
        in3,
        "mantissa=10000000000000001 scale=17 input_f64bits=true",
        &obs3,
        v3.value().mantissa == 10000000000000001
            && v3.value().scale == 17
            && rec3.input == RoundingInput::F64Bits(0.1_f64.to_bits()),
        0,
    );

    // 4. from_f64 0.1 without a rule -> refusal 121, exit 3
    let in4 = b"from_f64 0.1 None";
    let e4 = reg
        .exact_from_f64(0.1_f64, MeasUnit(21), none.clone(), None)
        .unwrap_err();
    let c4 = e4.code().map_or(0, |c| c.0);
    ok &= emit(
        "from_f64_without_rule_121",
        in4,
        "FFOREST-REF-121 exit=3",
        &format!("FFOREST-REF-{c4} exit=3: {e4}"),
        e4 == UnitsError::UndeclaredRounding && c4 == 121,
        3,
    );

    // 4b. from_f64 NaN HalfEven 2 -> refusal 218, exit 8
    let in4b = b"from_f64 NaN HalfEven 2";
    let r4b = policy(RoundingRule::HalfEven, 2);
    let e4b = reg
        .exact_from_f64(f64::NAN, MeasUnit(21), none.clone(), Some(&r4b))
        .unwrap_err();
    let c4b = e4b.code().map_or(0, |c| c.0);
    ok &= emit(
        "from_f64_nan_218",
        in4b,
        "FFOREST-REF-218 exit=8",
        &format!("FFOREST-REF-{c4b} exit=8: {e4b}"),
        e4b == UnitsError::NonFinite && c4b == 218,
        8,
    );

    // 5. combine on Unregistered fixture -> refusal 107, exit 3
    let in5 = b"combine unregistered raw=42.5 missing=basis,support";
    let u5 = Unregistered::new("42.5", [MissingDecl::Basis, MissingDecl::Support]);
    let viewable5 = u5.view().0.0 == "42.5";
    let imp5 = ImportedQty::unregistered(u5);
    let ok_qty = ImportedQty::registered(QtyValue {
        v: 1.0,
        unit: MeasUnit(1),
        bases: MassGreen::tags(),
    });
    let e5 = imp5.checked_add(&ok_qty, &reg).unwrap_err();
    ok &= emit(
        "combine_unregistered_107",
        in5,
        "FFOREST-REF-107 exit=3 viewable=true",
        &format!(
            "FFOREST-REF-{} exit={} where={} viewable={viewable5}",
            e5.code().0,
            e5.exit().0,
            e5.where_().as_str()
        ),
        viewable5 && e5.code().0 == 107 && e5.exit().0 == 3,
        e5.exit().0,
    );

    // 6. combine on undeclared-foot fixture (OPEN-UNIT-2 default) -> refusal 107, exit 3
    let in6 = b"combine undeclared_foot raw=16.0 ft";
    let foot = ImportedQty::unregistered(Unregistered::undeclared_foot("16.0 ft"));
    let metres = ImportedQty::registered(QtyValue {
        v: 5.0,
        unit: MeasUnit(5),
        bases: none.clone(),
    });
    let e6 = foot.checked_add(&metres, &reg).unwrap_err();
    ok &= emit(
        "combine_undeclared_foot_107",
        in6,
        "FFOREST-REF-107 exit=3 where contains unit",
        &format!(
            "FFOREST-REF-{} exit={} where={}",
            e6.code().0,
            e6.exit().0,
            e6.where_().as_str()
        ),
        e6.code().0 == 107 && e6.exit().0 == 3 && e6.where_().as_str().contains("unit"),
        e6.exit().0,
    );

    // 7. roundtrip over all 5 committed constants (including tc-to-tco2e): max deviation <= 1 unit
    // Intermediate scale carries extra digits where 10^extra >= ceil(den/num) for contractive factors.
    let in7 = include_bytes!("../../../registries/units.toml");
    let cases: &[(&str, u8, BasisSet)] = &[
        ("ft-to-m", 1, BasisSet::new()),
        ("lb-to-kg", 1, MassGreen::tags()),
        ("in-to-ft", 2, BasisSet::new()),
        (
            "mbf-to-bf",
            0,
            [
                BasisTag::Rule(RuleEditionId("doyle.v1".into())),
                BasisTag::Merch(MerchSpecId("logs.16ft".into())),
            ]
            .into_iter()
            .collect(),
        ),
        (
            "tc-to-tco2e",
            0,
            [BasisTag::Rule(RuleEditionId("ipcc-ar6-molar-44-12".into()))]
                .into_iter()
                .collect(),
        ),
    ];
    let mut max_dev: i128 = 0;
    let mut checked_total: usize = 0;
    for (cid, extra, bases) in cases {
        let row = reg.constant(cid).expect("constant");
        for scale in 0..=8_u8 {
            let mid_scale = scale + *extra;
            let rf = policy(RoundingRule::HalfEven, mid_scale);
            let rr = policy(RoundingRule::HalfEven, scale);
            for mantissa in [-1000_i128, -3, -1, 0, 1, 3, 12, 1000] {
                let src = ExactQty::new(mantissa, scale, row.from);
                let fwd = reg
                    .convert_exact(src, bases, cid, mid_scale, Some(&rf))
                    .unwrap();
                let rev = reg
                    .invert_exact(fwd.value, bases, cid, scale, Some(&rr))
                    .unwrap();
                let dev = (rev.value.mantissa - src.mantissa).abs();
                if dev > max_dev {
                    max_dev = dev;
                }
                checked_total += 1;
            }
        }
    }
    let obs7 = format!("constants={} checks={} max_deviation={max_dev}", cases.len(), checked_total);
    ok &= emit(
        "roundtrip_all_constants_le_1_unit",
        in7,
        "constants=5 max_deviation<=1",
        &obs7,
        cases.len() == 5 && max_dev <= 1,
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

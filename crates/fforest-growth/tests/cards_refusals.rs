#![forbid(unsafe_code)]
//! §32.5 Negative suite for the `material-tsv-v1` card reader (BD-460).
//!
//! Sole owner of the malformed-row (`FFOREST-REF-539`, exit 8) and forbidden spatial-key
//! (`FFOREST-REF-538`, exit 3) test suites over BD-449's shared parser (`parse_pack` and
//! `read_pinned`). Zero `std::fs` calls (K1/K0 `xtask check-caps` clean): committed byte
//! fixtures under `tests/fixtures/cards/` are embedded with `include_bytes!`.

use std::collections::BTreeMap;

use fforest_core::canonical::{self, Value};
use fforest_core::refusal::{REF_538, REF_539, Refusal, RefusalCode, row as refusal_row};
use fforest_growth::cards::reader::{
    ACTIVE_FF_SIM_REV, MAX_BUNDLE_BYTES, MAX_LINE_BYTES, MAX_MANIFEST_BYTES, MAX_SOURCE_BYTES,
    PackSource, SPATIAL_KEYS, parse_pack, parse_ref_539_detail,
};

const BASE_MANIFEST: &str = "\
frankensim.matdb-manifest.v3
pack_id\tspruce-sitka-fpl-gtr282
redistribution\tpermitted\tUS Gov public domain
citation\tFPL-GTR-282 Table 5-3a p. 5-7
license\tWork-of-the-US-Government-Public-Use-Permitted
source\tprimary\tproperties.tsv\tmaterial-tsv-v1
axis\tmoisture_content\tmoisture_content\tdimensional
";

const BASE_PROPS: &str = "\
frankensim.matdb-source.v1
observation\twh-clear-wood\tSitka clear wood\tFPL-GTR-282 Table 5-3a\t-
scalar\tmoe-bending\twh-clear-wood\tmodulus_of_elasticity_bending\t10800\tMPa\tconstant
uncertainty\tmoe-bending\tunstated\t-\t-\t-\t-
validity\tmoe-bending\tmoisture_content\t12\t12\t%
";

const MANIFEST_PATH: &str = "data/matdb/seed-v1/spruce-sitka-fpl-gtr282/manifest.tsv";
const PROPS_PATH: &str = "data/matdb/seed-v1/spruce-sitka-fpl-gtr282/properties.tsv";

fn run_pack(manifest: &[u8], props: &[u8]) -> Result<fforest_growth::cards::Pack, Refusal> {
    let mut sources = BTreeMap::new();
    sources.insert("properties.tsv".to_owned(), props.to_vec());
    parse_pack(
        manifest,
        &sources,
        PackSource::upstream(ACTIVE_FF_SIM_REV, MANIFEST_PATH, BTreeMap::new()),
        &[],
    )
}

fn assert_refusal(
    res: Result<fforest_growth::cards::Pack, Refusal>,
    expected_code: RefusalCode,
    expected_exit: u8,
    expected_path: &str,
    expected_line: u32,
    expected_field: &str,
) {
    let err = res.expect_err("expected refusal");
    assert_eq!(err.code(), expected_code, "refusal: {err}");
    assert_eq!(err.exit().0, expected_exit, "refusal: {err}");
    let detail = parse_ref_539_detail(&err).expect("structured detail in refusal locator");
    assert_eq!(detail.path, expected_path, "detail={detail:?}");
    assert_eq!(detail.line, expected_line, "detail={detail:?}");
    assert_eq!(detail.field, expected_field, "detail={detail:?}");
}

// --------------------------------------------------------------------------- Committed fixtures

type CommittedFixture = (&'static str, &'static [u8], &'static [u8], &'static [u8]);

const COMMITTED_FIXTURES: &[CommittedFixture] = &[
    (
        "negative_zero",
        include_bytes!("fixtures/cards/negative_zero/manifest.tsv"),
        include_bytes!("fixtures/cards/negative_zero/properties.tsv"),
        include_bytes!("fixtures/cards/negative_zero/expected.json"),
    ),
    (
        "missing_uncertainty",
        include_bytes!("fixtures/cards/missing_uncertainty/manifest.tsv"),
        include_bytes!("fixtures/cards/missing_uncertainty/properties.tsv"),
        include_bytes!("fixtures/cards/missing_uncertainty/expected.json"),
    ),
    (
        "malformed_kind",
        include_bytes!("fixtures/cards/malformed_kind/manifest.tsv"),
        include_bytes!("fixtures/cards/malformed_kind/properties.tsv"),
        include_bytes!("fixtures/cards/malformed_kind/expected.json"),
    ),
    (
        "unknown_unit",
        include_bytes!("fixtures/cards/unknown_unit/manifest.tsv"),
        include_bytes!("fixtures/cards/unknown_unit/properties.tsv"),
        include_bytes!("fixtures/cards/unknown_unit/expected.json"),
    ),
    (
        "unit_dimension",
        include_bytes!("fixtures/cards/unit_dimension/manifest.tsv"),
        include_bytes!("fixtures/cards/unit_dimension/properties.tsv"),
        include_bytes!("fixtures/cards/unit_dimension/expected.json"),
    ),
    (
        "unknown_property",
        include_bytes!("fixtures/cards/unknown_property/manifest.tsv"),
        include_bytes!("fixtures/cards/unknown_property/properties.tsv"),
        include_bytes!("fixtures/cards/unknown_property/expected.json"),
    ),
    (
        "unknown_axis",
        include_bytes!("fixtures/cards/unknown_axis/manifest.tsv"),
        include_bytes!("fixtures/cards/unknown_axis/properties.tsv"),
        include_bytes!("fixtures/cards/unknown_axis/expected.json"),
    ),
    (
        "negative_half_width",
        include_bytes!("fixtures/cards/negative_half_width/manifest.tsv"),
        include_bytes!("fixtures/cards/negative_half_width/properties.tsv"),
        include_bytes!("fixtures/cards/negative_half_width/expected.json"),
    ),
    (
        "offset_half_width",
        include_bytes!("fixtures/cards/offset_half_width/manifest.tsv"),
        include_bytes!("fixtures/cards/offset_half_width/properties.tsv"),
        include_bytes!("fixtures/cards/offset_half_width/expected.json"),
    ),
    (
        "spatial_plot_id",
        include_bytes!("fixtures/cards/spatial_plot_id/manifest.tsv"),
        include_bytes!("fixtures/cards/spatial_plot_id/properties.tsv"),
        include_bytes!("fixtures/cards/spatial_plot_id/expected.json"),
    ),
    (
        "spatial_key_malformed_row_539",
        include_bytes!("fixtures/cards/spatial_key_malformed_row_539/manifest.tsv"),
        include_bytes!("fixtures/cards/spatial_key_malformed_row_539/properties.tsv"),
        include_bytes!("fixtures/cards/spatial_key_malformed_row_539/expected.json"),
    ),
];

#[test]
fn detail_names_pack_path_line_field_for_every_committed_fixture() {
    for &(name, manifest, props, expected_raw) in COMMITTED_FIXTURES {
        let exp = canonical::decode(expected_raw).expect("expected.json P-8");
        let want_code = exp.get("code").and_then(Value::as_str).unwrap();
        let want_exit = exp.get("exit").and_then(Value::as_int).unwrap() as u8;
        let want_pack = exp.get("pack").and_then(Value::as_str).unwrap();
        let want_path = exp.get("path").and_then(Value::as_str).unwrap();
        let want_line = exp.get("line").and_then(Value::as_int).unwrap() as u32;
        let want_field = exp.get("field").and_then(Value::as_str).unwrap();

        let err = run_pack(manifest, props)
            .unwrap_err_or_else(|| panic!("fixture {name} unexpectedly succeeded"));
        assert_eq!(err.code().to_string(), want_code, "fixture {name}");
        assert_eq!(err.exit().0, want_exit, "fixture {name}");
        let detail = parse_ref_539_detail(&err).expect("structured detail");
        assert_eq!(detail.pack, want_pack, "fixture {name}");
        assert_eq!(detail.path, want_path, "fixture {name}");
        assert_eq!(detail.line, want_line, "fixture {name}");
        assert_eq!(detail.field, want_field, "fixture {name}");
    }
}

trait UnwrapErrOrElse<E> {
    fn unwrap_err_or_else(self, f: impl FnOnce() -> E) -> E;
}
impl<T, E> UnwrapErrOrElse<E> for Result<T, E> {
    fn unwrap_err_or_else(self, f: impl FnOnce() -> E) -> E {
        match self {
            Err(e) => e,
            Ok(_) => f(),
        }
    }
}

// --------------------------------------------------------------------------- Fixtures 1-50 (539)

#[test]
fn refuses_encoding_and_header_fixtures_1_to_7_539() {
    // 1. bom
    let mut bom = vec![0xEF, 0xBB, 0xBF];
    bom.extend_from_slice(BASE_MANIFEST.as_bytes());
    assert_refusal(run_pack(&bom, BASE_PROPS.as_bytes()), REF_539, 8, MANIFEST_PATH, 1, "1:bom");

    // 2. nul
    let mut nul = BASE_PROPS.as_bytes().to_vec();
    nul.insert(30, 0);
    assert_refusal(run_pack(BASE_MANIFEST.as_bytes(), &nul), REF_539, 8, PROPS_PATH, 2, "0:nul");

    // 3. blank_record
    let blank = BASE_PROPS.replace("\nscalar\t", "\n\nscalar\t");
    assert_refusal(run_pack(BASE_MANIFEST.as_bytes(), blank.as_bytes()), REF_539, 8, PROPS_PATH, 3, "0:blank");

    // 4. bad_utf8
    let mut bad_utf8 = BASE_PROPS.as_bytes().to_vec();
    bad_utf8.extend_from_slice(&[0xFF, 0xFE]);
    assert_eq!(run_pack(BASE_MANIFEST.as_bytes(), &bad_utf8).unwrap_err().code(), REF_539);

    // 5. escape (`\t` literal escape where a TAB is required)
    let esc = BASE_PROPS.replace("scalar\tmoe-bending", "scalar\\tmoe-bending");
    assert_refusal(run_pack(BASE_MANIFEST.as_bytes(), esc.as_bytes()), REF_539, 8, PROPS_PATH, 3, "1:escape");

    // 6. manifest_header (.v2)
    let bad_mh = BASE_MANIFEST.replace(".v3", ".v2");
    assert_refusal(run_pack(bad_mh.as_bytes(), BASE_PROPS.as_bytes()), REF_539, 8, MANIFEST_PATH, 1, "1:header");

    // 7. source_header (.v2)
    let bad_sh = BASE_PROPS.replace(".v1", ".v2");
    assert_refusal(run_pack(BASE_MANIFEST.as_bytes(), bad_sh.as_bytes()), REF_539, 8, PROPS_PATH, 1, "1:header");
}

#[test]
fn refuses_manifest_singletons_and_sources_8_to_17_539() {
    // 8a-8d. missing singletons
    for tag in ["pack_id", "redistribution", "citation", "license"] {
        let filtered: String = BASE_MANIFEST
            .lines()
            .filter(|l| !l.starts_with(tag))
            .map(|l| format!("{l}\n"))
            .collect();
        assert_eq!(run_pack(filtered.as_bytes(), BASE_PROPS.as_bytes()).unwrap_err().code(), REF_539);
    }

    // 9. duplicate_singleton (`license` twice)
    let dup_lic = format!("{BASE_MANIFEST}license\tWork-of-the-US-Government-Public-Use-Permitted\n");
    assert_eq!(run_pack(dup_lic.as_bytes(), BASE_PROPS.as_bytes()).unwrap_err().code(), REF_539);

    // 10. redistribution_not_permitted
    let red = BASE_MANIFEST.replace("redistribution\tpermitted\t", "redistribution\trefused\t");
    assert_refusal(run_pack(red.as_bytes(), BASE_PROPS.as_bytes()), REF_539, 8, MANIFEST_PATH, 3, "2:redistribution");

    // 11. source_absolute
    let abs = BASE_MANIFEST.replace("\tproperties.tsv\t", "\t/etc/x.tsv\t");
    assert_refusal(run_pack(abs.as_bytes(), BASE_PROPS.as_bytes()), REF_539, 8, MANIFEST_PATH, 6, "3:path");

    // 12. source_traversal
    let trav = BASE_MANIFEST.replace("\tproperties.tsv\t", "\t../x.tsv\t");
    assert_refusal(run_pack(trav.as_bytes(), BASE_PROPS.as_bytes()), REF_539, 8, MANIFEST_PATH, 6, "3:path");

    // 13. source_symlink
    let mut srcs = BTreeMap::new();
    srcs.insert("properties.tsv".to_owned(), BASE_PROPS.as_bytes().to_vec());
    let sym_err = parse_pack(
        BASE_MANIFEST.as_bytes(),
        &srcs,
        PackSource::upstream(ACTIVE_FF_SIM_REV, MANIFEST_PATH, BTreeMap::new())
            .with_symlink("properties.tsv"),
        &[],
    )
    .unwrap_err();
    assert_eq!(sym_err.code(), REF_539);
    assert_eq!(sym_err.exit().0, 8);

    // 14. undeclared_member
    let mut extra_srcs = BTreeMap::new();
    extra_srcs.insert("properties.tsv".to_owned(), BASE_PROPS.as_bytes().to_vec());
    extra_srcs.insert("extra.tsv".to_owned(), b"surprise".to_vec());
    let extra_err = parse_pack(
        BASE_MANIFEST.as_bytes(),
        &extra_srcs,
        PackSource::upstream(ACTIVE_FF_SIM_REV, MANIFEST_PATH, BTreeMap::new()),
        &[],
    )
    .unwrap_err();
    assert_eq!(extra_err.code(), REF_539);
    assert_eq!(extra_err.exit().0, 8);

    // 15. source_format
    let bad_fmt = BASE_MANIFEST.replace("material-tsv-v1", "material-tsv-v2");
    assert_refusal(run_pack(bad_fmt.as_bytes(), BASE_PROPS.as_bytes()), REF_539, 8, MANIFEST_PATH, 6, "4:format");

    // 16. malformed_kind
    let bad_kind = BASE_MANIFEST.replace("\tdimensional\n", "\twet-mass\n");
    assert_refusal(run_pack(bad_kind.as_bytes(), BASE_PROPS.as_bytes()), REF_539, 8, MANIFEST_PATH, 7, "4:kind");

    // 17. duplicate_axis_map
    let dup_ax = format!("{BASE_MANIFEST}axis\tmoisture_content\tmoisture_content\tdimensional\n");
    assert_refusal(run_pack(dup_ax.as_bytes(), BASE_PROPS.as_bytes()), REF_539, 8, MANIFEST_PATH, 8, "2:src");
}

#[test]
fn refuses_ids_numbers_units_refs_18_to_34_539() {
    // 18. id_charset
    let bad_id = BASE_PROPS.replace("moe-bending", "moe bending");
    assert_refusal(run_pack(BASE_MANIFEST.as_bytes(), bad_id.as_bytes()), REF_539, 8, PROPS_PATH, 3, "2:claim_id");

    // 19. id_empty
    let empty_id = BASE_PROPS.replace("scalar\tmoe-bending\t", "scalar\t\t");
    assert_refusal(run_pack(BASE_MANIFEST.as_bytes(), empty_id.as_bytes()), REF_539, 8, PROPS_PATH, 3, "2:claim_id");

    // 20a. id_129_bytes fails, 20b. id_128_bytes passes!
    let id128 = "a".repeat(128);
    let id129 = "a".repeat(129);
    assert!(run_pack(BASE_MANIFEST.as_bytes(), BASE_PROPS.replace("moe-bending", &id128).as_bytes()).is_ok());
    assert_refusal(
        run_pack(BASE_MANIFEST.as_bytes(), BASE_PROPS.replace("moe-bending", &id129).as_bytes()),
        REF_539,
        8,
        PROPS_PATH,
        3,
        "2:claim_id",
    );

    // 21a-25. -0, -0.0, underflow, NaN, inf, -inf, hex
    for bad_num in ["-0", "-0.0", "1e-400", "NaN", "inf", "-inf", "0x1p3"] {
        let p = BASE_PROPS.replace("\t10800\t", &format!("\t{bad_num}\t"));
        assert_refusal(run_pack(BASE_MANIFEST.as_bytes(), p.as_bytes()), REF_539, 8, PROPS_PATH, 3, "5:value");
    }

    // 26. unknown_unit (`psi`), 27. unit_dimension (`bending_mor` in `N`), 28. unknown_property, 29. unknown_axis
    assert_eq!(run_pack(BASE_MANIFEST.as_bytes(), BASE_PROPS.replace("\tMPa\t", "\tpsi\t").as_bytes()).unwrap_err().code(), REF_539);
    assert_eq!(run_pack(BASE_MANIFEST.as_bytes(), BASE_PROPS.replace("modulus_of_elasticity_bending\t10800\tMPa", "bending_mor\t10800\tN").as_bytes()).unwrap_err().code(), REF_539);
    assert_eq!(run_pack(BASE_MANIFEST.as_bytes(), BASE_PROPS.replace("modulus_of_elasticity_bending", "modulus_of_elasticity_bendy").as_bytes()).unwrap_err().code(), REF_539);
    assert_eq!(run_pack(BASE_MANIFEST.as_bytes(), BASE_PROPS.replace("validity\tmoe-bending\tmoisture_content", "validity\tmoe-bending\thumidity").as_bytes()).unwrap_err().code(), REF_539);

    // 30. duplicate_id
    let dup_claim = format!("{BASE_PROPS}scalar\tmoe-bending\twh-clear-wood\tmodulus_of_elasticity_bending\t10800\tMPa\tconstant\n");
    assert_refusal(run_pack(BASE_MANIFEST.as_bytes(), dup_claim.as_bytes()), REF_539, 8, PROPS_PATH, 6, "2:claim_id");

    // 31. dangling_ref
    let dangling = BASE_PROPS.replace("\twh-clear-wood\tmodulus_of_elasticity_bending", "\tno-such-obs\tmodulus_of_elasticity_bending");
    assert_refusal(run_pack(BASE_MANIFEST.as_bytes(), dangling.as_bytes()), REF_539, 8, PROPS_PATH, 3, "3:obs_ids");

    // 32. two_validity_same_axis
    let dup_val = format!("{BASE_PROPS}validity\tmoe-bending\tmoisture_content\t10\t14\t%\n");
    assert_refusal(run_pack(BASE_MANIFEST.as_bytes(), dup_val.as_bytes()), REF_539, 8, PROPS_PATH, 6, "3:axis");

    // 33. missing_uncertainty
    let no_unc = BASE_PROPS.replace("uncertainty\tmoe-bending\tunstated\t-\t-\t-\t-\n", "");
    assert_refusal(run_pack(BASE_MANIFEST.as_bytes(), no_unc.as_bytes()), REF_539, 8, PROPS_PATH, 3, "0:uncertainty");

    // 34. two_uncertainty
    let two_unc = format!("{BASE_PROPS}uncertainty\tmoe-bending\tunstated\t-\t-\t-\t-\n");
    assert_refusal(run_pack(BASE_MANIFEST.as_bytes(), two_unc.as_bytes()), REF_539, 8, PROPS_PATH, 6, "2:claim_id");
}

#[test]
fn refuses_uncertainty_bounds_curves_and_row_forms_35_to_41_49_50_539() {
    // 35. unstated_not_four_dashes
    let bad_un = BASE_PROPS.replace("unstated\t-\t-\t-\t-", "unstated\t0\t-\t-\t-");
    assert_refusal(run_pack(BASE_MANIFEST.as_bytes(), bad_un.as_bytes()), REF_539, 8, PROPS_PATH, 4, "4:magnitude");

    // 36. negative_half_width
    let neg_hw = BASE_PROPS.replace("unstated\t-\t-\t-\t-", "absolute\t-1\tMPa\t0.95\t1");
    assert_refusal(run_pack(BASE_MANIFEST.as_bytes(), neg_hw.as_bytes()), REF_539, 8, PROPS_PATH, 4, "4:magnitude");

    // 37a. offset_half_width wrong dimension (`%` on Stress claim)
    let dim_hw = BASE_PROPS.replace("unstated\t-\t-\t-\t-", "absolute\t1\t%\t0.95\t1");
    assert_refusal(run_pack(BASE_MANIFEST.as_bytes(), dim_hw.as_bytes()), REF_539, 8, PROPS_PATH, 4, "5:unit");

    // 37b. refuses_absolute_uncertainty_on_absolute_temperature_539
    let m_abs = format!("{BASE_MANIFEST}property\ttemperature\ttemperature\tabsolute-temperature\n");
    let p_abs = "\
frankensim.matdb-source.v1
observation\twh-clear-wood\tSitka\tTable 1\t-
scalar\ttemp-c\twh-clear-wood\ttemperature\t300\tK\tconstant
uncertainty\ttemp-c\tabsolute\t0.5\tK\t0.95\t1
";
    assert_refusal(run_pack(m_abs.as_bytes(), p_abs.as_bytes()), REF_539, 8, PROPS_PATH, 4, "5:unit");

    // 38. relative_out_of_range (relative 1.0, relative 0, confidence 1.0, confidence unit `%`)
    for bad_rel in [
        "relative\t1.0\t1\t0.95\t1",
        "relative\t0\t1\t0.95\t1",
        "relative\t0.1\t1\t1.0\t1",
        "relative\t0.1\t1\t0.95\t%",
    ] {
        let p = BASE_PROPS.replace("unstated\t-\t-\t-\t-", bad_rel);
        assert_eq!(run_pack(BASE_MANIFEST.as_bytes(), p.as_bytes()).unwrap_err().code(), REF_539);
    }

    // 39. bounds_unordered
    let unord = BASE_PROPS.replace("moisture_content\t12\t12\t%", "moisture_content\t30\t0\t%");
    assert_refusal(run_pack(BASE_MANIFEST.as_bytes(), unord.as_bytes()), REF_539, 8, PROPS_PATH, 5, "4:lower");

    // 40. one_knot
    let one_k = "\
frankensim.matdb-source.v1
observation\to1\tspec\tEquation 4-17\t-
curve\tcp\to1\tspecific_heat_capacity\ttemperature\tK\tJ/kg/K\t280:1500\tlinear
uncertainty\tcp\tunstated\t-\t-\t-\t-
";
    assert_refusal(run_pack(BASE_MANIFEST.as_bytes(), one_k.as_bytes()), REF_539, 8, PROPS_PATH, 3, "8:points");

    // 41. knots_not_increasing (`1:1500,1:1600`)
    let non_inc = one_k.replace("280:1500", "280:1500,280:1600");
    assert_refusal(run_pack(BASE_MANIFEST.as_bytes(), non_inc.as_bytes()), REF_539, 8, PROPS_PATH, 3, "8:points");

    // 49. row_tag_unknown (`scalr`)
    let bad_tag = BASE_PROPS.replace("scalar\t", "scalr\t");
    assert_refusal(run_pack(BASE_MANIFEST.as_bytes(), bad_tag.as_bytes()), REF_539, 8, PROPS_PATH, 3, "1:tag");

    // 50. row_arity (scalar with five fields)
    let bad_arity = BASE_PROPS.replace("\t10800\tMPa\tconstant", "\t10800");
    assert_refusal(run_pack(BASE_MANIFEST.as_bytes(), bad_arity.as_bytes()), REF_539, 8, PROPS_PATH, 3, "0:arity");
}

#[test]
fn refuses_caps_42_to_48_539() {
    // 43. manifest_over_1mib
    let mut big_m = BASE_MANIFEST.as_bytes().to_vec();
    big_m.resize(MAX_MANIFEST_BYTES + 1, b'x');
    assert_refusal(run_pack(&big_m, BASE_PROPS.as_bytes()), REF_539, 8, MANIFEST_PATH, 1, "0:manifest_cap");

    // 44. line_over_1mib
    let mut big_line = String::from("frankensim.matdb-source.v1\nobservation\to1\tspec\t");
    big_line.push_str(&"a".repeat(MAX_LINE_BYTES + 1));
    big_line.push_str("\t-\n");
    assert_refusal(run_pack(BASE_MANIFEST.as_bytes(), big_line.as_bytes()), REF_539, 8, PROPS_PATH, 2, "0:line_cap");

    // 45. source_over_64mib
    let big_src = vec![b'a'; MAX_SOURCE_BYTES + 1];
    assert_eq!(run_pack(BASE_MANIFEST.as_bytes(), &big_src).unwrap_err().code(), REF_539);

    // 46. bundle_over_256mib (5 sources of 52 MiB each = 260 MiB > 256 MiB, each < 64 MiB)
    let mut m_bundle = String::from(
        "frankensim.matdb-manifest.v1\npack_id\tcap-bundle\nredistribution\tpermitted\tUS Gov\ncitation\tTable 1\nlicense\tWork-of-the-US-Government-Public-Use-Permitted\n",
    );
    let mut srcs = BTreeMap::new();
    let chunk = vec![b'a'; (MAX_BUNDLE_BYTES / 5) + 1024 * 1024];
    for i in 0..5 {
        let name = format!("s{i}.tsv");
        m_bundle.push_str(&format!("source\ts{i}\t{name}\tmaterial-tsv-v1\n"));
        srcs.insert(name, chunk.clone());
    }
    let err_bundle = parse_pack(
        m_bundle.as_bytes(),
        &srcs,
        PackSource::upstream(ACTIVE_FF_SIM_REV, MANIFEST_PATH, BTreeMap::new()),
        &[],
    )
    .unwrap_err();
    assert_eq!(err_bundle.code(), REF_539);

    // 47. sources_over_256 (257 source rows)
    let mut m_257 = String::from(
        "frankensim.matdb-manifest.v1\npack_id\tcap-sources\nredistribution\tpermitted\tUS Gov\ncitation\tTable 1\nlicense\tWork-of-the-US-Government-Public-Use-Permitted\n",
    );
    for i in 0..257 {
        m_257.push_str(&format!("source\ts{i}\ts{i}.tsv\tmaterial-tsv-v1\n"));
    }
    assert_eq!(run_pack(m_257.as_bytes(), BASE_PROPS.as_bytes()).unwrap_err().code(), REF_539);

    // 48. rows_over_200k (200,001 lines in source)
    let mut many_rows = String::with_capacity(200_010 * 10);
    many_rows.push_str("frankensim.matdb-source.v1\n");
    for _ in 0..200_000 {
        many_rows.push_str("x\n");
    }
    assert_eq!(run_pack(BASE_MANIFEST.as_bytes(), many_rows.as_bytes()).unwrap_err().code(), REF_539);

    // 42. knots_over_cap (1,000,001 knots -> 539; 1,000,000 knots -> pass, split across 200 curves of 5000 knots)
    let mut curve_1m = String::with_capacity(14_000_000);
    curve_1m.push_str("frankensim.matdb-source.v1\nobservation\to1\tspec\tEq\t-\n");
    let mut seg = String::with_capacity(5000 * 12);
    for k in 0..5000usize {
        if k > 0 {
            seg.push(',');
        }
        use std::fmt::Write;
        let _ = write!(seg, "{k}:1");
    }
    for c in 0..200usize {
        use std::fmt::Write;
        let _ = writeln!(
            curve_1m,
            "curve\tc{c}\to1\tspecific_heat_capacity\ttemperature\tK\tJ/kg/K\t{seg}\tlinear"
        );
        let _ = writeln!(curve_1m, "uncertainty\tc{c}\tunstated\t-\t-\t-\t-");
    }
    assert!(
        run_pack(BASE_MANIFEST.as_bytes(), curve_1m.as_bytes()).is_ok(),
        "exactly 1,000,000 knots must pass (42b)"
    );
    curve_1m.push_str("curve\tc_over\to1\tspecific_heat_capacity\ttemperature\tK\tJ/kg/K\t1:1,2:1\tlinear\nuncertainty\tc_over\tunstated\t-\t-\t-\t-\n");
    assert_eq!(
        run_pack(BASE_MANIFEST.as_bytes(), curve_1m.as_bytes())
            .unwrap_err()
            .code(),
        REF_539
    );
}

// --------------------------------------------------------------------------- Spatial keys (538) & near misses

#[test]
fn refuses_all_22_spatial_keys_and_all_key_fields_and_normalisation_538() {
    assert_eq!(SPATIAL_KEYS.len(), 22);
    for key in SPATIAL_KEYS {
        let p = BASE_PROPS.replace("modulus_of_elasticity_bending\t10800\tMPa", &format!("{key}\t1\t1"));
        let err = run_pack(BASE_MANIFEST.as_bytes(), p.as_bytes()).unwrap_err();
        assert_eq!(err.code(), REF_538, "spatial key `{key}`");
        assert_eq!(err.exit().0, 3, "spatial key `{key}`");
    }

    // Spatial key in axis name, manifest axis src/dst, manifest property src/dst.
    let p_axis = BASE_PROPS.replace("validity\tmoe-bending\tmoisture_content\t12\t12\t%", "validity\tmoe-bending\tlat\t0\t1\t1");
    assert_eq!(run_pack(BASE_MANIFEST.as_bytes(), p_axis.as_bytes()).unwrap_err().code(), REF_538);

    let m_ax_src = format!("{BASE_MANIFEST}axis\tmukey\tmoisture_content\tdimensional\n");
    assert_eq!(run_pack(m_ax_src.as_bytes(), BASE_PROPS.as_bytes()).unwrap_err().code(), REF_538);

    let m_ax_dst = format!("{BASE_MANIFEST}axis\tclear_specimen\tcounty_fips\tdimensional\n");
    assert_eq!(run_pack(m_ax_dst.as_bytes(), BASE_PROPS.as_bytes()).unwrap_err().code(), REF_538);

    let m_pr_src = format!("{BASE_MANIFEST}property\tepsg\tspecific_gravity\tdimensional\n");
    assert_eq!(run_pack(m_pr_src.as_bytes(), BASE_PROPS.as_bytes()).unwrap_err().code(), REF_538);

    let m_pr_dst = format!("{BASE_MANIFEST}property\tspecific_gravity\tplot_id\tdimensional\n");
    assert_eq!(run_pack(m_pr_dst.as_bytes(), BASE_PROPS.as_bytes()).unwrap_err().code(), REF_538);

    // B3D-WP-14-18 normalisation cases: LAT, Plot-ID, plot.id, `plot id`, Stand_ID -> 538.
    for variant in ["LAT", "Plot-ID", "plot.id", "plot id", "Stand_ID"] {
        let p = BASE_PROPS.replace("modulus_of_elasticity_bending\t10800\tMPa", &format!("{variant}\t1\t1"));
        let err = run_pack(BASE_MANIFEST.as_bytes(), p.as_bytes()).unwrap_err();
        assert_eq!(err.code(), REF_538, "normalised variant `{variant}`");
        assert_eq!(err.exit().0, 3);
    }

    // Grammar (539) checked BEFORE spatial (538): scalar keyed `lat` with value `-0` -> 539!
    let p_mal = BASE_PROPS.replace("modulus_of_elasticity_bending\t10800\tMPa", "lat\t-0\t1");
    assert_refusal(run_pack(BASE_MANIFEST.as_bytes(), p_mal.as_bytes()), REF_539, 8, PROPS_PATH, 3, "5:value");
}

#[test]
fn near_miss_keys_parse_cleanly() {
    for near_miss in [
        "lat_deg",
        "lateral_shrinkage",
        "latewood_fraction",
        "geometry_factor",
    ] {
        // Rename upstream near-miss source key to canonical `specific_gravity` via manifest v3 map.
        let m = format!("{BASE_MANIFEST}property\t{near_miss}\tspecific_gravity\tdimensional\n");
        let p = BASE_PROPS.replace(
            "modulus_of_elasticity_bending\t10800\tMPa",
            &format!("{near_miss}\t0.4\t1"),
        );
        let pack = run_pack(m.as_bytes(), p.as_bytes())
            .unwrap_or_else(|e| panic!("near-miss `{near_miss}` must parse cleanly: {e}"));
        assert_eq!(pack.claims[0].property, near_miss);
    }
}

#[test]
fn app_i_538_539_fields_complete() {
    let r538 = refusal_row(REF_538).expect("538 row");
    assert_eq!(r538.exit.0, 3);
    assert!(!r538.retryable);
    assert_eq!(r538.retry_after_s, None);
    assert!(!r538.fix_hint.is_empty());
    assert_eq!(r538.docs.as_str(), "robot-docs#FFOREST-REF-538");

    let r539 = refusal_row(REF_539).expect("539 row");
    assert_eq!(r539.exit.0, 8);
    assert!(!r539.retryable);
    assert_eq!(r539.retry_after_s, None);
    assert!(!r539.fix_hint.is_empty());
    assert_eq!(r539.docs.as_str(), "robot-docs#FFOREST-REF-539");
}

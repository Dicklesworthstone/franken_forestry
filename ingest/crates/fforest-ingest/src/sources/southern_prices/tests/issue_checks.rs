use super::*;
use fforest_core::refusal::REF_267;

const RELEASE: &str = "2026-Jul-Aug";
const BODY: &[u8] = b"%PDF-ttpt-original";
const TABLE: &str = "Product|Stumpage_Price\nPine Saw|*\nPine Pulp|0.00\n";

fn options(p: &IssueTokenProvenance) -> PriceParseOptions<'_> {
    PriceParseOptions {
        dialect_id: "tamu.ttpt.bimonthly.v1",
        source_id: TTPT_SOURCE_KEY,
        vendor: "Texas A&M Forest Service",
        version: "2026",
        is_ttpt: true,
        open_data_6_stumpage_only: true,
        is_mirror_role: true,
        provenance: p,
    }
}

fn report(text: &str) -> SouthernAdmissionReport {
    let row = mrow(TTPT_SOURCE_KEY, RELEASE);
    let cap = capture(&row);
    admit_southern_issues(&[row], &[cap], &BTreeMap::new(), &extractor(text), &pin()).unwrap()
}

fn products() -> [Vec<String>; 2] {
    [vec!["Pine Saw".into()], vec!["Pine Pulp".into()]]
}

fn uid() -> u32 {
    crate::mirror::current_euid().expect("test account")
}

#[test]
fn tokens_method_and_headers_come_from_the_same_issue() {
    let reg = price_dialects();
    let input = Untrusted(TABLE.to_owned());
    let clean = prov(TTPT_SOURCE_KEY, RELEASE, BODY, Some(TTPT_METHOD));
    for change in 0..9 {
        let mut p = clean.clone();
        match change {
            0 => p.source_key = LDAF_SOURCE_KEY.into(),
            1 => p.release.push('x'),
            2 => p.suppressed.clear(),
            3 => p.absence.push("0.00".into()),
            4 => p.stated_method_edition = Some("other".into()),
            5 => p.stated_basis_tags.push("Stacked".into()),
            6 => p.absence.push("NA".into()),
            7 => p.headers.swap(0, 1),
            _ => p.pdf_sha256 = sha256(b"other"),
        }
        let err = report(TABLE)
            .ttpt_stumpage_counts(
                uid(),
                &reg,
                &options(&p),
                sha256(TABLE.as_bytes()),
                &products(),
            )
            .unwrap_err();
        assert_eq!(
            err.code(),
            match change {
                7 => REF_261,
                8 => REF_267,
                _ => REF_260,
            }
        );
    }
    let mut opts = options(&clean);
    opts.is_ttpt = false;
    assert_eq!(
        parse_price_table_in_quarantine(&input, &reg, &opts)
            .unwrap_err()
            .code(),
        REF_260
    );
    let bounded = PRICE_DIALECTS
        .replace("67108864", &TABLE.len().to_string())
        .replace("100000", "2");
    let (receipt, _) =
        parse_price_table_in_quarantine(&input, &parse_dialects(&bounded), &options(&clean))
            .unwrap();
    assert_eq!(
        (receipt.max_bytes, receipt.max_rows),
        (TABLE.len() as u64, 2)
    );
    for smaller in [
        PRICE_DIALECTS.replace("67108864", &(TABLE.len() - 1).to_string()),
        PRICE_DIALECTS.replace("100000", "1"),
    ] {
        let err =
            parse_price_table_in_quarantine(&input, &parse_dialects(&smaller), &options(&clean))
                .unwrap_err();
        assert_eq!(err.code(), REF_261);
    }
}

#[test]
fn selected_capture_is_unique_protected_and_pinned() {
    let mut row = mrow(TTPT_SOURCE_KEY, RELEASE);
    row.terms_url = Some("https://agency.example.gov/terms".into());
    let caps = [capture(&row)];
    let manifest = [row.clone(), mrow("usfs.fiadb", "TX")];
    let clean = admit(&manifest, &caps).unwrap();
    assert_eq!(clean.admitted.len(), 1);
    assert_eq!(
        Some(&clean.admitted[0].record.terms_url),
        row.terms_url.as_ref()
    );
    assert!(clean.pending.is_empty());
    let err = admit(&[row.clone(), row.clone()], &caps).unwrap_err();
    assert_eq!(err.code(), REF_218);
    for i in 0..4 {
        let mut changed = caps[0].clone();
        match i {
            0 => changed.headers_sha256 = sha256(b"other"),
            1 => changed.dialect_id.push_str(".other"),
            2 => changed.terms_sha256 = sha256(b"other"),
            _ => changed.http_status = 404,
        }
        let mut ambiguous = [caps[0].clone(), changed];
        for _ in 0..2 {
            assert_eq!(admit(&manifest, &ambiguous).unwrap_err().code(), REF_218);
            ambiguous.reverse();
        }
    }
    row.protected = false;
    assert_eq!(admit(&[row], &caps).unwrap_err().code(), REF_218);
    let bad = mrow(TTPT_SOURCE_KEY, "../issue");
    assert_eq!(
        admit(std::slice::from_ref(&bad), &[capture(&bad)])
            .unwrap_err()
            .code(),
        REF_218
    );
    let other = mrow(LDAF_SEVERANCE_SOURCE_KEY, "2026");
    let mut cap = capture(&other);
    cap.dialect_id = "ldaf.severance.v1".into();
    let annual = admit(&[other], &[cap]).unwrap();
    assert!(annual.admitted[0].val_only);
    assert!(!annual.ttpt_two_issues_met);
}

#[test]
fn empty_and_changed_terms_never_reach_extractor() {
    let row = mrow(TTPT_SOURCE_KEY, RELEASE);
    let mut wrong = pin();
    wrong.tool = "other".into();
    for changed in [false, true] {
        let mut cap = capture(&row);
        if changed {
            cap.terms_sha256 = sha256(b"other");
        } else {
            cap.pdf_bytes = Some(Vec::new());
        }
        let rep = admit_southern_issues(
            std::slice::from_ref(&row),
            &[cap],
            &BTreeMap::new(),
            &extractor(TABLE),
            &wrong,
        )
        .unwrap();
        assert!(
            rep.admitted.is_empty()
                && rep.custody_store.is_empty()
                && rep.mirror_metadata.is_empty()
        );
        assert_eq!(rep.pending[0].code, 268);
        let p = prov(TTPT_SOURCE_KEY, RELEASE, BODY, Some(TTPT_METHOD));
        let err = rep
            .ttpt_stumpage_counts(
                uid(),
                &price_dialects(),
                &options(&p),
                sha256(TABLE.as_bytes()),
                &products(),
            )
            .unwrap_err();
        assert_eq!(err.code(), REF_268);
    }
    let mut other = extractor(TABLE);
    other.name = wrong.tool.clone();
    assert_eq!(
        extract_pdf_text_pinned(&other, &wrong, BODY)
            .unwrap_err()
            .code(),
        REF_526
    );
}

#[test]
fn suppression_uses_all_four_prices_independently_of_row_precedence() {
    check_four_prices(|text| (report(text), BODY.to_vec(), text.to_owned()));
}

#[cfg(unix)]
#[test]
#[ignore = "requires an explicit Poppler fixture pin"]
fn installed_converter_to_ttpt_counts() {
    use crate::mirror::pdf::tests::{document, installed};

    let (converter, pin) = installed();
    let row = mrow(TTPT_SOURCE_KEY, RELEASE);
    check_four_prices(|text| {
        let pdf = document(text);
        let mut cap = capture(&row);
        cap.pdf_bytes = Some(pdf.clone());
        let admitted = admit_southern_issues(
            std::slice::from_ref(&row),
            &[cap],
            &BTreeMap::new(),
            &converter,
            &pin,
        )
        .unwrap();
        (admitted, pdf, format!("{text}\n\x0c"))
    });
}

fn check_four_prices(
    mut admit_table: impl FnMut(&str) -> (SouthernAdmissionReport, Vec<u8>, String),
) {
    // Two product rows by two stumpage regions. The third, delivered
    // column is always suppressed and must contribute nothing.
    let dialects = parse_dialects(
        &PRICE_DIALECTS
            .replace("Delivered_Price", "South_Price")
            .replace(
                "[[dialect]]\ndialect_id = \"ldaf.quarterly.v1\"",
                r#"[[dialect.column]]
source = "Delivered_Price"
role = "qty"
kind = "Price"
method = "tamu.ttpt.volwt.2026"
unit = 31
bases = []
support = "Region"

[[dialect]]
dialect_id = "ldaf.quarterly.v1""#,
            ),
    );
    let mut p = prov(TTPT_SOURCE_KEY, RELEASE, BODY, Some(TTPT_METHOD));
    p.headers
        .extend(["South_Price".into(), "Delivered_Price".into()]);
    let account = uid();
    let mut buckets = [0; 5];
    for n in 0..81 {
        let cells = [1, 3, 9, 27].map(|d| ["0.00", "*", "NA"][(n / d) % 3]);
        let [a, b, c, d] = cells;
        let text = format!(
            "{}\nPine Pulp|{a}|{b}|*\nPine Saw|{c}|{d}|*",
            p.headers.join("|")
        );
        let (admitted, pdf, layout) = admit_table(&text);
        p.pdf_sha256 = sha256(&pdf);
        let counts = admitted
            .ttpt_stumpage_counts(
                account,
                &dialects,
                &options(&p),
                sha256(layout.as_bytes()),
                &products(),
            )
            .unwrap();
        let expected =
            ["0.00", "*", "NA"].map(|s| cells.iter().filter(|&&t| t == s).count() as u64);
        assert_eq!(
            [counts.emitted, counts.redacted, counts.not_observable],
            expected
        );
        assert_eq!(counts.above_half(), Some(expected[1] > 2));
        assert_eq!(counts.digests.pdf_sha256, sha256(&pdf));
        assert_eq!(counts.digests.pdftotext_sha256, sha256(layout.as_bytes()));
        buckets[counts.redacted as usize] += 1;
    }
    assert_eq!(buckets, [16, 32, 24, 8, 1]);
    eprintln!("81 TTPT tables verified, counts by suppressed cells {buckets:?}");
}

#[test]
fn exact_roster_and_conversion_are_required_even_when_the_count_matches() {
    let reg = price_dialects();
    let p = prov(TTPT_SOURCE_KEY, RELEASE, BODY, Some(TTPT_METHOD));
    let account = uid();
    let run = |r: &SouthernAdmissionReport, text: &str, roster: &[Vec<String>]| {
        r.ttpt_stumpage_counts(account, &reg, &options(&p), sha256(text.as_bytes()), roster)
    };
    let clean = report(TABLE);
    assert_eq!(
        run(&clean, TABLE, &products()).unwrap().above_half(),
        Some(false)
    );
    for changed in [
        TABLE.replace("Pine Pulp", "Pine Saw"),
        TABLE.replace("Pine Pulp", "Other"),
        TABLE.replace("Pine Pulp|0.00\n", ""),
        TABLE.replace("Pine Pulp|0.00\n", "Pine Pulp|0.00\nExtra|*\n"),
        TABLE.replace("0.00", "$$0"),
        "Product|Stumpage_Price\n".to_owned(),
    ] {
        assert_eq!(
            run(&report(&changed), &changed, &products())
                .unwrap_err()
                .code(),
            REF_261
        );
    }
    for roster in [
        vec![],
        vec![vec!["".into()]],
        vec![vec!["Pine Saw".into()]; 2],
    ] {
        assert_eq!(run(&clean, TABLE, &roster).unwrap_err().code(), REF_261);
    }
    let other = TABLE.replace("0.00", "NA");
    assert_eq!(
        run(&report(&other), TABLE, &products()).unwrap_err().code(),
        REF_267
    );
    for change in 0..8 {
        let mut bad = clean.clone();
        let issue = &mut bad.admitted[0];
        match change {
            0 => bad
                .custody_store
                .get_mut(&issue.custody.custody_pdf_path)
                .unwrap()
                .push(0),
            1 => bad
                .custody_store
                .get_mut(issue.custody.custody_text_path.as_ref().unwrap())
                .unwrap()
                .push(0),
            2 => issue.receipt.terms_sha256 = sha256(b"other"),
            3 => issue.record.dialect_id.push('x'),
            4 => issue.val_only = true,
            5 => bad.mirror_metadata.clear(),
            6 => bad.admitted.push(clean.admitted[0].clone()),
            _ => issue.record.vintage_tag.push('x'),
        }
        assert_eq!(run(&bad, TABLE, &products()).unwrap_err().code(), REF_267);
    }
    let err = clean
        .ttpt_stumpage_counts(
            account ^ 1,
            &reg,
            &options(&p),
            sha256(TABLE.as_bytes()),
            &products(),
        )
        .unwrap_err();
    assert_eq!(err.code(), REF_330);
}

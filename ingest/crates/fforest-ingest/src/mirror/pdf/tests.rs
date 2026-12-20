use super::*;
use crate::mirror::current_euid;
use fforest_core::refusal::REF_330;
use fforest_core::sha256::sha256;
use std::fmt::Write as _;

const LIMITS: PdfLimits = PdfLimits {
    max_pdf_bytes: 65536,
    max_layout_bytes: 4096,
    timeout: Duration::from_secs(10),
};

/// Pins for explicitly requested host tests only. The production converter
/// takes its pin from its caller and never looks at environment variables.
pub(crate) fn installed() -> (PinnedPdfText, OraclePin) {
    let pin = OraclePin {
        tool: "pdftotext".into(),
        path: std::env::var("FFOREST_TEST_PDFTOTEXT").unwrap().into(),
        expected_version: std::env::var("FFOREST_TEST_PDFTOTEXT_VERSION").unwrap(),
        expected_sha256: Sha256::from_hex_full(
            &std::env::var("FFOREST_TEST_PDFTOTEXT_SHA256").unwrap(),
        )
        .unwrap(),
    };
    let tool = PinnedPdfText::new(current_euid().unwrap(), &pin, LIMITS).unwrap();
    eprintln!(
        "pdftotext {} sha256 {}",
        pin.expected_version,
        pin.expected_sha256.to_hex()
    );
    (tool, pin)
}

/// Single-page Courier PDF with an explicit cross-reference table.
pub(crate) fn document(lines: &str) -> Vec<u8> {
    let mut stream = String::from("BT /F1 10 Tf 44 710 Td 16 TL\n");
    for line in lines.lines() {
        assert!(line.is_ascii() && !line.contains(['(', ')', '\\']));
        writeln!(stream, "({line}) Tj T*").unwrap();
    }
    stream.push_str("ET\n");
    let mut pdf = String::from("%PDF-1.4\n");
    let mut xref = String::from("xref\n0 6\n0000000000 65535 f \n");
    for (i, obj) in [
        "<< /Type /Catalog /Pages 2 0 R >>",
        "<< /Type /Pages /Kids [3 0 R] /Count 1 >>",
        "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] /Contents 4 0 R /Resources << /Font << /F1 5 0 R >> >> >>",
        &format!("<< /Length {} >>\nstream\n{stream}endstream", stream.len()),
        "<< /Type /Font /Subtype /Type1 /BaseFont /Courier >>",
    ].into_iter().enumerate() {
        writeln!(xref, "{:010} 00000 n ", pdf.len()).unwrap();
        writeln!(pdf, "{} 0 obj\n{obj}\nendobj", i + 1).unwrap();
    }
    let start = pdf.len();
    writeln!(
        pdf,
        "{xref}trailer\n<< /Size 6 /Root 1 0 R >>\nstartxref\n{start}\n%%EOF"
    )
    .unwrap();
    pdf.into_bytes()
}

#[test]
fn role_before_io_and_exact_identity() {
    let uid = current_euid().unwrap();
    let mut pin = OraclePin {
        tool: "pdftotext".into(),
        path: "/missing/pdftotext".into(),
        expected_version: "1".into(),
        expected_sha256: sha256(b"missing"),
    };
    let refused = |user, p: &OraclePin| PinnedPdfText::new(user, p, LIMITS).err().unwrap().code();
    assert_eq!(refused(uid ^ 1, &pin), REF_330);
    assert_eq!(refused(uid, &pin), REF_526);
    pin.path = "/bin/cat".into();
    assert_eq!(refused(uid, &pin), REF_526);
    pin.expected_sha256 = sha256(&std::fs::read(&pin.path).unwrap());
    assert_eq!(refused(uid, &pin), REF_526);
    pin.path = "cat".into();
    assert_eq!(refused(uid, &pin), REF_526);
}

#[test]
fn duplex_limits_exit_and_timeout_are_enforced() {
    let bytes = vec![42; 1 << 20];
    let run = |limit| {
        exchange(
            Command::new("/bin/cat"),
            &bytes,
            false,
            limit,
            LIMITS.timeout,
        )
    };
    assert_eq!(run(bytes.len() as u64).unwrap(), bytes);
    assert_eq!(
        run(bytes.len() as u64 - 1).unwrap_err().where_().as_str(),
        "mirror.pdftotext.output_size"
    );
    let mut failed = Command::new("/bin/sh");
    failed.args(["-c", "printf partial; printf private >&2; exit 1"]);
    let err = exchange(failed, &[], false, 32, LIMITS.timeout).unwrap_err();
    assert_eq!(err.code(), REF_553);
    assert_eq!(err.where_().as_str(), "mirror.pdftotext.exit");
    let mut stalled = Command::new("/bin/sleep");
    stalled.arg("30");
    let err = exchange(stalled, &bytes, false, 32, Duration::from_millis(25)).unwrap_err();
    assert_eq!(err.where_().as_str(), "mirror.pdftotext.timeout");
}

#[test]
#[ignore = "requires an explicit Poppler fixture pin"]
fn installed_converter_requires_exact_pin_and_rechecks_before_layout() {
    let (mut converter, mut pin) = installed();
    let uid = current_euid().unwrap();
    pin.expected_version.pop();
    assert_eq!(
        PinnedPdfText::new(uid, &pin, LIMITS).err().unwrap().code(),
        REF_526
    );
    let pdf = document("Pine");
    converter.limits.max_pdf_bytes = pdf.len() as u64;
    converter.limits.max_layout_bytes = 6;
    assert_eq!(converter.extract_layout(&pdf).unwrap(), b"Pine\n\x0c");
    converter.limits.max_layout_bytes -= 1;
    assert_eq!(
        converter
            .extract_layout(&pdf)
            .unwrap_err()
            .where_()
            .as_str(),
        "mirror.pdftotext.output_size"
    );
    converter.limits.max_pdf_bytes -= 1;
    assert_eq!(
        converter
            .extract_layout(&pdf)
            .unwrap_err()
            .where_()
            .as_str(),
        "mirror.pdftotext.input_size"
    );
    converter.limits = LIMITS;
    converter.pin.path = "/bin/cat".into();
    assert_eq!(converter.extract_layout(&pdf).unwrap_err().code(), REF_526);
    converter.mirror_uid ^= 1;
    assert_eq!(converter.extract_layout(&pdf).unwrap_err().code(), REF_330);
}

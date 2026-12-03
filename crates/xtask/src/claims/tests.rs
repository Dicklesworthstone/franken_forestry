use super::*;
use std::path::PathBuf;

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn temp(tag: &str) -> PathBuf {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    let dir = std::env::temp_dir().join(format!("ffclaims-{tag}-{}-{nanos}", std::process::id()));
    fs::create_dir_all(&dir).expect("temp dir");
    dir
}

fn write_file(root: &Path, rel: &str, text: &str) {
    let p = root.join(rel);
    fs::create_dir_all(p.parent().expect("parent")).expect("mkdir");
    fs::write(p, text).expect("write");
}

fn make_fixture(
    tag: &str,
    crate_name: &str,
    layer: &str,
    lib_src: &str,
    allowlist_toml: &str,
) -> PathBuf {
    let root = temp(tag);
    write_file(
        &root,
        "registries/layers.toml",
        &format!("[[module]]\npath = \"{crate_name}\"\nlayer = \"{layer}\"\n"),
    );
    write_file(&root, REGISTRY, allowlist_toml);
    write_file(&root, &format!("crates/{crate_name}/src/lib.rs"), lib_src);
    root
}

#[test]
fn planted_bare_f64_mass_fails() {
    let root = repo().join("crates/xtask/tests/fixtures/claims/planted");
    let (code, _out, err) = run(&["--root".into(), root.display().to_string()], &repo());
    assert_eq!(code, EXIT_CODE, "stderr={err}");
    assert!(err.contains("fforest-growth"), "missing crate: {err}");
    assert!(err.contains("haul_cost"), "missing fn: {err}");
    assert!(err.contains("mass_t"), "missing param: {err}");
    assert!(!err.contains("FFOREST-REF-"), "check-claims has no refusal code: {err}");
}

#[test]
fn planted_slice_f64_mass_fails() {
    let root = make_fixture(
        "slice",
        "fforest-growth",
        "K1",
        "pub fn total(masses: &[f64]) -> f64 { masses.iter().sum() }\n",
        "",
    );
    let (code, _out, err) = run(&["--root".into(), root.display().to_string()], &repo());
    assert_eq!(code, EXIT_CODE, "stderr={err}");
    assert!(err.contains("fforest-growth"), "{err}");
    assert!(err.contains("total"), "{err}");
    assert!(err.contains("masses"), "{err}");
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn container_and_f32_flagged() {
    let src = r#"
pub struct Qty<D, B, R>(std::marker::PhantomData<(D, B, R)>);
pub struct Mass;
pub struct MassGreen;
pub struct Interval<T>(T);

pub fn opt_f64(a: Option<f64>) -> f64 { a.unwrap_or(0.0) }
pub fn arr_f32(b: [f32; 3]) -> f32 { b[0] }
pub fn tup_f64(c: (f64, u32)) -> f64 { c.0 }
pub fn vec_f64(d: Vec<f64>) -> usize { d.len() }
pub fn return_only(n: u32) -> f64 { n as f64 }
pub fn typed_qty(_q: Qty<Mass, MassGreen, f64>, _iv: Interval<f64>) -> f64 { 0.0 }
pub(crate) fn internal_only(raw: f64) -> f64 { raw }
pub trait KernelSurface {
    fn trait_param(&self, raw_t: f32) -> f64;
}
"#;
    let root = make_fixture("containers", "fforest-growth", "K1", src, "");
    let outcome = check(&root).expect("check fixture");
    let found: BTreeSet<(String, String)> = outcome
        .findings
        .iter()
        .map(|f| (f.fn_name.clone(), f.param.clone()))
        .collect();
    let expected: BTreeSet<(String, String)> = [
        ("opt_f64", "a"),
        ("arr_f32", "b"),
        ("tup_f64", "c"),
        ("vec_f64", "d"),
        ("KernelSurface::trait_param", "raw_t"),
    ]
    .into_iter()
    .map(|(f, p)| (f.to_owned(), p.to_owned()))
    .collect();
    assert_eq!(found, expected, "findings={:?}", outcome.findings);
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn allowlisted_param_passes() {
    let root = make_fixture(
        "allow",
        "fforest-growth",
        "K1",
        "pub fn weight(p: f64) -> f64 { p }\n",
        "[[param]]\npath = \"fforest-growth\"\nfn_name = \"weight\"\nparam = \"p\"\nreason = \"dimensionless probability weight\"\n",
    );
    let (code, out, err) = run(&["--root".into(), root.display().to_string()], &repo());
    assert_eq!(code, 0, "stdout={out} stderr={err}");
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn stale_row_fails() {
    let root = repo().join("crates/xtask/tests/fixtures/claims/stale_row");
    let (code, _out, err) = run(&["--root".into(), root.display().to_string()], &repo());
    assert_eq!(code, EXIT_CODE, "stderr={err}");
    assert!(err.contains("stale allowlist row"), "{err}");
    assert!(err.contains("retired_weight"), "{err}");
}

#[test]
fn out_of_scope_crate_ignored() {
    let root = make_fixture(
        "tlayer",
        "xtask",
        "T",
        "pub fn helper(raw_mass: f64) -> f64 { raw_mass }\n",
        "",
    );
    let (code, out, err) = run(&["--root".into(), root.display().to_string()], &repo());
    assert_eq!(code, 0, "stdout={out} stderr={err}");
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn clean_tree_passes() {
    let r = repo();
    let (code, out, err) = run(&["--root".into(), r.display().to_string()], &r);
    assert_eq!(code, 0, "real tree failed check-claims!\nstdout={out}\nstderr={err}");
}

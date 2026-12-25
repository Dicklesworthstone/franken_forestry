//! Snapshot integration tests for `BD-304` (`snapshot_01_315`..`snapshot_10_613` + M1 ceiling).

use fforest_cli::refusal_render::{SNAPSHOT_NAMES, render_named_snapshot};
use fforest_core::refusal::{Arg, ArgName, ExitCode, InputNeed, RefusalCode};
use std::fs;
use std::path::PathBuf;

fn golden_path(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/golden/refusals")
        .join(format!("{name}.json"))
}

fn assert_matches_golden(name: &str) -> String {
    let rendered = render_named_snapshot(name).expect("snapshot must render");
    let json = rendered
        .to_canonical_json()
        .expect("canonical P-8 JSON");
    let path = golden_path(name);
    let expected = fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("missing golden {}: {e}", path.display()));
    assert_eq!(
        json,
        expected.trim_end(),
        "snapshot {name} drifted from golden {}",
        path.display()
    );
    json
}

#[test]
fn snapshot_01_315() {
    let rendered = render_named_snapshot("snapshot_01_315").unwrap();
    assert_eq!(rendered.code, RefusalCode(315));
    assert_eq!(rendered.exit, ExitCode(6));
    let fix = rendered.fix_cmd.as_ref().unwrap();
    assert_eq!(fix.verb.0, "effect reconcile");
    assert_eq!(
        fix.argv,
        vec![
            Arg::new("--occurrence").unwrap(),
            Arg::new("OCC-1111111111111111111111111111111111111111111111111111111111111111").unwrap(),
            Arg::new("--evidence").unwrap(),
            Arg::new("{ref}").unwrap(),
        ]
    );
    assert_eq!(
        rendered.requires_input,
        vec![InputNeed::Arg {
            name: ArgName::new("--evidence").unwrap(),
            kind: None,
        }]
    );
    assert_matches_golden("snapshot_01_315");
}

#[test]
fn snapshot_01_315_m1_ceiling_null() {
    let rendered = render_named_snapshot("snapshot_01_315_m1_ceiling_null").unwrap();
    assert_eq!(rendered.code, RefusalCode(315));
    assert!(rendered.fix_cmd.is_none());
    assert_matches_golden("snapshot_01_315_m1_ceiling_null");
}

#[test]
fn snapshot_02_328() {
    let rendered = render_named_snapshot("snapshot_02_328").unwrap();
    assert_eq!(rendered.code, RefusalCode(328));
    assert_eq!(rendered.exit, ExitCode(7));
    assert_eq!(rendered.fix_cmd.as_ref().unwrap().verb.0, "effect show");
    assert!(!rendered.requires_input.is_empty());
    assert_matches_golden("snapshot_02_328");
}

#[test]
fn snapshot_03_110_typo() {
    let rendered = render_named_snapshot("snapshot_03_110_typo").unwrap();
    assert_eq!(rendered.code, RefusalCode(110));
    assert_eq!(rendered.exit, ExitCode(2));
    assert_matches_golden("snapshot_03_110_typo");
}

#[test]
fn snapshot_04_110_wrong_prefix() {
    assert_matches_golden("snapshot_04_110_wrong_prefix");
}

#[test]
fn snapshot_05_110_unbound_world() {
    assert_matches_golden("snapshot_05_110_unbound_world");
}

#[test]
fn snapshot_06_322() {
    assert_matches_golden("snapshot_06_322");
}

#[test]
fn snapshot_07_308() {
    assert_matches_golden("snapshot_07_308");
}

#[test]
fn snapshot_08_330() {
    assert_matches_golden("snapshot_08_330");
}

#[test]
fn snapshot_09_624() {
    let rendered = render_named_snapshot("snapshot_09_624").unwrap();
    assert!(rendered.what.contains("max_actions=50"));
    assert!(rendered.fix_cmd.is_none());
    assert_matches_golden("snapshot_09_624");
}

#[test]
fn snapshot_10_613() {
    assert_matches_golden("snapshot_10_613");
}

#[test]
fn all_eleven_snapshots_present() {
    assert_eq!(SNAPSHOT_NAMES.len(), 11);
    for &name in SNAPSHOT_NAMES {
        assert_matches_golden(name);
    }
}

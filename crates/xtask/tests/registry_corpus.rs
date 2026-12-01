//! The on-disk side of the §30.6 registry fixture corpus (BD-028; moved here by BD-013). fforest-core is S0, so the
//! test file it shares with xtask (`crates/fforest-core/src/registry/tests.rs`, byte-identical to `crates/xtask/src/toml/tests.rs`)
//! embeds every file it reads and lists no directory (INV-CX-1, B3D-WP-00-33). xtask is T, so this test reads the
//! directory itself: every `*.toml` fixture (not `*.canonical.toml`) has exactly one `expect.tsv` row, and every file
//! in the corpus is embedded in that shared file's `FILES` table.

use std::fs;
use std::path::Path;

#[test]
fn registry_corpus_on_disk_matches_expect_and_files_table() {
    let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let dir = repo.join("crates/fforest-core/tests/fixtures/registry");
    let mut on_disk: Vec<String> = fs::read_dir(&dir)
        .expect("fixture corpus")
        .map(|e| {
            e.expect("dir entry")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    on_disk.sort();
    let expect = fs::read_to_string(dir.join("expect.tsv")).expect("expect.tsv");
    let mut listed: Vec<String> = expect
        .lines()
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .map(|l| l.split('\t').next().unwrap_or("").to_owned())
        .collect();
    listed.sort();
    let fixtures: Vec<String> = on_disk
        .iter()
        .filter(|n| n.ends_with(".toml") && !n.ends_with(".canonical.toml"))
        .cloned()
        .collect();
    assert_eq!(
        fixtures, listed,
        "every fixture has exactly one expect.tsv row"
    );
    let shared = fs::read_to_string(repo.join("crates/fforest-core/src/registry/tests.rs"))
        .expect("tests.rs");
    for name in &on_disk {
        let literal = format!("\"crates/fforest-core/tests/fixtures/registry/{name}\"");
        assert!(
            shared.contains(&literal),
            "{name} is not embedded in FILES of crates/fforest-core/src/registry/tests.rs"
        );
    }
}

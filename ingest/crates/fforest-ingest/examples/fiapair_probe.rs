//! Reproduce the invented Gulf South pair files. No live data or key input.
#[path = "../tests/fixtures/fiapair/mod.rs"]
mod fixture;

use fforest_core::canonical::from_bytes;
use fforest_core::data_contract::{FiaHoldoutManifest, FiaPairCorpus};
use fforest_core::refusal::Refusal;
use fforest_core::sha256::sha256;
use fforest_core::units::Known;
use fforest_ingest::compile::fiapair::{FiaCompileOutput, compile};
use fforest_ingest::confidentiality::{JoinKeyKind, JoinSpec, check_join};
use fforest_landbase::check_support_resolution;

fn refusal<T>(result: Result<T, Refusal>) -> String {
    match result {
        Err(r) => format!("{}/{}", r.code().0, r.exit().0),
        Ok(_) => "accepted".into(),
    }
}

// Exercise the existing resolution and confidentiality guards. The compiler
// itself only accepts county weather and has no point or pixel join API.
fn point_to_cell() -> String {
    let from=from_bytes(br#"{"FuzzedPoint":{"coarse":{"County":"48001"},"grid":null,"radius_m":1609,"swap_probability_ppm":200000}}"#).unwrap();
    let county = from_bytes(br#"{"County":"48001"}"#).unwrap();
    let cell = from_bytes(br#"{"Cell":{"col":0,"row":0,"tile":{"x":0,"y":0}}}"#).unwrap();
    check_support_resolution(&from, &county).unwrap();
    refusal(check_support_resolution(&from, &cell))
}

fn plot_to_pixel() -> String {
    refusal(check_join(&JoinSpec {
        left_source_id: "fia.fiadb.tx".into(),
        left_fields: vec!["PLT_CN".into()],
        right_source_id: "usgs.3dep".into(),
        right_fields: vec!["cell".into()],
        key_kind: JoinKeyKind::PixelCell,
        internal_only: false,
        restricted_microdata: false,
    }))
}

fn probe(out: &FiaCompileOutput, files: [&[u8]; 3], step: &str) {
    let [train, holdout, manifest] = files;
    let mut data = fixture::panels();
    let weather = fixture::weather();
    let spec = fixture::spec();
    let key = fixture::test_key();
    let input = sha256(include_bytes!("../tests/fixtures/fiapair/mod.rs"));
    let mut found = false;
    let mut emit = |name: &str, observed: String| {
        if step == "all" || step == name {
            println!("FIAPAIR\t{input}\t{name}\t{observed}");
            found = true;
        }
    };
    let r = &out.report;
    emit(
        "compile",
        format!("{}/{}/{}", r.pairs_read, r.train_pairs, r.holdout_pairs),
    );
    for (name, bytes) in [("train", train), ("holdout", holdout)] {
        let read = FiaPairCorpus::from_p8(bytes).unwrap();
        assert_eq!(read.to_p8().unwrap(), bytes);
        emit(name, sha256(bytes).to_hex());
    }
    let m = FiaHoldoutManifest::from_p8(manifest).unwrap();
    assert_eq!(m.to_p8().unwrap(), manifest);
    assert_eq!(m.compute_manifest_digest().unwrap(), m.manifest_digest);
    emit("manifest", sha256(manifest).to_hex());
    let overlaps = out
        .train
        .pairs
        .iter()
        .filter(|p| m.entries.iter().any(|e| e.lineage == p.lineage))
        .count();
    emit(
        "lineage",
        format!("{}/{}/{}", r.excluded_lineages, r.excluded_pairs, overlaps),
    );
    let hits = data
        .iter()
        .flat_map(|p| &p.visits)
        .flat_map(|v| std::iter::once(&v.plot_cn).chain(v.stems.iter().map(|s| &s.tree_cn)))
        .filter(|cn| {
            files
                .iter()
                .any(|bytes| std::str::from_utf8(bytes).unwrap().contains(cn.as_str()))
        })
        .count();
    emit("residual", hits.to_string());
    // In the TX fixture the only nonzero daily PET is at 31 N on day 196.
    let Known::Is(water) = &out.train.pairs[1].water_mm_y else {
        panic!("missing TX water")
    };
    emit("daymet", format!("{:.5}", 365.0 - water.v));
    emit("sub_fuzz", point_to_cell());
    emit("plot_id", plot_to_pixel());
    let last = data[0].evaluations.pop().unwrap();
    emit(
        "missing_evalid",
        refusal(compile(&data, &weather, &spec, &key)),
    );
    data[0].evaluations.push(last);
    let pin = data[0].pin.snapshot_sha256.take();
    emit("unpinned", refusal(compile(&data, &weather, &spec, &key)));
    data[0].pin.snapshot_sha256 = pin;
    let repeated = data[0].visits[1].clone();
    data[0].visits.push(repeated);
    let again = compile(&data, &weather, &spec, &key).unwrap();
    let same =
        again.train == out.train && again.holdout == out.holdout && again.manifest == out.manifest;
    emit("duplicate", format!("{}/{same}", again.report.duplicates));
    assert!(found, "unknown synthetic probe step");
}

fn main() {
    let out = compile(
        &fixture::panels(),
        &fixture::weather(),
        &fixture::spec(),
        &fixture::test_key(),
    )
    .expect("compile synthetic visits");
    let train = out.train.to_p8().unwrap();
    let holdout = out.holdout.to_p8().unwrap();
    let manifest = out.manifest.to_p8().unwrap();
    assert_eq!(FiaPairCorpus::from_p8(&train).unwrap(), out.train);
    assert_eq!(FiaPairCorpus::from_p8(&holdout).unwrap(), out.holdout);
    assert_eq!(
        FiaHoldoutManifest::from_p8(&manifest).unwrap(),
        out.manifest
    );
    let args: Vec<_> = std::env::args().skip(1).collect();
    if args.is_empty() {
        println!(
            "Synthetic FIA pairs, {} training and {} held out, {} earlier visits excluded",
            out.train.pairs.len(),
            out.holdout.pairs.len(),
            out.report.excluded_pairs
        );
        println!("train {}", out.train.digest().unwrap());
        println!("holdout {}", out.holdout.digest().unwrap());
        println!("manifest {}", out.manifest.manifest_digest);
    } else if args.len() == 1 {
        let bytes = match args[0].as_str() {
            "train" => train,
            "holdout" => holdout,
            "manifest" => manifest,
            _ => panic!("expected train, holdout or manifest"),
        };
        std::io::Write::write_all(&mut std::io::stdout().lock(), &bytes).unwrap();
    } else if args.len() == 2 && args[0] == "synthetic" {
        probe(&out, [&train, &holdout, &manifest], &args[1]);
    } else {
        panic!("expected a fixture name or synthetic <step>");
    }
}

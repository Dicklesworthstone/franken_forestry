//! BD-454 e2e: `registries/upstream_asks.toml` (FMT-ASK-1) through the real `xtask check-registries` binary.
//! Steps: (1) clean tree -> exit 0 and "34 expected, 34 present"; (2) scratch tree with UA-FSIM-10 removed -> exit 8,
//! 528, omitted `UA-FSIM-10`; (3) extra `UA-FSIM-14` -> exit 8, 528, extra id; (4) inline table -> exit 8, 527;
//! (5) status Sent without `sent` -> exit 8, 218 naming id and `sent`; (6) restore and re-run -> exit 0.
#![forbid(unsafe_code)]

mod gate_e2e;

use std::fs;
use std::path::Path;
use std::process::Command;

use gate_e2e::{Log, Run};
use xtask::registries::asks;

const BEAD: &str = "BD-454";
const MARKER: &str = "WP14-ASKS-E2E";

fn run_check(root: &Path) -> Run {
    let out = Command::new(gate_e2e::BIN)
        .args(["check-registries", "--root"])
        .arg(root)
        .output()
        .expect("run xtask check-registries");
    Run {
        code: out.status.code().unwrap_or(-1),
        stdout: String::from_utf8_lossy(&out.stdout).into_owned(),
        stderr: String::from_utf8_lossy(&out.stderr).into_owned(),
    }
}

#[test]
fn wp14_asks_e2e() {
    let run = gate_e2e::run_dir("ffasks-e2e");
    let mut log = Log::new(MARKER, BEAD);
    let repo = gate_e2e::repo();
    let orig_bytes = fs::read(repo.join(asks::REGISTRY)).expect("upstream_asks.toml");
    let orig_text = String::from_utf8(orig_bytes.clone()).expect("utf8");

    // 1. Clean tree: exit 0 and "34 expected, 34 present".
    let r1 = run_check(&repo);
    let ok1 = r1.code == 0 && r1.stdout.contains("34 expected, 34 present, 0 omitted, 0 extra");
    log.emit(
        "clean_tree_34_asks",
        &orig_bytes,
        "exit 0 and `34 expected, 34 present, 0 omitted, 0 extra`",
        &r1,
        ok1,
    );

    // Prepare scratch copy of the repository tree.
    let scratch = run.join("tree");
    let _ = gate_e2e::checkout(&scratch, BEAD);
    let scratch_reg = scratch.join(asks::REGISTRY);

    // 2. Remove UA-FSIM-10 -> exit 8, FFOREST-REF-528 naming UA-FSIM-10.
    let start = orig_text
        .find("[[ask]]\nid = \"UA-FSIM-10\"")
        .expect("UA-FSIM-10");
    let end = orig_text[start + 7..].find("[[ask]]").expect("next") + start + 7;
    let mut missing_10 = String::new();
    missing_10.push_str(&orig_text[..start]);
    missing_10.push_str(&orig_text[end..]);
    fs::write(&scratch_reg, &missing_10).expect("write missing_10");
    let r2 = run_check(&scratch);
    let ok2 = r2.code == 8
        && r2.stderr.contains("FFOREST-REF-528")
        && r2.stderr.contains("UA-FSIM-10");
    log.emit(
        "missing_fsim10_refused_528",
        missing_10.as_bytes(),
        "exit 8, FFOREST-REF-528 naming omitted UA-FSIM-10",
        &r2,
        ok2,
    );

    // 3. Add extra UA-FSIM-14 -> exit 8, FFOREST-REF-528 naming UA-FSIM-14.
    let mut extra_14 = orig_text.clone();
    extra_14.push_str(
        "\n[[ask]]\nid = \"UA-FSIM-14\"\ntarget = \"frankensim\"\nrequest = \"extra\"\nanchor = \"§34.4\"\nfallback = \"none\"\nneeded = \"M4\"\nstatus = \"Drafted\"\n",
    );
    fs::write(&scratch_reg, &extra_14).expect("write extra_14");
    let r3 = run_check(&scratch);
    let ok3 = r3.code == 8
        && r3.stderr.contains("FFOREST-REF-528")
        && r3.stderr.contains("UA-FSIM-14");
    log.emit(
        "extra_fsim14_refused_528",
        extra_14.as_bytes(),
        "exit 8, FFOREST-REF-528 naming extra UA-FSIM-14",
        &r3,
        ok3,
    );

    // 4. Inline table -> exit 8, FFOREST-REF-527.
    let mut inline_tbl = orig_text.clone();
    inline_tbl.push_str("\nmeta = { k = \"v\" }\n");
    fs::write(&scratch_reg, &inline_tbl).expect("write inline_tbl");
    let r4 = run_check(&scratch);
    let ok4 = r4.code == 8 && r4.stderr.contains("FFOREST-REF-527");
    log.emit(
        "inline_table_refused_527",
        inline_tbl.as_bytes(),
        "exit 8, FFOREST-REF-527 on inline table",
        &r4,
        ok4,
    );

    // 5. Status Sent without `sent` -> exit 8, FFOREST-REF-218 naming UA-FSIM-1 and `sent`.
    let sent_no_ts = orig_text.replacen("status = \"Drafted\"", "status = \"Sent\"", 1);
    fs::write(&scratch_reg, &sent_no_ts).expect("write sent_no_ts");
    let r5 = run_check(&scratch);
    let ok5 = r5.code == 8
        && r5.stderr.contains("FFOREST-REF-218")
        && r5.stderr.contains("UA-FSIM-1")
        && r5.stderr.contains("`sent`");
    log.emit(
        "sent_without_time_refused_218",
        sent_no_ts.as_bytes(),
        "exit 8, FFOREST-REF-218 naming UA-FSIM-1 and `sent`",
        &r5,
        ok5,
    );

    // 6. Restore and re-run -> exit 0.
    fs::write(&scratch_reg, &orig_bytes).expect("restore");
    let r6 = run_check(&scratch);
    let ok6 = r6.code == 0 && r6.stdout.contains("34 expected, 34 present, 0 omitted, 0 extra");
    log.emit(
        "restored_tree_clean",
        &orig_bytes,
        "exit 0 and `34 expected, 34 present, 0 omitted, 0 extra` after restore",
        &r6,
        ok6,
    );

    log.finish();
    let _ = fs::remove_dir_all(&run);
}

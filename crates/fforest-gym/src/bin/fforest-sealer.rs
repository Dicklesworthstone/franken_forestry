#![forbid(unsafe_code)]
//! `fforest-sealer`: M0 separate-OS-user sealer daemon and administration CLI
//! (BD-080, BD-081, BD-082, BD-083, BD-085; §27.7, INV-P1, ADR-GYM-04).
//!
//! Layer: E (`fforest-gym::fforest-sealer`). Calls only public arena, peer, and millkey
//! entry points; never names `SealedTruth::mint` or `SealedTruth::open`.

use fforest_core::canonical::{self, Canonical, Value};
use fforest_core::ids::{CellId, Digest32, FamilyDigest, TaskContractDigest, TileId};
use fforest_core::refusal::{REF_110, Refusal};
use fforest_core::time::ForestTime;
use fforest_gym::arena::layout::{
    SealerLayout, load_and_verify_principals, verify_startup_layout,
};
use fforest_gym::arena::probe::probe_sealer;
use fforest_gym::arena::protocol::{
    CostTable, RuntimeWallClock, SealerClient, SealerPlantedFaults, SealerService,
    check_admin_authority, request_mill_key,
};
use fforest_gym::millkey::{
    MillRankKey, MillScope, derive_rank_key, encode_mill_rank_key, scope_digest, write_custody,
};
use fforest_gym::peer;
use fforest_gym::wire::{
    Budget, CampaignId, ConfirmationRequest, EstimateRequest, QuoteId,
};
use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;

fn usage() -> &'static str {
    "usage: fforest-sealer <subcommand> [options]\n\n\
subcommands:\n\
  check-layout    [--root <dir> | --store <dir> --scratch <dir> --sock-dir <dir>] [--principals <path>] [--service-uid <u32>]\n\
  serve           [--root <dir> | --store <dir> --scratch <dir> --sock-dir <dir>] [--principals <path>] [--service-uid <u32>] [--max-requests <n>] [--open-contract <64-hex>] [--canary-digests-out <path>] [--planted-divergent] [--planted-timing-leak] [--mill-seed-hex <32-hex>]\n\
  campaign open   <contract-64-hex> [--root <dir> ...] [--principals <path>] [--canary-digests-out <path>]\n\
  campaign close  <campaign-64-hex> [--root <dir> ...] [--principals <path>] [--export-replay-dir <dir>]\n\
  millkey-fixture --custody-root <dir> --wedge <str> --as-of-us <i64>\n\
  client probe    [--root <dir> ...] [--service-uid <u32>]\n\
  client status   <campaign-64-hex> [--root <dir> ...] [--service-uid <u32>]\n\
  client estimate <campaign-64-hex> <contract-64-hex> <candidate-64-hex> [--core-s <u64>] [--clusters <u32>] [--mem-mib <u32>] [--root <dir> ...] [--service-uid <u32>]\n\
  client commit   <campaign-64-hex> <contract-64-hex> <candidate-64-hex> <quote-64-hex> <index> [--core-s <u64>] [--clusters <u32>] [--mem-mib <u32>] [--root <dir> ...] [--service-uid <u32>]\n\
  client receipt  <request-64-hex> [--root <dir> ...] [--service-uid <u32>]\n\
  client mill-key --custody-root <dir> --wedge <str> --as-of-us <i64> [--root <dir> ...] [--service-uid <u32>]\n\
  help\n"
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("help" | "--help" | "-h") | None => {
            print!("{}", usage());
            ExitCode::SUCCESS
        }
        Some("check-layout") => run_check_layout(&args[1..]),
        Some("serve") => run_serve(&args[1..]),
        Some("campaign") => run_campaign(&args[1..]),
        Some("millkey-fixture") => run_millkey_fixture(&args[1..]),
        Some("client") => run_client(&args[1..]),
        Some(other) => {
            eprintln!("fforest-sealer: unknown subcommand `{other}`\n{}", usage());
            ExitCode::from(2)
        }
    }
}

fn parse_layout_flags(args: &[String]) -> Result<(SealerLayout, Vec<String>), String> {
    let mut service_uid: Option<u32> = None;
    let mut root: Option<PathBuf> = None;
    let mut store: Option<PathBuf> = None;
    let mut scratch: Option<PathBuf> = None;
    let mut sock_dir: Option<PathBuf> = None;
    let mut principals: Option<PathBuf> = None;
    let mut rest = Vec::new();

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--service-uid" => {
                i += 1;
                let v = args.get(i).ok_or("--service-uid requires a value")?;
                service_uid = Some(v.parse::<u32>().map_err(|_| "invalid --service-uid")?);
            }
            "--root" => {
                i += 1;
                let v = args.get(i).ok_or("--root requires a value")?;
                root = Some(PathBuf::from(v));
            }
            "--store" => {
                i += 1;
                let v = args.get(i).ok_or("--store requires a value")?;
                store = Some(PathBuf::from(v));
            }
            "--scratch" => {
                i += 1;
                let v = args.get(i).ok_or("--scratch requires a value")?;
                scratch = Some(PathBuf::from(v));
            }
            "--sock-dir" => {
                i += 1;
                let v = args.get(i).ok_or("--sock-dir requires a value")?;
                sock_dir = Some(PathBuf::from(v));
            }
            "--principals" => {
                i += 1;
                let v = args.get(i).ok_or("--principals requires a value")?;
                principals = Some(PathBuf::from(v));
            }
            other => rest.push(other.to_owned()),
        }
        i += 1;
    }

    let uid = service_uid.unwrap_or_else(peer::own_uid);
    let mut layout = match root {
        Some(r) => SealerLayout::under_root(uid, &r),
        None => SealerLayout::host_default(uid),
    };
    if let Some(p) = store {
        layout.store_dir = p;
    }
    if let Some(p) = scratch {
        layout.scratch_dir = p;
    }
    if let Some(p) = sock_dir {
        layout.set_sock_dir(p);
    }
    if let Some(p) = principals {
        layout.principals_path = p;
    }
    Ok((layout, rest))
}

fn emit_refusal(r: &Refusal) -> ExitCode {
    if let Ok(p8) = canonical::encode(&r.to_value())
        && let Ok(s) = String::from_utf8(p8)
    {
        println!("{s}");
    } else {
        eprintln!("{r}");
    }
    ExitCode::from(r.exit().0)
}

fn run_check_layout(args: &[String]) -> ExitCode {
    let (layout, _) = match parse_layout_flags(args) {
        Ok(v) => v,
        Err(msg) => {
            eprintln!("fforest-sealer check-layout: {msg}");
            return ExitCode::from(2);
        }
    };
    if let Err(r) = verify_startup_layout(&layout, peer::own_uid()) {
        return emit_refusal(&r);
    }
    match load_and_verify_principals(&layout) {
        Ok(cfg) => {
            println!(
                "sealer layout ok: service_uid={} principals={}",
                cfg.sealer_uid,
                cfg.principals.len()
            );
            ExitCode::SUCCESS
        }
        Err(r) => emit_refusal(&r),
    }
}

fn run_serve(args: &[String]) -> ExitCode {
    let (layout, rest) = match parse_layout_flags(args) {
        Ok(v) => v,
        Err(msg) => {
            eprintln!("fforest-sealer serve: {msg}");
            return ExitCode::from(2);
        }
    };
    let mut max_requests: Option<usize> = None;
    let mut open_contract: Option<Digest32> = None;
    let mut canary_digests_out: Option<PathBuf> = None;
    let mut faults = SealerPlantedFaults::default();
    let mut mill_seed_root: Option<[u8; 16]> = None;

    let mut i = 0;
    while i < rest.len() {
        match rest[i].as_str() {
            "--max-requests" => {
                i += 1;
                let Some(v) = rest.get(i).and_then(|s| s.parse::<usize>().ok()) else {
                    eprintln!("fforest-sealer serve: invalid --max-requests");
                    return ExitCode::from(2);
                };
                max_requests = Some(v);
            }
            "--open-contract" => {
                i += 1;
                let Some(v) = rest.get(i).and_then(|s| Digest32::from_hex_full(s).ok()) else {
                    eprintln!("fforest-sealer serve: invalid --open-contract 64-hex");
                    return ExitCode::from(2);
                };
                open_contract = Some(v);
            }
            "--canary-digests-out" => {
                i += 1;
                let Some(v) = rest.get(i) else {
                    eprintln!("fforest-sealer serve: --canary-digests-out requires path");
                    return ExitCode::from(2);
                };
                canary_digests_out = Some(PathBuf::from(v));
            }
            "--planted-divergent" => faults.planted_divergence = true,
            "--planted-timing-leak" => faults.planted_secret_timing_leak = true,
            "--mill-seed-hex" => {
                i += 1;
                let Some(hex) = rest.get(i) else {
                    eprintln!("fforest-sealer serve: --mill-seed-hex requires 32 hex chars");
                    return ExitCode::from(2);
                };
                match parse_hex_16(hex) {
                    Ok(b) => mill_seed_root = Some(b),
                    Err(msg) => {
                        eprintln!("fforest-sealer serve: {msg}");
                        return ExitCode::from(2);
                    }
                }
            }
            other => {
                eprintln!("fforest-sealer serve: unknown option `{other}`");
                return ExitCode::from(2);
            }
        }
        i += 1;
    }

    // Check principals BEFORE opening store or binding socket (F25, F29).
    if let Err(r) = load_and_verify_principals(&layout) {
        return emit_refusal(&r);
    }
    if let Err(r) = verify_startup_layout(&layout, peer::own_uid()) {
        return emit_refusal(&r);
    }

    let mut svc = match SealerService::start(layout, RuntimeWallClock, CostTable::default()) {
        Ok(s) => s,
        Err(r) => return emit_refusal(&r),
    };
    svc.set_faults(faults);
    if let Some(seed) = mill_seed_root {
        svc.set_mill_seed_root(seed);
    }
    if let Some(contract_d) = open_contract {
        let info = match svc.open_campaign(
            TaskContractDigest(contract_d),
            FamilyDigest(Digest32::derive("FFOREST-TOY-FAMILY-1", &contract_d.0)),
            Vec::new(),
            vec![11, 22, 33],
            vec![0, 1],
            None,
        ) {
            Ok(v) => v,
            Err(r) => return emit_refusal(&r),
        };
        if let Some(out_path) = canary_digests_out
            && let Ok(bytes) = info.canary_digests.to_p8_bytes()
        {
            let _ = fs::write(out_path, bytes);
        }
        let meta = Value::object([
            ("campaign", info.campaign_id.0.to_value()),
            ("contract", info.contract.0.to_value()),
            ("principals_digest", info.principals_digest.to_value()),
        ]);
        if let Ok(bytes) = canonical::encode(&meta)
            && let Ok(s) = String::from_utf8(bytes)
        {
            println!("{s}");
        }
    }

    match svc.serve_socket(max_requests) {
        Ok(()) => ExitCode::SUCCESS,
        Err(r) => emit_refusal(&r),
    }
}

fn run_campaign(args: &[String]) -> ExitCode {
    let Some(action) = args.first().map(String::as_str) else {
        eprintln!("fforest-sealer campaign: expected `open` or `close`");
        return ExitCode::from(2);
    };
    let (layout, rest) = match parse_layout_flags(&args[1..]) {
        Ok(v) => v,
        Err(msg) => {
            eprintln!("fforest-sealer campaign: {msg}");
            return ExitCode::from(2);
        }
    };
    // Enforce principals readability (218) and own_uid == sealer_uid (330) BEFORE touching disk!
    if let Err(r) = check_admin_authority(&layout) {
        return emit_refusal(&r);
    }
    if let Err(r) = verify_startup_layout(&layout, peer::own_uid()) {
        return emit_refusal(&r);
    }

    let mut svc = match SealerService::start(layout, RuntimeWallClock, CostTable::default()) {
        Ok(s) => s,
        Err(r) => return emit_refusal(&r),
    };

    match action {
        "open" => {
            let Some(contract_hex) = rest.first() else {
                eprintln!("fforest-sealer campaign open: requires <contract-64-hex>");
                return ExitCode::from(2);
            };
            let Ok(contract_d) = Digest32::from_hex_full(contract_hex) else {
                eprintln!("fforest-sealer campaign open: invalid 64-hex contract digest");
                return ExitCode::from(2);
            };
            let mut canary_out: Option<PathBuf> = None;
            let mut i = 1;
            while i < rest.len() {
                if rest[i] == "--canary-digests-out" {
                    i += 1;
                    canary_out = rest.get(i).map(PathBuf::from);
                }
                i += 1;
            }
            match svc.open_campaign(
                TaskContractDigest(contract_d),
                FamilyDigest(Digest32::derive("FFOREST-TOY-FAMILY-1", &contract_d.0)),
                Vec::new(),
                vec![11, 22, 33],
                vec![0, 1],
                None,
            ) {
                Ok(info) => {
                    if let Some(p) = canary_out
                        && let Ok(b) = info.canary_digests.to_p8_bytes()
                    {
                        let _ = fs::write(p, b);
                    }
                    let v = Value::object([
                        ("campaign", info.campaign_id.0.to_value()),
                        ("contract", info.contract.0.to_value()),
                        ("entries", Value::Int(i128::from(info.head.entries))),
                        ("principals_digest", info.principals_digest.to_value()),
                        ("root", info.head.root.0.to_value()),
                    ]);
                    if let Ok(b) = canonical::encode(&v)
                        && let Ok(s) = String::from_utf8(b)
                    {
                        println!("{s}");
                    }
                    ExitCode::SUCCESS
                }
                Err(r) => emit_refusal(&r),
            }
        }
        "close" => {
            let Some(camp_hex) = rest.first() else {
                eprintln!("fforest-sealer campaign close: requires <campaign-64-hex>");
                return ExitCode::from(2);
            };
            let Ok(camp_d) = Digest32::from_hex_full(camp_hex) else {
                eprintln!("fforest-sealer campaign close: invalid 64-hex campaign id");
                return ExitCode::from(2);
            };
            let mut export_dir: Option<PathBuf> = None;
            let mut i = 1;
            while i < rest.len() {
                if rest[i] == "--export-replay-dir" {
                    i += 1;
                    export_dir = rest.get(i).map(PathBuf::from);
                }
                i += 1;
            }
            match svc.close_campaign(CampaignId(camp_d), export_dir.as_deref()) {
                Ok(info) => {
                    let v = Value::object([
                        ("campaign", info.campaign_id.0.to_value()),
                        ("entries", Value::Int(i128::from(info.head.entries))),
                        ("retired_seed", info.retired_seed.to_value()),
                        ("root", info.head.root.0.to_value()),
                    ]);
                    if let Ok(b) = canonical::encode(&v)
                        && let Ok(s) = String::from_utf8(b)
                    {
                        println!("{s}");
                    }
                    ExitCode::SUCCESS
                }
                Err(r) => emit_refusal(&r),
            }
        }
        other => {
            eprintln!("fforest-sealer campaign: unknown action `{other}`");
            ExitCode::from(2)
        }
    }
}

fn run_client(args: &[String]) -> ExitCode {
    let Some(action) = args.first().map(String::as_str) else {
        eprintln!("fforest-sealer client: expected subcommand");
        return ExitCode::from(2);
    };
    let (layout, rest) = match parse_layout_flags(&args[1..]) {
        Ok(v) => v,
        Err(msg) => {
            eprintln!("fforest-sealer client: {msg}");
            return ExitCode::from(2);
        }
    };
    let client = SealerClient::new(layout.clone());

    match action {
        "probe" => {
            let p = probe_sealer(&layout);
            let details: Vec<Value> = p
                .details
                .iter()
                .map(|c| {
                    Value::object([
                        ("passed", Value::Bool(c.passed)),
                        ("predicate", Value::str(c.predicate)),
                        ("summary", Value::str(&c.summary)),
                    ])
                })
                .collect();
            let v = Value::object([
                ("details", Value::Array(details)),
                ("since", p.since.to_value()),
                ("state", Value::str(p.status.as_str())),
            ]);
            if let Ok(b) = canonical::encode(&v)
                && let Ok(s) = String::from_utf8(b)
            {
                println!("{s}");
            }
            ExitCode::SUCCESS
        }
        "status" => {
            let Some(camp_d) = rest.first().and_then(|s| Digest32::from_hex_full(s).ok()) else {
                return emit_refusal(&Refusal::at(REF_110, "sealer.client.status.campaign").expect("110"));
            };
            match client.status(CampaignId(camp_d)) {
                Ok(h) => {
                    let v = Value::object([
                        ("entries", Value::Int(i128::from(h.entries))),
                        ("root", h.root.0.to_value()),
                    ]);
                    if let Ok(b) = canonical::encode(&v)
                        && let Ok(s) = String::from_utf8(b)
                    {
                        println!("{s}");
                    }
                    ExitCode::SUCCESS
                }
                Err(r) => emit_refusal(&r),
            }
        }
        "estimate" => {
            if rest.len() < 3 {
                return emit_refusal(&Refusal::at(REF_110, "sealer.client.estimate.args").expect("110"));
            }
            let (Ok(camp), Ok(contract), Ok(cand)) = (
                Digest32::from_hex_full(&rest[0]),
                Digest32::from_hex_full(&rest[1]),
                Digest32::from_hex_full(&rest[2]),
            ) else {
                return emit_refusal(&Refusal::at(REF_110, "sealer.client.estimate.hex").expect("110"));
            };
            let budget = parse_budget_flags(&rest[3..]);
            let est = EstimateRequest {
                campaign: CampaignId(camp),
                index: 1,
                candidate: fforest_core::ids::PolicyDigest(cand),
                budget,
                contract: TaskContractDigest(contract),
                tighten: None,
            };
            match client.estimate(&est) {
                Ok(q) => {
                    let v = Value::object([
                        ("expires_at", q.expires_at.to_value()),
                        ("head", q.head.0.to_value()),
                        ("index", Value::Int(i128::from(q.index))),
                        ("quote_id", q.id.0.to_value()),
                        ("request", q.request.to_value()),
                    ]);
                    if let Ok(b) = canonical::encode(&v)
                        && let Ok(s) = String::from_utf8(b)
                    {
                        println!("{s}");
                    }
                    ExitCode::SUCCESS
                }
                Err(r) => emit_refusal(&r),
            }
        }
        "commit" => {
            if rest.len() < 5 {
                return emit_refusal(&Refusal::at(REF_110, "sealer.client.commit.args").expect("110"));
            }
            let (Ok(camp), Ok(contract), Ok(cand), Ok(quote_d), Ok(index)) = (
                Digest32::from_hex_full(&rest[0]),
                Digest32::from_hex_full(&rest[1]),
                Digest32::from_hex_full(&rest[2]),
                Digest32::from_hex_full(&rest[3]),
                rest[4].parse::<u32>(),
            ) else {
                return emit_refusal(&Refusal::at(REF_110, "sealer.client.commit.hex").expect("110"));
            };
            let budget = parse_budget_flags(&rest[5..]);
            let creq = ConfirmationRequest {
                campaign: CampaignId(camp),
                index,
                candidate: fforest_core::ids::PolicyDigest(cand),
                budget,
                quote: QuoteId(quote_d),
                contract: TaskContractDigest(contract),
                tighten: None,
            };
            match client.commit(&creq) {
                Ok(res) => {
                    let v = Value::object([
                        ("index", Value::Int(i128::from(res.index))),
                        ("job_id", Value::str(&res.job_id)),
                    ]);
                    if let Ok(b) = canonical::encode(&v)
                        && let Ok(s) = String::from_utf8(b)
                    {
                        println!("{s}");
                    }
                    ExitCode::SUCCESS
                }
                Err(r) => emit_refusal(&r),
            }
        }
        "receipt" => {
            let Some(req_d) = rest.first().and_then(|s| Digest32::from_hex_full(s).ok()) else {
                return emit_refusal(&Refusal::at(REF_110, "sealer.client.receipt.digest").expect("110"));
            };
            match client.receipt(req_d) {
                Ok(rec) => {
                    let v = Value::object([
                        ("index", Value::Int(i128::from(rec.core.index))),
                        ("released_at", rec.sealer.released_at.to_value()),
                        ("request", rec.core.request.to_value()),
                        ("sealed_detail", rec.core.sealed_detail.to_value()),
                        ("transcript", rec.transcript.0.to_value()),
                    ]);
                    if let Ok(b) = canonical::encode(&v)
                        && let Ok(s) = String::from_utf8(b)
                    {
                        println!("{s}");
                    }
                    ExitCode::SUCCESS
                }
                Err(r) => emit_refusal(&r),
            }
        }
        "mill-key" => {
            let mut custody_root: Option<PathBuf> = None;
            let mut wedge: Option<String> = None;
            let mut as_of_us: Option<i64> = None;
            let mut i = 0;
            while i < rest.len() {
                match rest[i].as_str() {
                    "--custody-root" => {
                        i += 1;
                        custody_root = rest.get(i).map(PathBuf::from);
                    }
                    "--wedge" => {
                        i += 1;
                        wedge = rest.get(i).cloned();
                    }
                    "--as-of-us" => {
                        i += 1;
                        as_of_us = rest.get(i).and_then(|s| s.parse::<i64>().ok());
                    }
                    _ => {}
                }
                i += 1;
            }
            let (Some(root), Some(wedge), Some(us)) = (custody_root, wedge, as_of_us) else {
                return emit_refusal(&Refusal::at(REF_110, "sealer.client.mill_key.args").expect("110"));
            };
            let scope = MillScope {
                wedge,
                as_of: ForestTime::from_micros(us),
            };
            match request_mill_key(&layout, &root, &scope) {
                Ok(path) => {
                    println!("{}", path.display());
                    ExitCode::SUCCESS
                }
                Err(r) => emit_refusal(&r),
            }
        }
        other => {
            eprintln!("fforest-sealer client: unknown action `{other}`");
            ExitCode::from(2)
        }
    }
}

fn parse_budget_flags(args: &[String]) -> Budget {
    let mut b = Budget {
        core_s: 60,
        clusters: 4,
        live_calls: 0,
        mem_mib: 128,
    };
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--core-s" => {
                i += 1;
                if let Some(v) = args.get(i).and_then(|s| s.parse::<u64>().ok()) {
                    b.core_s = v;
                }
            }
            "--clusters" => {
                i += 1;
                if let Some(v) = args.get(i).and_then(|s| s.parse::<u32>().ok()) {
                    b.clusters = v;
                }
            }
            "--mem-mib" => {
                i += 1;
                if let Some(v) = args.get(i).and_then(|s| s.parse::<u32>().ok()) {
                    b.mem_mib = v;
                }
            }
            _ => {}
        }
        i += 1;
    }
    b
}

fn parse_hex_16(hex: &str) -> Result<[u8; 16], String> {
    if hex.len() != 32 {
        return Err("expected 32 lowercase hex characters".to_owned());
    }
    let mut out = [0u8; 16];
    for (i, slot) in out.iter_mut().enumerate() {
        *slot = u8::from_str_radix(&hex[i * 2..i * 2 + 2], 16)
            .map_err(|_| "invalid hex character".to_owned())?;
    }
    Ok(out)
}

fn run_millkey_fixture(args: &[String]) -> ExitCode {
    let mut custody_root: Option<PathBuf> = None;
    let mut wedge: Option<String> = None;
    let mut as_of_us: Option<i64> = None;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--custody-root" => {
                i += 1;
                custody_root = args.get(i).map(PathBuf::from);
            }
            "--wedge" => {
                i += 1;
                wedge = args.get(i).cloned();
            }
            "--as-of-us" => {
                i += 1;
                as_of_us = args.get(i).and_then(|s| s.parse::<i64>().ok());
            }
            other => {
                eprintln!("fforest-sealer millkey-fixture: unknown option `{other}`");
                return ExitCode::from(2);
            }
        }
        i += 1;
    }

    let (Some(root), Some(wedge), Some(as_of_us)) = (custody_root, wedge, as_of_us) else {
        eprintln!("fforest-sealer millkey-fixture: --custody-root, --wedge, --as-of-us required");
        return ExitCode::from(2);
    };

    let scope = MillScope {
        wedge,
        as_of: ForestTime::from_micros(as_of_us),
    };
    let sd = match scope_digest(&scope) {
        Ok(d) => d,
        Err(r) => return emit_refusal(&r),
    };
    let seed_root = [
        0x10, 0x21, 0x32, 0x43, 0x54, 0x65, 0x76, 0x87, 0x98, 0xa9, 0xba, 0xcb, 0xdc, 0xed, 0xfe,
        0x0f,
    ];
    let rk = derive_rank_key(&seed_root, sd);
    let key = MillRankKey {
        rank_key: rk,
        haul_cells: vec![CellId {
            tile: TileId { y: 31, x: -94 },
            row: 12,
            col: 34,
        }],
    };
    let bytes = match encode_mill_rank_key(&key) {
        Ok(b) => b,
        Err(r) => return emit_refusal(&r),
    };
    match write_custody(&root, sd, &bytes) {
        Ok(path) => {
            println!("{}", path.display());
            ExitCode::SUCCESS
        }
        Err(r) => emit_refusal(&r),
    }
}

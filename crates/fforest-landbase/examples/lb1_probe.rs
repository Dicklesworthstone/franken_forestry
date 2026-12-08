//! Deterministic CLI probe for `BD-121` (`e2e/landbase_fmt_lb1.sh`).
//!
//! Supports all 11 `BD-121` E2E steps plus `dump_golden` (prints exact hex of `lb1_min.bin`,
//! `lb1_min.root.hex`, and `lb1_min_amended.bin`).

#[path = "../tests/common/mod.rs"]
mod common;

use std::io::{self, Read};
use std::process::ExitCode;

use common::{
    build_lb1_min_amended_sealed, build_lb1_min_artifact, build_lb1_min_sealed,
    locate_table_slice, reseal_table_digest,
};
use fforest_core::ids::{CellId, Digest32, LandbaseId, SmzId, TileId};
use fforest_landbase::{CoverageAtom, FaceId, TABLE_KEYS, decode, encode, root};

fn to_hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        use std::fmt::Write;
        let _ = write!(&mut s, "{b:02x}");
    }
    s
}

const GOLDEN_BIN: &[u8] = include_bytes!("../tests/golden/fmt_lb1/lb1_min.bin");
const GOLDEN_ROOT_HEX: &str = include_str!("../tests/golden/fmt_lb1/lb1_min.root.hex");

fn main() -> ExitCode {
    let mut input = String::new();
    if io::stdin().read_to_string(&mut input).is_err() {
        eprintln!("failed to read step from stdin");
        return ExitCode::from(2);
    }
    let step = input.trim();
    if step.is_empty() {
        eprintln!("usage: printf '<step>\\n' | lb1_probe");
        return ExitCode::from(2);
    }

    match step {
        "dump_golden" => {
            let base = build_lb1_min_sealed();
            let amended = build_lb1_min_amended_sealed();
            println!("ROOT:{}", base.id.0.to_hex());
            println!("BASE_HEX:{}", to_hex(&base.bytes));
            println!("AMENDED_HEX:{}", to_hex(&amended.bytes));
        }
        "atom_fixed_width" => {
            let tile = TileId { y: 0, x: 0 };
            let atom = CoverageAtom {
                cell: CellId { tile, row: 513, col: 7 },
                idx: 2,
                slots: [1, 0, 3, 0, 0, 0x0102_0304],
                area_cm2: 8_999_985,
            };
            let row = atom.encode_row().expect("encode_row");
            let hex = to_hex(&row);
            println!("{hex}");
            if hex != "01020700020000000100000000000000030000000000000000000000040302013154890000000000" {
                return ExitCode::from(8);
            }
        }
        "golden_roundtrip" => {
            let id = LandbaseId(Digest32::from_hex_full(GOLDEN_ROOT_HEX.trim()).expect("valid root hex"));
            let decoded = decode(GOLDEN_BIN, Some(id)).expect("decode golden");
            let re = encode(&decoded).expect("reencode golden");
            if re.bytes != GOLDEN_BIN {
                eprintln!("roundtrip mismatch: {} vs {}", re.bytes.len(), GOLDEN_BIN.len());
                return ExitCode::from(8);
            }
            println!("{{\"bytes\":{},\"identical\":true}}", re.bytes.len());
        }
        "golden_root" => {
            let expected = GOLDEN_ROOT_HEX.trim();
            let decoded = decode(GOLDEN_BIN, None).expect("decode golden");
            let got = root(&decoded).0.to_hex();
            println!("{got}");
            if got != expected {
                return ExitCode::from(8);
            }
        }
        "overlap_kat" => {
            let sealed = build_lb1_min_sealed();
            let decoded = decode(&sealed.bytes, Some(sealed.id)).expect("decode");
            let a = SmzId::new("A").unwrap();
            let b = SmzId::new("B").unwrap();
            let atoms = &decoded.tables.atoms[0].atoms;
            let dict = &decoded.tables.dict_smz;
            let area_a: u64 = atoms
                .iter()
                .filter(|at| dict[at.slots[2] as usize].contains(&a))
                .map(|at| u64::from(at.area_cm2))
                .sum();
            let area_b: u64 = atoms
                .iter()
                .filter(|at| dict[at.slots[2] as usize].contains(&b))
                .map(|at| u64::from(at.area_cm2))
                .sum();
            let area_u: u64 = atoms
                .iter()
                .filter(|at| {
                    let s = &dict[at.slots[2] as usize];
                    s.contains(&a) || s.contains(&b)
                })
                .map(|at| u64::from(at.area_cm2))
                .sum();
            println!("{{\"A\":{area_a},\"B\":{area_b},\"A|B\":{area_u}}}");
            if (area_a, area_b, area_u) != (10, 10, 15) {
                return ExitCode::from(8);
            }
        }
        "same_tuple_faces" => {
            let sealed = build_lb1_min_sealed();
            let decoded = decode(&sealed.bytes, Some(sealed.id)).expect("decode");
            let c1 = CellId {
                tile: TileId { y: 0, x: 0 },
                row: 0,
                col: 1,
            };
            let rows: Vec<_> = decoded.tables.atoms[0]
                .atoms
                .iter()
                .filter(|a| a.cell == c1)
                .collect();
            let f0 = FaceId::new(rows[0].cell, rows[0].idx).unwrap();
            let f1 = FaceId::new(rows[1].cell, rows[1].idx).unwrap();
            println!(
                "{{\"rows\":{},\"distinct_faces\":{}}}",
                rows.len(),
                if f0 != f1 { 2 } else { 1 }
            );
            if rows.len() != 2 || f0 == f1 {
                return ExitCode::from(8);
            }
        }
        "truncated" => {
            let sealed = build_lb1_min_sealed();
            let err = decode(&sealed.bytes[..sealed.bytes.len() - 1], None).unwrap_err();
            println!("{{\"code\":{},\"exit\":{}}}", err.code().0, err.exit().0);
            return ExitCode::from(err.exit().0);
        }
        "unordered" => {
            let mut sealed = build_lb1_min_sealed();
            let (_, abs_off, _) = locate_table_slice(&sealed.bytes, "areas");
            let r0 = abs_off + 6;
            let r1 = r0 + 44;
            let mut tmp = [0u8; 44];
            tmp.copy_from_slice(&sealed.bytes[r0..r1]);
            sealed.bytes.copy_within(r1..r1 + 44, r0);
            sealed.bytes[r1..r1 + 44].copy_from_slice(&tmp);
            let heap = r1 + 44 + 12;
            let mut htmp = [0u8; 2];
            htmp.copy_from_slice(&sealed.bytes[heap..heap + 2]);
            sealed.bytes.copy_within(heap + 2..heap + 4, heap);
            sealed.bytes[heap + 2..heap + 4].copy_from_slice(&htmp);
            let nr = reseal_table_digest(&mut sealed.bytes, "areas");
            let err = decode(&sealed.bytes, Some(nr)).unwrap_err();
            println!("{{\"code\":{},\"exit\":{}}}", err.code().0, err.exit().0);
            return ExitCode::from(err.exit().0);
        }
        "missealed" => {
            let mut sealed = build_lb1_min_sealed();
            let (_, abs_off, _) = locate_table_slice(&sealed.bytes, "tile_sums");
            sealed.bytes[abs_off + 6 + 8] ^= 0x01;
            let err = decode(&sealed.bytes, Some(sealed.id)).unwrap_err();
            println!("{{\"code\":{},\"exit\":{}}}", err.code().0, err.exit().0);
            return ExitCode::from(err.exit().0);
        }
        "amendment_trailer" => {
            let base = build_lb1_min_sealed();
            let amended = build_lb1_min_amended_sealed();
            let unchanged = base.id == amended.id;
            println!(
                "{{\"root_unchanged\":{},\"root\":\"{}\"}}",
                unchanged,
                base.id.0.to_hex()
            );
            if !unchanged {
                return ExitCode::from(8);
            }
        }
        "faceid_overflow" => {
            let mut a = build_lb1_min_artifact();
            a.tables.atoms[0].atoms[0].idx = 4096;
            let err = encode(&a).unwrap_err();
            println!("{{\"code\":{},\"exit\":{}}}", err.code().0, err.exit().0);
            return ExitCode::from(err.exit().0);
        }
        "table_keys" => {
            println!("{}", TABLE_KEYS.join(","));
        }
        other => {
            eprintln!("unknown step: {other}");
            return ExitCode::from(2);
        }
    }
    ExitCode::SUCCESS
}

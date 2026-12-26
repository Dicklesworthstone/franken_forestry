//! Pure bytes-in probe for `fforest-geo::{raster, cog}` (`BD-134`).
//! ZERO filesystem, clock, or process access (Layer V `fforest-geo` discipline).
//!
//! Reads `<step>` from the first CLI argument (or stdin line 1) and optional GeoTIFF bytes from
//! stdin, exercising `open`, `read_window`, `check_declared_crs` (132), `check_declared_vertical`
//! (157), `outside_subset_refused` (158), `resample_nearest`, and `resample_area_weighted`.

use std::io::{self, Read};
use std::process::ExitCode;

use fforest_core::ids::Digest32;
use fforest_core::refusal::Refusal;
use fforest_core::units::Ratio;
use fforest_geo::cog;
use fforest_geo::raster::{
    Band, GeoKeys, LayerKind, Layout, LevelInfo, Resample, Resampled, SampleKind, TargetGrid,
    ToSourcePixel, check_declared_crs, check_declared_vertical, open, resample,
};

struct AffinePx {
    scale_mm: f64,
    offset_px: [f64; 2],
}

impl ToSourcePixel for AffinePx {
    fn map(&self, x_mm: i64, y_mm: i64) -> Result<[f64; 2], Refusal> {
        Ok([
            (x_mm as f64) / self.scale_mm + self.offset_px[0],
            (y_mm as f64) / self.scale_mm + self.offset_px[1],
        ])
    }
}

fn synthetic_level(w: u32, h: u32, kind: SampleKind) -> LevelInfo {
    LevelInfo {
        width: w,
        height: h,
        samples: 1,
        kind,
        compression: 1,
        predictor: 1,
        layout: Layout::Strips { rows_per_strip: h },
        origin: [0.0, 0.0],
        pixel_size: [1.0, -1.0],
        nodata: None,
    }
}

fn main() -> ExitCode {
    let mut args = std::env::args().skip(1);
    let step = match args.next() {
        Some(s) => s,
        None => {
            eprintln!("usage: geo_cog_probe <decode_stdin|overviews_stdin|nodata_stdin|outside_subset_refused|crs_mismatch_refused|vertical_mismatch_refused|resample_nearest|resample_area_weighted>");
            return ExitCode::from(2);
        }
    };

    match step.as_str() {
        "decode_stdin" => {
            let mut buf = Vec::new();
            if io::stdin().read_to_end(&mut buf).is_err() {
                eprintln!("failed to read stdin");
                return ExitCode::from(2);
            }
            match open(&buf).and_then(|t| t.canonical_pixel_dump_digest()) {
                Ok(dig) => {
                    println!("{}", dig.to_hex());
                    ExitCode::SUCCESS
                }
                Err(err) => {
                    eprintln!("{} {}", err.code(), err.what());
                    ExitCode::from(err.exit().0)
                }
            }
        }
        "overviews_stdin" => {
            let mut buf = Vec::new();
            if io::stdin().read_to_end(&mut buf).is_err() {
                eprintln!("failed to read stdin");
                return ExitCode::from(2);
            }
            match open(&buf) {
                Ok(tiff) => {
                    let lvls = cog::levels(&tiff);
                    let sizes: Vec<String> = lvls
                        .iter()
                        .map(|l| format!("{}x{}", l.width, l.height))
                        .collect();
                    println!("levels={} sizes={}", lvls.len(), sizes.join(","));
                    ExitCode::SUCCESS
                }
                Err(err) => {
                    eprintln!("{} {}", err.code(), err.what());
                    ExitCode::from(err.exit().0)
                }
            }
        }
        "nodata_stdin" => {
            let mut buf = Vec::new();
            if io::stdin().read_to_end(&mut buf).is_err() {
                eprintln!("failed to read stdin");
                return ExitCode::from(2);
            }
            match open(&buf).and_then(|t| {
                let l0 = &t.levels()[0];
                t.read_window(0, 0, 0, l0.width, l0.height)
            }) {
                Ok(band) => {
                    println!("absent={}", band.absent_count());
                    ExitCode::SUCCESS
                }
                Err(err) => {
                    eprintln!("{} {}", err.code(), err.what());
                    ExitCode::from(err.exit().0)
                }
            }
        }
        "outside_subset_refused" => {
            // BigTIFF header (magic 43) must refuse FFOREST-REF-158 (exit 3).
            let bigtiff = [b'I', b'I', 43, 0, 8, 0, 0, 0, 16, 0, 0, 0, 0, 0, 0, 0];
            match open(&bigtiff) {
                Ok(_) => {
                    eprintln!("unexpected success on BigTIFF");
                    ExitCode::from(1)
                }
                Err(err) => {
                    eprintln!("{} {}", err.code(), err.what());
                    ExitCode::from(err.exit().0)
                }
            }
        }
        "crs_mismatch_refused" => {
            let gk = GeoKeys {
                projected: Some(3005),
                ..GeoKeys::default()
            };
            match check_declared_crs(&gk, 5070) {
                Ok(()) => ExitCode::from(1),
                Err(err) => {
                    eprintln!("{} {}", err.code(), err.what());
                    ExitCode::from(err.exit().0)
                }
            }
        }
        "vertical_mismatch_refused" => {
            let gk = GeoKeys {
                vertical_cs: Some(6647),
                vertical_units: Some(9001),
                ..GeoKeys::default()
            };
            match check_declared_vertical(&gk, 5703, 9001) {
                Ok(()) => ExitCode::from(1),
                Err(err) => {
                    eprintln!("{} {}", err.code(), err.what());
                    ExitCode::from(err.exit().0)
                }
            }
        }
        "resample_nearest" => {
            let src = Band::U16(vec![Some(101), Some(205), None, Some(309)]);
            let info = synthetic_level(2, 2, SampleKind::U16);
            let target = TargetGrid {
                cell_mm: 1000,
                origin_mm: [0, 0],
                rows: 2,
                cols: 2,
                segmentation_mm: 1000,
            };
            let map = AffinePx {
                scale_mm: 1000.0,
                offset_px: [0.0, 0.0],
            };
            match resample(
                &src,
                &info,
                &target,
                &map,
                Resample::Nearest,
                LayerKind::Categorical,
            ) {
                Ok(Resampled::Categorical(cells)) => {
                    let mut payload = Vec::new();
                    for cell in cells {
                        match cell {
                            None => payload.push(0),
                            Some(pairs) => {
                                payload.push(1);
                                for (c, r) in pairs {
                                    payload.extend_from_slice(&c.to_le_bytes());
                                    payload.extend_from_slice(r.to_string().as_bytes());
                                }
                            }
                        }
                    }
                    let dig = Digest32::derive("BD-134/probe-nearest", &payload);
                    println!("{}", dig.to_hex());
                    ExitCode::SUCCESS
                }
                Ok(_) => ExitCode::from(1),
                Err(err) => {
                    eprintln!("{} {}", err.code(), err.what());
                    ExitCode::from(err.exit().0)
                }
            }
        }
        "resample_area_weighted" => {
            let src = Band::F64(vec![Some(10.0), Some(20.0), Some(30.0), Some(40.0)]);
            let info = synthetic_level(2, 2, SampleKind::F64);
            let target = TargetGrid {
                cell_mm: 1000,
                origin_mm: [0, 0],
                rows: 1,
                cols: 1,
                segmentation_mm: 500,
            };
            let map = AffinePx {
                scale_mm: 1000.0,
                offset_px: [0.5, 0.5],
            };
            match resample(
                &src,
                &info,
                &target,
                &map,
                Resample::AreaWeighted,
                LayerKind::Continuous,
            ) {
                Ok(Resampled::Continuous(cells)) => {
                    if let Some((mean, Ratio::ONE)) = cells[0] {
                        println!("mean={mean:.6} present=1/1");
                        ExitCode::SUCCESS
                    } else {
                        eprintln!("unexpected cell {:?}", cells[0]);
                        ExitCode::from(1)
                    }
                }
                Ok(_) => ExitCode::from(1),
                Err(err) => {
                    eprintln!("{} {}", err.code(), err.what());
                    ExitCode::from(err.exit().0)
                }
            }
        }
        other => {
            eprintln!("unknown step: {other}");
            ExitCode::from(2)
        }
    }
}

//! Owned minimal GeoTIFF/COG reader (`BD-134`, ADR-LB-06, Layer V, asupersync-free, std-only).
//!
//! Decodes Classic TIFF (`II`/`MM`, magic 42) strips and tiles, Compression 1 (None), 5 (TIFF
//! LZW), 8 / 32946 (zlib DEFLATE + Adler-32), and 32773 (PackBits), Predictors 1 / 2 / 3,
//! SampleFormat 1 / 2 / 3 at 8/16/32/64-bit, GeoKeys with declared CRS (132) and vertical (157)
//! checks, strict nodata (`None`, never `0`), COG overviews, and `Nearest` / `AreaWeighted`
//! resampling. Inputs outside the subset or structurally malformed refuse `FFOREST-REF-158`
//! (exit 3) with no partial output.

mod decode;
mod geokeys;
pub mod lcms;
mod resample;
pub mod terrain;
#[cfg(test)]
pub(crate) mod tests;

use std::collections::BTreeSet;

use fforest_core::ids::Digest32;
use fforest_core::refusal::{REF_158, Refusal};

pub use geokeys::{GeoKeys, KeyValue, RasterType, check_declared_crs, check_declared_vertical};
pub use lcms::{
    LCMS_MIN_PATCH_PIXELS, LcmsExtraction, LcmsPatchRecord, LcmsTileGrid, lcms_fast_loss_patches,
    lcms_fast_loss_patches_detailed,
};
pub use resample::{
    LayerKind, Resample, Resampled, TargetGrid, ToSourcePixel, resample, resampling_for,
};

const PIXEL_DUMP_DOMAIN: &str = "FFOREST-GEO-PIXEL-DUMP-1";

// TIFF 6.0 & OGC GeoTIFF 1.1 tag numbers.
const TAG_NEW_SUBFILE_TYPE: u16 = 254;
const TAG_IMAGE_WIDTH: u16 = 256;
const TAG_IMAGE_LENGTH: u16 = 257;
const TAG_BITS_PER_SAMPLE: u16 = 258;
const TAG_COMPRESSION: u16 = 259;
const TAG_PHOTOMETRIC: u16 = 262;
const TAG_STRIP_OFFSETS: u16 = 273;
const TAG_SAMPLES_PER_PIXEL: u16 = 277;
const TAG_ROWS_PER_STRIP: u16 = 278;
const TAG_STRIP_BYTE_COUNTS: u16 = 279;
const TAG_PLANAR_CONFIG: u16 = 284;
const TAG_PREDICTOR: u16 = 317;
const TAG_TILE_WIDTH: u16 = 322;
const TAG_TILE_LENGTH: u16 = 323;
const TAG_TILE_OFFSETS: u16 = 324;
const TAG_TILE_BYTE_COUNTS: u16 = 325;
const TAG_SAMPLE_FORMAT: u16 = 339;
const TAG_MODEL_PIXEL_SCALE: u16 = 33550;
const TAG_MODEL_TIEPOINT: u16 = 33922;
const TAG_MODEL_TRANSFORMATION: u16 = 34264;
const TAG_GEO_KEY_DIRECTORY: u16 = 34735;
const TAG_GEO_DOUBLE_PARAMS: u16 = 34736;
const TAG_GEO_ASCII_PARAMS: u16 = 34737;
const TAG_GDAL_NODATA: u16 = 42113;

fn ref_158(locator: &str) -> Refusal {
    Refusal::at(REF_158, locator).expect("registered REF_158")
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ByteOrder {
    Little,
    Big,
}

impl ByteOrder {
    pub(crate) fn read_u16(self, b: &[u8]) -> u16 {
        let arr = [b[0], b[1]];
        match self {
            Self::Little => u16::from_le_bytes(arr),
            Self::Big => u16::from_be_bytes(arr),
        }
    }

    pub(crate) fn read_u32(self, b: &[u8]) -> u32 {
        let arr = [b[0], b[1], b[2], b[3]];
        match self {
            Self::Little => u32::from_le_bytes(arr),
            Self::Big => u32::from_be_bytes(arr),
        }
    }

    pub(crate) fn read_u64(self, b: &[u8]) -> u64 {
        let arr = [b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7]];
        match self {
            Self::Little => u64::from_le_bytes(arr),
            Self::Big => u64::from_be_bytes(arr),
        }
    }

    pub(crate) fn read_f32(self, b: &[u8]) -> f32 {
        f32::from_bits(self.read_u32(b))
    }

    pub(crate) fn read_f64(self, b: &[u8]) -> f64 {
        f64::from_bits(self.read_u64(b))
    }

    pub(crate) fn write_u16(self, v: u16, dst: &mut [u8]) {
        let bytes = match self {
            Self::Little => v.to_le_bytes(),
            Self::Big => v.to_be_bytes(),
        };
        dst.copy_from_slice(&bytes);
    }

    pub(crate) fn write_u32(self, v: u32, dst: &mut [u8]) {
        let bytes = match self {
            Self::Little => v.to_le_bytes(),
            Self::Big => v.to_be_bytes(),
        };
        dst.copy_from_slice(&bytes);
    }

    pub(crate) fn write_u64(self, v: u64, dst: &mut [u8]) {
        let bytes = match self {
            Self::Little => v.to_le_bytes(),
            Self::Big => v.to_be_bytes(),
        };
        dst.copy_from_slice(&bytes);
    }
}

/// Admitted TIFF sample type (`SampleFormat` 1/2/3 × `BitsPerSample` 8/16/32/64).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SampleKind {
    U8,
    U16,
    U32,
    U64,
    I8,
    I16,
    I32,
    I64,
    F32,
    F64,
}

impl SampleKind {
    pub const ALL: [Self; 10] = [
        Self::U8,
        Self::U16,
        Self::U32,
        Self::U64,
        Self::I8,
        Self::I16,
        Self::I32,
        Self::I64,
        Self::F32,
        Self::F64,
    ];

    pub const fn byte_width(self) -> usize {
        match self {
            Self::U8 | Self::I8 => 1,
            Self::U16 | Self::I16 => 2,
            Self::U32 | Self::I32 | Self::F32 => 4,
            Self::U64 | Self::I64 | Self::F64 => 8,
        }
    }

    fn from_tiff(sample_format: u16, bits_per_sample: u16) -> Result<Self, Refusal> {
        match (sample_format, bits_per_sample) {
            (1, 8) => Ok(Self::U8),
            (1, 16) => Ok(Self::U16),
            (1, 32) => Ok(Self::U32),
            (1, 64) => Ok(Self::U64),
            (2, 8) => Ok(Self::I8),
            (2, 16) => Ok(Self::I16),
            (2, 32) => Ok(Self::I32),
            (2, 64) => Ok(Self::I64),
            (3, 32) => Ok(Self::F32),
            (3, 64) => Ok(Self::F64),
            _ => Err(ref_158("geo.raster.sample_format_unsupported")),
        }
    }
}

/// Chunk layout of a TIFF IFD (`BD-134` Scope §4).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Layout {
    Strips { rows_per_strip: u32 },
    Tiles { width: u32, height: u32 },
}

/// Parsed `GDAL_NODATA` (tag 42113) sentinel matching the IFD's [`SampleKind`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum NoData {
    Unsigned(u64),
    Signed(i64),
    Float32(f32),
    Float64(f64),
    FloatNan,
}

impl NoData {
    fn parse(kind: SampleKind, raw: &str) -> Result<Self, Refusal> {
        let s = raw.trim().trim_end_matches('\0').trim();
        if s.is_empty() {
            return Err(ref_158("geo.raster.nodata.empty"));
        }
        match kind {
            SampleKind::U8 => s
                .parse::<u8>()
                .map(|v| Self::Unsigned(u64::from(v)))
                .map_err(|_| ref_158("geo.raster.nodata.u8")),
            SampleKind::U16 => s
                .parse::<u16>()
                .map(|v| Self::Unsigned(u64::from(v)))
                .map_err(|_| ref_158("geo.raster.nodata.u16")),
            SampleKind::U32 => s
                .parse::<u32>()
                .map(|v| Self::Unsigned(u64::from(v)))
                .map_err(|_| ref_158("geo.raster.nodata.u32")),
            SampleKind::U64 => s
                .parse::<u64>()
                .map(Self::Unsigned)
                .map_err(|_| ref_158("geo.raster.nodata.u64")),
            SampleKind::I8 => s
                .parse::<i8>()
                .map(|v| Self::Signed(i64::from(v)))
                .map_err(|_| ref_158("geo.raster.nodata.i8")),
            SampleKind::I16 => s
                .parse::<i16>()
                .map(|v| Self::Signed(i64::from(v)))
                .map_err(|_| ref_158("geo.raster.nodata.i16")),
            SampleKind::I32 => s
                .parse::<i32>()
                .map(|v| Self::Signed(i64::from(v)))
                .map_err(|_| ref_158("geo.raster.nodata.i32")),
            SampleKind::I64 => s
                .parse::<i64>()
                .map(Self::Signed)
                .map_err(|_| ref_158("geo.raster.nodata.i64")),
            SampleKind::F32 => {
                if s.eq_ignore_ascii_case("nan") {
                    Ok(Self::FloatNan)
                } else {
                    let v = s
                        .parse::<f32>()
                        .map_err(|_| ref_158("geo.raster.nodata.f32"))?;
                    if v.is_nan() {
                        Ok(Self::FloatNan)
                    } else if v.is_finite() {
                        Ok(Self::Float32(v))
                    } else {
                        Err(ref_158("geo.raster.nodata.f32_inf"))
                    }
                }
            }
            SampleKind::F64 => {
                if s.eq_ignore_ascii_case("nan") {
                    Ok(Self::FloatNan)
                } else {
                    let v = s
                        .parse::<f64>()
                        .map_err(|_| ref_158("geo.raster.nodata.f64"))?;
                    if v.is_nan() {
                        Ok(Self::FloatNan)
                    } else if v.is_finite() {
                        Ok(Self::Float64(v))
                    } else {
                        Err(ref_158("geo.raster.nodata.f64_inf"))
                    }
                }
            }
        }
    }
}

/// Metadata for one TIFF IFD level (level 0 native resolution, then COG overviews).
#[derive(Clone, Debug, PartialEq)]
pub struct LevelInfo {
    pub width: u32,
    pub height: u32,
    pub samples: u16,
    pub kind: SampleKind,
    pub compression: u16,
    pub predictor: u16,
    pub layout: Layout,
    pub origin: [f64; 2],
    pub pixel_size: [f64; 2],
    pub nodata: Option<NoData>,
}

/// Decoded pixel window in row-major order (`w * h * samples`).
/// Absent pixels (`GDAL_NODATA` or `NaN`) are strictly `None`, never `0`.
#[derive(Clone, Debug, PartialEq)]
pub enum Band {
    U8(Vec<Option<u8>>),
    U16(Vec<Option<u16>>),
    U32(Vec<Option<u32>>),
    U64(Vec<Option<u64>>),
    I8(Vec<Option<i8>>),
    I16(Vec<Option<i16>>),
    I32(Vec<Option<i32>>),
    I64(Vec<Option<i64>>),
    F32(Vec<Option<f32>>),
    F64(Vec<Option<f64>>),
}

impl Band {
    pub fn len(&self) -> usize {
        match self {
            Self::U8(v) => v.len(),
            Self::U16(v) => v.len(),
            Self::U32(v) => v.len(),
            Self::U64(v) => v.len(),
            Self::I8(v) => v.len(),
            Self::I16(v) => v.len(),
            Self::I32(v) => v.len(),
            Self::I64(v) => v.len(),
            Self::F32(v) => v.len(),
            Self::F64(v) => v.len(),
        }
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Count absent (`None`) samples in this decoded window.
    pub fn absent_count(&self) -> usize {
        match self {
            Self::U8(v) => v.iter().filter(|x| x.is_none()).count(),
            Self::U16(v) => v.iter().filter(|x| x.is_none()).count(),
            Self::U32(v) => v.iter().filter(|x| x.is_none()).count(),
            Self::U64(v) => v.iter().filter(|x| x.is_none()).count(),
            Self::I8(v) => v.iter().filter(|x| x.is_none()).count(),
            Self::I16(v) => v.iter().filter(|x| x.is_none()).count(),
            Self::I32(v) => v.iter().filter(|x| x.is_none()).count(),
            Self::I64(v) => v.iter().filter(|x| x.is_none()).count(),
            Self::F32(v) => v.iter().filter(|x| x.is_none()).count(),
            Self::F64(v) => v.iter().filter(|x| x.is_none()).count(),
        }
    }

    pub(crate) fn get_f64(&self, idx: usize) -> Option<f64> {
        match self {
            Self::U8(v) => v.get(idx).copied().flatten().map(f64::from),
            Self::U16(v) => v.get(idx).copied().flatten().map(f64::from),
            Self::U32(v) => v.get(idx).copied().flatten().map(f64::from),
            Self::U64(v) => v.get(idx).copied().flatten().map(|x| x as f64),
            Self::I8(v) => v.get(idx).copied().flatten().map(f64::from),
            Self::I16(v) => v.get(idx).copied().flatten().map(f64::from),
            Self::I32(v) => v.get(idx).copied().flatten().map(f64::from),
            Self::I64(v) => v.get(idx).copied().flatten().map(|x| x as f64),
            Self::F32(v) => v.get(idx).copied().flatten().map(f64::from),
            Self::F64(v) => v.get(idx).copied().flatten(),
        }
    }

    pub(crate) fn get_categorical_i64(&self, idx: usize) -> Result<Option<i64>, Refusal> {
        match self {
            Self::U8(v) => Ok(v.get(idx).copied().flatten().map(i64::from)),
            Self::U16(v) => Ok(v.get(idx).copied().flatten().map(i64::from)),
            Self::U32(v) => Ok(v.get(idx).copied().flatten().map(i64::from)),
            Self::U64(v) => match v.get(idx).copied().flatten() {
                None => Ok(None),
                Some(x) => i64::try_from(x)
                    .map(Some)
                    .map_err(|_| ref_158("geo.raster.categorical.u64_overflow")),
            },
            Self::I8(v) => Ok(v.get(idx).copied().flatten().map(i64::from)),
            Self::I16(v) => Ok(v.get(idx).copied().flatten().map(i64::from)),
            Self::I32(v) => Ok(v.get(idx).copied().flatten().map(i64::from)),
            Self::I64(v) => Ok(v.get(idx).copied().flatten()),
            Self::F32(_) | Self::F64(_) => {
                Err(ref_158("geo.raster.categorical.float_band_unsupported"))
            }
        }
    }

    /// Append canonical little-endian pixel bytes plus a one-byte-per-sample present mask
    /// (`1` = present, `0` = absent with zero payload bytes) to `out` (`BD-134` Fixtures).
    pub fn append_canonical_dump(&self, out: &mut Vec<u8>) {
        match self {
            Self::U8(v) => {
                for opt in v {
                    match opt {
                        Some(x) => out.push(*x),
                        None => out.push(0),
                    }
                }
                for opt in v {
                    out.push(u8::from(opt.is_some()));
                }
            }
            Self::U16(v) => {
                for opt in v {
                    out.extend_from_slice(&opt.unwrap_or(0).to_le_bytes());
                }
                for opt in v {
                    out.push(u8::from(opt.is_some()));
                }
            }
            Self::U32(v) => {
                for opt in v {
                    out.extend_from_slice(&opt.unwrap_or(0).to_le_bytes());
                }
                for opt in v {
                    out.push(u8::from(opt.is_some()));
                }
            }
            Self::U64(v) => {
                for opt in v {
                    out.extend_from_slice(&opt.unwrap_or(0).to_le_bytes());
                }
                for opt in v {
                    out.push(u8::from(opt.is_some()));
                }
            }
            Self::I8(v) => {
                for opt in v {
                    out.extend_from_slice(&opt.unwrap_or(0).to_le_bytes());
                }
                for opt in v {
                    out.push(u8::from(opt.is_some()));
                }
            }
            Self::I16(v) => {
                for opt in v {
                    out.extend_from_slice(&opt.unwrap_or(0).to_le_bytes());
                }
                for opt in v {
                    out.push(u8::from(opt.is_some()));
                }
            }
            Self::I32(v) => {
                for opt in v {
                    out.extend_from_slice(&opt.unwrap_or(0).to_le_bytes());
                }
                for opt in v {
                    out.push(u8::from(opt.is_some()));
                }
            }
            Self::I64(v) => {
                for opt in v {
                    out.extend_from_slice(&opt.unwrap_or(0).to_le_bytes());
                }
                for opt in v {
                    out.push(u8::from(opt.is_some()));
                }
            }
            Self::F32(v) => {
                for opt in v {
                    let bits = opt.map_or(0u32, f32::to_bits);
                    out.extend_from_slice(&bits.to_le_bytes());
                }
                for opt in v {
                    out.push(u8::from(opt.is_some()));
                }
            }
            Self::F64(v) => {
                for opt in v {
                    let bits = opt.map_or(0u64, f64::to_bits);
                    out.extend_from_slice(&bits.to_le_bytes());
                }
                for opt in v {
                    out.push(u8::from(opt.is_some()));
                }
            }
        }
    }
}

#[derive(Clone, Debug)]
struct ChunkTable {
    offsets: Vec<u32>,
    byte_counts: Vec<u32>,
}

/// Borrowed Classic TIFF/GeoTIFF/COG container (`BD-134`, bytes in, zero filesystem access).
#[derive(Clone, Debug)]
pub struct Tiff<'a> {
    bytes: &'a [u8],
    byte_order: ByteOrder,
    levels: Vec<LevelInfo>,
    chunks: Vec<ChunkTable>,
    geokeys: GeoKeys,
}

/// Open a Classic GeoTIFF/COG from borrowed bytes (`BD-134` Scope §1–§13).
///
/// Validates header, IFD chain (with loop detection), tags, compression/predictor/sample-format
/// subset, georeferencing (rejecting rotation/shear), GeoKeys, nodata, chunk bounds, and overview
/// monotonicity up front. Refuses `FFOREST-REF-158` (exit 3) on any violation with no partial
/// output.
pub fn open(bytes: &[u8]) -> Result<Tiff<'_>, Refusal> {
    if bytes.len() < 8 {
        return Err(ref_158("geo.raster.header.too_short"));
    }
    let byte_order = match &bytes[0..2] {
        b"II" => ByteOrder::Little,
        b"MM" => ByteOrder::Big,
        _ => return Err(ref_158("geo.raster.header.byte_order")),
    };
    let magic = byte_order.read_u16(&bytes[2..4]);
    if magic != 42 {
        return Err(ref_158("geo.raster.header.not_classic_tiff_42"));
    }
    let first_ifd = byte_order.read_u32(&bytes[4..8]);
    if first_ifd == 0 {
        return Err(ref_158("geo.raster.header.zero_first_ifd"));
    }

    let mut visited = BTreeSet::new();
    let mut cur_off = first_ifd;
    let mut levels = Vec::new();
    let mut chunks = Vec::new();
    let mut level0_geokeys = GeoKeys::default();

    while cur_off != 0 {
        if !visited.insert(cur_off) {
            return Err(ref_158("geo.raster.ifd.loop_detected"));
        }
        let level_idx = levels.len();
        let (parsed_info, parsed_chunks, parsed_geokeys, next_ifd) =
            parse_ifd(bytes, byte_order, cur_off, level_idx, levels.first())?;
        if level_idx == 0 {
            level0_geokeys = parsed_geokeys;
        }
        levels.push(parsed_info);
        chunks.push(parsed_chunks);
        cur_off = next_ifd;
    }

    crate::cog::validate_overview_chain(&levels)?;

    Ok(Tiff {
        bytes,
        byte_order,
        levels,
        chunks,
        geokeys: level0_geokeys,
    })
}

impl<'a> Tiff<'a> {
    /// Full-resolution level 0 followed by reduced-resolution COG overviews in file order.
    pub fn levels(&self) -> &[LevelInfo] {
        &self.levels
    }

    /// Raw GeoKeys parsed from level 0 (`BD-134` Scope §8).
    pub fn geokeys(&self) -> &GeoKeys {
        &self.geokeys
    }

    /// Decode pixel window `[x0..x0+w, y0..y0+h)` at `level` into a row-major [`Band`].
    pub fn read_window(
        &self,
        level: usize,
        x0: u32,
        y0: u32,
        w: u32,
        h: u32,
    ) -> Result<Band, Refusal> {
        let info = self
            .levels
            .get(level)
            .ok_or_else(|| ref_158("geo.raster.read_window.level_oob"))?;
        let chunks = &self.chunks[level];
        let x1 = x0
            .checked_add(w)
            .ok_or_else(|| ref_158("geo.raster.read_window.x_overflow"))?;
        let y1 = y0
            .checked_add(h)
            .ok_or_else(|| ref_158("geo.raster.read_window.y_overflow"))?;
        if x1 > info.width || y1 > info.height {
            return Err(ref_158("geo.raster.read_window.bounds"));
        }

        let samples = usize::from(info.samples);
        let bps = info.kind.byte_width();
        let pixel_bytes = samples
            .checked_mul(bps)
            .ok_or_else(|| ref_158("geo.raster.read_window.pixel_bytes"))?;
        let out_row_bytes = (w as usize)
            .checked_mul(pixel_bytes)
            .ok_or_else(|| ref_158("geo.raster.read_window.out_row_bytes"))?;
        let total_out_bytes = out_row_bytes
            .checked_mul(h as usize)
            .ok_or_else(|| ref_158("geo.raster.read_window.out_bytes"))?;
        let mut raw_window = vec![0u8; total_out_bytes];

        if w > 0 && h > 0 {
            match info.layout {
                Layout::Strips { rows_per_strip } => {
                    let first_strip = y0 / rows_per_strip;
                    let last_strip = (y1 - 1) / rows_per_strip;
                    for s_idx in first_strip..=last_strip {
                        let strip_y0 = s_idx * rows_per_strip;
                        let strip_rows = (info.height - strip_y0).min(rows_per_strip);
                        let expected = (strip_rows as usize)
                            .checked_mul(info.width as usize)
                            .and_then(|n| n.checked_mul(pixel_bytes))
                            .ok_or_else(|| ref_158("geo.raster.read_window.strip_size"))?;
                        let slice = chunk_slice(self.bytes, chunks, s_idx as usize)?;
                        let mut decoded = decode::decompress(info.compression, slice, expected)?;
                        decode::undo_predictor(
                            info.predictor,
                            info.kind,
                            self.byte_order,
                            info.width as usize,
                            strip_rows as usize,
                            samples,
                            &mut decoded[..expected],
                        )?;
                        let copy_y0 = strip_y0.max(y0);
                        let copy_y1 = (strip_y0 + strip_rows).min(y1);
                        let src_row_bytes = (info.width as usize) * pixel_bytes;
                        for gy in copy_y0..copy_y1 {
                            let sy = (gy - strip_y0) as usize;
                            let dy = (gy - y0) as usize;
                            let src_start = sy * src_row_bytes + (x0 as usize) * pixel_bytes;
                            let dst_start = dy * out_row_bytes;
                            raw_window[dst_start..dst_start + out_row_bytes]
                                .copy_from_slice(&decoded[src_start..src_start + out_row_bytes]);
                        }
                    }
                }
                Layout::Tiles {
                    width: tile_w,
                    height: tile_h,
                } => {
                    let tiles_across = info.width.div_ceil(tile_w);
                    let tx0 = x0 / tile_w;
                    let tx1 = (x1 - 1) / tile_w;
                    let ty0 = y0 / tile_h;
                    let ty1 = (y1 - 1) / tile_h;
                    let expected = (tile_h as usize)
                        .checked_mul(tile_w as usize)
                        .and_then(|n| n.checked_mul(pixel_bytes))
                        .ok_or_else(|| ref_158("geo.raster.read_window.tile_size"))?;
                    let tile_row_bytes = (tile_w as usize) * pixel_bytes;

                    for ty in ty0..=ty1 {
                        for tx in tx0..=tx1 {
                            let t_idx = (ty * tiles_across + tx) as usize;
                            let slice = chunk_slice(self.bytes, chunks, t_idx)?;
                            let mut decoded =
                                decode::decompress(info.compression, slice, expected)?;
                            decode::undo_predictor(
                                info.predictor,
                                info.kind,
                                self.byte_order,
                                tile_w as usize,
                                tile_h as usize,
                                samples,
                                &mut decoded[..expected],
                            )?;
                            let tile_x0 = tx * tile_w;
                            let tile_y0 = ty * tile_h;
                            let valid_x1 = (tile_x0 + tile_w).min(info.width);
                            let valid_y1 = (tile_y0 + tile_h).min(info.height);
                            let copy_x0 = tile_x0.max(x0);
                            let copy_x1 = valid_x1.min(x1);
                            let copy_y0 = tile_y0.max(y0);
                            let copy_y1 = valid_y1.min(y1);
                            let span_bytes = ((copy_x1 - copy_x0) as usize) * pixel_bytes;
                            for gy in copy_y0..copy_y1 {
                                let sy = (gy - tile_y0) as usize;
                                let sx = (copy_x0 - tile_x0) as usize;
                                let dy = (gy - y0) as usize;
                                let dx = (copy_x0 - x0) as usize;
                                let src_start = sy * tile_row_bytes + sx * pixel_bytes;
                                let dst_start = dy * out_row_bytes + dx * pixel_bytes;
                                raw_window[dst_start..dst_start + span_bytes]
                                    .copy_from_slice(&decoded[src_start..src_start + span_bytes]);
                            }
                        }
                    }
                }
            }
        }

        Ok(bytes_to_band(
            &raw_window,
            info.kind,
            self.byte_order,
            info.nodata,
        ))
    }

    /// Compute the canonical pixel-dump BLAKE3 digest across all levels (`BD-134` Fixtures).
    pub fn canonical_pixel_dump_digest(&self) -> Result<Digest32, Refusal> {
        let mut dump = Vec::new();
        for (idx, lvl) in self.levels.iter().enumerate() {
            let band = self.read_window(idx, 0, 0, lvl.width, lvl.height)?;
            band.append_canonical_dump(&mut dump);
        }
        Ok(Digest32::derive(PIXEL_DUMP_DOMAIN, &dump))
    }
}

fn chunk_slice<'a>(bytes: &'a [u8], chunks: &ChunkTable, idx: usize) -> Result<&'a [u8], Refusal> {
    let off = *chunks
        .offsets
        .get(idx)
        .ok_or_else(|| ref_158("geo.raster.chunk.offset_oob"))? as usize;
    let cnt = *chunks
        .byte_counts
        .get(idx)
        .ok_or_else(|| ref_158("geo.raster.chunk.count_oob"))? as usize;
    let end = off
        .checked_add(cnt)
        .ok_or_else(|| ref_158("geo.raster.chunk.range_overflow"))?;
    bytes
        .get(off..end)
        .ok_or_else(|| ref_158("geo.raster.chunk.truncated"))
}

fn bytes_to_band(raw: &[u8], kind: SampleKind, bo: ByteOrder, nodata: Option<NoData>) -> Band {
    let bps = kind.byte_width();
    let count = raw.len() / bps;
    match kind {
        SampleKind::U8 => {
            let nd = match nodata {
                Some(NoData::Unsigned(v)) => Some(v as u8),
                _ => None,
            };
            let mut out = Vec::with_capacity(count);
            for &b in raw {
                out.push(if nd == Some(b) { None } else { Some(b) });
            }
            Band::U8(out)
        }
        SampleKind::U16 => {
            let nd = match nodata {
                Some(NoData::Unsigned(v)) => Some(v as u16),
                _ => None,
            };
            let mut out = Vec::with_capacity(count);
            for chunk in raw.as_chunks::<2>().0 {
                let v = bo.read_u16(chunk);
                out.push(if nd == Some(v) { None } else { Some(v) });
            }
            Band::U16(out)
        }
        SampleKind::U32 => {
            let nd = match nodata {
                Some(NoData::Unsigned(v)) => Some(v as u32),
                _ => None,
            };
            let mut out = Vec::with_capacity(count);
            for chunk in raw.as_chunks::<4>().0 {
                let v = bo.read_u32(chunk);
                out.push(if nd == Some(v) { None } else { Some(v) });
            }
            Band::U32(out)
        }
        SampleKind::U64 => {
            let nd = match nodata {
                Some(NoData::Unsigned(v)) => Some(v),
                _ => None,
            };
            let mut out = Vec::with_capacity(count);
            for chunk in raw.as_chunks::<8>().0 {
                let v = bo.read_u64(chunk);
                out.push(if nd == Some(v) { None } else { Some(v) });
            }
            Band::U64(out)
        }
        SampleKind::I8 => {
            let nd = match nodata {
                Some(NoData::Signed(v)) => Some(v as i8),
                _ => None,
            };
            let mut out = Vec::with_capacity(count);
            for &b in raw {
                let v = b as i8;
                out.push(if nd == Some(v) { None } else { Some(v) });
            }
            Band::I8(out)
        }
        SampleKind::I16 => {
            let nd = match nodata {
                Some(NoData::Signed(v)) => Some(v as i16),
                _ => None,
            };
            let mut out = Vec::with_capacity(count);
            for chunk in raw.as_chunks::<2>().0 {
                let v = bo.read_u16(chunk) as i16;
                out.push(if nd == Some(v) { None } else { Some(v) });
            }
            Band::I16(out)
        }
        SampleKind::I32 => {
            let nd = match nodata {
                Some(NoData::Signed(v)) => Some(v as i32),
                _ => None,
            };
            let mut out = Vec::with_capacity(count);
            for chunk in raw.as_chunks::<4>().0 {
                let v = bo.read_u32(chunk) as i32;
                out.push(if nd == Some(v) { None } else { Some(v) });
            }
            Band::I32(out)
        }
        SampleKind::I64 => {
            let nd = match nodata {
                Some(NoData::Signed(v)) => Some(v),
                _ => None,
            };
            let mut out = Vec::with_capacity(count);
            for chunk in raw.as_chunks::<8>().0 {
                let v = bo.read_u64(chunk) as i64;
                out.push(if nd == Some(v) { None } else { Some(v) });
            }
            Band::I64(out)
        }
        SampleKind::F32 => {
            let nd = match nodata {
                Some(NoData::Float32(v)) => Some(v),
                _ => None,
            };
            let mut out = Vec::with_capacity(count);
            for chunk in raw.as_chunks::<4>().0 {
                let v = bo.read_f32(chunk);
                if v.is_nan() || nd.is_some_and(|n| v == n) {
                    out.push(None);
                } else {
                    out.push(Some(v));
                }
            }
            Band::F32(out)
        }
        SampleKind::F64 => {
            let nd = match nodata {
                Some(NoData::Float64(v)) => Some(v),
                _ => None,
            };
            let mut out = Vec::with_capacity(count);
            for chunk in raw.as_chunks::<8>().0 {
                let v = bo.read_f64(chunk);
                if v.is_nan() || nd.is_some_and(|n| v == n) {
                    out.push(None);
                } else {
                    out.push(Some(v));
                }
            }
            Band::F64(out)
        }
    }
}

// ----------------------------------------------------------------------------- IFD parsing

struct RawEntry<'a> {
    field_type: u16,
    count: u32,
    raw_bytes: &'a [u8],
}

fn type_byte_size(field_type: u16) -> Option<usize> {
    match field_type {
        1 | 2 | 6 | 7 => Some(1),
        3 | 8 => Some(2),
        4 | 9 | 11 => Some(4),
        5 | 10 | 12 => Some(8),
        _ => None,
    }
}

impl<'a> RawEntry<'a> {
    fn as_u32_vec(&self, bo: ByteOrder) -> Result<Vec<u32>, Refusal> {
        let n = self.count as usize;
        match self.field_type {
            1 => Ok(self.raw_bytes.iter().copied().map(u32::from).collect()),
            3 => {
                let mut out = Vec::with_capacity(n);
                for c in self.raw_bytes.as_chunks::<2>().0 {
                    out.push(u32::from(bo.read_u16(c)));
                }
                Ok(out)
            }
            4 => {
                let mut out = Vec::with_capacity(n);
                for c in self.raw_bytes.as_chunks::<4>().0 {
                    out.push(bo.read_u32(c));
                }
                Ok(out)
            }
            _ => Err(ref_158("geo.raster.tag.expected_uint")),
        }
    }

    fn as_u16_vec(&self, bo: ByteOrder) -> Result<Vec<u16>, Refusal> {
        if self.field_type != 3 {
            return Err(ref_158("geo.raster.tag.expected_short"));
        }
        let mut out = Vec::with_capacity(self.count as usize);
        for c in self.raw_bytes.as_chunks::<2>().0 {
            out.push(bo.read_u16(c));
        }
        Ok(out)
    }

    fn as_u32_scalar(&self, bo: ByteOrder) -> Result<u32, Refusal> {
        let vals = self.as_u32_vec(bo)?;
        if vals.len() != 1 {
            return Err(ref_158("geo.raster.tag.expected_scalar_u32"));
        }
        Ok(vals[0])
    }

    fn as_u16_scalar(&self, bo: ByteOrder) -> Result<u16, Refusal> {
        let v = self.as_u32_scalar(bo)?;
        u16::try_from(v).map_err(|_| ref_158("geo.raster.tag.u16_range"))
    }

    fn as_f64_vec(&self, bo: ByteOrder) -> Result<Vec<f64>, Refusal> {
        if self.field_type != 12 {
            return Err(ref_158("geo.raster.tag.expected_double"));
        }
        let mut out = Vec::with_capacity(self.count as usize);
        for c in self.raw_bytes.as_chunks::<8>().0 {
            out.push(bo.read_f64(c));
        }
        Ok(out)
    }

    fn as_ascii(&self) -> Result<&'a str, Refusal> {
        if self.field_type != 2 {
            return Err(ref_158("geo.raster.tag.expected_ascii"));
        }
        std::str::from_utf8(self.raw_bytes).map_err(|_| ref_158("geo.raster.tag.ascii_utf8"))
    }
}

fn parse_ifd<'a>(
    bytes: &'a [u8],
    bo: ByteOrder,
    offset: u32,
    level_idx: usize,
    level0: Option<&LevelInfo>,
) -> Result<(LevelInfo, ChunkTable, GeoKeys, u32), Refusal> {
    let off = offset as usize;
    let count_slice = bytes
        .get(off..off.checked_add(2).ok_or_else(|| ref_158("geo.raster.ifd.off_overflow"))?)
        .ok_or_else(|| ref_158("geo.raster.ifd.offset_oob"))?;
    let entry_count = usize::from(bo.read_u16(count_slice));
    let entries_bytes = entry_count
        .checked_mul(12)
        .ok_or_else(|| ref_158("geo.raster.ifd.entry_bytes_overflow"))?;
    let entries_start = off
        .checked_add(2)
        .ok_or_else(|| ref_158("geo.raster.ifd.entries_start"))?;
    let next_off_pos = entries_start
        .checked_add(entries_bytes)
        .ok_or_else(|| ref_158("geo.raster.ifd.next_pos"))?;
    let ifd_end = next_off_pos
        .checked_add(4)
        .ok_or_else(|| ref_158("geo.raster.ifd.end"))?;
    if ifd_end > bytes.len() {
        return Err(ref_158("geo.raster.ifd.truncated"));
    }

    let mut new_subfile_type: u32 = 0;
    let mut width: Option<u32> = None;
    let mut height: Option<u32> = None;
    let mut bits_per_sample: Option<Vec<u16>> = None;
    let mut compression: u16 = 1;
    let mut photometric: Option<u16> = None;
    let mut samples_per_pixel: u16 = 1;
    let mut planar_config: u16 = 1;
    let mut predictor: u16 = 1;
    let mut sample_format: Option<Vec<u16>> = None;

    let mut strip_offsets: Option<Vec<u32>> = None;
    let mut rows_per_strip: Option<u32> = None;
    let mut strip_byte_counts: Option<Vec<u32>> = None;

    let mut tile_width: Option<u32> = None;
    let mut tile_length: Option<u32> = None;
    let mut tile_offsets: Option<Vec<u32>> = None;
    let mut tile_byte_counts: Option<Vec<u32>> = None;

    let mut pixel_scale: Option<Vec<f64>> = None;
    let mut tiepoint: Option<Vec<f64>> = None;
    let mut transformation: Option<Vec<f64>> = None;
    let mut geokey_dir: Option<Vec<u16>> = None;
    let mut geodouble_params: Option<Vec<f64>> = None;
    let mut geoascii_params: Option<&'a str> = None;
    let mut gdal_nodata: Option<&'a str> = None;

    for i in 0..entry_count {
        let base = entries_start + i * 12;
        let tag = bo.read_u16(&bytes[base..base + 2]);
        let field_type = bo.read_u16(&bytes[base + 2..base + 4]);
        let count = bo.read_u32(&bytes[base + 4..base + 8]);
        let val_or_off = &bytes[base + 8..base + 12];

        // Unknown tags are skipped (BD-134 Scope §3).
        let known = matches!(
            tag,
            TAG_NEW_SUBFILE_TYPE
                | TAG_IMAGE_WIDTH
                | TAG_IMAGE_LENGTH
                | TAG_BITS_PER_SAMPLE
                | TAG_COMPRESSION
                | TAG_PHOTOMETRIC
                | TAG_STRIP_OFFSETS
                | TAG_SAMPLES_PER_PIXEL
                | TAG_ROWS_PER_STRIP
                | TAG_STRIP_BYTE_COUNTS
                | TAG_PLANAR_CONFIG
                | TAG_PREDICTOR
                | TAG_TILE_WIDTH
                | TAG_TILE_LENGTH
                | TAG_TILE_OFFSETS
                | TAG_TILE_BYTE_COUNTS
                | TAG_SAMPLE_FORMAT
                | TAG_MODEL_PIXEL_SCALE
                | TAG_MODEL_TIEPOINT
                | TAG_MODEL_TRANSFORMATION
                | TAG_GEO_KEY_DIRECTORY
                | TAG_GEO_DOUBLE_PARAMS
                | TAG_GEO_ASCII_PARAMS
                | TAG_GDAL_NODATA
        );
        if !known {
            continue;
        }

        let elem_size =
            type_byte_size(field_type).ok_or_else(|| ref_158("geo.raster.tag.unknown_type"))?;
        let byte_len = (count as usize)
            .checked_mul(elem_size)
            .ok_or_else(|| ref_158("geo.raster.tag.len_overflow"))?;
        let raw_bytes = if byte_len <= 4 {
            &val_or_off[..byte_len]
        } else {
            let val_off = bo.read_u32(val_or_off) as usize;
            let val_end = val_off
                .checked_add(byte_len)
                .ok_or_else(|| ref_158("geo.raster.tag.off_overflow"))?;
            bytes
                .get(val_off..val_end)
                .ok_or_else(|| ref_158("geo.raster.tag.value_oob"))?
        };
        let entry = RawEntry {
            field_type,
            count,
            raw_bytes,
        };

        match tag {
            TAG_NEW_SUBFILE_TYPE => new_subfile_type = entry.as_u32_scalar(bo)?,
            TAG_IMAGE_WIDTH => width = Some(entry.as_u32_scalar(bo)?),
            TAG_IMAGE_LENGTH => height = Some(entry.as_u32_scalar(bo)?),
            TAG_BITS_PER_SAMPLE => bits_per_sample = Some(entry.as_u16_vec(bo)?),
            TAG_COMPRESSION => compression = entry.as_u16_scalar(bo)?,
            TAG_PHOTOMETRIC => photometric = Some(entry.as_u16_scalar(bo)?),
            TAG_STRIP_OFFSETS => strip_offsets = Some(entry.as_u32_vec(bo)?),
            TAG_SAMPLES_PER_PIXEL => samples_per_pixel = entry.as_u16_scalar(bo)?,
            TAG_ROWS_PER_STRIP => rows_per_strip = Some(entry.as_u32_scalar(bo)?),
            TAG_STRIP_BYTE_COUNTS => strip_byte_counts = Some(entry.as_u32_vec(bo)?),
            TAG_PLANAR_CONFIG => planar_config = entry.as_u16_scalar(bo)?,
            TAG_PREDICTOR => predictor = entry.as_u16_scalar(bo)?,
            TAG_TILE_WIDTH => tile_width = Some(entry.as_u32_scalar(bo)?),
            TAG_TILE_LENGTH => tile_length = Some(entry.as_u32_scalar(bo)?),
            TAG_TILE_OFFSETS => tile_offsets = Some(entry.as_u32_vec(bo)?),
            TAG_TILE_BYTE_COUNTS => tile_byte_counts = Some(entry.as_u32_vec(bo)?),
            TAG_SAMPLE_FORMAT => sample_format = Some(entry.as_u16_vec(bo)?),
            TAG_MODEL_PIXEL_SCALE => pixel_scale = Some(entry.as_f64_vec(bo)?),
            TAG_MODEL_TIEPOINT => tiepoint = Some(entry.as_f64_vec(bo)?),
            TAG_MODEL_TRANSFORMATION => transformation = Some(entry.as_f64_vec(bo)?),
            TAG_GEO_KEY_DIRECTORY => geokey_dir = Some(entry.as_u16_vec(bo)?),
            TAG_GEO_DOUBLE_PARAMS => geodouble_params = Some(entry.as_f64_vec(bo)?),
            TAG_GEO_ASCII_PARAMS => geoascii_params = Some(entry.as_ascii()?),
            TAG_GDAL_NODATA => gdal_nodata = Some(entry.as_ascii()?),
            _ => {}
        }
    }

    // Mask IFDs (NewSubfileType bit 2) are outside the subset.
    if (new_subfile_type & 0x04) != 0 {
        return Err(ref_158("geo.raster.ifd.mask_ifd_unsupported"));
    }
    // Overviews (level > 0) must carry NewSubfileType bit 0 (reduced-resolution image).
    if level_idx > 0 && (new_subfile_type & 0x01) == 0 {
        return Err(ref_158("geo.raster.ifd.non_overview_subsequent_ifd"));
    }

    let width = width
        .filter(|&w| w > 0)
        .ok_or_else(|| ref_158("geo.raster.tag.missing_width"))?;
    let height = height
        .filter(|&h| h > 0)
        .ok_or_else(|| ref_158("geo.raster.tag.missing_height"))?;
    if samples_per_pixel == 0 {
        return Err(ref_158("geo.raster.tag.zero_samples"));
    }
    if planar_config != 1 {
        return Err(ref_158("geo.raster.tag.planar_config_unsupported"));
    }
    // Palette images (PhotometricInterpretation == 3) are outside the subset.
    if photometric == Some(3) {
        return Err(ref_158("geo.raster.tag.palette_unsupported"));
    }
    if !matches!(compression, 1 | 5 | 8 | 32946 | 32773) {
        return Err(ref_158("geo.raster.tag.compression_unsupported"));
    }

    let bps_vec = bits_per_sample.ok_or_else(|| ref_158("geo.raster.tag.missing_bps"))?;
    if bps_vec.is_empty()
        || (bps_vec.len() != 1 && bps_vec.len() != usize::from(samples_per_pixel))
    {
        return Err(ref_158("geo.raster.tag.bps_count"));
    }
    let bps = bps_vec[0];
    if !bps_vec.iter().all(|&b| b == bps) {
        return Err(ref_158("geo.raster.tag.bps_heterogeneous"));
    }

    let sf = match sample_format {
        None => 1u16,
        Some(ref v) => {
            if v.is_empty() || (v.len() != 1 && v.len() != usize::from(samples_per_pixel)) {
                return Err(ref_158("geo.raster.tag.sample_format_count"));
            }
            let first = v[0];
            if !v.iter().all(|&x| x == first) {
                return Err(ref_158("geo.raster.tag.sample_format_heterogeneous"));
            }
            first
        }
    };
    let kind = SampleKind::from_tiff(sf, bps)?;

    match predictor {
        1 => {}
        2 if !matches!(kind, SampleKind::F32 | SampleKind::F64) => {}
        3 if matches!(kind, SampleKind::F32 | SampleKind::F64) => {}
        _ => return Err(ref_158("geo.raster.tag.predictor_unsupported")),
    }

    let has_strips = strip_offsets.is_some() || strip_byte_counts.is_some();
    let has_tiles =
        tile_offsets.is_some() || tile_byte_counts.is_some() || tile_width.is_some() || tile_length.is_some();
    if has_strips == has_tiles {
        return Err(ref_158("geo.raster.layout.ambiguous_or_missing"));
    }

    let (layout, chunk_table) = if has_strips {
        let rps = rows_per_strip.unwrap_or(height);
        if rps == 0 {
            return Err(ref_158("geo.raster.layout.zero_rows_per_strip"));
        }
        let offsets = strip_offsets.ok_or_else(|| ref_158("geo.raster.layout.missing_strip_offsets"))?;
        let counts =
            strip_byte_counts.ok_or_else(|| ref_158("geo.raster.layout.missing_strip_counts"))?;
        let expected_chunks = height.div_ceil(rps) as usize;
        if offsets.len() != expected_chunks || counts.len() != expected_chunks {
            return Err(ref_158("geo.raster.layout.strip_count_mismatch"));
        }
        verify_chunk_bounds(bytes.len(), &offsets, &counts)?;
        (
            Layout::Strips {
                rows_per_strip: rps,
            },
            ChunkTable {
                offsets,
                byte_counts: counts,
            },
        )
    } else {
        let tw = tile_width
            .filter(|&v| v > 0)
            .ok_or_else(|| ref_158("geo.raster.layout.missing_tile_width"))?;
        let tl = tile_length
            .filter(|&v| v > 0)
            .ok_or_else(|| ref_158("geo.raster.layout.missing_tile_length"))?;
        let offsets = tile_offsets.ok_or_else(|| ref_158("geo.raster.layout.missing_tile_offsets"))?;
        let counts =
            tile_byte_counts.ok_or_else(|| ref_158("geo.raster.layout.missing_tile_counts"))?;
        let expected_chunks = (width.div_ceil(tw) as usize)
            .checked_mul(height.div_ceil(tl) as usize)
            .ok_or_else(|| ref_158("geo.raster.layout.tile_count_overflow"))?;
        if offsets.len() != expected_chunks || counts.len() != expected_chunks {
            return Err(ref_158("geo.raster.layout.tile_count_mismatch"));
        }
        verify_chunk_bounds(bytes.len(), &offsets, &counts)?;
        (
            Layout::Tiles {
                width: tw,
                height: tl,
            },
            ChunkTable {
                offsets,
                byte_counts: counts,
            },
        )
    };

    let geokeys = geokeys::parse_geokeys(
        geokey_dir.as_deref(),
        geodouble_params.as_deref(),
        geoascii_params,
    )?;

    let (mut origin, pixel_size) = parse_georef(
        pixel_scale.as_deref(),
        tiepoint.as_deref(),
        transformation.as_deref(),
        width,
        height,
        level0,
    )?;

    // PixelIsPoint (GTRasterType == 2): tiepoint / origin refers to pixel center; shift by half a
    // pixel so `origin` always denotes the outer upper-left corner of pixel (0, 0).
    if level_idx == 0 && geokeys.raster_type == RasterType::PixelIsPoint {
        origin[0] -= 0.5 * pixel_size[0];
        origin[1] -= 0.5 * pixel_size[1];
    }

    let nodata = match gdal_nodata {
        Some(raw) => Some(NoData::parse(kind, raw)?),
        None => level0.and_then(|l0| l0.nodata),
    };

    let next_ifd = bo.read_u32(&bytes[next_off_pos..next_off_pos + 4]);
    let info = LevelInfo {
        width,
        height,
        samples: samples_per_pixel,
        kind,
        compression,
        predictor,
        layout,
        origin,
        pixel_size,
        nodata,
    };

    Ok((info, chunk_table, geokeys, next_ifd))
}

fn verify_chunk_bounds(file_len: usize, offsets: &[u32], counts: &[u32]) -> Result<(), Refusal> {
    for (&off, &cnt) in offsets.iter().zip(counts.iter()) {
        let end = (off as usize)
            .checked_add(cnt as usize)
            .ok_or_else(|| ref_158("geo.raster.chunk.bounds_overflow"))?;
        if end > file_len {
            return Err(ref_158("geo.raster.chunk.past_eof"));
        }
    }
    Ok(())
}

fn parse_georef(
    pixel_scale: Option<&[f64]>,
    tiepoint: Option<&[f64]>,
    transformation: Option<&[f64]>,
    width: u32,
    height: u32,
    level0: Option<&LevelInfo>,
) -> Result<([f64; 2], [f64; 2]), Refusal> {
    if let Some(m) = transformation {
        if m.len() != 16 || !m.iter().all(|v| v.is_finite()) {
            return Err(ref_158("geo.raster.georef.bad_transform"));
        }
        // Rotation or shear is outside the north-up subset (BD-134 Scope §8 & §13).
        if m[1] != 0.0 || m[4] != 0.0 || m[0] == 0.0 || m[5] == 0.0 {
            return Err(ref_158("geo.raster.georef.rotated_or_sheared"));
        }
        return Ok(([m[3], m[7]], [m[0], m[5]]));
    }
    if let (Some(scale), Some(tp)) = (pixel_scale, tiepoint) {
        if scale.len() != 3 || tp.len() < 6 || tp.len() % 6 != 0 {
            return Err(ref_158("geo.raster.georef.bad_scale_or_tiepoint"));
        }
        if tp.len() != 6 {
            return Err(ref_158("geo.raster.georef.multiple_tiepoints_unsupported"));
        }
        if !scale.iter().all(|v| v.is_finite()) || !tp.iter().all(|v| v.is_finite()) {
            return Err(ref_158("geo.raster.georef.nonfinite"));
        }
        let sx = scale[0];
        let sy = scale[1];
        if !(sx > 0.0 && sy > 0.0) {
            return Err(ref_158("geo.raster.georef.nonpositive_scale"));
        }
        let dx = sx;
        let dy = -sy;
        let ox = tp[3] - tp[0] * dx;
        let oy = tp[4] - tp[1] * dy;
        return Ok(([ox, oy], [dx, dy]));
    }
    if pixel_scale.is_some() || tiepoint.is_some() {
        return Err(ref_158("geo.raster.georef.incomplete_scale_tiepoint"));
    }
    if let Some(l0) = level0 {
        let sx = l0.pixel_size[0] * (f64::from(l0.width) / f64::from(width));
        let sy = l0.pixel_size[1] * (f64::from(l0.height) / f64::from(height));
        return Ok((l0.origin, [sx, sy]));
    }
    // Non-georeferenced plain TIFF (unit pixel grid fallback when no GeoTIFF tags appear).
    Ok(([0.0, 0.0], [1.0, -1.0]))
}

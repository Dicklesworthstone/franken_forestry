//! GeoTIFF 1.1 `GeoKeyDirectory` parser and declared CRS / vertical checks (`BD-134`,
//! `B3D-WP-04-63`, `B3D-WP-04-65`).

use fforest_core::refusal::{REF_132, REF_157, REF_158, Refusal};

const USER_DEFINED_GEOKEY: u16 = 32767;

fn ref_132(locator: &str) -> Refusal {
    Refusal::at(REF_132, locator).expect("registered REF_132")
}

fn ref_157(locator: &str) -> Refusal {
    Refusal::at(REF_157, locator).expect("registered REF_157")
}

fn ref_158(locator: &str) -> Refusal {
    Refusal::at(REF_158, locator).expect("registered REF_158")
}

/// GeoTIFF `GTRasterTypeGeoKey` (1025) pixel-registration convention.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RasterType {
    PixelIsArea,
    PixelIsPoint,
}

/// Raw GeoKey value decoded from `GeoKeyDirectory` (34735), `GeoDoubleParams` (34736), or
/// `GeoAsciiParams` (34737).
#[derive(Clone, Debug, PartialEq)]
pub enum KeyValue {
    Short(u16),
    Double(Vec<f64>),
    Ascii(String),
}

/// Raw GeoKey values parsed from a GeoTIFF IFD (`BD-134` Scope §8).
///
/// The reader never infers a CRS from keys alone; callers validate against their declared
/// `FMT-DIALECT-1` `crs` and `FMT-LBSRC-1` `vertical_ref` via [`check_declared_crs`] and
/// [`check_declared_vertical`].
#[derive(Clone, Debug, PartialEq)]
pub struct GeoKeys {
    pub model_type: Option<u16>,
    pub raster_type: RasterType,
    pub geographic: Option<u16>,
    pub projected: Option<u16>,
    pub linear_units: Option<u16>,
    pub vertical_cs: Option<u16>,
    pub vertical_datum: Option<u16>,
    pub vertical_units: Option<u16>,
    pub raw: Vec<(u16, KeyValue)>,
}

impl Default for GeoKeys {
    fn default() -> Self {
        Self {
            model_type: None,
            raster_type: RasterType::PixelIsArea,
            geographic: None,
            projected: None,
            linear_units: None,
            vertical_cs: None,
            vertical_datum: None,
            vertical_units: None,
            raw: Vec::new(),
        }
    }
}

/// Parse GeoTIFF tags 34735 (`GeoKeyDirectory`), 34736 (`GeoDoubleParams`), and 34737
/// (`GeoAsciiParams`).
pub(crate) fn parse_geokeys(
    directory: Option<&[u16]>,
    double_params: Option<&[f64]>,
    ascii_params: Option<&str>,
) -> Result<GeoKeys, Refusal> {
    let Some(dir) = directory else {
        return Ok(GeoKeys::default());
    };
    if dir.len() < 4 || dir[0] != 1 {
        return Err(ref_158("geo.raster.geokeys.header"));
    }
    let num_keys = usize::from(dir[3]);
    let expected_len = 4usize
        .checked_add(num_keys.checked_mul(4).ok_or_else(|| ref_158("geo.raster.geokeys.count"))?)
        .ok_or_else(|| ref_158("geo.raster.geokeys.len"))?;
    if dir.len() < expected_len {
        return Err(ref_158("geo.raster.geokeys.truncated"));
    }

    let mut keys = GeoKeys {
        raw: Vec::with_capacity(num_keys),
        ..GeoKeys::default()
    };

    for idx in 0..num_keys {
        let base = 4 + idx * 4;
        let key_id = dir[base];
        let tag_loc = dir[base + 1];
        let count = usize::from(dir[base + 2]);
        let val_off = dir[base + 3];

        let value = match tag_loc {
            0 => {
                if count != 1 {
                    return Err(ref_158("geo.raster.geokeys.short_count"));
                }
                KeyValue::Short(val_off)
            }
            34736 => {
                let doubles = double_params
                    .ok_or_else(|| ref_158("geo.raster.geokeys.missing_double_params"))?;
                let start = usize::from(val_off);
                let end = start
                    .checked_add(count)
                    .ok_or_else(|| ref_158("geo.raster.geokeys.double_range"))?;
                if end > doubles.len() {
                    return Err(ref_158("geo.raster.geokeys.double_oob"));
                }
                KeyValue::Double(doubles[start..end].to_vec())
            }
            34737 => {
                let ascii = ascii_params
                    .ok_or_else(|| ref_158("geo.raster.geokeys.missing_ascii_params"))?;
                let bytes = ascii.as_bytes();
                let start = usize::from(val_off);
                let end = start
                    .checked_add(count)
                    .ok_or_else(|| ref_158("geo.raster.geokeys.ascii_range"))?;
                if end > bytes.len() {
                    return Err(ref_158("geo.raster.geokeys.ascii_oob"));
                }
                let slice = std::str::from_utf8(&bytes[start..end])
                    .map_err(|_| ref_158("geo.raster.geokeys.ascii_utf8"))?;
                let trimmed = slice.trim_end_matches(['|', '\0']).to_owned();
                KeyValue::Ascii(trimmed)
            }
            _ => return Err(ref_158("geo.raster.geokeys.unknown_tag_location")),
        };

        if let KeyValue::Short(s) = value {
            match key_id {
                1024 => keys.model_type = Some(s),
                1025 => {
                    keys.raster_type = match s {
                        1 => RasterType::PixelIsArea,
                        2 => RasterType::PixelIsPoint,
                        _ => return Err(ref_158("geo.raster.geokeys.unknown_raster_type")),
                    };
                }
                2048 => keys.geographic = Some(s),
                3072 => keys.projected = Some(s),
                3076 => keys.linear_units = Some(s),
                4096 => keys.vertical_cs = Some(s),
                4098 => keys.vertical_datum = Some(s),
                4099 => keys.vertical_units = Some(s),
                _ => {}
            }
        }
        keys.raw.push((key_id, value));
    }

    Ok(keys)
}

/// Verify horizontal GeoKeys against the caller's declared EPSG code (`B3D-WP-04-63`).
///
/// Refuses `FFOREST-REF-132` (`UnregisteredCrs`, exit 3) if `declared_epsg == 0`, if either
/// `ProjectedCSTypeGeoKey` (3072) or `GeographicTypeGeoKey` (2048) is user-defined (`32767`),
/// if both keys are absent, or if the file's primary CRS key disagrees with `declared_epsg`.
pub fn check_declared_crs(keys: &GeoKeys, declared_epsg: u32) -> Result<(), Refusal> {
    if declared_epsg == 0 {
        return Err(ref_132("geo.raster.crs.undeclared"));
    }
    if keys.projected == Some(USER_DEFINED_GEOKEY) || keys.geographic == Some(USER_DEFINED_GEOKEY) {
        return Err(ref_132("geo.raster.crs.user_defined_geokey"));
    }
    match (keys.projected, keys.geographic) {
        (Some(p), _) if u32::from(p) == declared_epsg => Ok(()),
        (Some(_), _) => Err(ref_132("geo.raster.crs.projected_mismatch")),
        (None, Some(g)) if u32::from(g) == declared_epsg => Ok(()),
        (None, Some(_)) => Err(ref_132("geo.raster.crs.geographic_mismatch")),
        (None, None) => Err(ref_132("geo.raster.crs.missing_geokeys")),
    }
}

/// Verify vertical GeoKeys (when present) against the caller's declared vertical CRS and linear
/// units EPSG codes (`B3D-WP-04-65`).
///
/// Absent vertical keys pass (the manifest's `vertical_ref` declaration governs). A present
/// `VerticalCSTypeGeoKey` (4096) or `VerticalUnitsGeoKey` (4099) that disagrees with the
/// declaration (or is user-defined `32767`) refuses `FFOREST-REF-157`
/// (`VerticalReferenceMismatch`, exit 3).
pub fn check_declared_vertical(
    keys: &GeoKeys,
    vertical_epsg: u32,
    units_epsg: u16,
) -> Result<(), Refusal> {
    if let Some(vcs) = keys.vertical_cs
        && (vcs == USER_DEFINED_GEOKEY || u32::from(vcs) != vertical_epsg)
    {
        return Err(ref_157("geo.raster.vertical.cs_mismatch"));
    }
    if let Some(vu) = keys.vertical_units
        && (vu == USER_DEFINED_GEOKEY || vu != units_epsg)
    {
        return Err(ref_157("geo.raster.vertical.units_mismatch"));
    }
    Ok(())
}

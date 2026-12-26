//! COG IFD chain inspection, overview selection, and layout checks (`BD-134`, ADR-LB-06, FS-02).
//!
//! `open` never selects an overview automatically; callers explicitly request an overview level
//! via [`select_overview`] only when a consuming process asks for one.

use fforest_core::refusal::{REF_158, Refusal};

use crate::raster::{Layout, LevelInfo, Tiff};

fn ref_158(locator: &str) -> Refusal {
    Refusal::at(REF_158, locator).expect("registered REF_158")
}

/// Summary of COG layout properties detected on an opened [`Tiff`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CogLayout {
    pub has_ghost_header: bool,
    pub level_count: usize,
    pub tiled_all_levels: bool,
}

/// Expose the level list (level 0 full resolution followed by reduced-resolution overviews).
pub fn levels<'a>(tiff: &'a Tiff<'a>) -> &'a [LevelInfo] {
    tiff.levels()
}

/// Validate that reduced-resolution overview levels strictly decrease in size relative to the
/// preceding level (`BD-134` Scope §10).
pub(crate) fn validate_overview_chain(levels: &[LevelInfo]) -> Result<(), Refusal> {
    if levels.is_empty() {
        return Err(ref_158("geo.cog.empty_ifd_chain"));
    }
    for pair in levels.windows(2) {
        let prev = &pair[0];
        let next = &pair[1];
        let decreases = next.width <= prev.width
            && next.height <= prev.height
            && (next.width < prev.width || next.height < prev.height);
        if !decreases {
            return Err(ref_158("geo.cog.overview_not_decreasing"));
        }
    }
    Ok(())
}

/// Select the coarsest overview level whose pixel size (in both x and y) is no coarser than
/// `target_pixel_size` (`[|dx|, |dy|]`). Returns `0` (native resolution) when no overview is
/// fine enough or when `target_pixel_size` is non-positive/non-finite.
pub fn select_overview(levels: &[LevelInfo], target_pixel_size: [f64; 2]) -> usize {
    let tx = target_pixel_size[0].abs();
    let ty = target_pixel_size[1].abs();
    if levels.is_empty() || !tx.is_finite() || !ty.is_finite() || tx <= 0.0 || ty <= 0.0 {
        return 0;
    }
    let mut best = 0usize;
    for (idx, lvl) in levels.iter().enumerate() {
        let px = lvl.pixel_size[0].abs();
        let py = lvl.pixel_size[1].abs();
        if px.is_finite() && py.is_finite() && px > 0.0 && py > 0.0 && px <= tx && py <= ty {
            best = idx;
        }
    }
    best
}

/// Inspect optional GDAL COG ghost metadata block and tiling status across all levels.
/// A ghost header is ignored when absent and never required (`BD-134` Scope §10).
pub fn inspect_layout(bytes: &[u8], tiff: &Tiff<'_>) -> CogLayout {
    let ghost_probe = bytes.get(8..bytes.len().min(512)).unwrap_or(&[]);
    let has_ghost_header = ghost_probe
        .windows(b"GDAL_STRUCTURAL_METADATA_SIZE=".len())
        .any(|w| w == b"GDAL_STRUCTURAL_METADATA_SIZE=");
    let tiled_all_levels = tiff
        .levels()
        .iter()
        .all(|l| matches!(l.layout, Layout::Tiles { .. }));
    CogLayout {
        has_ghost_header,
        level_count: tiff.levels().len(),
        tiled_all_levels,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::raster::tests::encode_multi_level_cog_u16;
    use crate::raster::{Band, open};

    #[test]
    fn overview_levels_decrease_and_select() {
        // Level 0: 8x8 at 10 m, Level 1: 4x4 at 20 m, Level 2: 2x2 at 40 m.
        let bytes = encode_multi_level_cog_u16(&[(8, 8), (4, 4), (2, 2)], [10.0, 10.0], true);
        let tiff = open(&bytes).expect("valid 3-level COG");
        let lvls = levels(&tiff);
        assert_eq!(lvls.len(), 3);
        assert_eq!((lvls[0].width, lvls[0].height), (8, 8));
        assert_eq!((lvls[1].width, lvls[1].height), (4, 4));
        assert_eq!((lvls[2].width, lvls[2].height), (2, 2));

        assert_eq!(select_overview(lvls, [10.0, 10.0]), 0);
        assert_eq!(select_overview(lvls, [15.0, 15.0]), 0);
        assert_eq!(select_overview(lvls, [20.0, 20.0]), 1);
        assert_eq!(select_overview(lvls, [39.0, 39.0]), 1);
        assert_eq!(select_overview(lvls, [40.0, 40.0]), 2);
        assert_eq!(select_overview(lvls, [80.0, 80.0]), 2);

        let layout = inspect_layout(&bytes, &tiff);
        assert!(layout.has_ghost_header);
        assert_eq!(layout.level_count, 3);
        assert!(layout.tiled_all_levels);

        // Read level 2 window and verify pixels decode cleanly.
        let Band::U16(pixels) = tiff.read_window(2, 0, 0, 2, 2).expect("read overview 2") else {
            panic!("expected U16 band");
        };
        assert_eq!(pixels.len(), 4);
        assert!(pixels.iter().all(Option::is_some));

        // Non-decreasing overview dimensions (8x8 -> 8x8) must refuse 158.
        let bad = encode_multi_level_cog_u16(&[(8, 8), (8, 8)], [10.0, 10.0], false);
        let err = open(&bad).expect_err("non-decreasing overview must refuse 158");
        assert_eq!(err.code(), fforest_core::refusal::REF_158);
        assert_eq!(err.exit().0, 3);
    }
}

#![forbid(unsafe_code)]
//! Pure forecast verification kernels. Storage and forecast registration belong
//! to their drivers; computing a score does not confer calibration or authority.

pub mod forecast;
#[cfg(feature = "t-layer")]
pub mod gates;
pub mod monitors;
pub mod scores;
#[cfg(feature = "t-layer")]
pub mod testpit;

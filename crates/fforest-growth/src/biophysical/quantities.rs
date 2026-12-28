//! Units of the biophysical inputs (`INV-UNIT-1`).
//!
//! Each public entry point of the subsystem takes its measured inputs in one of these types, so a
//! caller cannot pass a latitude where a longitude belongs, a time step where a soil-water depth
//! belongs, or a fraction where a water potential belongs. Helpers used only inside the subsystem
//! keep plain `f64`s.

/// Air temperature in degrees Celsius.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TempC(pub f64);

/// Length of one model step in years, `(0, 5]` for the stand model and positive for the canopy.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StepYears(pub f64);

/// Photosynthetically active radiation reaching the canopy over a year, in MJ per m² per year.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ParMjM2Yr(pub f64);

/// Plant-available soil water as a depth of water, in millimetres.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SoilWaterMm(pub f64);

/// Stand leaf area index: m² of one-sided leaf area per m² of ground.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lai(pub f64);

/// Soil fertility rating in `[0, 1]`, as
/// [`SoilProfile`](crate::biophysical::topography::SoilProfile) carries it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SoilFertility(pub f64);

/// Photosynthetically active radiation reaching a crown, as a fraction of the open-sky value.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LightFraction(pub f64);

/// Xylem water potential in megapascals, negative under tension.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct XylemPsiMpa(pub f64);

/// Latitude in decimal degrees, positive north.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LatitudeDeg(pub f64);

/// Longitude in decimal degrees, positive east.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LongitudeDeg(pub f64);

/// Elevation above sea level in metres.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ElevationM(pub f64);

/// A horizontal position on the plot along one axis, in metres.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlotM(pub f64);

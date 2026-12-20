//! County water balance for FIA pairs (§14.8, BD-166). County cell membership
//! comes from a supplied boundary intersection. No plot or plot point enters
//! the grid calculation. Only county-year balances survive the reduction.

use std::collections::BTreeMap;
use std::f64::consts::PI;

use fforest_core::data_contract::FIA_UNIT_MM_PER_YEAR;
use fforest_core::ids::Fips;
use fforest_core::lift::det;
use fforest_core::refusal::{REF_218, Refusal};
use fforest_core::time::CivilDate;
use fforest_core::units::{BasisSet, Known, QtyValue, UnknownWhy};

pub const FIRST_YEAR: u16 = 1980;
pub const LAST_YEAR: u16 = 2024;

fn invalid(field: &str) -> Refusal {
    Refusal::at(REF_218, field).expect("registered Daymet integrity refusal")
}

/// Fraction of a 1 km cell inside one county. The latitude is that of the cell centre.
#[derive(Clone, Copy, Debug)]
pub struct CountyCell {
    pub cell: u64,
    pub latitude_deg: f64,
    pub fraction: f64,
}

/// Daily Daymet V4 R1 observation after source fill values have been removed.
#[derive(Clone, Copy, Debug)]
pub struct DaymetDay {
    pub date: CivilDate,
    pub prcp_mm: f64,
    pub tmin_c: f64,
    pub tmax_c: f64,
}

/// Extraterrestrial radiation in equivalent mm/day, FAO-56 (§14.8).
fn radiation(latitude_deg: f64, ordinal: u16) -> f64 {
    let phi = latitude_deg * (PI / 180.0);
    let angle = (2.0 * PI * f64::from(ordinal)) / 365.0;
    let distance = 1.0 + 0.033 * det::cos(angle);
    let delta = 0.409 * det::sin(angle - 1.39);
    let sunset = det::acos((-det::tan(phi) * det::tan(delta)).clamp(-1.0, 1.0));
    0.408
        * (1440.0 / PI)
        * 0.0820
        * distance
        * (sunset * det::sin(phi) * det::sin(delta)
            + det::cos(phi) * det::cos(delta) * det::sin(sunset))
}

fn hargreaves(ra: f64, tmin: f64, tmax: f64) -> f64 {
    0.0023 * ra * ((tmin + tmax) / 2.0 + 17.8) * det::sqrt(tmax - tmin)
}

fn cell_year(latitude: f64, year: u16, days: &[DaymetDay]) -> Result<Option<f64>, Refusal> {
    // Preserve Gregorian ordinals, including February 29. In a leap year
    // Daymet omits December 31. It cannot fill a hole earlier in the year.
    let mut daily = [None; 366];
    for day in days {
        let ordinal = day.date.day_of_year();
        let slot = &mut daily[usize::from(ordinal - 1)];
        if day.date.year() != i32::from(year) || slot.is_some() {
            return Err(invalid("daymet.date"));
        }
        if !day.prcp_mm.is_finite()
            || day.prcp_mm < 0.0
            || !day.tmin_c.is_finite()
            || !day.tmax_c.is_finite()
            || day.tmin_c <= -273.15
            || day.tmin_c > day.tmax_c
        {
            return Err(invalid("daymet.measurement"));
        }
        let pet = hargreaves(radiation(latitude, ordinal), day.tmin_c, day.tmax_c);
        let balance = day.prcp_mm - pet;
        if !balance.is_finite() {
            return Err(invalid("daymet.daily_balance"));
        }
        *slot = Some(balance);
    }
    let total: Option<f64> = daily[..365].iter().copied().sum();
    if total.is_some_and(|v| !v.is_finite()) {
        return Err(invalid("daymet.cell_balance"));
    }
    Ok(total)
}

/// Reduces one county at a time. Its complete cell roster is fixed before
/// reading weather so a missing cell cannot silently increase another's weight.
pub struct CountyWeather {
    county: Fips,
    cells: BTreeMap<u64, CountyCell>,
    years: BTreeMap<u16, Known<f64>>,
}

impl CountyWeather {
    pub fn new(county: Fips, roster: &[CountyCell]) -> Result<Self, Refusal> {
        let mut cells = BTreeMap::new();
        for &cell in roster {
            if !(cell.latitude_deg.abs() < 90.0 && cell.fraction > 0.0 && cell.fraction <= 1.0)
                || cells.insert(cell.cell, cell).is_some()
            {
                return Err(invalid("daymet.coverage"));
            }
        }
        if cells.is_empty() {
            return Err(invalid("daymet.empty_coverage"));
        }
        Ok(Self {
            county,
            cells,
            years: BTreeMap::new(),
        })
    }

    /// Accept one cell series at a time, in any order. A missing series or day
    /// marks the county-year unknown. An invalid series fails the whole insert.
    pub fn add_year<D: AsRef<[DaymetDay]>>(
        &mut self,
        year: u16,
        series: impl IntoIterator<Item = (u64, D)>,
    ) -> Result<(), Refusal> {
        if !(FIRST_YEAR..=LAST_YEAR).contains(&year) || self.years.contains_key(&year) {
            return Err(invalid("daymet.year"));
        }
        let mut totals = BTreeMap::new();
        for (id, observations) in series {
            let cell = self
                .cells
                .get(&id)
                .ok_or_else(|| invalid("daymet.foreign_cell"))?;
            let total = cell_year(cell.latitude_deg, year, observations.as_ref())?;
            if totals.insert(id, total).is_some() {
                return Err(invalid("daymet.duplicate_cell"));
            }
        }
        let mut weighted = 0.0;
        let mut area = 0.0;
        for (id, cell) in &self.cells {
            let Some(Some(total)) = totals.get(id) else {
                self.years
                    .insert(year, Known::Unknown(UnknownWhy::Unrecorded));
                return Ok(());
            };
            weighted += total * cell.fraction;
            area += cell.fraction;
        }
        let balance = weighted / area;
        if !balance.is_finite() {
            return Err(invalid("daymet.county_balance"));
        }
        self.years.insert(year, Known::Is(balance));
        Ok(())
    }
}

/// A county lookup is the sole weather join available to the pair compiler.
#[derive(Default)]
pub struct DaymetCountyTable {
    counties: BTreeMap<Fips, BTreeMap<u16, Known<f64>>>,
}

impl DaymetCountyTable {
    pub fn insert(&mut self, weather: CountyWeather) -> Result<(), Refusal> {
        if self.counties.contains_key(&weather.county) {
            return Err(invalid("daymet.duplicate_county"));
        }
        self.counties.insert(weather.county, weather.years);
        Ok(())
    }

    /// Mean of the full calendar years (previous, current], in mm/year.
    pub fn water_mm_y(
        &self,
        county: Fips,
        previous: u16,
        current: u16,
    ) -> Result<Known<QtyValue>, Refusal> {
        if current <= previous {
            return Err(invalid("daymet.measurement_interval"));
        }
        if previous + 1 < FIRST_YEAR || current > LAST_YEAR {
            return Ok(Known::Unknown(UnknownWhy::OutsideMirror));
        }
        let Some(years) = self.counties.get(&county) else {
            return Ok(Known::Unknown(UnknownWhy::NoEvidence));
        };
        let mut total = 0.0;
        for year in previous + 1..=current {
            match years.get(&year) {
                Some(Known::Is(value)) => total += value,
                _ => return Ok(Known::Unknown(UnknownWhy::Unrecorded)),
            }
        }
        if !total.is_finite() {
            return Err(invalid("daymet.pair_balance"));
        }
        Ok(Known::Is(QtyValue {
            v: total / f64::from(current - previous),
            unit: FIA_UNIT_MM_PER_YEAR,
            bases: BasisSet::new(),
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn county() -> Fips {
        Fips::new("01001").unwrap()
    }

    fn cell(cell: u64, fraction: f64) -> CountyCell {
        CountyCell {
            cell,
            latitude_deg: 31.0,
            fraction,
        }
    }

    // Equal temperatures isolate rainfall from PET in calendar and area tests.
    fn year_days(year: u16, rain: f64) -> Vec<DaymetDay> {
        let jan = CivilDate::new(i32::from(year), 1, 1).unwrap();
        (0..365)
            .map(|i| DaymetDay {
                date: jan.checked_add_days(i).unwrap(),
                prcp_mm: rain,
                tmin_c: 20.0,
                tmax_c: 20.0,
            })
            .collect()
    }

    fn table(series: CountyWeather) -> DaymetCountyTable {
        let mut table = DaymetCountyTable::default();
        table.insert(series).unwrap();
        table
    }

    fn value(v: f64) -> Known<QtyValue> {
        Known::Is(QtyValue {
            v,
            unit: FIA_UNIT_MM_PER_YEAR,
            bases: BasisSet::new(),
        })
    }

    #[test]
    fn ra_kat_31n_d196() {
        assert!((radiation(31.0, 196) - 16.56589).abs() < 5e-6);
    }

    #[test]
    fn pet_kat_31n_d196() {
        let pet = hargreaves(radiation(31.0, 196), 20.0, 35.0);
        assert!((pet - 6.68477).abs() < 5e-6);
        let mut days = year_days(2020, 0.0);
        days[195].tmax_c = 35.0;
        let mut series = CountyWeather::new(county(), &[cell(1, 1.0)]).unwrap();
        series.add_year(2020, [(1, days)]).unwrap();
        assert_eq!(
            table(series).water_mm_y(county(), 2019, 2020).unwrap(),
            value(-pet)
        );
    }

    #[test]
    fn leap_dec31_omitted() {
        let mut days = year_days(2024, 1.0);
        assert_eq!(days[59].date, CivilDate::new(2024, 2, 29).unwrap());
        days[59].prcp_mm = 5.0;
        let mut last = days[364];
        last.date = CivilDate::new(2024, 12, 31).unwrap();
        last.prcp_mm = 1_000_000.0;
        days.push(last);
        assert_eq!(cell_year(31.0, 2024, &days).unwrap(), Some(369.0));
        days.remove(59);
        assert_eq!(cell_year(31.0, 2024, &days).unwrap(), None);
        assert_eq!(
            cell_year(31.0, 2023, &year_days(2023, 1.0)).unwrap(),
            Some(365.0)
        );
    }

    #[test]
    fn water_years_prev_plus_one() {
        let mut series = CountyWeather::new(county(), &[cell(1, 0.25)]).unwrap();
        for year in (2014..=2019).rev() {
            series
                .add_year(year, [(1, year_days(year, f64::from(year - 2014)))])
                .unwrap();
        }
        let data = table(series);
        assert_eq!(
            data.water_mm_y(county(), 2014, 2019).unwrap(),
            value(3.0 * 365.0)
        );
        assert_eq!(
            data.water_mm_y(county(), 2018, 2019).unwrap(),
            value(5.0 * 365.0)
        );
        assert_eq!(
            data.water_mm_y(county(), 2014, 2020).unwrap(),
            Known::Unknown(UnknownWhy::Unrecorded)
        );
        assert_eq!(
            data.water_mm_y(Fips::new("01003").unwrap(), 2014, 2019)
                .unwrap(),
            Known::Unknown(UnknownWhy::NoEvidence)
        );
        for pair in [(2020, 2020), (2024, 2021), (u16::MAX, 0)] {
            assert_eq!(
                data.water_mm_y(county(), pair.0, pair.1)
                    .unwrap_err()
                    .code(),
                REF_218
            );
        }
    }

    #[test]
    fn outside_mirror_unknown() {
        let mut series = CountyWeather::new(county(), &[cell(1, 1.0)]).unwrap();
        for year in [1980, 2024] {
            series.add_year(year, [(1, year_days(year, 0.0))]).unwrap();
        }
        let data = table(series);
        for (previous, current) in [(1978, 1980), (2019, 2025)] {
            assert_eq!(
                data.water_mm_y(county(), previous, current).unwrap(),
                Known::Unknown(UnknownWhy::OutsideMirror)
            );
        }
        for year in [1980, 2024] {
            assert_eq!(
                data.water_mm_y(county(), year - 1, year).unwrap(),
                value(0.0)
            );
        }
    }

    #[test]
    fn county_area_weighted() {
        let mut series = CountyWeather::new(county(), &[cell(2, 0.75), cell(1, 0.25)]).unwrap();
        series
            .add_year(2019, [(1, year_days(2019, 2.0)), (2, year_days(2019, 6.0))])
            .unwrap();
        assert_eq!(
            table(series).water_mm_y(county(), 2018, 2019).unwrap(),
            value(5.0 * 365.0)
        );
    }

    #[test]
    fn clock_and_cell_permutations_preserve_bits() {
        let run = |reverse: bool| {
            let mut roster = [cell(1, 1.0), cell(7, 0.002), cell(3, 0.2)];
            roster[2].latitude_deg = 31.75;
            if reverse {
                roster.reverse();
            }
            let mut series = CountyWeather::new(county(), &roster).unwrap();
            series
                .add_year(
                    2023,
                    roster.map(|c| {
                        let mut days = year_days(2023, c.fraction);
                        for (i, day) in days.iter_mut().enumerate() {
                            day.tmax_c += (i % 17) as f64;
                        }
                        if reverse {
                            days.reverse();
                        }
                        (c.cell, days)
                    }),
                )
                .unwrap();
            let Known::Is(q) = table(series).water_mm_y(county(), 2022, 2023).unwrap() else {
                panic!("missing complete series");
            };
            q.v.to_bits()
        };
        assert_eq!(run(false), run(true));
    }

    #[test]
    fn missing_days_and_cells_never_renormalize() {
        let mut series = CountyWeather::new(county(), &[cell(1, 1.0), cell(2, 0.5)]).unwrap();
        series.add_year(2022, [(1, year_days(2022, 5.0))]).unwrap();
        let days = year_days(2023, 5.0);
        series
            .add_year(2023, [(2, &days[1..]), (1, &days[..])])
            .unwrap();
        let data = table(series);
        for year in [2022, 2023] {
            assert_eq!(
                data.water_mm_y(county(), year - 1, year).unwrap(),
                Known::Unknown(UnknownWhy::Unrecorded)
            );
        }
    }

    #[test]
    fn bad_rows_and_duplicate_keys_refuse_without_partial_install() {
        assert!(CountyWeather::new(county(), &[]).is_err());
        assert!(CountyWeather::new(county(), &[cell(1, 0.3), cell(1, 0.4)]).is_err());
        for fraction in [f64::NAN, 0.0, -0.1, 1.1] {
            assert!(CountyWeather::new(county(), &[cell(1, fraction)]).is_err());
        }
        for lat in [f64::NAN, 90.0, -90.0, 91.0] {
            assert!(
                CountyWeather::new(
                    county(),
                    &[CountyCell {
                        latitude_deg: lat,
                        ..cell(1, 1.0)
                    }]
                )
                .is_err()
            );
        }
        let mut series = CountyWeather::new(county(), &[cell(1, 1.0)]).unwrap();
        let days = year_days(2024, 1.0);
        let d = days[0];
        for bad in [
            DaymetDay {
                prcp_mm: f64::NAN,
                ..d
            },
            DaymetDay { prcp_mm: -1.0, ..d },
            DaymetDay {
                tmax_c: f64::INFINITY,
                ..d
            },
            DaymetDay {
                tmin_c: -9999.0,
                ..d
            },
            DaymetDay { tmin_c: 36.0, ..d },
            DaymetDay {
                date: CivilDate::new(2023, 1, 1).unwrap(),
                ..d
            },
        ] {
            assert_eq!(
                series.add_year(2024, [(1, [bad])]).unwrap_err().code(),
                REF_218
            );
        }
        assert!(series.add_year(2024, [(1, [d, d])]).is_err());
        assert!(series.add_year(2024, [(2, [d])]).is_err());
        assert!(series.add_year(2024, [(1, [d]), (1, [d])]).is_err());
        assert!(series.add_year(2025, [(1, [d])]).is_err());
        series.add_year(2024, [(1, days)]).unwrap();
        assert!(series.add_year(2024, [(1, [d])]).is_err());
        let mut data = table(series);
        assert!(
            data.insert(CountyWeather::new(county(), &[cell(9, 1.0)]).unwrap())
                .is_err()
        );
        assert_eq!(data.water_mm_y(county(), 2023, 2024).unwrap(), value(365.0));
    }
}

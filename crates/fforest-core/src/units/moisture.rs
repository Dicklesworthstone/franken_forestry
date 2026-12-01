//! Exact wet/dry moisture laws, with no empirical shrinkage or mass factor.
use super::{Mass, MassGreen, MassOvenDry, Qty, Ratio, SiRepr, UnitsError};
fn check_wet(mc: Ratio) -> Result<(), UnitsError> {
    if mc < Ratio::ZERO || mc >= Ratio::ONE {
        Err(UnitsError::Domain("domain.mc_wb"))
    } else {
        Ok(())
    }
}
pub fn dry_from_wet(mc_wb: Ratio) -> Result<Ratio, UnitsError> {
    check_wet(mc_wb)?;
    Ratio::from_parts(mc_wb.num(), mc_wb.den() - mc_wb.num() as u64)
}
pub fn wet_from_dry(mc_db: Ratio) -> Result<Ratio, UnitsError> {
    if mc_db < Ratio::ZERO {
        return Err(UnitsError::Domain("domain.mc_db"));
    }
    let d = mc_db
        .den()
        .checked_add(mc_db.num() as u64)
        .ok_or(UnitsError::Overflow)?;
    Ratio::from_parts(mc_db.num(), d)
}
/// Implementations apply an unsigned dry-mass fraction before narrowing.
pub trait MoistureRepr: SiRepr {
    fn scale_mass_fraction(self, numerator: u64, denominator: u64) -> Result<Self, UnitsError>;
    fn is_negative(self) -> bool;
}
fn check_fraction(numerator: u64, denominator: u64) -> Result<(), UnitsError> {
    if denominator == 0 || numerator > denominator {
        Err(UnitsError::Domain("domain.dry_mass_fraction"))
    } else {
        Ok(())
    }
}
impl MoistureRepr for Ratio {
    fn scale_mass_fraction(self, numerator: u64, denominator: u64) -> Result<Self, UnitsError> {
        check_fraction(numerator, denominator)?;
        // i64 × u64 fits signed i128; u64 × u64 fits u128. Reduce the whole
        // product before narrowing, rather than materializing 1−MC as a Ratio.
        Ratio::from_wide(
            i128::from(self.num()) * i128::from(numerator),
            u128::from(self.den()) * u128::from(denominator),
        )
        .ok_or(UnitsError::Overflow)
    }
    fn is_negative(self) -> bool {
        self < Ratio::ZERO
    }
}
impl MoistureRepr for f64 {
    fn scale_mass_fraction(self, numerator: u64, denominator: u64) -> Result<Self, UnitsError> {
        check_fraction(numerator, denominator)?;
        let v = self * (numerator as f64 / denominator as f64);
        if v.is_finite() {
            Ok(v)
        } else {
            Err(UnitsError::Overflow)
        }
    }
    fn is_negative(self) -> bool {
        self < 0.0
    }
}
#[allow(private_bounds)]
pub fn oven_dry_from_green<R: MoistureRepr + super::qty::Arithmetic>(
    green: Qty<Mass, MassGreen, R>,
    mc_wb: Ratio,
) -> Result<Qty<Mass, MassOvenDry, R>, UnitsError> {
    check_wet(mc_wb)?;
    if green.value().is_negative() {
        return Err(UnitsError::Domain("domain.green_mass"));
    }
    Qty::new(
        green
            .value()
            .scale_mass_fraction(mc_wb.den() - mc_wb.num() as u64, mc_wb.den())?,
    )
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn plan_known_answers() {
        assert_eq!(
            dry_from_wet(Ratio::new(45, 100).unwrap()).unwrap(),
            Ratio::new(9, 11).unwrap()
        );
        assert_eq!(
            dry_from_wet(Ratio::new(55, 100).unwrap()).unwrap(),
            Ratio::new(11, 9).unwrap()
        );
        let green = Qty::<Mass, MassGreen, Ratio>::new(Ratio::new(1000, 1).unwrap()).unwrap();
        assert_eq!(
            oven_dry_from_green(green, Ratio::new(1, 2).unwrap())
                .unwrap()
                .value(),
            Ratio::new(500, 1).unwrap()
        );
    }
    #[test]
    fn roundtrip_and_domain() {
        for n in 0..100 {
            let wet = Ratio::new(n, 100).unwrap();
            assert_eq!(wet_from_dry(dry_from_wet(wet).unwrap()), Ok(wet));
        }
        for bad in [
            Ratio::new(-1, 100).unwrap(),
            Ratio::ONE,
            Ratio::new(2, 1).unwrap(),
        ] {
            assert_eq!(dry_from_wet(bad), Err(UnitsError::Domain("domain.mc_wb")));
        }
        assert!(wet_from_dry(Ratio::new(-1, 1).unwrap()).is_err());
        assert_eq!(
            wet_from_dry(Ratio::new(i64::MAX, 1).unwrap()),
            Ratio::from_parts(i64::MAX, 1_u64 << 63)
        );
        assert!(
            oven_dry_from_green(Qty::<Mass, MassGreen>::new(-1.0).unwrap(), Ratio::ZERO).is_err()
        );
    }
    #[test]
    fn full_width_moisture_cancels_before_narrowing() {
        let mc = Ratio::from_parts(1, u64::MAX).unwrap();
        let green = Qty::<Mass, MassGreen, Ratio>::new(Ratio::new(1, 2).unwrap()).unwrap();
        assert_eq!(
            oven_dry_from_green(green, mc).unwrap().value(),
            Ratio::from_parts(i64::MAX, u64::MAX).unwrap()
        );
        let floating = Qty::<Mass, MassGreen>::new(0.5).unwrap();
        assert_eq!(oven_dry_from_green(floating, mc).unwrap().value(), 0.5);
    }
}

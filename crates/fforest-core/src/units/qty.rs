use super::{
    BasisSet, BasisTag, ExactQty, MeasUnit, QuantityKind, Ratio, UnitRegistry, UnitRow, UnitsError,
};
use std::{
    marker::PhantomData,
    ops::{Add, Sub},
};

mod sealed {
    pub trait Dim {}
    pub trait Basis {}
    pub trait SiRepr {}
    pub trait LogRule {}
    pub trait Repr {}
}

/// Internal scalar operations are deliberately not a supertrait of public
/// Repr: a private module alone would not hide callable supertrait methods.
pub(super) trait Arithmetic: Repr {
    fn validate(self) -> Result<(), UnitsError>;
    fn unit(self) -> Option<MeasUnit> {
        None
    }
    fn scale(self) -> Option<u8> {
        None
    }
    fn matches_definition(_admission: &Self::Admission, _row: &UnitRow) -> bool {
        true
    }
    fn checked_add(self, rhs: Self) -> Result<Self, UnitsError>;
    fn checked_sub(self, rhs: Self) -> Result<Self, UnitsError>;
}
pub trait Dim: sealed::Dim {
    const KIND: QuantityKind;
}
pub trait Basis: sealed::Basis {
    fn tags() -> BasisSet;
    fn admits(kind: QuantityKind) -> bool;
}
/// Closed numeric representations; registry admission is carried by Qty.
/// This trait exposes no arithmetic on unadmitted ExactQty wire values.
///
/// ```compile_fail
/// use fforest_core::units::{Repr, UnitsError};
/// fn unadmitted_add<R: Repr>(a: R, b: R) -> Result<R, UnitsError> {
///     a.checked_add(b)
/// }
/// ```
pub trait Repr: sealed::Repr + Copy {
    #[doc(hidden)]
    type Admission: Clone + std::fmt::Debug + Eq;
}
/// Representations whose numeric value itself is in the dimension's SI unit.
pub trait SiRepr: Repr<Admission = ()> + sealed::SiRepr {}
/// Closed log-rule families. A family marker does not select an edition,
/// admit a merchandising rule, or provide an empirical recovery factor.
///
/// ```compile_fail
/// use fforest_core::units::LogRule;
/// struct Undeclared;
/// impl LogRule for Undeclared { const FAMILY: &'static str = "doyle"; }
/// ```
pub trait LogRule: sealed::LogRule {
    const FAMILY: &'static str;
}
macro_rules! log_rules {
    ($($name:ident => $family:literal),+ $(,)?) => {$(
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub struct $name;
        impl sealed::LogRule for $name {}
        impl LogRule for $name { const FAMILY: &'static str = $family; }
    )+};
}
log_rules! {
    Doyle => "doyle",
    ScribnerDecimalC => "scribner-decimal-c",
    InternationalQuarterInch => "international-quarter-inch",
}
macro_rules! dims{
    ($($d:ident),+$(,)?)=>{$(
        #[derive(Debug,Clone,Copy,PartialEq,Eq)] pub struct $d;
        impl sealed::Dim for $d{}
        impl Dim for $d{const KIND:QuantityKind=QuantityKind::$d;}
    )+}
}
dims!(Mass, Volume, Area, Length, Moisture, Carbon, Dimensionless);
macro_rules! basis {
    ($name:ident,$kind:ident,$tag:ident) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub struct $name;
        impl sealed::Basis for $name {}
        impl Basis for $name {
            fn tags() -> BasisSet {
                [BasisTag::$tag].into_iter().collect()
            }
            fn admits(kind: QuantityKind) -> bool {
                kind == QuantityKind::$kind
            }
        }
    };
}
basis!(MassGreen, Mass, Green);
basis!(MassOvenDry, Mass, OvenDry);
basis!(VolSolid, Volume, Solid);
basis!(VolStacked, Volume, Stacked);
basis!(MoistureWet, Moisture, WetBasis);
basis!(MoistureDry, Moisture, DryBasis);
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Unbased;
impl sealed::Basis for Unbased {}
impl Basis for Unbased {
    fn tags() -> BasisSet {
        BasisSet::new()
    }
    fn admits(k: QuantityKind) -> bool {
        !matches!(
            k,
            QuantityKind::Mass
                | QuantityKind::Volume
                | QuantityKind::Moisture
                | QuantityKind::LogScaleBoardFeet
        )
    }
}
impl Arithmetic for f64 {
    fn validate(self) -> Result<(), UnitsError> {
        if self.is_finite() {
            Ok(())
        } else {
            Err(UnitsError::NonFinite)
        }
    }
    fn checked_add(self, rhs: Self) -> Result<Self, UnitsError> {
        let v = self + rhs;
        if v.is_finite() {
            Ok(v)
        } else {
            Err(UnitsError::Overflow)
        }
    }
    fn checked_sub(self, rhs: Self) -> Result<Self, UnitsError> {
        let v = self - rhs;
        if v.is_finite() {
            Ok(v)
        } else {
            Err(UnitsError::Overflow)
        }
    }
}
impl sealed::Repr for f64 {}
impl Repr for f64 {
    type Admission = ();
}
impl sealed::SiRepr for f64 {}
impl SiRepr for f64 {}
impl Arithmetic for Ratio {
    fn validate(self) -> Result<(), UnitsError> {
        Ok(())
    }
    fn checked_add(self, rhs: Self) -> Result<Self, UnitsError> {
        self.checked_add(rhs).ok_or(UnitsError::Overflow)
    }
    fn checked_sub(self, rhs: Self) -> Result<Self, UnitsError> {
        self.checked_sub(rhs).ok_or(UnitsError::Overflow)
    }
}
impl sealed::Repr for Ratio {}
impl Repr for Ratio {
    type Admission = ();
}
impl sealed::SiRepr for Ratio {}
impl SiRepr for Ratio {}
impl Arithmetic for ExactQty {
    fn validate(self) -> Result<(), UnitsError> {
        Ok(())
    }
    fn unit(self) -> Option<MeasUnit> {
        Some(self.unit)
    }
    fn scale(self) -> Option<u8> {
        Some(self.scale)
    }
    fn matches_definition(admission: &UnitRow, row: &UnitRow) -> bool {
        admission == row
    }
    fn checked_add(self, rhs: Self) -> Result<Self, UnitsError> {
        self.checked_add(rhs)
    }
    fn checked_sub(self, rhs: Self) -> Result<Self, UnitsError> {
        self.checked_sub(rhs)
    }
}
impl sealed::Repr for ExactQty {}
impl Repr for ExactQty {
    type Admission = UnitRow;
}

/// Physical quantity with a dimension, basis and checked representation.
/// Floating-point and Ratio representations use SI-coherent units. ExactQty
/// enters only through from_exact with a caller-supplied unit registry. Its
/// admitted unit definition is retained and compared by every typed operation.
///
/// ```compile_fail
/// use fforest_core::units::{GreenTons,OvenDryTons};
/// let invalid = GreenTons::new(1.0).unwrap() + OvenDryTons::new(1.0).unwrap();
/// ```
/// ```compile_fail
/// use fforest_core::units::{Qty,Volume,VolSolid,VolStacked};
/// let invalid = Qty::<Volume,VolSolid>::new(1.0).unwrap() + Qty::<Volume,VolStacked>::new(1.0).unwrap();
/// ```
/// ```compile_fail
/// use fforest_core::units::{Dim,QuantityKind};
/// struct MyDim;
/// impl Dim for MyDim { const KIND: QuantityKind = QuantityKind::Mass; }
/// ```
/// ```compile_fail
/// use fforest_core::units::{GreenTons,OvenDryTons};
/// let green = GreenTons::new(1.0).unwrap();
/// let _ovendry: OvenDryTons = green.into();
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Qty<D: Dim, B: Basis, R: Repr = f64> {
    v: R,
    admission: R::Admission,
    marker: PhantomData<(D, B)>,
}
impl<D: Dim + Copy, B: Basis + Copy, R: Repr> Copy for Qty<D, B, R> where R::Admission: Copy {}
pub type GreenTons = Qty<Mass, MassGreen>;
pub type OvenDryTons = Qty<Mass, MassOvenDry>;
impl<D: Dim, B: Basis, R: Repr> Qty<D, B, R> {
    pub const fn value(&self) -> R {
        self.v
    }
    /// A checked unit/basis template. The value-specific form also keeps scale.
    pub fn spec(unit: MeasUnit, registry: &UnitRegistry) -> Result<QtySpec, UnitsError> {
        let row = registry
            .row(unit)
            .ok_or(UnitsError::UndeclaredUnitOrBasis)?;
        if !B::admits(D::KIND) || row.dimension != D::KIND {
            return Err(UnitsError::BasisMismatch);
        }
        let bases = B::tags();
        super::unit_registry::validate_bases(row, &bases)?;
        Ok(QtySpec {
            unit,
            bases,
            scale: None,
        })
    }
}
// The representation set is closed; external callers use these operations
// through concrete Qty types without receiving raw representation arithmetic.
#[allow(private_bounds)]
impl<D: Dim, B: Basis, R: Arithmetic> Qty<D, B, R> {
    fn from_repr(v: R, admission: R::Admission) -> Result<Self, UnitsError> {
        if !B::admits(D::KIND) {
            return Err(UnitsError::BasisMismatch);
        }
        v.validate()?;
        Ok(Self {
            v,
            admission,
            marker: PhantomData,
        })
    }
    pub fn checked_add(self, rhs: Self) -> Result<Self, UnitsError> {
        if self.admission != rhs.admission {
            return Err(UnitsError::UnregisteredConversion);
        }
        Self::from_repr(self.v.checked_add(rhs.v)?, self.admission)
    }
    pub fn checked_sub(self, rhs: Self) -> Result<Self, UnitsError> {
        if self.admission != rhs.admission {
            return Err(UnitsError::UnregisteredConversion);
        }
        Self::from_repr(self.v.checked_sub(rhs.v)?, self.admission)
    }
    pub fn value_spec(
        &self,
        unit: MeasUnit,
        registry: &UnitRegistry,
    ) -> Result<QtySpec, UnitsError> {
        if self.v.unit().is_some_and(|known| known != unit) {
            return Err(UnitsError::UnregisteredConversion);
        }
        let mut spec = Self::spec(unit, registry)?;
        let row = registry
            .row(unit)
            .ok_or(UnitsError::UndeclaredUnitOrBasis)?;
        if !R::matches_definition(&self.admission, row) {
            return Err(UnitsError::UnregisteredConversion);
        }
        spec.scale = self.v.scale();
        Ok(spec)
    }
}
#[allow(private_bounds)]
impl<D: Dim, B: Basis, R: SiRepr + Arithmetic> Qty<D, B, R> {
    pub fn new(v: R) -> Result<Self, UnitsError> {
        Self::from_repr(v, ())
    }
}
impl<D: Dim, B: Basis> Qty<D, B, ExactQty> {
    pub fn from_exact(value: ExactQty, registry: &UnitRegistry) -> Result<Self, UnitsError> {
        registry.validate_exact(&value, &B::tags())?;
        let row = registry
            .row(value.unit)
            .ok_or(UnitsError::UndeclaredUnitOrBasis)?;
        if row.dimension != D::KIND {
            return Err(UnitsError::BasisMismatch);
        }
        Self::from_repr(value, row.clone())
    }
}
#[allow(private_bounds)]
impl<D: Dim, B: Basis, R: Arithmetic> Add for Qty<D, B, R> {
    type Output = Result<Self, UnitsError>;
    fn add(self, rhs: Self) -> Self::Output {
        self.checked_add(rhs)
    }
}
#[allow(private_bounds)]
impl<D: Dim, B: Basis, R: Arithmetic> Sub for Qty<D, B, R> {
    type Output = Result<Self, UnitsError>;
    fn sub(self, rhs: Self) -> Self::Output {
        self.checked_sub(rhs)
    }
}

/// Unadmitted import DTO; operations must provide the registry that defines it.
#[derive(Debug, Clone, PartialEq)]
pub struct QtyValue {
    pub v: f64,
    pub unit: MeasUnit,
    pub bases: BasisSet,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QtySpec {
    pub unit: MeasUnit,
    pub bases: BasisSet,
    pub scale: Option<u8>,
}
impl QtyValue {
    pub fn checked_add(&self, rhs: &Self, registry: &UnitRegistry) -> Result<Self, UnitsError> {
        self.checked_add_in(rhs, registry)
    }
    pub fn checked_sub(&self, rhs: &Self, registry: &UnitRegistry) -> Result<Self, UnitsError> {
        self.checked_sub_in(rhs, registry)
    }
    /// Arithmetic on two values that [`UnitRegistry::require_combinable`] has admitted.
    pub(super) fn combine_admitted(&self, rhs: &Self, subtract: bool) -> Result<Self, UnitsError> {
        let v = if subtract {
            self.v - rhs.v
        } else {
            self.v + rhs.v
        };
        if !v.is_finite() {
            return Err(UnitsError::Overflow);
        }
        Ok(Self {
            v,
            unit: self.unit,
            bases: self.bases.clone(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::units::{MerchSpecId, RuleEditionId};
    #[test]
    fn typed_values_stay_finite() {
        assert_eq!(GreenTons::new(f64::NAN), Err(UnitsError::NonFinite));
        let a = GreenTons::new(f64::MAX).unwrap();
        assert_eq!(a + a, Err(UnitsError::Overflow));
        assert_eq!(
            (GreenTons::new(12.0).unwrap() + GreenTons::new(5.0).unwrap())
                .unwrap()
                .value(),
            17.0
        );
        assert!(Qty::<Length, MassGreen>::new(1.0).is_err());
    }
    #[test]
    fn untyped_arithmetic_never_converts_implicitly() {
        let reg = UnitRegistry::embedded().unwrap();
        let a = QtyValue {
            v: 1.0,
            unit: MeasUnit(1),
            bases: MassGreen::tags(),
        };
        let mut b = a.clone();
        b.bases = MassOvenDry::tags();
        assert_eq!(a.checked_add(&b, &reg), Err(UnitsError::BasisMismatch));
        b.bases = a.bases.clone();
        b.unit = MeasUnit(2);
        assert_eq!(
            a.checked_add(&b, &reg),
            Err(UnitsError::UnregisteredConversion)
        );
        b.unit = a.unit;
        assert_eq!(a.checked_add(&b, &reg).unwrap().v, 2.0);
    }
    #[test]
    fn exact_typed_quantity_checks_dimension_and_keeps_scale() {
        let reg = UnitRegistry::embedded().unwrap();
        assert!(
            Qty::<Mass, MassGreen, ExactQty>::from_exact(ExactQty::new(1, 0, MeasUnit(5)), &reg)
                .is_err()
        );
        assert!(
            Qty::<Mass, MassGreen, ExactQty>::from_exact(
                ExactQty::new(1, 0, MeasUnit(u32::MAX)),
                &reg
            )
            .is_err()
        );
        let q =
            Qty::<Mass, MassGreen, ExactQty>::from_exact(ExactQty::new(125, 2, MeasUnit(1)), &reg)
                .unwrap();
        assert_eq!(q.value_spec(MeasUnit(1), &reg).unwrap().scale, Some(2));
        assert_eq!(
            q.value_spec(MeasUnit(2), &reg),
            Err(UnitsError::UnregisteredConversion)
        );
        let b =
            Qty::<Mass, MassGreen, ExactQty>::from_exact(ExactQty::new(1, 0, MeasUnit(2)), &reg)
                .unwrap();
        assert_eq!(q + b, Err(UnitsError::UnregisteredConversion));
    }
    #[test]
    fn every_spec_factory_checks_unit_and_dimension() {
        let reg = UnitRegistry::embedded().unwrap();
        let length = Qty::<Length, Unbased>::new(1.0).unwrap();
        for unit in [MeasUnit(1), MeasUnit(u32::MAX)] {
            assert!(length.value_spec(unit, &reg).is_err());
            assert!(Qty::<Length, Unbased>::spec(unit, &reg).is_err());
        }
    }

    #[test]
    fn typed_exact_values_retain_the_admitted_unit_definition() {
        let base = include_str!("../../../../registries/units.toml");
        let registry = |factor| {
            UnitRegistry::parse(format!(
                "{base}\n[[unit]]\nid = 100\ndimension = \"Length\"\nsi = \"{factor}/1\"\nbases = []\n"
            ).as_bytes()).unwrap()
        };
        let first = registry(1);
        let identical = registry(1);
        let conflicting = registry(2);
        let raw = ExactQty::new(25, 1, MeasUnit(100));
        let a = Qty::<Length, Unbased, ExactQty>::from_exact(raw, &first).unwrap();
        let same = Qty::<Length, Unbased, ExactQty>::from_exact(raw, &identical).unwrap();
        let different = Qty::<Length, Unbased, ExactQty>::from_exact(raw, &conflicting).unwrap();
        assert_eq!(
            a.clone().checked_add(different.clone()),
            Err(UnitsError::UnregisteredConversion)
        );
        assert_eq!(
            a.clone().checked_sub(different),
            Err(UnitsError::UnregisteredConversion)
        );
        assert_eq!(
            a.value_spec(MeasUnit(100), &conflicting),
            Err(UnitsError::UnregisteredConversion)
        );
        assert_eq!(
            a.value_spec(MeasUnit(100), &identical).unwrap().scale,
            Some(1)
        );
        let sum = a.clone().checked_add(same.clone()).unwrap();
        assert_eq!(sum.value(), ExactQty::new(50, 1, MeasUnit(100)));
        assert_eq!(
            sum.value_spec(MeasUnit(100), &conflicting),
            Err(UnitsError::UnregisteredConversion)
        );
        assert_eq!(a.checked_sub(same).unwrap().value().mantissa, 0);
    }

    #[test]
    fn typed_values_round_trip_through_their_wire_value() {
        fn check<D: Dim, B: Basis>(si: MeasUnit, other: BasisTag, reg: &UnitRegistry) {
            let q = Qty::<D, B>::new(12.25).unwrap();
            let wire = q.to_value(si, reg).unwrap();
            assert_eq!((wire.v, &wire.bases), (12.25, &B::tags()));
            assert_eq!(wire.to_typed::<D, B>(reg).unwrap().value(), 12.25);
            let bases = [other].into_iter().collect();
            let wrong = QtyValue {
                bases,
                ..wire.clone()
            };
            assert_eq!(
                wrong.to_typed::<D, B>(reg).err(),
                Some(UnitsError::BasisMismatch)
            );
            let bases = BasisSet::new();
            let undeclared = QtyValue { bases, ..wire };
            assert_eq!(
                undeclared.to_typed::<D, B>(reg).err(),
                Some(UnitsError::UndeclaredUnitOrBasis)
            );
        }
        let reg = UnitRegistry::embedded().unwrap();
        check::<Mass, MassGreen>(MeasUnit(1), BasisTag::OvenDry, &reg);
        check::<Mass, MassOvenDry>(MeasUnit(1), BasisTag::Green, &reg);
        check::<Volume, VolSolid>(MeasUnit(11), BasisTag::Stacked, &reg);
        check::<Volume, VolStacked>(MeasUnit(11), BasisTag::Solid, &reg);
    }
    #[test]
    fn pound_and_kilogram_inputs_add_as_kilograms() {
        let reg = UnitRegistry::embedded().unwrap();
        let green = |unit| {
            let bases = MassGreen::tags();
            QtyValue {
                v: 1.0,
                unit,
                bases,
            }
            .to_typed::<Mass, MassGreen>(&reg)
            .unwrap()
        };
        let sum = (green(MeasUnit(2)) + green(MeasUnit(1))).unwrap();
        assert!((sum.value() - 1.453_592_37).abs() <= f64::EPSILON * 2.0);
        let pounds = sum.to_value(MeasUnit(2), &reg).unwrap().v;
        assert!((pounds - (1.0 + 1.0 / 0.453_592_37)).abs() <= 1e-14);
    }
    #[test]
    fn a_unit_without_an_si_factor_never_becomes_a_typed_quantity() {
        let reg = UnitRegistry::embedded().unwrap();
        let one = |unit, bases| {
            let value = QtyValue {
                v: 1.0,
                unit: MeasUnit(unit),
                bases,
            };
            reg.validate_value(&value).unwrap();
            value
        };
        // tCO2e has a typed dimension and no factor.
        assert_eq!(
            one(20, BasisSet::new()).to_typed::<Carbon, Unbased>(&reg),
            Err(UnitsError::UnregisteredConversion)
        );
        // Nominal lumber and log scale have no typed dimension, so each is another kind than volume.
        let log_scale = [
            BasisTag::Rule(RuleEditionId("doyle.v1".into())),
            BasisTag::Merch(MerchSpecId("logs.16ft".into())),
        ];
        for value in [
            one(15, BasisSet::new()),
            one(16, log_scale.into_iter().collect()),
        ] {
            assert_eq!(
                value.to_typed::<Volume, VolSolid>(&reg),
                Err(UnitsError::BasisMismatch)
            );
        }
    }
    #[test]
    fn no_cross_basis_output_10k() {
        let reg = UnitRegistry::embedded().unwrap();
        let bases_pool: [BasisSet; 6] = [
            MassGreen::tags(),
            MassOvenDry::tags(),
            [BasisTag::AtMoisture].into_iter().collect(),
            VolSolid::tags(),
            VolStacked::tags(),
            [BasisTag::WetBasis].into_iter().collect(),
        ];
        let units_pool = [
            MeasUnit(1),
            MeasUnit(2),
            MeasUnit(3),
            MeasUnit(11),
            MeasUnit(12),
        ];
        let mut s: u64 = 0x9e37_79b9_7f4a_7c15;
        let mut next = || -> u64 {
            s ^= s << 13;
            s ^= s >> 7;
            s ^= s << 17;
            s
        };
        for _ in 0..10_000 {
            let a = QtyValue {
                v: ((next() % 1000) as f64) * 0.25,
                unit: units_pool[(next() as usize) % units_pool.len()],
                bases: bases_pool[(next() as usize) % bases_pool.len()].clone(),
            };
            let b = QtyValue {
                v: ((next() % 1000) as f64) * 0.25,
                unit: units_pool[(next() as usize) % units_pool.len()],
                bases: bases_pool[(next() as usize) % bases_pool.len()].clone(),
            };
            if let Ok(sum) = a.checked_add(&b, &reg) {
                assert_eq!(sum.bases, a.bases);
                assert_eq!(sum.bases, b.bases);
                assert_eq!(sum.unit, a.unit);
                assert_eq!(sum.unit, b.unit);
            }
            if let Ok(diff) = a.checked_sub(&b, &reg) {
                assert_eq!(diff.bases, a.bases);
                assert_eq!(diff.bases, b.bases);
                assert_eq!(diff.unit, a.unit);
                assert_eq!(diff.unit, b.unit);
            }
        }
    }
}

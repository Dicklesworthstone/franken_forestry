//! Spatial support admission and exact coverage roll-ups (§9.4, BD-043).
//!
//! This checks support, additivity, identity, and supplied coverage evidence.
//! It returns exact integer areas and the combination a caller must perform;
//! it does not evaluate quantities, invent mass/revenue weights, fit a population
//! estimator, or mint a Claim. Coverage and amendment facts enter only through
//! the two input traits. No Landbase store, coordinates, or nominal FIA plot IDs
//! cross this boundary.
//!
//! `Sum` and `Mean` require disjoint coverage; `Join` may merge identical atoms
//! once, but conflicting atom areas always refuse. An explicit target requires
//! exact coverage equality. M0 stand-to-cell disaggregation remains refused:
//! no registered rule or estimator authority is implied by a DTO.

use super::evidence;
use fforest_core::canonical::{self, Canonical, Error as CanonicalError, Value, obj, require_fields, variant};
use fforest_core::ids::{
    BasketId, CellId, ClusterId, DocRef, DrawId, EvalId, FamilyDigest, Fips, GridId, LandbaseId,
    MixRuleId, OwnershipId, ParcelId, RegionId, SmzId, StandId, UnitId,
};
use fforest_core::refusal::{
    REF_102, REF_103, REF_105, REF_109, REF_110, REF_113, REF_119, REF_120, REF_123, REF_257,
    Refusal, RefusalCode,
};
use fforest_core::time::{ForestTime, PeriodId};
use fforest_core::units::{
    BasisSet, EvidenceClass, Interval, Known, MeasUnit, MeasurandId, RuleEditionId,
};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Support {
    pub landbase: Option<LandbaseId>,
    pub space: SpatialSupport,
    pub time: TemporalSupport,
    pub cluster: Option<ClusterId>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum TemporalSupport {
    Instant(ForestTime),
    /// The plan's closed interval, including a single instant.
    Span(Interval<ForestTime>),
    Period(PeriodId),
    Atemporal,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum SpatialSupport {
    Cell(CellId),
    Stand(StandId),
    Unit(UnitId),
    Parcel(ParcelId),
    Smz(SmzId),
    Ownership(OwnershipId),
    Basket(BasketId),
    County(Fips),
    Region(RegionId),
    NonSpatial,
    FuzzedPoint(FuzzedPoint),
    SealedWorld { family: FamilyDigest, draw: DrawId },
}

/// A coarse FIA support has no cell-location variant.
///
/// ```compile_fail
/// use fforest_claim::claim::support::CoarseSupport;
/// use fforest_core::ids::CellId;
/// fn recover(cell: CellId) -> CoarseSupport { CoarseSupport::Cell(cell) }
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CoarseSupport {
    Grid { grid: GridId, cell: u32 },
    County(Fips),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GridSpec {
    pub id: GridId,
    pub side_m: u32,
}

/// Checked coarse-only point. Retaining the supplied grid definition prevents
/// raw enum construction or later field mutation from bypassing its floor.
/// The grid is construction context, not a recovered plot location.
///
/// ```compile_fail
/// use fforest_claim::claim::support::FuzzedPoint;
/// fn narrow(point: &mut FuzzedPoint) { point.radius_m = 1; }
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FuzzedPoint {
    coarse: CoarseSupport,
    radius_m: u32,
    swap_probability_ppm: u32,
    grid: Option<GridSpec>,
}

impl FuzzedPoint {
    pub fn new(
        coarse: CoarseSupport,
        grid: Option<&GridSpec>,
        radius_m: u32,
        swap_probability_ppm: u32,
    ) -> Result<Self, Refusal> {
        // County support does not depend on an unrelated supplied grid.
        let grid = if matches!(coarse, CoarseSupport::Grid { .. }) {
            grid.cloned()
        } else {
            None
        };
        let point = Self {
            coarse,
            radius_m,
            swap_probability_ppm,
            grid,
        };
        point.validate()?;
        Ok(point)
    }

    pub fn coarse(&self) -> &CoarseSupport {
        &self.coarse
    }
    pub fn radius_m(&self) -> u32 {
        self.radius_m
    }
    pub fn swap_probability_ppm(&self) -> u32 {
        self.swap_probability_ppm
    }
    pub fn grid(&self) -> Option<&GridSpec> {
        self.grid.as_ref()
    }

    fn validate(&self) -> Result<(), Refusal> {
        if self.swap_probability_ppm > 1_000_000 {
            return Err(refusal(REF_110, "invalid-swap-probability"));
        }
        if self.swap_probability_ppm > 0 && !matches!(self.coarse, CoarseSupport::County(_)) {
            return Err(refusal(REF_120, "swapped-point-needs-county"));
        }
        match &self.coarse {
            CoarseSupport::Grid { grid: id, .. } => {
                if !self
                    .grid
                    .as_ref()
                    .is_some_and(|spec| spec.id == *id && spec.side_m >= 2_000.max(self.radius_m))
                {
                    return Err(refusal(REF_120, "fuzz-grid-resolution"));
                }
                canonical::to_bytes(id).map_err(|_| refusal(REF_110, "invalid-grid-id"))?;
            }
            CoarseSupport::County(_) => (),
        }
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ExtBy {
    Area,
    Mass,
    Volume,
    Count,
    Money,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum WeightKind {
    Area,
    Mass,
    Volume,
    Count,
    Revenue,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Additivity {
    Extensive { by: ExtBy },
    Intensive { weight: WeightKind },
    NonAdditive { rule: Option<MixRuleId> },
    Population { evalid: EvalId },
    Quantile,
}

/// Rule metadata only. Registration and application are not inferred from
/// possession of this value; OPEN-SUP-1's M0 default still refuses splitting.
#[derive(Clone, Debug, PartialEq)]
pub struct DisaggregationRule {
    pub id: RuleEditionId,
    pub measurand: MeasurandId,
    pub conserves: ExtBy,
    pub evidence: EvidenceClass,
    pub source: DocRef,
}

/// Coverage is a set of `(CellId, atom index, integer cm²)` records. Unknown
/// means unavailable evidence, whereas `Is(vec![])` is known empty coverage.
pub trait SupportAtoms {
    fn atoms(
        &self,
        landbase: LandbaseId,
        unit: &SpatialSupport,
        at: &TemporalSupport,
    ) -> Known<Vec<(CellId, u16, u32)>>;
}

/// The caller binds this proof source to the relevant measurand. `Is(true)`
/// establishes unchanged support/measurand; false requests re-estimation and
/// Unknown means no proof. No unknown answer is interpreted as false.
pub trait AmendmentProof {
    fn unchanged(&self, from: LandbaseId, to: LandbaseId, unit: &SpatialSupport) -> Known<bool>;
}

impl CoarseSupport {
    pub fn grid(spec: &GridSpec, cell: u32) -> Self {
        Self::Grid {
            grid: spec.id.clone(),
            cell,
        }
    }
}

impl SpatialSupport {
    /// The ingest caller supplies the grid definition it used to mint this
    /// coarse point. Its immutable payload retains the definition needed to
    /// recheck admission at later operation boundaries.
    pub fn fuzzed_point(
        coarse: CoarseSupport,
        grid: Option<&GridSpec>,
        radius_m: u32,
        swap_probability_ppm: u32,
    ) -> Result<Self, Refusal> {
        FuzzedPoint::new(coarse, grid, radius_m, swap_probability_ppm).map(Self::FuzzedPoint)
    }

    fn needs_landbase(&self) -> bool {
        !matches!(
            self,
            Self::NonSpatial | Self::County(_) | Self::Region(_) | Self::SealedWorld { .. }
        )
    }

    fn validate(&self) -> Result<(), Refusal> {
        fn id<T: Canonical>(value: &T) -> Result<(), Refusal> {
            canonical::to_bytes(value)
                .map(|_| ())
                .map_err(|_| refusal(REF_110, "invalid-support-id"))
        }
        match self {
            Self::Cell(_) => Ok(()),
            Self::Stand(value) => id(value),
            Self::Unit(value) => id(value),
            Self::Parcel(value) => id(value),
            Self::Smz(value) => id(value),
            Self::Ownership(value) => id(value),
            Self::Basket(value) => id(value),
            Self::County(value) => id(value),
            Self::Region(value) => id(value),
            Self::NonSpatial | Self::SealedWorld { .. } => Ok(()),
            Self::FuzzedPoint(point) => point.validate(),
        }
    }
}

impl Support {
    pub fn new(
        landbase: Option<LandbaseId>,
        space: SpatialSupport,
        time: TemporalSupport,
        cluster: Option<ClusterId>,
    ) -> Result<Self, Refusal> {
        let result = Self {
            landbase,
            space,
            time,
            cluster,
        };
        result.validate()?;
        Ok(result)
    }

    /// Recheck public DTO fields at each operation boundary. A fuzzed point
    /// carries the immutable grid context validated by `fuzzed_point`.
    pub fn validate(&self) -> Result<(), Refusal> {
        self.space.validate()?;
        if self.space.needs_landbase() && self.landbase.is_none() {
            return Err(refusal(REF_102, "missing-landbase"));
        }
        if let TemporalSupport::Period(period) = self.time {
            period
                .validate()
                .map_err(|_| refusal(REF_110, "invalid-period"))?;
        }
        if let Some(cluster) = &self.cluster {
            canonical::to_bytes(cluster).map_err(|_| refusal(REF_110, "invalid-cluster"))?;
        }
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SupportOp {
    Sum,
    Mean,
    Join,
}

pub struct Operand<'a> {
    pub support: &'a Support,
    pub additivity: &'a Additivity,
    pub measurand: &'a MeasurandId,
    pub unit: MeasUnit,
    pub bases: &'a BasisSet,
    pub evidence: &'a EvidenceClass,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LawfulPath {
    pub steps: Vec<String>,
    pub target: Option<Support>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub struct AtomKey {
    pub cell: CellId,
    pub index: u16,
}

/// Exact union geometry. Input areas follow operand order; atom order and the
/// total are independent of operand order. These are GIS coverage, not legal area.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CheckedCoverage {
    landbase: LandbaseId,
    atoms: BTreeMap<AtomKey, u32>,
    area_cm2: u64,
    input_areas_cm2: Vec<u64>,
}
impl CheckedCoverage {
    pub fn landbase(&self) -> LandbaseId {
        self.landbase
    }
    pub fn atoms(&self) -> &BTreeMap<AtomKey, u32> {
        &self.atoms
    }
    pub fn area_cm2(&self) -> u64 {
        self.area_cm2
    }
    pub fn input_areas_cm2(&self) -> &[u64] {
        &self.input_areas_cm2
    }
}

/// The calculation that support admission permits the caller to attempt.
/// `WeightedMean` requires the named physical weights; only Area weights are
/// supplied by `CheckedCoverage`. Population needs its evaluation's estimator.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Combination {
    /// Preserve the original operand and its support metadata unchanged.
    Carry,
    Sum {
        by: ExtBy,
    },
    WeightedMean {
        weight: WeightKind,
    },
    Population {
        evalid: EvalId,
    },
    Join,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LawfulSupport {
    evidence: EvidenceClass,
    combination: Combination,
    coverage: Option<CheckedCoverage>,
    target: Option<Support>,
}
impl LawfulSupport {
    pub fn evidence(&self) -> &EvidenceClass {
        &self.evidence
    }
    pub fn combination(&self) -> &Combination {
        &self.combination
    }
    pub fn coverage(&self) -> Option<&CheckedCoverage> {
        self.coverage.as_ref()
    }
    pub fn target(&self) -> Option<&Support> {
        self.target.as_ref()
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
#[allow(clippy::large_enum_variant)]
pub enum CheckOk {
    Lawful(LawfulSupport),
    /// No carried value, geometry or evidence class accompanies this outcome.
    ReEstimate {
        from: LandbaseId,
        to: LandbaseId,
    },
}

type Failure = (Refusal, LawfulPath);

fn refusal(code: RefusalCode, detail: &str) -> Refusal {
    Refusal::at(code, format!("claim.support.{detail}"))
        .expect("registered code and escaped support locator")
}

fn fail(code: RefusalCode, detail: &str, step: &'static str, to: Option<&Support>) -> Failure {
    (
        refusal(code, detail),
        LawfulPath {
            steps: vec![step.into()],
            target: to.cloned(),
        },
    )
}

fn component(text: &str) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    if text.is_empty() {
        return "%00".into();
    }
    let mut result = String::new();
    for byte in text.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-') {
            result.push(char::from(byte));
        } else {
            result.push('%');
            result.push(char::from(HEX[usize::from(byte >> 4)]));
            result.push(char::from(HEX[usize::from(byte & 15)]));
        }
    }
    result
}

fn space_key(space: &SpatialSupport) -> String {
    match space {
        SpatialSupport::Cell(c) => format!("cell-{}-{}-{}-{}", c.tile.y, c.tile.x, c.row, c.col),
        SpatialSupport::Stand(id) => format!("stand-{}", component(&id.0)),
        SpatialSupport::Unit(id) => format!("unit-{}", id.0),
        SpatialSupport::Parcel(id) => format!("parcel-{}", component(&id.0)),
        SpatialSupport::Smz(id) => format!("smz-{}", component(&id.0)),
        SpatialSupport::Ownership(id) => format!("ownership-{}", component(&id.0)),
        SpatialSupport::Basket(id) => format!("basket-{}", component(&id.0)),
        SpatialSupport::County(id) => format!("county-{}", id.as_str()),
        SpatialSupport::Region(id) => format!("region-{}", component(&id.0)),
        SpatialSupport::NonSpatial => "nonspatial".into(),
        SpatialSupport::FuzzedPoint(point) => match point.coarse() {
            CoarseSupport::Grid { grid, cell } => {
                format!("fuzz-grid-{}-{cell}", component(&grid.0))
            }
            CoarseSupport::County(id) => format!("fuzz-county-{}", id.as_str()),
        },
        SpatialSupport::SealedWorld { family, draw } => format!("sealed-{}-{}", family.0, draw.0),
    }
}

fn atom_key(key: &AtomKey) -> String {
    let c = key.cell;
    format!(
        "{}-{}-{}-{}-{}",
        c.tile.y, c.tile.x, c.row, c.col, key.index
    )
}

fn fuzzy_allows(point: &FuzzedPoint, target: &SpatialSupport) -> bool {
    match target {
        SpatialSupport::Region(_) | SpatialSupport::NonSpatial => true,
        SpatialSupport::County(county) => *point.coarse() == CoarseSupport::County(*county),
        // SpatialSupport has no separate Grid variant. The same coarse grid
        // (or county) is represented by its existing coarse-only FuzzedPoint.
        SpatialSupport::FuzzedPoint(other) => {
            point.coarse() == other.coarse() && point.grid() == other.grid()
        }
        _ => false,
    }
}

/// Check the requested support operation. `Join` preserves additivity; moving
/// marginal Quantile operands onto an aggregate support therefore refuses 123.
/// A Sum or Mean of quantiles refuses 103. An absent target leaves the union
/// unnamed; it never invents a Stand, ownership, cluster or Landbase identity.
#[allow(clippy::result_large_err)]
pub fn check(
    ops: &[Operand<'_>],
    op: SupportOp,
    to: Option<&Support>,
    atoms: &dyn SupportAtoms,
    amend: Option<&dyn AmendmentProof>,
) -> Result<CheckOk, Failure> {
    let Some(first) = ops.first() else {
        return Err(fail(
            REF_102,
            "no-operands",
            "Supply at least one supported operand.",
            to,
        ));
    };

    // P5B's evaluation failures take precedence over generic support/fuzz codes.
    let population = ops.iter().find_map(|operand| match operand.additivity {
        Additivity::Population { evalid } => Some(evalid),
        _ => None,
    });
    let any_fuzzed = ops
        .iter()
        .any(|operand| matches!(operand.support.space, SpatialSupport::FuzzedPoint(_)));
    if let Some(evalid) = population {
        if canonical::to_bytes(evalid).is_err()
            || ops.iter().any(|operand| !matches!(operand.additivity, Additivity::Population { evalid: other } if other == evalid))
        {
            return Err(fail(REF_257, "evaluation-mismatch", "Aggregate within one explicitly selected EVALID; keep evaluations separate.", to));
        }
    } else if any_fuzzed && op != SupportOp::Join {
        return Err(fail(
            REF_257,
            "missing-evaluation",
            "Use the population estimator for one explicitly selected EVALID.",
            to,
        ));
    }

    if ops
        .iter()
        .any(|operand| matches!(operand.additivity, Additivity::Quantile))
        && op != SupportOp::Join
    {
        return Err(fail(
            REF_103,
            "quantile-arithmetic",
            "Do not sum or average marginal quantiles; use joint draws for an aggregate distribution.",
            to,
        ));
    }
    if let Some(rule) = ops.iter().find_map(|operand| match operand.additivity {
        Additivity::NonAdditive { rule } => Some(rule),
        _ => None,
    }) {
        if rule
            .as_ref()
            .is_some_and(|id| canonical::to_bytes(id).is_err())
        {
            return Err(fail(
                REF_110,
                "invalid-mix-rule-id",
                "Supply a valid mix-rule identifier.",
                to,
            ));
        }
        let detail = rule.as_ref().map_or_else(
            || "missing-mix-rule".into(),
            |id| format!("unregistered-mix-rule.{}", component(&id.0)),
        );
        return Err(fail(
            REF_103,
            &detail,
            "Supply the registered mix rule; M0 does not admit an ad hoc mixing formula.",
            to,
        ));
    }

    for operand in ops {
        operand.support.validate().map_err(|error| {
            (
                error,
                LawfulPath {
                    steps: vec![
                        "Supply a valid support with its required Landbase identity.".into(),
                    ],
                    target: to.cloned(),
                },
            )
        })?;
        if operand.measurand.validate().is_err()
            || canonical::to_bytes(operand.bases).is_err()
            || canonical::to_bytes(operand.evidence).is_err()
        {
            return Err(fail(
                REF_110,
                "invalid-measurand",
                "Supply a structurally valid measurand and basis set.",
                to,
            ));
        }
        if operand.bases != first.bases || operand.bases != &operand.measurand.bases {
            return Err(fail(
                REF_105,
                "basis-mismatch",
                "Apply an explicit admitted basis conversion before combining operands.",
                to,
            ));
        }
        if operand.unit != first.unit {
            return Err(fail(
                REF_109,
                "unit-mismatch",
                "Apply an explicit registered unit conversion before combining operands.",
                to,
            ));
        }
        if operand.measurand.kind != first.measurand.kind {
            return Err(fail(
                REF_102,
                "measurand-kind-mismatch",
                "Combine operands measuring the same quantity kind.",
                to,
            ));
        }
        if operand.measurand.method != first.measurand.method {
            return Err(fail(
                REF_113,
                "method-edition-mismatch",
                "Apply the explicit directed edition mapping before combining operands.",
                to,
            ));
        }
        if operand.additivity != first.additivity || operand.support.time != first.support.time {
            return Err(fail(
                REF_102,
                "additivity-or-time-mismatch",
                "Use one additivity rule and matching temporal support.",
                to,
            ));
        }
    }
    if let Some(target) = to {
        target.validate().map_err(|error| {
            (
                error,
                LawfulPath {
                    steps: vec!["Supply a valid target support.".into()],
                    target: to.cloned(),
                },
            )
        })?;
        if target.time != first.support.time {
            return Err(fail(
                REF_102,
                "target-time-mismatch",
                "Align all operands and the target to the same temporal support.",
                to,
            ));
        }
    }

    // Coarser aggregation may combine distinct cells, but a single GridId
    // cannot mean different grid definitions within the same operation.
    // Check this independently of pairwise Join/target compatibility so an
    // all-fuzzed Population sum cannot hide the conflict behind a Region.
    let mut grids = BTreeMap::new();
    for support in ops.iter().map(|operand| operand.support).chain(to) {
        if let SpatialSupport::FuzzedPoint(point) = &support.space
            && let Some(grid) = point.grid()
            && let Some(side_m) = grids.insert(grid.id.clone(), grid.side_m)
            && side_m != grid.side_m
        {
            return Err(fail(
                REF_120,
                &format!("conflicting-grid-definition.{}", component(&grid.id.0)),
                "Supply one consistent grid definition for each GridId.",
                to,
            ));
        }
    }

    let combination = match (op, first.additivity) {
        (SupportOp::Join, _) => Combination::Join,
        (SupportOp::Sum, Additivity::Extensive { by }) => Combination::Sum { by: *by },
        (SupportOp::Mean, Additivity::Intensive { weight }) => {
            Combination::WeightedMean { weight: *weight }
        }
        (SupportOp::Sum, Additivity::Population { evalid }) => Combination::Population {
            evalid: evalid.clone(),
        },
        (SupportOp::Sum, Additivity::Intensive { .. }) => {
            return Err(fail(
                REF_102,
                "intensive-sum",
                "Use a weighted mean with the declared WeightKind.",
                to,
            ));
        }
        _ => {
            return Err(fail(
                REF_102,
                "unsupported-combination",
                "Use an extensive sum, a declared weighted mean, or the evaluation's population estimator.",
                to,
            ));
        }
    };

    let sealed = matches!(first.support.space, SpatialSupport::SealedWorld { .. });
    if ops
        .iter()
        .any(|o| matches!(o.support.space, SpatialSupport::SealedWorld { .. }) != sealed)
        || to.is_some_and(|target| {
            matches!(target.space, SpatialSupport::SealedWorld { .. }) != sealed
        })
        || sealed
            && (ops.iter().any(|o| o.support.space != first.support.space)
                || to.is_some_and(|target| target.space != first.support.space))
    {
        return Err(fail(
            REF_102,
            "sealed-world-mismatch",
            "Keep one sealed family/draw separate from ordinary supports.",
            to,
        ));
    }

    if matches!(first.additivity, Additivity::Quantile)
        && (ops.iter().any(|o| o.support.space != first.support.space)
            || to.is_some_and(|target| target.space != first.support.space))
    {
        return Err(fail(
            REF_123,
            "tail-from-marginals",
            "joint draws on (RealizationSetId, r)",
            to,
        ));
    }

    for operand in ops {
        if let SpatialSupport::FuzzedPoint(point) = &operand.support.space {
            let bad_target = to.is_some_and(|target| !fuzzy_allows(point, &target.space));
            // A broad output target cannot authorize first joining a coarse
            // FIA point to a finer operand. Population sums may aggregate
            // distinct counties into an explicit Region without such a join.
            let bad_operand = (op == SupportOp::Join || to.is_none())
                && ops
                    .iter()
                    .any(|other| !fuzzy_allows(point, &other.support.space));
            let bad = bad_target || bad_operand;
            if bad {
                return Err(fail(
                    REF_120,
                    "below-coarse-support",
                    "aggregate to the coarse support or coarser",
                    to,
                ));
            }
        }
    }
    if ops
        .iter()
        .any(|o| matches!(o.support.space, SpatialSupport::Stand(_)))
        && (to.is_some_and(|target| matches!(target.space, SpatialSupport::Cell(_)))
            || op == SupportOp::Join
                && ops
                    .iter()
                    .any(|o| matches!(o.support.space, SpatialSupport::Cell(_))))
    {
        return Err(fail(
            REF_102,
            "stand-disaggregation",
            "carry the stand claim by reference",
            to,
        ));
    }

    let landbases: BTreeSet<_> = ops.iter().filter_map(|o| o.support.landbase).collect();
    if to.is_some_and(|target| target.landbase.is_none()) && !landbases.is_empty() {
        return Err(fail(
            REF_119,
            "target-drops-landbase",
            "Retain the source Landbase identity, or name the destination and supply an amendment proof.",
            to,
        ));
    }
    let destination = to
        .and_then(|target| target.landbase)
        .or_else(|| (landbases.len() == 1).then(|| *landbases.first().expect("one Landbase")));
    if landbases.len() > 1 && to.and_then(|target| target.landbase).is_none() {
        return Err(fail(
            REF_119,
            "mixed-landbases-without-target",
            "Select a target Landbase and inspect fforest landbase diff before carrying values.",
            to,
        ));
    }
    let mut changed = None;
    if let Some(destination) = destination {
        // Stable order makes the first reported re-estimation independent of
        // input order when several source Landbases changed.
        for from in &landbases {
            if *from == destination {
                continue;
            }
            for operand in ops.iter().filter(|o| o.support.landbase == Some(*from)) {
                let answer =
                    amend.map(|proof| proof.unchanged(*from, destination, &operand.support.space));
                match answer {
                    Some(Known::Is(true)) => (),
                    Some(Known::Is(false)) => {
                        changed.get_or_insert(*from);
                    }
                    Some(Known::Unknown(_)) | None => {
                        let detail = format!(
                            "missing-amendment.from-{}.to-{}.{}",
                            from.0,
                            destination.0,
                            space_key(&operand.support.space)
                        );
                        return Err(fail(
                            REF_119,
                            &detail,
                            "Inspect fforest landbase diff and supply an amendment proof, or re-estimate on the target.",
                            to,
                        ));
                    }
                }
            }
        }
        if let Some(from) = changed {
            return Ok(CheckOk::ReEstimate {
                from,
                to: destination,
            });
        }
    }

    let class =
        evidence::meet_all(ops.iter().map(|operand| operand.evidence)).expect("nonempty operands");
    let lawful = |combination, coverage| {
        Ok(CheckOk::Lawful(LawfulSupport {
            evidence: class.clone(),
            combination,
            coverage,
            target: to.cloned(),
        }))
    };

    // A proven unchanged single support is a carry, not a new geometric sum.
    if op != SupportOp::Mean
        && ops.len() == 1
        && to.is_none_or(|target| target.space == first.support.space)
    {
        return lawful(Combination::Carry, None);
    }
    if any_fuzzed {
        if op != SupportOp::Join
            && ops
                .iter()
                .any(|operand| !matches!(operand.support.space, SpatialSupport::FuzzedPoint(_)))
        {
            return Err(fail(
                REF_102,
                "mixed-population-estimators",
                "Use an admitted estimator for mixed coarse population and ordinary spatial inputs.",
                to,
            ));
        }
        // Coarse support / evaluation admission carries no invented plot
        // footprint, population variance, or numerical estimator result.
        return lawful(combination, None);
    }
    if sealed || matches!(first.support.space, SpatialSupport::NonSpatial) {
        if op == SupportOp::Join
            && ops.iter().all(|o| o.support.space == first.support.space)
            && to.is_none_or(|target| target.space == first.support.space)
        {
            return lawful(combination, None);
        }
        return Err(fail(
            REF_102,
            "unproved-disjointness",
            "Supply disjoint spatial coverage or use a support-specific admitted operation.",
            to,
        ));
    }
    let Some(landbase) = destination else {
        return Err(fail(
            REF_102,
            "coverage-without-landbase",
            "Supply the Landbase that resolves all source and target coverage.",
            to,
        ));
    };
    let coverage = check_coverage(ops, op, to, atoms, landbase)?;
    if matches!(
        combination,
        Combination::WeightedMean {
            weight: WeightKind::Area
        }
    ) && coverage.area_cm2 == 0
    {
        return Err(fail(
            REF_102,
            "zero-area-weights",
            "A weighted mean requires a positive total weight.",
            to,
        ));
    }
    lawful(combination, Some(coverage))
}

#[allow(clippy::result_large_err)]
fn read_atoms(
    source: &dyn SupportAtoms,
    landbase: LandbaseId,
    support: &Support,
    to: Option<&Support>,
) -> Result<(BTreeMap<AtomKey, u32>, u64), Failure> {
    let Known::Is(rows) = source.atoms(landbase, &support.space, &support.time) else {
        let detail = format!(
            "unknown-coverage.landbase-{}.{}",
            landbase.0,
            space_key(&support.space)
        );
        return Err(fail(
            REF_102,
            &detail,
            "Resolve coverage for the named unit and Landbase; unknown coverage is not zero.",
            to,
        ));
    };
    let mut map = BTreeMap::new();
    let mut total = 0_u64;
    for (cell, index, area) in rows {
        let key = AtomKey { cell, index };
        if map.insert(key, area).is_some() {
            return Err(fail(
                REF_102,
                &format!("duplicate-source-atom.{}", atom_key(&key)),
                "Supply each coverage atom exactly once for a support.",
                to,
            ));
        }
        total = total.checked_add(u64::from(area)).ok_or_else(|| {
            fail(
                REF_102,
                "coverage-area-overflow",
                "Partition the operation so exact area totals remain representable.",
                to,
            )
        })?;
    }
    Ok((map, total))
}

#[allow(clippy::result_large_err)]
fn check_coverage(
    ops: &[Operand<'_>],
    op: SupportOp,
    to: Option<&Support>,
    source: &dyn SupportAtoms,
    landbase: LandbaseId,
) -> Result<CheckedCoverage, Failure> {
    let mut union = BTreeMap::new();
    let mut total = 0_u64;
    let mut input_areas = Vec::with_capacity(ops.len());
    for operand in ops {
        let (records, area) = read_atoms(source, landbase, operand.support, to)?;
        input_areas.push(area);
        for (key, area) in records {
            if let Some(existing) = union.get(&key) {
                if *existing != area {
                    return Err(fail(
                        REF_102,
                        &format!("conflicting-atom-area.{}", atom_key(&key)),
                        "Use one consistent integer area for each coverage atom.",
                        to,
                    ));
                }
                if op != SupportOp::Join {
                    return Err(fail(
                        REF_102,
                        &format!("overlap.{}", atom_key(&key)),
                        "Use disjoint supports; do not count an extensive observation or weight twice.",
                        to,
                    ));
                }
            } else {
                total = total.checked_add(u64::from(area)).ok_or_else(|| {
                    fail(
                        REF_102,
                        "coverage-area-overflow",
                        "Partition the operation so exact area totals remain representable.",
                        to,
                    )
                })?;
                union.insert(key, area);
            }
        }
    }
    if let Some(target) = to {
        let (expected, _) = read_atoms(source, landbase, target, to)?;
        let missing: Vec<_> = expected
            .keys()
            .filter(|key| !union.contains_key(*key))
            .map(atom_key)
            .collect();
        if !missing.is_empty() {
            return Err(fail(
                REF_102,
                &format!("coverage-gap.missing-{}", missing.join("+")),
                "Supply the target's missing atoms; a partial observation cannot be spread by an area fraction.",
                to,
            ));
        }
        let extra: Vec<_> = union
            .keys()
            .filter(|key| !expected.contains_key(*key))
            .map(atom_key)
            .collect();
        if !extra.is_empty() {
            return Err(fail(
                REF_102,
                &format!("outside-target.atoms-{}", extra.join("+")),
                "Use the complete input support or an admitted disaggregation rule; do not trim by area fraction.",
                to,
            ));
        }
        if let Some((key, _)) = union
            .iter()
            .find(|(key, area)| expected.get(*key) != Some(*area))
        {
            return Err(fail(
                REF_102,
                &format!("target-atom-area-mismatch.{}", atom_key(key)),
                "Reconcile source and target atom areas before aggregation.",
                to,
            ));
        }
    }
    Ok(CheckedCoverage {
        landbase,
        atoms: union,
        area_cm2: total,
        input_areas_cm2: input_areas,
    })
}

impl Canonical for GridSpec {
    fn to_value(&self) -> Value {
        obj([
            ("id", self.id.to_value()),
            ("side_m", self.side_m.to_value()),
        ])
    }

    fn from_value(v: &Value) -> Result<Self, CanonicalError> {
        require_fields(v, &["id", "side_m"])?;
        Ok(Self {
            id: GridId::from_value(v.get("id").expect("checked field"))?,
            side_m: u32::from_value(v.get("side_m").expect("checked field"))?,
        })
    }
}

impl Canonical for CoarseSupport {
    fn to_value(&self) -> Value {
        match self {
            Self::Grid { grid, cell } => variant(
                "Grid",
                obj([("cell", cell.to_value()), ("grid", grid.to_value())]),
            ),
            Self::County(fips) => variant("County", fips.to_value()),
        }
    }

    fn from_value(v: &Value) -> Result<Self, CanonicalError> {
        let f = v
            .as_object()
            .filter(|x| x.len() == 1)
            .ok_or_else(|| CanonicalError::new(0, "CoarseSupport needs one variant"))?;
        match f[0].0.as_str() {
            "Grid" => {
                require_fields(&f[0].1, &["cell", "grid"])?;
                Ok(Self::Grid {
                    grid: GridId::from_value(f[0].1.get("grid").expect("checked field"))?,
                    cell: u32::from_value(f[0].1.get("cell").expect("checked field"))?,
                })
            }
            "County" => Fips::from_value(&f[0].1).map(Self::County),
            _ => Err(CanonicalError::new(0, "unknown CoarseSupport variant")),
        }
    }
}

impl Canonical for FuzzedPoint {
    fn to_value(&self) -> Value {
        obj([
            ("coarse", self.coarse.to_value()),
            ("grid", self.grid.to_value()),
            ("radius_m", self.radius_m.to_value()),
            ("swap_probability_ppm", self.swap_probability_ppm.to_value()),
        ])
    }

    fn from_value(v: &Value) -> Result<Self, CanonicalError> {
        require_fields(v, &["coarse", "grid", "radius_m", "swap_probability_ppm"])?;
        let coarse = CoarseSupport::from_value(v.get("coarse").expect("checked field"))?;
        let grid = Option::<GridSpec>::from_value(v.get("grid").expect("checked field"))?;
        let radius_m = u32::from_value(v.get("radius_m").expect("checked field"))?;
        let swap_probability_ppm =
            u32::from_value(v.get("swap_probability_ppm").expect("checked field"))?;
        Self::new(coarse, grid.as_ref(), radius_m, swap_probability_ppm)
            .map_err(|e| CanonicalError::new(0, e.to_string()))
    }
}

impl Canonical for TemporalSupport {
    fn to_value(&self) -> Value {
        match self {
            Self::Instant(t) => variant("Instant", t.to_value()),
            Self::Span(s) => variant("Span", s.to_value()),
            Self::Period(p) => variant("Period", p.to_value()),
            Self::Atemporal => Value::str("Atemporal"),
        }
    }

    fn from_value(v: &Value) -> Result<Self, CanonicalError> {
        if v.as_str() == Some("Atemporal") {
            return Ok(Self::Atemporal);
        }
        let f = v
            .as_object()
            .filter(|x| x.len() == 1)
            .ok_or_else(|| CanonicalError::new(0, "TemporalSupport needs one variant"))?;
        match f[0].0.as_str() {
            "Instant" => ForestTime::from_value(&f[0].1).map(Self::Instant),
            "Span" => Interval::<ForestTime>::from_value(&f[0].1).map(Self::Span),
            "Period" => PeriodId::from_value(&f[0].1).map(Self::Period),
            _ => Err(CanonicalError::new(0, "unknown TemporalSupport variant")),
        }
    }
}

impl Canonical for SpatialSupport {
    fn to_value(&self) -> Value {
        match self {
            Self::Cell(x) => variant("Cell", x.to_value()),
            Self::Stand(x) => variant("Stand", x.to_value()),
            Self::Unit(x) => variant("Unit", x.to_value()),
            Self::Parcel(x) => variant("Parcel", x.to_value()),
            Self::Smz(x) => variant("Smz", x.to_value()),
            Self::Ownership(x) => variant("Ownership", x.to_value()),
            Self::Basket(x) => variant("Basket", x.to_value()),
            Self::County(x) => variant("County", x.to_value()),
            Self::Region(x) => variant("Region", x.to_value()),
            Self::NonSpatial => Value::str("NonSpatial"),
            Self::FuzzedPoint(x) => variant("FuzzedPoint", x.to_value()),
            Self::SealedWorld { family, draw } => variant(
                "SealedWorld",
                obj([("draw", draw.to_value()), ("family", family.to_value())]),
            ),
        }
    }

    fn from_value(v: &Value) -> Result<Self, CanonicalError> {
        if v.as_str() == Some("NonSpatial") {
            return Ok(Self::NonSpatial);
        }
        let f = v
            .as_object()
            .filter(|x| x.len() == 1)
            .ok_or_else(|| CanonicalError::new(0, "SpatialSupport needs one variant"))?;
        match f[0].0.as_str() {
            "Cell" => CellId::from_value(&f[0].1).map(Self::Cell),
            "Stand" => StandId::from_value(&f[0].1).map(Self::Stand),
            "Unit" => UnitId::from_value(&f[0].1).map(Self::Unit),
            "Parcel" => ParcelId::from_value(&f[0].1).map(Self::Parcel),
            "Smz" => SmzId::from_value(&f[0].1).map(Self::Smz),
            "Ownership" => OwnershipId::from_value(&f[0].1).map(Self::Ownership),
            "Basket" => BasketId::from_value(&f[0].1).map(Self::Basket),
            "County" => Fips::from_value(&f[0].1).map(Self::County),
            "Region" => RegionId::from_value(&f[0].1).map(Self::Region),
            "FuzzedPoint" => FuzzedPoint::from_value(&f[0].1).map(Self::FuzzedPoint),
            "SealedWorld" => {
                require_fields(&f[0].1, &["draw", "family"])?;
                Ok(Self::SealedWorld {
                    family: FamilyDigest::from_value(f[0].1.get("family").expect("checked field"))?,
                    draw: DrawId::from_value(f[0].1.get("draw").expect("checked field"))?,
                })
            }
            _ => Err(CanonicalError::new(0, "unknown SpatialSupport variant")),
        }
    }
}

impl Canonical for Support {
    fn to_value(&self) -> Value {
        obj([
            ("cluster", self.cluster.to_value()),
            ("landbase", self.landbase.to_value()),
            ("space", self.space.to_value()),
            ("time", self.time.to_value()),
        ])
    }

    fn from_value(v: &Value) -> Result<Self, CanonicalError> {
        require_fields(v, &["cluster", "landbase", "space", "time"])?;
        let landbase = Option::<LandbaseId>::from_value(v.get("landbase").expect("checked field"))?;
        let space = SpatialSupport::from_value(v.get("space").expect("checked field"))?;
        let time = TemporalSupport::from_value(v.get("time").expect("checked field"))?;
        let cluster = Option::<ClusterId>::from_value(v.get("cluster").expect("checked field"))?;
        Self::new(landbase, space, time, cluster)
            .map_err(|e| CanonicalError::new(0, e.to_string()))
    }
}

#[cfg(test)]
mod tests;

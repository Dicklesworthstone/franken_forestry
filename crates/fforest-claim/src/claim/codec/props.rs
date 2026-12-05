//! Philox property tests for FMT-CLAIM-2 (§7.4, BD-044).
//!
//! Seed key: first 8 bytes of `BLAKE3 derive_key("WP01-TEST/claim-codec", b"")`
//! as `PhiloxKey.seed` with `kernel = 0`, `tile = 0`.

use super::*;
use crate::claim::interval::{IntervalEnds, IntervalKind, IntervalMetadata, IntervalScope};
use crate::claim::provenance::ProvenanceNode;
use crate::claim::representation::{CodeClass, CodeClassTable, Representation};
use crate::claim::state::AbsenceClass;
use crate::claim::support::{
    Additivity, CoarseSupport, ExtBy, FuzzedPoint, GridSpec, SpatialSupport, Support,
    TemporalSupport, WeightKind,
};
use crate::claim::{Claim, ClaimDraft, EpistemicStatus, EvidenceClass, TransformCap};
use crate::measurand::MeasurandFamily;
use crate::uu::UuTerm;
use fforest_core::authz::{
    AllowedUse, BanReason, BasketSide, IsolationBoundary, Label, LabelTier, LicenceSet,
    LicenceTier, LicenceTierKey, NoticeEntry, OcapEntry, PossessionMode, SourceObligation,
    StatutoryFlag, SubjectScope,
};
use fforest_core::ids::{
    Anchor, AnchorPoint, AnchorRef, AoaId, BaselineId, BasketId, BranchRef, CELL_CLAIM, CELL_EVID,
    CELL_FCST, CellId, ClaimId, ClassCommitment, ClusterId, CodeClassId, CodeId, Digest32, DocRef,
    DrawId, EvalId, FamilyDigest, Fips, ForecastRef, FundId, GridId, HostId, HumanActId,
    InstitutionId, JustificationId, LandbaseId, LedgerCell, MethodEditionId, MixRuleId, ModelId,
    NationId, NdaId, OwnershipId, ParcelId, PersonId, Principal, ProjectionPolicyId,
    RealizationSpaceId, RefClassId, RegionId, RoleId, SemVer, SeriesId, SessionId, Sha256, SmzId,
    SourceId, StandId, SubjectRef, TenantId, TileId, TractId, TruthCommitment, UnitId, Url, WallId,
    WorldId, WorldKind,
};
use fforest_core::kernelctl::DeterminismClass;
use fforest_core::rand::{PhiloxKey, draw_u64};
use fforest_core::refusal::{REF_105, REF_113, Refusal};
use fforest_core::time::{
    ForestTime, PeriodId, RecordRef, TemporalStamp, TimeBounds, TimeEvidence, TimeInterval,
    TimeSource, VintageRef,
};
use fforest_core::units::{
    AxisBound, AxisKey, BasisSet, BasisTag, DistSpec, ExactQty, FlipBound, FlipMargin, Interval,
    MeasUnit, MeasurandId, MerchSpecId, QtySpec, QuantityKind, Ratio, RuleEditionId, ValidityBox,
};
use std::collections::{BTreeMap, BTreeSet};

pub(super) struct Rng {
    key: PhiloxKey,
    counter: u64,
}

impl Rng {
    pub(super) fn from_domain(domain: &'static str, tile: u32) -> Self {
        let d = Digest32::derive(domain, b"");
        let seed = u64::from_le_bytes(d.0[..8].try_into().expect("8 bytes"));
        Self {
            key: PhiloxKey {
                seed,
                kernel: 0,
                tile,
            },
            counter: 0,
        }
    }

    pub(super) fn next_u64(&mut self) -> u64 {
        let v = draw_u64(&self.key, self.counter);
        self.counter += 1;
        v
    }

    fn next_usize(&mut self, bound: usize) -> usize {
        (self.next_u64() as usize) % bound
    }

    fn next_bool(&mut self) -> bool {
        (self.next_u64() & 1) != 0
    }

    fn next_digest(&mut self) -> Digest32 {
        let mut b = [0u8; 32];
        for chunk in b.as_chunks_mut::<8>().0 {
            chunk.copy_from_slice(&self.next_u64().to_le_bytes());
        }
        Digest32(b)
    }

    fn next_key(&mut self, prefix: &str) -> String {
        format!("{prefix}-{}", self.next_u64() % 10_000)
    }

    fn next_slug(&mut self, prefix: &str) -> String {
        format!("{prefix}-{}", self.next_u64() % 10_000)
    }

    fn next_exact(&mut self, unit: MeasUnit) -> ExactQty {
        let m = (self.next_u64() as i64 as i128) % 1_000_000;
        let s = (self.next_u64() % 6) as u8;
        ExactQty::new(m, s, unit)
    }

    fn next_open_ratio(&mut self) -> Ratio {
        let den = (self.next_u64() % 98) + 2; // 2..=99
        let num = (self.next_u64() % (den - 1)) + 1; // 1..den
        Ratio::from_parts(num as i64, den).unwrap()
    }
}

pub(super) fn prop_code_table() -> CodeClassTable {
    CodeClassTable::new(vec![
        (
            CodeClassId::new("site_class").unwrap(),
            BTreeSet::from([
                CodeId::new("I").unwrap(),
                CodeId::new("II").unwrap(),
                CodeId::new("III").unwrap(),
            ]),
        ),
        (
            CodeClassId::new("hazard").unwrap(),
            BTreeSet::from([
                CodeId::new("low").unwrap(),
                CodeId::new("high").unwrap(),
            ]),
        ),
    ])
    .unwrap()
}

fn gen_bases(rng: &mut Rng) -> BasisSet {
    let pool = [
        BasisTag::Green,
        BasisTag::OvenDry,
        BasisTag::InsideBark,
        BasisTag::OutsideBark,
        BasisTag::Solid,
        BasisTag::Stacked,
        BasisTag::Merch(MerchSpecId("logs-16".into())),
        BasisTag::Rule(RuleEditionId("doyle-v1".into())),
    ];
    let mut set = BasisSet::new();
    let count = rng.next_usize(3);
    for _ in 0..count {
        set.insert(pool[rng.next_usize(pool.len())].clone());
    }
    set
}

fn gen_world(rng: &mut Rng) -> WorldKind {
    match rng.next_usize(4) {
        0 => WorldKind::Sim {
            world: WorldId(rng.next_digest()),
            truth: TruthCommitment::new(
                FamilyDigest(rng.next_digest()),
                rng.next_digest(),
                if rng.next_bool() {
                    vec![ClassCommitment::new(rng.next_key("cls"), rng.next_digest())]
                } else {
                    vec![]
                },
                HostId::new(rng.next_key("sealer")).unwrap(),
            )
            .unwrap(),
        },
        1 => {
            let rows = if rng.next_bool() {
                vec![
                    (CELL_EVID, rng.next_u64() % 1000, rng.next_digest()),
                    (CELL_CLAIM, rng.next_u64() % 1000, rng.next_digest()),
                ]
            } else {
                vec![(CELL_FCST, rng.next_u64() % 1000, rng.next_digest())]
            };
            let anchor = Anchor::new(rows).unwrap();
            let witness = rng.next_bool().then(|| rng.next_digest());
            WorldKind::Replay {
                as_of: AnchorRef::new(AnchorPoint::new(
                    ForestTime::from_micros((rng.next_u64() as i64) % 10_000_000),
                    anchor,
                    witness,
                )),
            }
        }
        2 => WorldKind::Shadow {
            tenant: TenantId::new(rng.next_slug("sh")).unwrap(),
        },
        _ => WorldKind::Real {
            tenant: TenantId::new(rng.next_slug("rl")).unwrap(),
        },
    }
}

fn gen_family(rng: &mut Rng) -> MeasurandFamily {
    match rng.next_usize(5) {
        0 => MeasurandFamily::World,
        1 => MeasurandFamily::Contract {
            rule: RuleEditionId(rng.next_key("rule")),
        },
        2 => MeasurandFamily::Counterfactual {
            branch: BranchRef(rng.next_digest()),
        },
        3 => MeasurandFamily::PopulationEffect {
            evidence: rng.next_digest(),
        },
        _ => MeasurandFamily::ModelContrast {
            branch: BranchRef(rng.next_digest()),
        },
    }
}

fn gen_support(rng: &mut Rng) -> Support {
    let space = match rng.next_usize(12) {
        0 => SpatialSupport::Cell(CellId {
            tile: TileId {
                y: (rng.next_u64() as i32) % 100,
                x: (rng.next_u64() as i32) % 100,
            },
            row: (rng.next_u64() % 64) as u16,
            col: (rng.next_u64() % 64) as u16,
        }),
        1 => SpatialSupport::Stand(StandId::new(rng.next_key("st")).unwrap()),
        2 => SpatialSupport::Unit(UnitId((rng.next_u64() % 500) as u32)),
        3 => SpatialSupport::Parcel(ParcelId::new(rng.next_key("pc")).unwrap()),
        4 => SpatialSupport::Smz(SmzId::new(rng.next_key("smz")).unwrap()),
        5 => SpatialSupport::Ownership(OwnershipId::new(rng.next_key("own")).unwrap()),
        6 => SpatialSupport::Basket(BasketId::new(rng.next_key("bsk")).unwrap()),
        7 => SpatialSupport::County(Fips::new("41039").unwrap()),
        8 => SpatialSupport::Region(RegionId::new(rng.next_key("reg")).unwrap()),
        9 => SpatialSupport::NonSpatial,
        10 => {
            if rng.next_bool() {
                let g = GridSpec {
                    id: GridId::new("g2km").unwrap(),
                    side_m: 2_500,
                };
                SpatialSupport::FuzzedPoint(
                    FuzzedPoint::new(
                        CoarseSupport::Grid {
                            grid: g.id.clone(),
                            cell: (rng.next_u64() % 100) as u32,
                        },
                        Some(&g),
                        1_609,
                        0,
                    )
                    .unwrap(),
                )
            } else {
                SpatialSupport::FuzzedPoint(
                    FuzzedPoint::new(
                        CoarseSupport::County(Fips::new("13121").unwrap()),
                        None,
                        1_609,
                        100_000,
                    )
                    .unwrap(),
                )
            }
        }
        _ => SpatialSupport::SealedWorld {
            family: FamilyDigest(rng.next_digest()),
            draw: DrawId(rng.next_digest()),
        },
    };
    let time = match rng.next_usize(4) {
        0 => TemporalSupport::Instant(ForestTime::from_micros((rng.next_u64() % 10_000) as i64)),
        1 => {
            let a = (rng.next_u64() % 5_000) as i64;
            let b = a + (rng.next_u64() % 5_000) as i64;
            TemporalSupport::Span(
                Interval::new(ForestTime::from_micros(a), ForestTime::from_micros(b)).unwrap(),
            )
        }
        2 => TemporalSupport::Period(PeriodId::month(2026, ((rng.next_u64() % 12) + 1) as u8).unwrap()),
        _ => TemporalSupport::Atemporal,
    };
    Support {
        landbase: rng.next_bool().then(|| LandbaseId(rng.next_digest())),
        space,
        time,
        cluster: rng
            .next_bool()
            .then(|| ClusterId::new(rng.next_key("cl")).unwrap()),
    }
}

fn gen_additivity(rng: &mut Rng) -> Additivity {
    match rng.next_usize(5) {
        0 => Additivity::Extensive {
            by: [
                ExtBy::Area,
                ExtBy::Mass,
                ExtBy::Volume,
                ExtBy::Count,
                ExtBy::Money,
            ][rng.next_usize(5)],
        },
        1 => Additivity::Intensive {
            weight: [
                WeightKind::Area,
                WeightKind::Mass,
                WeightKind::Volume,
                WeightKind::Count,
                WeightKind::Revenue,
            ][rng.next_usize(5)],
        },
        2 => Additivity::NonAdditive {
            rule: rng
                .next_bool()
                .then(|| MixRuleId::new(rng.next_key("mix")).unwrap()),
        },
        3 => Additivity::Population {
            evalid: EvalId::new(rng.next_key("ev")).unwrap(),
        },
        _ => Additivity::Quantile,
    }
}

fn gen_repr(rng: &mut Rng, unit: MeasUnit, table: &CodeClassTable) -> Representation {
    match rng.next_usize(7) {
        0 => {
            let d = match rng.next_usize(8) {
                0 => DistSpec::Normal {
                    mu: ((rng.next_u64() % 200) as f64) - 100.0,
                    sd: ((rng.next_u64() % 50) as f64) * 0.5,
                },
                1 => DistSpec::LogNormal {
                    mu: 1.0,
                    sigma: 0.25,
                },
                2 => DistSpec::Gamma {
                    k: 2.0,
                    theta: 1.5,
                },
                3 => DistSpec::Beta { a: 2.0, b: 5.0 },
                4 => DistSpec::StudentT {
                    mu: 0.0,
                    s: 1.0,
                    nu: 5.0,
                },
                5 => DistSpec::Uniform { lo: -1.0, hi: 2.0 },
                6 => DistSpec::Dirac {
                    at: rng.next_exact(unit),
                    basis: rng.next_digest(),
                },
                _ => DistSpec::Bernoulli {
                    p: rng.next_open_ratio(),
                },
            };
            Representation::Closed(d)
        }
        1 => Representation::Ensemble {
            space: RealizationSpaceId(rng.next_digest()),
            artifact: rng.next_digest(),
        },
        2 => {
            let base = ((rng.next_u64() % 100) as f64) - 50.0;
            Representation::Quantiles(vec![
                (0.1, base),
                (0.5, base + 1.5),
                (0.9, base + 4.0),
            ])
        }
        3 => {
            let kind = [
                IntervalKind::Enclosure,
                IntervalKind::PartialIdentification,
                IntervalKind::Confidence,
                IntervalKind::Prediction,
                IntervalKind::Credible,
                IntervalKind::JointRegion,
            ][rng.next_usize(6)];
            let level = match kind {
                IntervalKind::Enclosure | IntervalKind::PartialIdentification => None,
                _ => Some(rng.next_open_ratio()),
            };
            let lo = ExactQty::new((rng.next_u64() % 500) as i128, 0, unit);
            let hi = ExactQty::new(lo.mantissa + (rng.next_u64() % 500) as i128, 0, unit);
            let ends = match rng.next_usize(3) {
                0 => IntervalEnds::Closed { lo, hi },
                1 => IntervalEnds::Lower(lo),
                _ => IntervalEnds::Upper(hi),
            };
            let scope = if rng.next_bool() {
                IntervalScope::Marginal
            } else {
                IntervalScope::Simultaneous {
                    family: rng.next_digest(),
                }
            };
            let t0 = (rng.next_u64() % 1_000) as i64;
            let iv = ClaimInterval::new(
                ends,
                kind,
                level,
                IntervalMetadata {
                    target: rng.next_digest(),
                    population: rng.next_digest(),
                    horizon: TimeInterval::new(
                        ForestTime::from_micros(t0),
                        ForestTime::from_micros(t0 + 100),
                    )
                    .unwrap(),
                    conditioning: rng.next_digest(),
                    method: rng.next_digest(),
                    scope,
                },
                unit,
            )
            .unwrap();
            Representation::Interval(iv)
        }
        4 => {
            let cc = CodeClass::new(
                CodeClassId::new("site_class").unwrap(),
                CodeId::new(["I", "II", "III"][rng.next_usize(3)]).unwrap(),
                table,
            )
            .unwrap();
            Representation::Category(cc)
        }
        5 => Representation::Projected {
            value: rng.next_exact(unit),
            policy: ProjectionPolicyId(rng.next_digest()),
        },
        _ => Representation::Refused(
            Refusal::at(if rng.next_bool() { REF_105 } else { REF_113 }, "prop.refusal").unwrap(),
        ),
    }
}

fn gen_doc_ref(rng: &mut Rng) -> DocRef {
    let licence = match rng.next_usize(4) {
        0 => LicenceTier::T1PublicDomain,
        1 => LicenceTier::T2OpenAttribution {
            licence_id: "CC-BY-4.0".into(),
            required_notice: "notice".into(),
            change_note_required: rng.next_bool(),
        },
        2 => LicenceTier::T3IsolatedOrFactsOnly {
            boundary: IsolationBoundary::FactsOnlyNoRawExport,
            max_verbatim_bytes: 256,
        },
        _ => LicenceTier::T4Banned {
            reason: BanReason::PaidProprietarySeries,
        },
    };
    if rng.next_bool() {
        DocRef::Stored {
            cas: rng.next_digest(),
            locator: Url::parse("urn:fixture:stored").unwrap(),
            licence,
        }
    } else {
        DocRef::ReferenceOnly {
            sha256: Sha256(rng.next_digest().0),
            locator: Url::parse("urn:fixture:ref").unwrap(),
            licence,
        }
    }
}

fn gen_uu(rng: &mut Rng, unit: MeasUnit) -> Option<UuTerm> {
    match rng.next_usize(5) {
        0 => None,
        1 => Some(UuTerm::RefClass {
            class: RefClassId::new(rng.next_key("rc")).unwrap(),
            eps: rng.next_open_ratio(),
        }),
        2 => Some(UuTerm::CatchAll {
            h0: rng.next_open_ratio(),
        }),
        3 => {
            let bound = match rng.next_usize(3) {
                0 => FlipBound::Unbounded,
                1 => FlipBound::Bounded {
                    ceiling: rng.next_exact(unit),
                    source: gen_doc_ref(rng),
                },
                _ => FlipBound::Joint {
                    proof: rng.next_digest(),
                },
            };
            Some(UuTerm::FlipMargin(FlipMargin::new(
                rng.next_digest(),
                rng.next_exact(unit),
                bound,
            )))
        }
        _ => Some(UuTerm::NotDecisionRelevant {
            why: JustificationId(rng.next_digest()),
        }),
    }
}

fn gen_validity(rng: &mut Rng, unit: MeasUnit) -> ValidityBox {
    let mut axes = Vec::new();
    if rng.next_bool() {
        let m = MeasurandId::new(
            QuantityKind::Length,
            MethodEditionId::new("dbh.v1").unwrap(),
            BasisSet::new(),
        )
        .unwrap();
        let lo = ExactQty::new(10, 0, unit);
        let hi = ExactQty::new(10 + (rng.next_u64() % 100) as i128, 0, unit);
        axes.push((AxisKey::Measurand(m), AxisBound::Range { lo, hi }));
    }
    if rng.next_bool() {
        axes.push((
            AxisKey::Code(CodeClassId::new("species").unwrap()),
            AxisBound::Codes(BTreeSet::from([CodeId::new("loblolly").unwrap()])),
        ));
    }
    ValidityBox::new(axes).unwrap()
}

fn gen_label(rng: &mut Rng) -> Label {
    let tier = [
        LabelTier::Public,
        LabelTier::Internal,
        LabelTier::Venture,
        LabelTier::Mnpi,
    ][rng.next_usize(4)];
    let mut l = Label::public();
    l.tier = tier;
    if rng.next_bool() {
        l.tenants.insert(TenantId::new(rng.next_slug("t")).unwrap());
    }
    if rng.next_bool() {
        l.funds.insert(FundId::new(rng.next_key("f")).unwrap());
    }
    if rng.next_bool() {
        l.walls.insert(WallId::new(rng.next_key("w")).unwrap());
    }
    if rng.next_bool() {
        l.ndas.insert(NdaId(rng.next_digest()));
    }
    if rng.next_bool() {
        let mut sources = BTreeMap::new();
        sources.insert(
            "fia".into(),
            SourceObligation {
                terms_sha256: Sha256(rng.next_digest().0),
                terms_version: "2026".into(),
                tier: LicenceTierKey::T1,
                uses: BTreeSet::from([AllowedUse::Ingest, AllowedUse::Derive]),
                isolation: None,
                notice: Some(NoticeEntry {
                    source_id: "fia".into(),
                    licence_id: "PD".into(),
                    text: "public".into(),
                    change_note: None,
                }),
                entitlement: None,
                lineage: vec!["root".into()],
            },
        );
        l.licences = LicenceSet {
            tiers: BTreeSet::from([LicenceTierKey::T1]),
            sources,
        };
    }
    if rng.next_bool() {
        l.ocap.insert(OcapEntry {
            nation: NationId::new(rng.next_key("nat")).unwrap(),
            agreement: Some(rng.next_digest()),
            mode: PossessionMode::Custodial,
            scope: SubjectScope {
                units: vec![UnitId(1)],
                tracts: vec![TractId::new("tr-1").unwrap()],
                basket: None,
            },
            rights: BTreeSet::from(["read".into()]),
        });
    }
    if rng.next_bool() {
        l.basket_sides.insert((
            BasketId::new(rng.next_key("bsk")).unwrap(),
            if rng.next_bool() {
                BasketSide::Buy
            } else {
                BasketSide::Sell
            },
        ));
    }
    if rng.next_bool() {
        l.statutory.insert(StatutoryFlag::FiaTpoProtected);
    }
    l
}

fn gen_principal(rng: &mut Rng) -> Principal {
    match rng.next_usize(5) {
        0 => Principal::Model {
            id: ModelId::new(rng.next_key("mod")).unwrap(),
            version: SemVer {
                major: 1,
                minor: (rng.next_u64() % 10) as u16,
                patch: (rng.next_u64() % 10) as u16,
            },
        },
        1 => Principal::Agent {
            program: "fforest".into(),
            model: "test-model".into(),
            version: "0.1".into(),
            session: SessionId::new(rng.next_key("ses")).unwrap(),
        },
        2 => Principal::Human {
            person: PersonId::new(rng.next_key("per")).unwrap(),
            role: RoleId::new("analyst").unwrap(),
        },
        3 => Principal::Reference {
            institution: InstitutionId::new("USDA").unwrap(),
            series: SeriesId::new(rng.next_key("ser")).unwrap(),
        },
        _ => Principal::Baseline {
            id: BaselineId::new(rng.next_key("base")).unwrap(),
        },
    }
}

fn gen_time(rng: &mut Rng) -> TemporalStamp {
    let t0 = (rng.next_u64() % 10_000) as i64;
    let t1 = t0 + (rng.next_u64() % 1_000) as i64;
    let bounds = TimeBounds::new(
        ForestTime::from_micros(t0),
        ForestTime::from_micros(t1),
        TimeEvidence {
            source: [
                TimeSource::HostClock,
                TimeSource::Witness,
                TimeSource::Publisher,
                TimeSource::Mirror,
            ][rng.next_usize(4)],
            receipt: rng.next_bool().then(|| rng.next_digest()),
        },
    )
    .unwrap();
    TemporalStamp {
        valid: Interval::new(ForestTime::from_micros(t0), ForestTime::from_micros(t1)).unwrap(),
        collected: rng
            .next_bool()
            .then(|| ForestTime::from_micros(t0 + 1)),
        available: bounds,
        recorded: RecordRef {
            cell: LedgerCell::new(((rng.next_u64() % 8) + 1) as u16).unwrap(),
            seq: rng.next_u64() % 10_000,
            at: bounds,
        },
        vintage: rng.next_bool().then(|| VintageRef {
            source: SourceId::new(rng.next_key("src")).unwrap(),
            tag: rng.next_key("v"),
        }),
    }
}

fn gen_claim(rng: &mut Rng, table: &CodeClassTable) -> Claim {
    let unit = MeasUnit(((rng.next_u64() % 20) + 1) as u32);
    let transform = rng.next_digest();
    let ha = if rng.next_bool() {
        vec![HumanActId(rng.next_digest())]
    } else {
        vec![]
    };
    let docs = if rng.next_bool() {
        vec![gen_doc_ref(rng)]
    } else {
        vec![]
    };
    let (provenance, provenance_spill) =
        ProvenanceNode::from_edges(vec![], transform, ha, docs)
            .unwrap()
            .into_parts();
    let evidence = match rng.next_usize(8) {
        0 => EvidenceClass::Measured,
        1 => EvidenceClass::Derived,
        2 => EvidenceClass::ModelledCalibrated,
        3 => EvidenceClass::ModelledUncalibrated,
        4 => EvidenceClass::Transferred {
            aoa: AoaId(rng.next_digest()),
        },
        5 => EvidenceClass::Elicited,
        6 => EvidenceClass::Assumed,
        _ => EvidenceClass::Assertion,
    };
    let enc = rng.next_bool();
    let cap = TransformCap::derived(transform, evidence, enc);
    let bases = gen_bases(rng);
    let draft = ClaimDraft {
        world: gen_world(rng),
        subject: SubjectRef(rng.next_digest()),
        measurand: MeasurandId::new(
            QuantityKind::ALL[rng.next_usize(QuantityKind::ALL.len())],
            MethodEditionId::new(rng.next_key("meth")).unwrap(),
            bases.clone(),
        )
        .unwrap(),
        family: gen_family(rng),
        qty: QtySpec {
            unit,
            bases,
            scale: rng.next_bool().then(|| (rng.next_u64() % 6) as u8),
        },
        support: gen_support(rng),
        additivity: gen_additivity(rng),
        repr: gen_repr(rng, unit, table),
        epistemic: [
            EpistemicStatus::KnownKnown,
            EpistemicStatus::KnownUnknown,
            EpistemicStatus::Unmodelled,
        ][rng.next_usize(3)],
        absence: rng.next_bool().then(|| {
            [
                AbsenceClass::A0,
                AbsenceClass::A1,
                AbsenceClass::A2,
                AbsenceClass::A3,
                AbsenceClass::A4,
            ][rng.next_usize(5)]
        }),
        uu: gen_uu(rng, unit),
        validity: gen_validity(rng, unit),
        provenance,
        provenance_spill,
        confidentiality: gen_label(rng),
        origin: gen_principal(rng),
        forecast: rng.next_bool().then(|| ForecastRef(rng.next_digest())),
        time: gen_time(rng),
        determinism: [
            DeterminismClass::Exact,
            DeterminismClass::BitwisePortable,
            DeterminismClass::DeterministicPerIsa,
            DeterminismClass::ThreadVariant,
        ][rng.next_usize(4)],
        supersedes: rng.next_bool().then(|| ClaimId(rng.next_digest())),
    };
    Claim::new(draft, &[], cap).unwrap()
}

fn flip_digest(mut d: Digest32) -> Digest32 {
    d.0[0] ^= 1;
    d
}

fn rehash_claim(mut c: Claim) -> (ClaimId, Vec<u8>) {
    let body = encode_v2_body(&c).unwrap();
    let id = claim_id_v2(&body);
    c.id = id;
    assert_eq!(encode_v2(&c).unwrap(), body);
    (id, body)
}

#[test]
fn claim_id_changes_with_any_field() {
    let table = prop_code_table();
    let mut rng = Rng::from_domain("WP01-TEST/claim-codec", 0);

    for _ in 0..10_000 {
        let base = gen_claim(&mut rng, &table);
        let base_body = encode_v2(&base).unwrap();
        assert_eq!(base.id, claim_id_v2(&base_body));

        // Mutate each of the 21 non-id fields minimally in turn.
        // 1. world
        {
            let mut m = base.clone();
            m.world = match m.world {
                WorldKind::Real { .. } => WorldKind::Shadow {
                    tenant: TenantId::new("alt-shadow").unwrap(),
                },
                _ => WorldKind::Real {
                    tenant: TenantId::new("alt-real").unwrap(),
                },
            };
            let (id, body) = rehash_claim(m);
            assert_ne!(id, base.id);
            assert_eq!(id, ClaimId(Digest32::derive("FMT-CLAIM-2", &body)));
        }
        // 2. subject
        {
            let mut m = base.clone();
            m.subject = SubjectRef(flip_digest(m.subject.0));
            let (id, body) = rehash_claim(m);
            assert_ne!(id, base.id);
            assert_eq!(id, ClaimId(Digest32::derive("FMT-CLAIM-2", &body)));
        }
        // 3. measurand
        {
            let mut m = base.clone();
            m.measurand.kind = if m.measurand.kind == QuantityKind::Mass {
                QuantityKind::Volume
            } else {
                QuantityKind::Mass
            };
            let (id, body) = rehash_claim(m);
            assert_ne!(id, base.id);
            assert_eq!(id, ClaimId(Digest32::derive("FMT-CLAIM-2", &body)));
        }
        // 4. family
        {
            let mut m = base.clone();
            m.family = match m.family {
                MeasurandFamily::World => MeasurandFamily::PopulationEffect {
                    evidence: Digest32([0xEE; 32]),
                },
                _ => MeasurandFamily::World,
            };
            let (id, body) = rehash_claim(m);
            assert_ne!(id, base.id);
            assert_eq!(id, ClaimId(Digest32::derive("FMT-CLAIM-2", &body)));
        }
        // 5. qty
        {
            let mut m = base.clone();
            m.qty.scale = match m.qty.scale {
                None => Some(0),
                Some(s) => Some(s.wrapping_add(1)),
            };
            let (id, body) = rehash_claim(m);
            assert_ne!(id, base.id);
            assert_eq!(id, ClaimId(Digest32::derive("FMT-CLAIM-2", &body)));
        }
        // 6. support
        {
            let mut m = base.clone();
            m.support.landbase = Some(match m.support.landbase {
                None => LandbaseId(Digest32([0x5A; 32])),
                Some(lb) => LandbaseId(flip_digest(lb.0)),
            });
            let (id, body) = rehash_claim(m);
            assert_ne!(id, base.id);
            assert_eq!(id, ClaimId(Digest32::derive("FMT-CLAIM-2", &body)));
        }
        // 7. additivity
        {
            let mut m = base.clone();
            m.additivity = match m.additivity {
                Additivity::Quantile => Additivity::Extensive { by: ExtBy::Area },
                _ => Additivity::Quantile,
            };
            let (id, body) = rehash_claim(m);
            assert_ne!(id, base.id);
            assert_eq!(id, ClaimId(Digest32::derive("FMT-CLAIM-2", &body)));
        }
        // 8. repr
        {
            let mut m = base.clone();
            m.repr = match m.repr {
                Representation::Ensemble { space, artifact } => Representation::Ensemble {
                    space,
                    artifact: flip_digest(artifact),
                },
                _ => Representation::Ensemble {
                    space: RealizationSpaceId(Digest32([0x12; 32])),
                    artifact: Digest32([0x34; 32]),
                },
            };
            let (id, body) = rehash_claim(m);
            assert_ne!(id, base.id);
            assert_eq!(id, ClaimId(Digest32::derive("FMT-CLAIM-2", &body)));
        }
        // 9. epistemic
        {
            let mut m = base.clone();
            m.epistemic = match m.epistemic {
                EpistemicStatus::KnownKnown => EpistemicStatus::KnownUnknown,
                _ => EpistemicStatus::KnownKnown,
            };
            let (id, body) = rehash_claim(m);
            assert_ne!(id, base.id);
            assert_eq!(id, ClaimId(Digest32::derive("FMT-CLAIM-2", &body)));
        }
        // 10. evidence (private field: rebuild via from_decoded with flipped evidence)
        {
            let alt_ev = match base.evidence() {
                EvidenceClass::Measured => EvidenceClass::Derived,
                _ => EvidenceClass::Measured,
            };
            let m = Claim::from_decoded(
                base.id,
                base.world.clone(),
                base.subject,
                base.measurand.clone(),
                base.family.clone(),
                base.qty.clone(),
                base.support.clone(),
                base.additivity.clone(),
                base.repr.clone(),
                base.epistemic,
                alt_ev,
                base.enclosure_certified(),
                base.absence,
                base.uu.clone(),
                base.validity.clone(),
                base.provenance.clone(),
                base.confidentiality.clone(),
                base.origin.clone(),
                base.forecast,
                base.time.clone(),
                base.determinism,
                base.supersedes,
            );
            let (id, body) = rehash_claim(m);
            assert_ne!(id, base.id);
            assert_eq!(id, ClaimId(Digest32::derive("FMT-CLAIM-2", &body)));
        }
        // 11. enclosure_certified (private field, B3D-WP-01a-70)
        {
            let m = Claim::from_decoded(
                base.id,
                base.world.clone(),
                base.subject,
                base.measurand.clone(),
                base.family.clone(),
                base.qty.clone(),
                base.support.clone(),
                base.additivity.clone(),
                base.repr.clone(),
                base.epistemic,
                base.evidence().clone(),
                !base.enclosure_certified(),
                base.absence,
                base.uu.clone(),
                base.validity.clone(),
                base.provenance.clone(),
                base.confidentiality.clone(),
                base.origin.clone(),
                base.forecast,
                base.time.clone(),
                base.determinism,
                base.supersedes,
            );
            let (id, body) = rehash_claim(m);
            assert_ne!(id, base.id);
            assert_eq!(id, ClaimId(Digest32::derive("FMT-CLAIM-2", &body)));
        }
        // 12. absence
        {
            let mut m = base.clone();
            m.absence = match m.absence {
                None => Some(AbsenceClass::A0),
                Some(_) => None,
            };
            let (id, body) = rehash_claim(m);
            assert_ne!(id, base.id);
            assert_eq!(id, ClaimId(Digest32::derive("FMT-CLAIM-2", &body)));
        }
        // 13. uu
        {
            let mut m = base.clone();
            m.uu = match m.uu {
                None => Some(UuTerm::CatchAll {
                    h0: Ratio::new(1, 20).unwrap(),
                }),
                Some(_) => None,
            };
            let (id, body) = rehash_claim(m);
            assert_ne!(id, base.id);
            assert_eq!(id, ClaimId(Digest32::derive("FMT-CLAIM-2", &body)));
        }
        // 14. validity
        {
            let mut m = base.clone();
            m.validity = if m.validity.axes().is_empty() {
                ValidityBox::new(vec![(
                    AxisKey::Code(CodeClassId::new("alt").unwrap()),
                    AxisBound::Codes(BTreeSet::from([CodeId::new("x").unwrap()])),
                )])
                .unwrap()
            } else {
                ValidityBox::new(vec![]).unwrap()
            };
            let (id, body) = rehash_claim(m);
            assert_ne!(id, base.id);
            assert_eq!(id, ClaimId(Digest32::derive("FMT-CLAIM-2", &body)));
        }
        // 15. provenance
        {
            let mut m = base.clone();
            m.provenance = ProvenanceNode::from_edges(
                vec![],
                flip_digest(m.provenance.transform()),
                m.provenance.human_acts().to_vec(),
                m.provenance.docs().to_vec(),
            )
            .unwrap()
            .into_parts()
            .0;
            let (id, body) = rehash_claim(m);
            assert_ne!(id, base.id);
            assert_eq!(id, ClaimId(Digest32::derive("FMT-CLAIM-2", &body)));
        }
        // 16. confidentiality
        {
            let mut m = base.clone();
            m.confidentiality.tier = match m.confidentiality.tier {
                LabelTier::Public => LabelTier::Internal,
                _ => LabelTier::Public,
            };
            let (id, body) = rehash_claim(m);
            assert_ne!(id, base.id);
            assert_eq!(id, ClaimId(Digest32::derive("FMT-CLAIM-2", &body)));
        }
        // 17. origin
        {
            let mut m = base.clone();
            m.origin = match m.origin {
                Principal::Baseline { .. } => Principal::Human {
                    person: PersonId::new("alt-p").unwrap(),
                    role: RoleId::new("alt-r").unwrap(),
                },
                _ => Principal::Baseline {
                    id: BaselineId::new("alt-b").unwrap(),
                },
            };
            let (id, body) = rehash_claim(m);
            assert_ne!(id, base.id);
            assert_eq!(id, ClaimId(Digest32::derive("FMT-CLAIM-2", &body)));
        }
        // 18. forecast
        {
            let mut m = base.clone();
            m.forecast = match m.forecast {
                None => Some(ForecastRef(Digest32([0x7E; 32]))),
                Some(_) => None,
            };
            let (id, body) = rehash_claim(m);
            assert_ne!(id, base.id);
            assert_eq!(id, ClaimId(Digest32::derive("FMT-CLAIM-2", &body)));
        }
        // 19. time
        {
            let mut m = base.clone();
            m.time.recorded.seq = m.time.recorded.seq.wrapping_add(1);
            let (id, body) = rehash_claim(m);
            assert_ne!(id, base.id);
            assert_eq!(id, ClaimId(Digest32::derive("FMT-CLAIM-2", &body)));
        }
        // 20. determinism
        {
            let mut m = base.clone();
            m.determinism = match m.determinism {
                DeterminismClass::Exact => DeterminismClass::BitwisePortable,
                _ => DeterminismClass::Exact,
            };
            let (id, body) = rehash_claim(m);
            assert_ne!(id, base.id);
            assert_eq!(id, ClaimId(Digest32::derive("FMT-CLAIM-2", &body)));
        }
        // 21. supersedes
        {
            let mut m = base.clone();
            m.supersedes = match m.supersedes {
                None => Some(ClaimId(Digest32([0x9C; 32]))),
                Some(_) => None,
            };
            let (id, body) = rehash_claim(m);
            assert_ne!(id, base.id);
            assert_eq!(id, ClaimId(Digest32::derive("FMT-CLAIM-2", &body)));
        }
    }
}

#[test]
fn encode_decode_identity() {
    let table = prop_code_table();
    let mut rng = Rng::from_domain("WP01-TEST/claim-codec", 0);

    for _ in 0..10_000 {
        let c = gen_claim(&mut rng, &table);
        let wire = encode_v2(&c).unwrap();
        let DecodedClaim::V2(decoded) = decode_with_table(&wire, &table).unwrap() else {
            panic!("expected V2 claim");
        };
        assert_eq!(decoded, c);
        assert_eq!(encode_v2(&decoded).unwrap(), wire);
    }
}

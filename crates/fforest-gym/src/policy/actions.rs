//! Check declaration-order action arguments and decode typed effect intents.
use super::{NodeType, PolicyError, invalid};
use crate::wire::*;
use fforest_core::{
    ids::{MarketNodeId, MeasurementId, StandId},
    refusal::RefusalCode,
    time::ForestTime,
    units::{ProductClass, Ratio},
};
use std::collections::BTreeSet;

#[derive(Clone, Copy, Debug)]
pub(super) enum StandShape {
    SitePrep(SitePrepKind),
    Plant(StockClass),
    Herbicide(HerbicideKind),
    Fertilize,
    Thin(ThinKind, ThinTargetTag),
    Prune,
    DeferAge,
    DeferDate,
    FinalHarvest(WastePolicy),
    Regenerate(RegenMethod),
    Retain(RetentionKind),
}
#[derive(Clone, Copy, Debug)]
pub(super) enum ThinTargetTag {
    Ba,
    Tpa,
    Sdi,
    Share,
}
#[derive(Clone, Copy, Debug)]
pub(super) enum ContractShape {
    LumpSumStanding,
    PayAsCut,
    Delivered,
    Auction(AuctionKind),
    Negotiated,
    LongTermSupply,
    CostPlusProposed { cap: bool },
}
#[derive(Clone, Debug)]
pub(super) enum ActionShape {
    Stand(StandShape),
    Sell {
        count: usize,
        contract: ContractShape,
    },
    Reserve(ProductClass),
    Measure {
        count: usize,
    },
    Abstain {
        separating: bool,
    },
}
macro_rules! tag {
    ($text:expr, $kind:ident, $($variant:ident),+ $(,)?) => {
        match $text {
            $(stringify!($variant) => $kind::$variant,)+
            _ => return Err(invalid("emit", concat!("unsupported ", stringify!($kind), " tag"))),
        }
    };
}
struct ShapeReader<'a> {
    args: &'a [u32],
    dag: &'a [Node],
    types: &'a [NodeType],
    at: usize,
}
impl<'a> ShapeReader<'a> {
    fn next(&mut self) -> Result<usize, PolicyError> {
        let index =
            self.args
                .get(self.at)
                .copied()
                .ok_or_else(|| invalid("emit", "too few action arguments"))? as usize;
        self.at += 1;
        Ok(index)
    }
    fn kind(&mut self, expected: ScalarType) -> Result<(), PolicyError> {
        let i = self.next()?;
        if self.types[i] != NodeType::Scalar(expected) {
            return Err(invalid("emit", "action argument kind mismatch"));
        }
        Ok(())
    }
    fn money(&mut self) -> Result<(), PolicyError> {
        let i = self.next()?;
        if !matches!(self.types[i], NodeType::Scalar(ScalarType::Money { .. })) {
            return Err(invalid("emit", "Money argument required"));
        }
        Ok(())
    }
    fn qty(&mut self) -> Result<(), PolicyError> {
        let i = self.next()?;
        if !matches!(self.types[i], NodeType::Scalar(ScalarType::Qty { .. })) {
            return Err(invalid("emit", "Qty argument required"));
        }
        Ok(())
    }
    fn tag(&mut self) -> Result<&'a str, PolicyError> {
        let i = self.next()?;
        match &self.dag[i] {
            Node::Const(Scalar::Id(value)) => Ok(value),
            _ => Err(invalid(
                "emit",
                "structural enum tags must be constant Id nodes",
            )),
        }
    }
    fn count(&mut self) -> Result<usize, PolicyError> {
        let i = self.next()?;
        match self.dag[i] {
            Node::Const(Scalar::Ratio(value))
                if value.den() == 1 && (1..=4096).contains(&value.num()) =>
            {
                Ok(value.num() as usize)
            }
            _ => Err(invalid(
                "emit",
                "stand vectors require a constant integer length in 1..=4096",
            )),
        }
    }
    fn present(&mut self) -> Result<bool, PolicyError> {
        let i = self.next()?;
        match self.dag[i] {
            Node::Const(Scalar::Bool(value)) => Ok(value),
            _ => Err(invalid(
                "emit",
                "Option presence must be a constant Bool node",
            )),
        }
    }
    fn numbers(&mut self, count: usize) -> Result<(), PolicyError> {
        for _ in 0..count {
            self.kind(ScalarType::Ratio)?;
        }
        Ok(())
    }
    fn stands(&mut self) -> Result<usize, PolicyError> {
        let n = self.count()?;
        for _ in 0..n {
            self.kind(ScalarType::Id)?;
        }
        Ok(n)
    }
    fn finish(self) -> Result<(), PolicyError> {
        if self.at != self.args.len() {
            Err(invalid("emit", "extra action arguments"))
        } else {
            Ok(())
        }
    }
}

pub(super) fn check(
    action: TierActionKind,
    args: &[u32],
    dag: &[Node],
    types: &[NodeType],
) -> Result<ActionShape, PolicyError> {
    let mut r = ShapeReader {
        args,
        dag,
        types,
        at: 0,
    };
    let shape = match action {
        TierActionKind::Stand => {
            r.kind(ScalarType::Id)?;
            let shape = match r.tag()? {
                "SitePrep" => StandShape::SitePrep(tag!(
                    r.tag()?,
                    SitePrepKind,
                    MechanicalBed,
                    ShearPile,
                    Rip,
                    ChemicalOnly,
                    PrescribedBurn,
                    None
                )),
                "Plant" => {
                    r.kind(ScalarType::Id)?;
                    r.numbers(1)?;
                    StandShape::Plant(tag!(
                        r.tag()?,
                        StockClass,
                        BareRootOpenPollinated,
                        BareRootCmc,
                        ContainerizedVarietal,
                        NaturalSeedling
                    ))
                }
                "Herbicide" => StandShape::Herbicide(tag!(
                    r.tag()?,
                    HerbicideKind,
                    SitePrepBroadcast,
                    HerbaceousBand,
                    WoodyRelease
                )),
                "Fertilize" => {
                    r.numbers(2)?;
                    StandShape::Fertilize
                }
                "Thin" => {
                    let kind = tag!(
                        r.tag()?,
                        ThinKind,
                        Row,
                        FromBelow,
                        RowPlusFromBelow,
                        Free,
                        CommercialSelection
                    );
                    let target = match r.tag()? {
                        "ResidualBaFt2Ac" => ThinTargetTag::Ba,
                        "ResidualTpa" => ThinTargetTag::Tpa,
                        "ResidualSdi" => ThinTargetTag::Sdi,
                        "RemovalSharePermille" => ThinTargetTag::Share,
                        _ => return Err(invalid("emit", "unsupported ThinTarget tag")),
                    };
                    r.numbers(3)?;
                    StandShape::Thin(kind, target)
                }
                "Prune" => {
                    r.numbers(1)?;
                    StandShape::Prune
                }
                "Defer" => match r.tag()? {
                    "Age" => {
                        r.numbers(1)?;
                        StandShape::DeferAge
                    }
                    "Date" => {
                        r.kind(ScalarType::Id)?;
                        StandShape::DeferDate
                    }
                    _ => {
                        return Err(invalid(
                            "emit",
                            "Observed and PriceBand triggers require their external contracts",
                        ));
                    }
                },
                "FinalHarvest" => {
                    r.numbers(2)?;
                    StandShape::FinalHarvest(tag!(
                        r.tag()?,
                        WastePolicy,
                        LeaveOnSite,
                        LopAndScatter,
                        PileAndBurn,
                        BiomassChip
                    ))
                }
                "Regenerate" => {
                    let method = tag!(
                        r.tag()?,
                        RegenMethod,
                        Plant,
                        NaturalSeedTree,
                        NaturalShelterwood,
                        Coppice
                    );
                    r.numbers(1)?;
                    StandShape::Regenerate(method)
                }
                "Retain" => {
                    r.numbers(1)?;
                    StandShape::Retain(tag!(
                        r.tag()?,
                        RetentionKind,
                        Dispersed,
                        Aggregated,
                        RipSmzBuffer,
                        WildlifeSnags
                    ))
                }
                _ => return Err(invalid("emit", "unsupported Stand action tag")),
            };
            ActionShape::Stand(shape)
        }
        TierActionKind::Sell => {
            let count = r.stands()?;
            let contract = match r.tag()? {
                "LumpSumStanding" => ContractShape::LumpSumStanding,
                "PayAsCut" => ContractShape::PayAsCut,
                "Delivered" => ContractShape::Delivered,
                "Auction" => ContractShape::Auction(tag!(
                    r.tag()?,
                    AuctionKind,
                    SealedBidFirstPrice,
                    OralAscending
                )),
                "Negotiated" => ContractShape::Negotiated,
                "LongTermSupply" => {
                    r.kind(ScalarType::Id)?;
                    r.kind(ScalarType::Id)?;
                    ContractShape::LongTermSupply
                }
                "CostPlusProposed" => {
                    r.numbers(1)?;
                    let cap = r.present()?;
                    if cap {
                        r.money()?;
                    }
                    ContractShape::CostPlusProposed { cap }
                }
                _ => return Err(invalid("emit", "unsupported ContractForm tag")),
            };
            ActionShape::Sell { count, contract }
        }
        TierActionKind::Reserve => {
            r.kind(ScalarType::Id)?;
            let product = tag!(
                r.tag()?,
                ProductClass,
                Sawlog,
                ChipNSaw,
                Panelwood,
                Pulpwood,
                Pelletwood,
                Biomass
            );
            r.qty()?;
            ActionShape::Reserve(product)
        }
        TierActionKind::Measure => {
            r.kind(ScalarType::Id)?;
            ActionShape::Measure { count: r.stands()? }
        }
        TierActionKind::Abstain => {
            r.kind(ScalarType::Id)?;
            let separating = r.present()?;
            if separating {
                r.kind(ScalarType::Id)?;
            }
            ActionShape::Abstain { separating }
        }
    };
    r.finish()?;
    Ok(shape)
}

fn id(args: &[Scalar], i: usize) -> Result<&str, PolicyError> {
    match &args[i] {
        Scalar::Id(value) => Ok(value),
        _ => Err(invalid("emit", "Id argument required")),
    }
}
fn integer(args: &[Scalar], i: usize, max: u64) -> Result<u64, PolicyError> {
    match args[i] {
        Scalar::Ratio(value)
            if value.den() == 1 && value.num() >= 0 && value.num() as u64 <= max =>
        {
            Ok(value.num() as u64)
        }
        _ => Err(invalid(
            "emit",
            "integer action argument is outside its declared field range",
        )),
    }
}
fn small(args: &[Scalar], i: usize) -> Result<u16, PolicyError> {
    Ok(integer(args, i, u16::MAX as u64)? as u16)
}
fn date(args: &[Scalar], i: usize) -> Result<ForestTime, PolicyError> {
    ForestTime::from_canonical_micros(id(args, i)?).map_err(|_| {
        invalid(
            "emit",
            "date argument requires canonical ForestTime microseconds",
        )
    })
}
fn window(args: &[Scalar], i: usize) -> Result<AgeWindow, PolicyError> {
    let min_y = small(args, i)?;
    let max_y = small(args, i + 1)?;
    if min_y > max_y {
        return Err(invalid("emit", "inverted age window"));
    }
    Ok(AgeWindow { min_y, max_y })
}
pub(super) fn live_code(code: RefusalCode) -> Result<(), PolicyError> {
    if code.is_retired() || RefusalCode::parse(&code.to_string()).is_err() {
        return Err(invalid("refusal", "unknown or retired refusal code"));
    }
    Ok(())
}
fn stands(args: &[Scalar], begin: usize, count: usize) -> Result<Vec<StandId>, PolicyError> {
    let mut result = Vec::with_capacity(count);
    let mut unique = BTreeSet::new();
    for i in begin..begin + count {
        let stand = StandId::new(id(args, i)?).map_err(|_| invalid("emit", "invalid StandId"))?;
        if !unique.insert(stand.clone()) {
            return Err(invalid("emit", "repeated stand in action vector"));
        }
        result.push(stand);
    }
    Ok(result)
}
pub(super) fn decode(shape: &ActionShape, args: &[Scalar]) -> Result<TierAction, PolicyError> {
    Ok(match shape {
        ActionShape::Stand(shape) => {
            let stand =
                StandId::new(id(args, 0)?).map_err(|_| invalid("emit", "invalid StandId"))?;
            let action = match *shape {
                StandShape::SitePrep(kind) => Action::SitePrep { kind },
                StandShape::Plant(stock) => {
                    let text = id(args, 2)?;
                    let species = text
                        .parse::<u16>()
                        .map_err(|_| invalid("emit", "species code must be a canonical u16 Id"))?;
                    if species.to_string() != text {
                        return Err(invalid("emit", "species code must be a canonical u16 Id"));
                    }
                    Action::Plant {
                        species: SpeciesCode(species),
                        tpa: small(args, 3)?,
                        stock,
                    }
                }
                StandShape::Herbicide(kind) => Action::Herbicide { kind },
                StandShape::Fertilize => Action::Fertilize {
                    n_lb_ac: small(args, 2)?,
                    p_lb_ac: small(args, 3)?,
                },
                StandShape::Thin(kind, target) => {
                    let n = small(args, 4)?;
                    let target = match target {
                        ThinTargetTag::Ba => ThinTarget::ResidualBaFt2Ac(n),
                        ThinTargetTag::Tpa => ThinTarget::ResidualTpa(n),
                        ThinTargetTag::Sdi => ThinTarget::ResidualSdi(n),
                        ThinTargetTag::Share if n <= 1000 => ThinTarget::RemovalSharePermille(n),
                        _ => return Err(invalid("emit", "removal share exceeds 1000 permille")),
                    };
                    Action::Thin {
                        kind,
                        target,
                        window: window(args, 5)?,
                    }
                }
                StandShape::Prune => Action::Prune {
                    lift_ft: integer(args, 2, u8::MAX as u64)? as u8,
                },
                StandShape::DeferAge => Action::Defer {
                    until: Trigger::Age(small(args, 3)?),
                },
                StandShape::DeferDate => Action::Defer {
                    until: Trigger::Date(date(args, 3)?),
                },
                StandShape::FinalHarvest(waste) => Action::FinalHarvest {
                    window: window(args, 2)?,
                    waste,
                },
                StandShape::Regenerate(method) => Action::Regenerate {
                    method,
                    within_d: integer(args, 3, u32::MAX as u64)? as u32,
                },
                StandShape::Retain(kind) => Action::Retain {
                    share_permille: integer(args, 2, 1000)? as u16,
                    kind,
                },
            };
            TierAction::Stand { stand, action }
        }
        ActionShape::Sell { count, contract } => {
            let stands = stands(args, 1, *count)?;
            let at = 1 + *count;
            let contract = match *contract {
                ContractShape::LumpSumStanding => ContractForm::LumpSumStanding,
                ContractShape::PayAsCut => ContractForm::PayAsCut,
                ContractShape::Delivered => ContractForm::Delivered,
                ContractShape::Auction(kind) => ContractForm::Auction(kind),
                ContractShape::Negotiated => ContractForm::Negotiated,
                ContractShape::LongTermSupply => {
                    let from = date(args, at + 1)?;
                    let until = date(args, at + 2)?;
                    if from >= until {
                        return Err(invalid("emit", "empty or inverted contract term"));
                    }
                    ContractForm::LongTermSupply {
                        term: fforest_core::units::Interval::new(from, until)
                            .map_err(|_| invalid("emit", "invalid contract term"))?,
                    }
                }
                ContractShape::CostPlusProposed { cap } => {
                    let Scalar::Ratio(fee_rate) = args[at + 1] else {
                        return Err(invalid("emit", "fee rate must be Ratio"));
                    };
                    if fee_rate < Ratio::ZERO {
                        return Err(invalid("emit", "negative cost-plus fee"));
                    }
                    let cost_cap = if cap {
                        let Scalar::Money(ref m) = args[at + 3] else {
                            return Err(invalid("emit", "cost cap must be Money"));
                        };
                        if m.mantissa < 0 {
                            return Err(invalid("emit", "negative cost cap"));
                        }
                        Some(m.clone())
                    } else {
                        None
                    };
                    ContractForm::CostPlusProposed { fee_rate, cost_cap }
                }
            };
            TierAction::Sell { stands, contract }
        }
        ActionShape::Reserve(product) => {
            let node = MarketNodeId::new(id(args, 0)?)
                .map_err(|_| invalid("emit", "invalid MarketNodeId"))?;
            let Scalar::Qty(volume) = args[2] else {
                return Err(invalid("emit", "reserve requires Qty"));
            };
            if volume.mantissa <= 0 {
                return Err(invalid("emit", "reserve volume must be positive"));
            }
            TierAction::Reserve {
                node,
                product: *product,
                volume,
            }
        }
        ActionShape::Measure { count } => {
            let measurement = MeasurementId::new(id(args, 0)?)
                .map_err(|_| invalid("emit", "invalid MeasurementId"))?;
            TierAction::Measure {
                measurement,
                stands: stands(args, 2, *count)?,
            }
        }
        ActionShape::Abstain { separating } => {
            let code = RefusalCode::parse(id(args, 0)?)
                .map_err(|_| invalid("emit", "invalid refusal code"))?;
            live_code(code)?;
            let separating = if *separating {
                Some(
                    MeasurementId::new(id(args, 2)?)
                        .map_err(|_| invalid("emit", "invalid separating MeasurementId"))?,
                )
            } else {
                None
            };
            TierAction::Abstain { code, separating }
        }
    })
}

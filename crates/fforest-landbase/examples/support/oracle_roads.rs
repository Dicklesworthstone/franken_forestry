//! Shared input grammar for the read-only haul and settlement examples.
//! The binary format omits the market cells and both edge declarations.
use fforest_core::ids::{
    CellId, Digest32, EdgeId, LandbaseId, MarketNodeId, NodeId, TileId, UnitId,
};
use fforest_landbase::{DistanceBasis, RouteTables};
use std::error::Error;

pub struct OracleRoads {
    pub id: LandbaseId,
    pub unit: UnitId,
    pub basis: DistanceBasis,
    one_way: Vec<EdgeId>,
    off_property: Vec<EdgeId>,
    cells: Vec<(MarketNodeId, CellId)>,
}

impl OracleRoads {
    pub fn parse(root: &str, unit: &str, args: &[String]) -> Result<Self, Box<dyn Error>> {
        const USAGE: &str = "expected BASIS ONE_WAY OFF_PROPERTY MARKET=Y,X,ROW,COL ...";
        let [basis, one_way, off_property, cells @ ..] = args else {
            return Err(USAGE.into());
        };
        if cells.is_empty() {
            return Err(USAGE.into());
        }
        let edges = |list: &str| {
            if list == "-" {
                Ok(Vec::new())
            } else {
                list.split(',')
                    .map(EdgeId::new)
                    .collect::<Result<Vec<_>, _>>()
            }
        };
        let mut roster = Vec::new();
        for spec in cells {
            let (id, coords) = spec.split_once('=').ok_or(USAGE)?;
            let parts: Vec<_> = coords.split(',').collect();
            let [y, x, row, col] = parts.as_slice() else {
                return Err(USAGE.into());
            };
            roster.push((
                MarketNodeId::new(id)?,
                CellId {
                    tile: TileId {
                        y: y.parse()?,
                        x: x.parse()?,
                    },
                    row: row.parse()?,
                    col: col.parse()?,
                },
            ));
        }
        Ok(Self {
            id: LandbaseId(Digest32::from_hex_full(root)?),
            unit: UnitId(unit.parse()?),
            basis: match basis.as_str() {
                "GeodesicEllipsoid" => DistanceBasis::GeodesicEllipsoid,
                "LocalTangentGround" => DistanceBasis::LocalTangentGround,
                raw => DistanceBasis::ProjectedGrid {
                    max_scale_err_ppm: raw
                        .strip_prefix("ProjectedGrid=")
                        .ok_or(
                            "expected GeodesicEllipsoid, LocalTangentGround or ProjectedGrid=PPM",
                        )?
                        .parse()?,
                },
            },
            one_way: edges(one_way)?,
            off_property: edges(off_property)?,
            cells: roster,
        })
    }

    pub fn load(&self, bytes: &[u8]) -> Result<(RouteTables, Option<NodeId>), Box<dyn Error>> {
        let landbase = fforest_landbase::load(bytes, &self.id)?;
        let tables = landbase.tables();
        if !tables.harvest_units.iter().any(|unit| unit.id == self.unit) {
            return Err("unit outside the sealed harvest roster".into());
        }
        let origin = tables
            .unit_access
            .iter()
            .find(|a| a.unit == self.unit)
            .map(|a| a.node.clone());
        let routes =
            landbase.replay_oracle_routes(&self.one_way, &self.off_property, &self.cells)?;
        Ok((routes, origin))
    }
}

//! Immutable anchor references and world identity (§12.4, §28.6, BD-030).
//!
//! This S0 vocabulary compares supplied values; it does not resolve ledger
//! records, verify witness signatures, or admit a caller to a world. Complete
//! equality includes a Replay world's as-of time, anchor and optional witness.

use super::{Anchor, Digest32, FamilyDigest, HostId, IdError, LedgerCell, TenantId, WorldId};
use crate::canonical::{Canonical, Error, Value, obj, require_fields, variant};
use crate::time::ForestTime;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AnchorPoint {
    at: ForestTime,
    anchor: Anchor,
    witness: Option<Digest32>,
}

impl AnchorPoint {
    pub fn new(at: ForestTime, anchor: Anchor, witness: Option<Digest32>) -> Self {
        Self {
            at,
            anchor,
            witness,
        }
    }

    pub fn at(&self) -> ForestTime {
        self.at
    }

    pub fn anchor(&self) -> &Anchor {
        &self.anchor
    }

    pub fn witness(&self) -> Option<Digest32> {
        self.witness
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AnchorRef(AnchorPoint);

impl AnchorRef {
    pub fn new(point: AnchorPoint) -> Self {
        Self(point)
    }

    pub fn point(&self) -> &AnchorPoint {
        &self.0
    }

    pub fn at(&self) -> ForestTime {
        self.0.at()
    }

    pub fn anchor(&self) -> &Anchor {
        self.0.anchor()
    }

    pub fn witness(&self) -> Option<Digest32> {
        self.0.witness()
    }
}

/// Public commitment to the sealed §27.6 payload and its private nonce.
/// The payload, nonce and sealer's verification remain outside S0.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ClassCommitment {
    id: String,
    digest: Digest32,
}

impl ClassCommitment {
    pub fn new(id: impl Into<String>, digest: Digest32) -> Self {
        Self {
            id: id.into(),
            digest,
        }
    }

    pub fn id(&self) -> &str {
        &self.id
    }

    pub fn digest(&self) -> Digest32 {
        self.digest
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TruthCommitment {
    family: FamilyDigest,
    seed_commit: Digest32,
    sealed_classes: Vec<ClassCommitment>,
    sealer: HostId,
}

impl TruthCommitment {
    /// Preserve the declared class order. This DTO makes no claim that the
    /// commitment was issued by the named sealer or opened successfully.
    pub fn new(
        family: FamilyDigest,
        seed_commit: Digest32,
        sealed_classes: Vec<ClassCommitment>,
        sealer: HostId,
    ) -> Result<Self, IdError> {
        // HostId retains its public tuple wrapper for compatibility; enforce
        // its established key grammar even when callers bypass HostId::new.
        HostId::new(sealer.as_str())?;
        Ok(Self {
            family,
            seed_commit,
            sealed_classes,
            sealer,
        })
    }

    pub fn family(&self) -> FamilyDigest {
        self.family
    }

    pub fn seed_commit(&self) -> Digest32 {
        self.seed_commit
    }

    pub fn sealed_classes(&self) -> &[ClassCommitment] {
        &self.sealed_classes
    }

    pub fn sealer(&self) -> &HostId {
        &self.sealer
    }
}

/// Shared world identity. Equal tenant names across different variants do not
/// make the worlds interchangeable; synthetic evidence cannot become Real.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum WorldKind {
    Sim {
        world: WorldId,
        truth: TruthCommitment,
    },
    Replay {
        as_of: AnchorRef,
    },
    Shadow {
        tenant: TenantId,
    },
    Real {
        tenant: TenantId,
    },
}

impl WorldKind {
    /// NL-10: join only identical world instances, including every commitment
    /// or Replay anchor field. The claim boundary maps a failed join to 114.
    pub fn join(&self, other: &Self) -> Option<Self> {
        (self == other).then(|| self.clone())
    }
}

/// In P-8 a one-field tuple struct uses its inner form, and each tuple row is
/// an array. FMT-ANCHOR-1's distinct binary codec remains [`Anchor::encode`].
impl Canonical for Anchor {
    fn to_value(&self) -> Value {
        Value::Array(
            self.rows()
                .iter()
                .map(|(cell, seq, digest)| {
                    Value::Array(vec![cell.to_value(), seq.to_value(), digest.to_value()])
                })
                .collect(),
        )
    }

    fn from_value(value: &Value) -> Result<Self, Error> {
        let rows = value
            .as_array()
            .ok_or_else(|| Error::new(0, "Anchor requires an array"))?;
        if rows.len() > 8 {
            return Err(Error::new(
                0,
                "Anchor has more rows than registered ledger cells",
            ));
        }
        let mut decoded = Vec::with_capacity(rows.len());
        for row in rows {
            let row = row
                .as_array()
                .ok_or_else(|| Error::new(0, "anchor row requires an array"))?;
            if row.len() != 3 {
                return Err(Error::new(
                    0,
                    "anchor row requires cell, sequence and digest",
                ));
            }
            decoded.push((
                LedgerCell::from_value(&row[0])?,
                u64::from_value(&row[1])?,
                Digest32::from_value(&row[2])?,
            ));
        }
        Self::new(decoded).map_err(|e| Error::new(0, format!("invalid Anchor: {e}")))
    }
}

impl Canonical for AnchorPoint {
    fn to_value(&self) -> Value {
        obj([
            ("at", self.at.to_value()),
            ("anchor", self.anchor.to_value()),
            ("witness", self.witness.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, Error> {
        require_fields(value, &["at", "anchor", "witness"])?;
        Ok(Self::new(
            ForestTime::from_value(value.get("at").expect("validated field set"))?,
            Anchor::from_value(value.get("anchor").expect("validated field set"))?,
            Option::<Digest32>::from_value(value.get("witness").expect("validated field set"))?,
        ))
    }
}

impl Canonical for AnchorRef {
    fn to_value(&self) -> Value {
        self.0.to_value()
    }

    fn from_value(value: &Value) -> Result<Self, Error> {
        AnchorPoint::from_value(value).map(Self::new)
    }
}

impl Canonical for ClassCommitment {
    fn to_value(&self) -> Value {
        obj([
            ("id", self.id.to_value()),
            ("digest", self.digest.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, Error> {
        require_fields(value, &["id", "digest"])?;
        Ok(Self::new(
            String::from_value(value.get("id").expect("validated field set"))?,
            Digest32::from_value(value.get("digest").expect("validated field set"))?,
        ))
    }
}

impl Canonical for TruthCommitment {
    fn to_value(&self) -> Value {
        obj([
            ("family", self.family.to_value()),
            ("seed_commit", self.seed_commit.to_value()),
            ("sealed_classes", self.sealed_classes.to_value()),
            ("sealer", self.sealer.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, Error> {
        require_fields(
            value,
            &["family", "seed_commit", "sealed_classes", "sealer"],
        )?;
        Self::new(
            FamilyDigest::from_value(value.get("family").expect("validated field set"))?,
            Digest32::from_value(value.get("seed_commit").expect("validated field set"))?,
            Vec::<ClassCommitment>::from_value(
                value.get("sealed_classes").expect("validated field set"),
            )?,
            HostId::from_value(value.get("sealer").expect("validated field set"))?,
        )
        .map_err(|e| Error::new(0, format!("invalid TruthCommitment: {e}")))
    }
}

impl Canonical for WorldKind {
    fn to_value(&self) -> Value {
        match self {
            Self::Sim { world, truth } => variant(
                "Sim",
                obj([("world", world.to_value()), ("truth", truth.to_value())]),
            ),
            Self::Replay { as_of } => variant("Replay", obj([("as_of", as_of.to_value())])),
            Self::Shadow { tenant } => variant("Shadow", obj([("tenant", tenant.to_value())])),
            Self::Real { tenant } => variant("Real", obj([("tenant", tenant.to_value())])),
        }
    }

    fn from_value(value: &Value) -> Result<Self, Error> {
        let fields = value
            .as_object()
            .ok_or_else(|| Error::new(0, "WorldKind requires a tagged object"))?;
        let [(tag, body)] = fields else {
            return Err(Error::new(0, "WorldKind requires exactly one variant"));
        };
        match tag.as_str() {
            "Sim" => {
                require_fields(body, &["world", "truth"])?;
                Ok(Self::Sim {
                    world: WorldId::from_value(body.get("world").expect("validated field set"))?,
                    truth: TruthCommitment::from_value(
                        body.get("truth").expect("validated field set"),
                    )?,
                })
            }
            "Replay" => {
                require_fields(body, &["as_of"])?;
                Ok(Self::Replay {
                    as_of: AnchorRef::from_value(body.get("as_of").expect("validated field set"))?,
                })
            }
            "Shadow" | "Real" => {
                require_fields(body, &["tenant"])?;
                let tenant =
                    TenantId::from_value(body.get("tenant").expect("validated field set"))?;
                Ok(if tag == "Shadow" {
                    Self::Shadow { tenant }
                } else {
                    Self::Real { tenant }
                })
            }
            _ => Err(Error::new(0, "unknown WorldKind variant")),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::canonical::{from_bytes, to_bytes};
    use crate::ids::{CELL_CLAIM, CELL_EVID};

    fn digest(byte: u8) -> Digest32 {
        Digest32([byte; 32])
    }

    fn truth() -> TruthCommitment {
        TruthCommitment::new(
            FamilyDigest(digest(1)),
            digest(2),
            vec![ClassCommitment::new("stress", digest(3))],
            HostId::new("sealer-1").unwrap(),
        )
        .unwrap()
    }

    fn replay(at: i64, seq: u64, head: Digest32, witness: Option<Digest32>) -> WorldKind {
        let anchor = Anchor::new(vec![(CELL_EVID, seq, head)]).unwrap();
        WorldKind::Replay {
            as_of: AnchorRef::new(AnchorPoint::new(
                ForestTime::from_micros(at),
                anchor,
                witness,
            )),
        }
    }

    #[test]
    fn world_join_is_symmetric_and_preserves_only_identical_worlds() {
        let tenant = TenantId::new("syn-one").unwrap();
        let worlds = [
            WorldKind::Sim {
                world: WorldId(digest(4)),
                truth: truth(),
            },
            replay(1, 1, digest(5), None),
            WorldKind::Shadow {
                tenant: tenant.clone(),
            },
            WorldKind::Real { tenant },
        ];
        for (i, left) in worlds.iter().enumerate() {
            assert_eq!(left.join(left), Some(left.clone()));
            for (j, right) in worlds.iter().enumerate() {
                assert_eq!(left.join(right), right.join(left));
                assert_eq!(left.join(right).is_some(), i == j);
            }
        }
        assert!(
            worlds[2]
                .join(&WorldKind::Shadow {
                    tenant: TenantId::new("syn-two").unwrap()
                })
                .is_none()
        );
        assert!(
            worlds[3]
                .join(&WorldKind::Real {
                    tenant: TenantId::new("syn-two").unwrap()
                })
                .is_none()
        );
    }

    #[test]
    fn replay_identity_covers_as_of_head_sequence_and_witness() {
        let base = replay(1, 2, digest(3), Some(digest(4)));
        for changed in [
            replay(2, 2, digest(3), Some(digest(4))),
            replay(1, 3, digest(3), Some(digest(4))),
            replay(1, 2, digest(5), Some(digest(4))),
            replay(1, 2, digest(3), Some(digest(5))),
            replay(1, 2, digest(3), None),
        ] {
            assert_ne!(base, changed);
            assert!(base.join(&changed).is_none());
        }
    }

    #[test]
    fn sim_identity_covers_world_and_all_truth_fields() {
        let base_truth = truth();
        let base = WorldKind::Sim {
            world: WorldId(digest(4)),
            truth: base_truth.clone(),
        };
        let variants = [
            TruthCommitment::new(
                FamilyDigest(digest(9)),
                digest(2),
                base_truth.sealed_classes().to_vec(),
                HostId::new("sealer-1").unwrap(),
            )
            .unwrap(),
            TruthCommitment::new(
                FamilyDigest(digest(1)),
                digest(9),
                base_truth.sealed_classes().to_vec(),
                HostId::new("sealer-1").unwrap(),
            )
            .unwrap(),
            TruthCommitment::new(
                FamilyDigest(digest(1)),
                digest(2),
                vec![ClassCommitment::new("stress", digest(9))],
                HostId::new("sealer-1").unwrap(),
            )
            .unwrap(),
            TruthCommitment::new(
                FamilyDigest(digest(1)),
                digest(2),
                vec![ClassCommitment::new("other", digest(3))],
                HostId::new("sealer-1").unwrap(),
            )
            .unwrap(),
            TruthCommitment::new(
                FamilyDigest(digest(1)),
                digest(2),
                base_truth.sealed_classes().to_vec(),
                HostId::new("sealer-2").unwrap(),
            )
            .unwrap(),
        ];
        for truth in variants {
            assert!(
                base.join(&WorldKind::Sim {
                    world: WorldId(digest(4)),
                    truth
                })
                .is_none()
            );
        }
        assert!(
            base.join(&WorldKind::Sim {
                world: WorldId(digest(5)),
                truth: base_truth
            })
            .is_none()
        );
    }

    #[test]
    fn p8_world_goldens_preserve_replay_and_all_variants() {
        let empty = WorldKind::Replay {
            as_of: AnchorRef::new(AnchorPoint::new(ForestTime::EPOCH, Anchor::default(), None)),
        };
        let expected = br#"{"Replay":{"as_of":{"anchor":[],"at":0,"witness":null}}}"#;
        assert_eq!(to_bytes(&empty).unwrap(), expected);
        assert_eq!(from_bytes::<WorldKind>(expected).unwrap(), empty);
        for (variant, world) in [
            (
                "Shadow",
                WorldKind::Shadow {
                    tenant: TenantId::new("syn-one").unwrap(),
                },
            ),
            (
                "Real",
                WorldKind::Real {
                    tenant: TenantId::new("syn-one").unwrap(),
                },
            ),
        ] {
            let expected = format!("{{\"{variant}\":{{\"tenant\":\"syn-one\"}}}}");
            assert_eq!(to_bytes(&world).unwrap(), expected.as_bytes());
            assert_eq!(from_bytes::<WorldKind>(expected.as_bytes()).unwrap(), world);
        }
        for world in [
            WorldKind::Sim {
                world: WorldId(digest(4)),
                truth: truth(),
            },
            replay(i64::MIN, u64::MAX, digest(5), Some(digest(6))),
        ] {
            assert_eq!(
                from_bytes::<WorldKind>(&to_bytes(&world).unwrap()).unwrap(),
                world
            );
        }
    }

    #[test]
    fn anchor_p8_rows_share_binary_order_and_validation() {
        let anchor =
            Anchor::new(vec![(CELL_EVID, 7, digest(1)), (CELL_CLAIM, 8, digest(2))]).unwrap();
        let bytes = to_bytes(&anchor).unwrap();
        let expected = format!(
            "[[1,7,\"{}\"],[2,8,\"{}\"]]",
            "01".repeat(32),
            "02".repeat(32)
        );
        assert_eq!(bytes, expected.as_bytes());
        assert_eq!(from_bytes::<Anchor>(&bytes).unwrap(), anchor);
        assert_eq!(Anchor::decode(&anchor.encode()).unwrap(), anchor);
        let row = |cell| {
            Value::Array(vec![
                Value::Int(cell),
                0u64.to_value(),
                digest(0).to_value(),
            ])
        };
        for invalid in [
            Value::Array(vec![row(0)]),
            Value::Array(vec![row(9)]),
            Value::Array(vec![row(1), row(1)]),
            Value::Array(vec![row(2), row(1)]),
            Value::Array(vec![Value::Array(vec![1u16.to_value(), 0u64.to_value()])]),
            Value::Array(vec![row(1); 9]),
        ] {
            assert_eq!(Anchor::from_value(&invalid).unwrap_err().code(), 218);
        }
    }

    #[test]
    fn world_wire_rejects_extra_fields_unknown_variants_and_invalid_nested_ids() {
        for wire in [
            r#"{"Replay":{"as_of":{"anchor":[],"at":0}}}"#,
            r#"{"Replay":{"as_of":{"anchor":[],"at":0,"witness":null},"tenant":"syn-one"}}"#,
            r#"{"Replay":{"as_of":{"anchor":[],"at":0,"witness":"bad"}}}"#,
            r#"{"Real":{"tenant":"not a slug"}}"#,
            r#"{"Real":{"tenant":"syn-one"},"Shadow":{"tenant":"syn-one"}}"#,
            r#"{"real":{"tenant":"syn-one"}}"#,
        ] {
            assert_eq!(
                from_bytes::<WorldKind>(wire.as_bytes()).unwrap_err().code(),
                218
            );
        }
        let invalid = WorldKind::Real {
            tenant: TenantId("bad tenant".into()),
        };
        assert_eq!(to_bytes(&invalid).unwrap_err().code(), 218);
        assert!(
            TruthCommitment::new(
                FamilyDigest(digest(1)),
                digest(2),
                vec![],
                HostId(" bad ".into())
            )
            .is_err()
        );
        let mut invalid = truth().to_value();
        if let Value::Object(fields) = &mut invalid {
            fields
                .iter_mut()
                .find(|(name, _)| name == "sealer")
                .unwrap()
                .1 = Value::str(" bad ");
        }
        assert_eq!(
            TruthCommitment::from_value(&invalid).unwrap_err().code(),
            218
        );
    }
}

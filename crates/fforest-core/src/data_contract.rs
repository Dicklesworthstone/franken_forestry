//! Licence metadata shared by source and document references (§33.4).
//!
//! These are data-only tags and canonical codecs. They grant no permission
//! to ingest, retain or export a document; admission belongs to the data lane.

use crate::canonical::{Canonical, Error, Value, obj, require_fields, variant};

mod capture;
pub use capture::{CaptureCosts, CaptureMechanism, CaptureParty, ValueBridge, ValueBridgeInput};

/// S0 material passed from the sealer to ingest for FMT-MILLKEY-1 (BD-041).
/// This data type grants no access to sealed worlds. Its file codec and OS
/// permissions belong to the sealer/ingest boundary, not this pure module.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MillRankKey {
    pub rank_key: crate::rand::PhiloxKey,
    pub haul_cells: Vec<crate::ids::CellId>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LicenceTier {
    T1PublicDomain,
    T2OpenAttribution {
        licence_id: String,
        required_notice: String,
        change_note_required: bool,
    },
    T3IsolatedOrFactsOnly {
        boundary: IsolationBoundary,
        max_verbatim_bytes: usize,
    },
    T4Banned {
        reason: BanReason,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum LicenceTierKey {
    T1,
    T2,
    T3,
    T4,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IsolationBoundary {
    SubprocessOnly,
    FactsOnlyNoRawExport,
    OracleLaneTransferred,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BanReason {
    PaidProprietarySeries,
    TmsRepublishedExtension,
    ExchangeMarketDataNoLic,
    ShareAlikeDatabaseTaint,
    NonCommercialPlatformTos,
    RestrictedProvincialLicence,
}

impl LicenceTier {
    pub const fn key(&self) -> LicenceTierKey {
        match self {
            Self::T1PublicDomain => LicenceTierKey::T1,
            Self::T2OpenAttribution { .. } => LicenceTierKey::T2,
            Self::T3IsolatedOrFactsOnly { .. } => LicenceTierKey::T3,
            Self::T4Banned { .. } => LicenceTierKey::T4,
        }
    }
}

macro_rules! tags {
    ($kind:ident { $($tag:ident),+ $(,)? }) => {
        impl Canonical for $kind {
            fn to_value(&self) -> Value {
                Value::str(match self { $(Self::$tag => stringify!($tag)),+ })
            }
            fn from_value(value: &Value) -> Result<Self, Error> {
                match value.as_str() {
                    $(Some(stringify!($tag)) => Ok(Self::$tag)),+,
                    _ => Err(Error::new(0, concat!("invalid ", stringify!($kind)))),
                }
            }
        }
    };
}

tags!(LicenceTierKey { T1, T2, T3, T4 });
tags!(IsolationBoundary {
    SubprocessOnly,
    FactsOnlyNoRawExport,
    OracleLaneTransferred
});
tags!(BanReason {
    PaidProprietarySeries,
    TmsRepublishedExtension,
    ExchangeMarketDataNoLic,
    ShareAlikeDatabaseTaint,
    NonCommercialPlatformTos,
    RestrictedProvincialLicence,
});

fn read<T: Canonical>(value: &Value, field: &str) -> Result<T, Error> {
    T::from_value(
        value
            .get(field)
            .ok_or_else(|| Error::new(0, format!("missing licence field {field}")))?,
    )
}

impl Canonical for LicenceTier {
    fn to_value(&self) -> Value {
        match self {
            Self::T1PublicDomain => Value::str("T1PublicDomain"),
            Self::T2OpenAttribution {
                licence_id,
                required_notice,
                change_note_required,
            } => variant(
                "T2OpenAttribution",
                obj([
                    ("licence_id", licence_id.to_value()),
                    ("required_notice", required_notice.to_value()),
                    ("change_note_required", change_note_required.to_value()),
                ]),
            ),
            Self::T3IsolatedOrFactsOnly {
                boundary,
                max_verbatim_bytes,
            } => variant(
                "T3IsolatedOrFactsOnly",
                obj([
                    ("boundary", boundary.to_value()),
                    (
                        "max_verbatim_bytes",
                        (*max_verbatim_bytes as u64).to_value(),
                    ),
                ]),
            ),
            Self::T4Banned { reason } => variant("T4Banned", obj([("reason", reason.to_value())])),
        }
    }

    fn from_value(value: &Value) -> Result<Self, Error> {
        if value.as_str() == Some("T1PublicDomain") {
            return Ok(Self::T1PublicDomain);
        }
        let fields = value
            .as_object()
            .filter(|fields| fields.len() == 1)
            .ok_or_else(|| Error::new(0, "expected a licence tier variant"))?;
        let (tag, payload) = &fields[0];
        match tag.as_str() {
            "T2OpenAttribution" => {
                require_fields(
                    payload,
                    &["licence_id", "required_notice", "change_note_required"],
                )?;
                Ok(Self::T2OpenAttribution {
                    licence_id: read(payload, "licence_id")?,
                    required_notice: read(payload, "required_notice")?,
                    change_note_required: read(payload, "change_note_required")?,
                })
            }
            "T3IsolatedOrFactsOnly" => {
                require_fields(payload, &["boundary", "max_verbatim_bytes"])?;
                let max_verbatim_bytes =
                    usize::try_from(read::<u64>(payload, "max_verbatim_bytes")?)
                        .map_err(|_| Error::new(0, "max_verbatim_bytes exceeds platform range"))?;
                Ok(Self::T3IsolatedOrFactsOnly {
                    boundary: read(payload, "boundary")?,
                    max_verbatim_bytes,
                })
            }
            "T4Banned" => {
                require_fields(payload, &["reason"])?;
                Ok(Self::T4Banned {
                    reason: read(payload, "reason")?,
                })
            }
            _ => Err(Error::new(0, "unknown licence tier")),
        }
    }
}

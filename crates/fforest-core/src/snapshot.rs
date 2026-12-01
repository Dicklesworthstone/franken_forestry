//! Stable external-publication identity and document references (BD-037).
//!
//! FMT-SNAP-1 hashes the complete canonical snapshot with a null witness.
//! Attaching a later witness changes its representation, never its identity.
//! These DTOs neither fetch a document nor verify a witness or licence.

use crate::canonical::{self, Canonical, Error, Value, obj, require_fields, variant};
use crate::data_contract::LicenceTier;
use crate::ids::{
    Digest32, Principal, ReleaseId, Sha256, SnapshotId, SourceId, Url, WitnessDigest,
};
use crate::refusal::{REF_218, Refusal};
use crate::time::{ForestTime, TimeBounds, VintageRef};

mod principal;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Snapshot {
    source: SourceId,
    vintage: VintageRef,
    release: ReleaseId,
    published: TimeBounds,
    sha256: Sha256,
    fetched: ForestTime,
    terms_sha256: Sha256,
    mirror: Principal,
    witness: Option<WitnessDigest>,
}

impl Snapshot {
    /// Construct an unwitnessed ingest snapshot, validating its complete P-8
    /// representation. A snapshot's source and vintage must identify the same
    /// publication series. No publication/fetch/record ordering is invented.
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        source: SourceId,
        vintage: VintageRef,
        release: ReleaseId,
        published: TimeBounds,
        sha256: Sha256,
        fetched: ForestTime,
        terms_sha256: Sha256,
        mirror: Principal,
    ) -> Result<Self, Error> {
        let result = Self {
            source,
            vintage,
            release,
            published,
            sha256,
            fetched,
            terms_sha256,
            mirror,
            witness: None,
        };
        Self::from_value(&result.to_value())
    }

    pub fn source(&self) -> &SourceId {
        &self.source
    }
    pub fn vintage(&self) -> &VintageRef {
        &self.vintage
    }
    pub fn release(&self) -> &ReleaseId {
        &self.release
    }
    pub fn published(&self) -> TimeBounds {
        self.published
    }
    pub fn sha256(&self) -> Sha256 {
        self.sha256
    }
    pub fn fetched(&self) -> ForestTime {
        self.fetched
    }
    pub fn terms_sha256(&self) -> Sha256 {
        self.terms_sha256
    }
    pub fn mirror(&self) -> &Principal {
        &self.mirror
    }
    pub fn witness(&self) -> Option<WitnessDigest> {
        self.witness
    }

    pub fn with_witness(mut self, witness: WitnessDigest) -> Self {
        self.witness = Some(witness);
        self
    }

    pub fn p8_bytes(&self) -> Vec<u8> {
        canonical::to_bytes(self).expect("Snapshot construction validates its immutable fields")
    }

    pub fn id(&self) -> SnapshotId {
        let mut body = self.to_value();
        if let Value::Object(fields) = &mut body {
            fields
                .iter_mut()
                .find(|(name, _)| name == "witness")
                .expect("Snapshot always writes witness")
                .1 = Value::Null;
        }
        let bytes = canonical::encode(&body).expect("validated Snapshot P-8 form");
        SnapshotId(Digest32::derive("FMT-SNAP-1", &bytes))
    }

    pub fn from_p8(bytes: &[u8]) -> Result<Self, Refusal> {
        canonical::from_bytes(bytes).map_err(|error| {
            Refusal::at(REF_218, format!("snapshot.p8.byte.{}", error.at))
                .expect("fixed canonical-data refusal")
        })
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DocRef {
    Stored {
        cas: Digest32,
        locator: Url,
        licence: LicenceTier,
    },
    ReferenceOnly {
        sha256: Sha256,
        locator: Url,
        licence: LicenceTier,
    },
}

fn read<T: Canonical>(value: &Value, field: &str) -> Result<T, Error> {
    T::from_value(
        value
            .get(field)
            .ok_or_else(|| Error::new(0, format!("missing snapshot field {field}")))?,
    )
}

impl Canonical for Snapshot {
    fn to_value(&self) -> Value {
        obj([
            ("source", self.source.to_value()),
            ("vintage", self.vintage.to_value()),
            ("release", self.release.to_value()),
            ("published", self.published.to_value()),
            ("sha256", self.sha256.to_value()),
            ("fetched", self.fetched.to_value()),
            ("terms_sha256", self.terms_sha256.to_value()),
            ("mirror", self.mirror.to_value()),
            ("witness", self.witness.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, Error> {
        require_fields(
            value,
            &[
                "source",
                "vintage",
                "release",
                "published",
                "sha256",
                "fetched",
                "terms_sha256",
                "mirror",
                "witness",
            ],
        )?;
        let result = Self {
            source: read(value, "source")?,
            vintage: read(value, "vintage")?,
            release: read(value, "release")?,
            published: read(value, "published")?,
            sha256: read(value, "sha256")?,
            fetched: read(value, "fetched")?,
            terms_sha256: read(value, "terms_sha256")?,
            mirror: read(value, "mirror")?,
            witness: read(value, "witness")?,
        };
        if result.source != result.vintage.source {
            return Err(Error::new(0, "snapshot source differs from vintage source"));
        }
        Ok(result)
    }
}

impl Canonical for DocRef {
    fn to_value(&self) -> Value {
        match self {
            Self::Stored {
                cas,
                locator,
                licence,
            } => variant(
                "Stored",
                obj([
                    ("cas", cas.to_value()),
                    ("locator", locator.to_value()),
                    ("licence", licence.to_value()),
                ]),
            ),
            Self::ReferenceOnly {
                sha256,
                locator,
                licence,
            } => variant(
                "ReferenceOnly",
                obj([
                    ("sha256", sha256.to_value()),
                    ("locator", locator.to_value()),
                    ("licence", licence.to_value()),
                ]),
            ),
        }
    }

    fn from_value(value: &Value) -> Result<Self, Error> {
        let fields = value
            .as_object()
            .filter(|fields| fields.len() == 1)
            .ok_or_else(|| Error::new(0, "DocRef must be a one-key variant object"))?;
        let (tag, payload) = &fields[0];
        match tag.as_str() {
            "Stored" => {
                require_fields(payload, &["cas", "locator", "licence"])?;
                Ok(Self::Stored {
                    cas: read(payload, "cas")?,
                    locator: read(payload, "locator")?,
                    licence: read(payload, "licence")?,
                })
            }
            "ReferenceOnly" => {
                require_fields(payload, &["sha256", "locator", "licence"])?;
                Ok(Self::ReferenceOnly {
                    sha256: read(payload, "sha256")?,
                    locator: read(payload, "locator")?,
                    licence: read(payload, "licence")?,
                })
            }
            _ => Err(Error::new(0, "unknown DocRef variant")),
        }
    }
}

#[cfg(test)]
mod tests;

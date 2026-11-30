//! The shared principal DTO's P-8 representation used by FMT-SNAP-1.
use crate::canonical::{Canonical, Error, Value, obj, require_fields, variant};
use crate::ids::{Principal, SemVer};

fn read<T: Canonical>(value: &Value, name: &str) -> Result<T, Error> {
    T::from_value(
        value
            .get(name)
            .ok_or_else(|| Error::new(0, "missing principal field"))?,
    )
}

impl Canonical for SemVer {
    fn to_value(&self) -> Value {
        obj([
            ("major", self.major.to_value()),
            ("minor", self.minor.to_value()),
            ("patch", self.patch.to_value()),
        ])
    }
    fn from_value(value: &Value) -> Result<Self, Error> {
        require_fields(value, &["major", "minor", "patch"])?;
        Ok(Self {
            major: read(value, "major")?,
            minor: read(value, "minor")?,
            patch: read(value, "patch")?,
        })
    }
}

impl Canonical for Principal {
    fn to_value(&self) -> Value {
        match self {
            Self::Model { id, version } => variant(
                "Model",
                obj([("id", id.to_value()), ("version", version.to_value())]),
            ),
            Self::Agent {
                program,
                model,
                version,
                session,
            } => variant(
                "Agent",
                obj([
                    ("program", program.to_value()),
                    ("model", model.to_value()),
                    ("version", version.to_value()),
                    ("session", session.to_value()),
                ]),
            ),
            Self::Human { person, role } => variant(
                "Human",
                obj([("person", person.to_value()), ("role", role.to_value())]),
            ),
            Self::Reference {
                institution,
                series,
            } => variant(
                "Reference",
                obj([
                    ("institution", institution.to_value()),
                    ("series", series.to_value()),
                ]),
            ),
            Self::Baseline { id } => variant("Baseline", obj([("id", id.to_value())])),
        }
    }

    fn from_value(value: &Value) -> Result<Self, Error> {
        let fields = value
            .as_object()
            .filter(|fields| fields.len() == 1)
            .ok_or_else(|| Error::new(0, "Principal must be a one-key variant object"))?;
        let (tag, payload) = &fields[0];
        match tag.as_str() {
            "Model" => {
                require_fields(payload, &["id", "version"])?;
                Ok(Self::Model {
                    id: read(payload, "id")?,
                    version: read(payload, "version")?,
                })
            }
            "Agent" => {
                require_fields(payload, &["program", "model", "version", "session"])?;
                Ok(Self::Agent {
                    program: read(payload, "program")?,
                    model: read(payload, "model")?,
                    version: read(payload, "version")?,
                    session: read(payload, "session")?,
                })
            }
            "Human" => {
                require_fields(payload, &["person", "role"])?;
                Ok(Self::Human {
                    person: read(payload, "person")?,
                    role: read(payload, "role")?,
                })
            }
            "Reference" => {
                require_fields(payload, &["institution", "series"])?;
                Ok(Self::Reference {
                    institution: read(payload, "institution")?,
                    series: read(payload, "series")?,
                })
            }
            "Baseline" => {
                require_fields(payload, &["id"])?;
                Ok(Self::Baseline {
                    id: read(payload, "id")?,
                })
            }
            _ => Err(Error::new(0, "unknown Principal variant")),
        }
    }
}

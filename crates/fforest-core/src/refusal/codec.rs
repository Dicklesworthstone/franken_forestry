//! Exact P-8 shapes. A Refusal additionally admits commands against its verb view.
use super::*;
use crate::canonical::{self, Canonical, Error, Value, obj, require_fields, variant};

fn err(error: RefusalError) -> Error {
    Error::new(0, error.to_string())
}
fn field<'a>(value: &'a Value, name: &str) -> Result<&'a Value, Error> {
    value
        .get(name)
        .ok_or_else(|| Error::new(0, format!("missing field {name}")))
}
fn read<T: Canonical>(value: &Value, name: &str) -> Result<T, Error> {
    T::from_value(field(value, name)?)
}

impl Canonical for RefusalCode {
    fn to_value(&self) -> Value {
        Value::str(self.to_string())
    }
    fn from_value(value: &Value) -> Result<Self, Error> {
        let value = value
            .as_str()
            .ok_or_else(|| Error::new(0, "refusal codes use FFOREST-REF-nnn strings"))?;
        Self::parse(value).map_err(err)
    }
}
impl Canonical for ExitCode {
    fn to_value(&self) -> Value {
        self.0.to_value()
    }
    fn from_value(value: &Value) -> Result<Self, Error> {
        Self::new(u8::from_value(value)?).map_err(err)
    }
}
macro_rules! string_codec {
    ($($name:ident),+ $(,)?) => {$(
        impl Canonical for $name {
            fn to_value(&self) -> Value { self.0.to_value() }
            fn from_value(value: &Value) -> Result<Self, Error> {
                Self::new(String::from_value(value)?).map_err(err)
            }
        }
    )+};
}
string_codec!(Locator, DocAnchor, ArgName, IdPrefix, CeilingId, Arg);

impl Canonical for CommandRef {
    fn to_value(&self) -> Value {
        obj([
            ("verb", self.verb.to_value()),
            ("argv", self.argv.to_value()),
        ])
    }
    fn from_value(value: &Value) -> Result<Self, Error> {
        require_fields(value, &["verb", "argv"])?;
        let command = Self {
            verb: read(value, "verb")?,
            argv: read(value, "argv")?,
        };
        commands::validate_verb_name(command.verb.as_str()).map_err(err)?;
        // Registry admission is done by Refusal or validate_for. A CommandRef
        // alone does not carry the active registry or milestone.
        for arg in &command.argv {
            Arg::new(arg.0.clone()).map_err(err)?;
        }
        Ok(command)
    }
}
impl Canonical for InputNeed {
    fn to_value(&self) -> Value {
        match self {
            Self::Arg { name, kind } => variant(
                "Arg",
                obj([("name", name.to_value()), ("kind", kind.to_value())]),
            ),
            Self::Role { role, verb } => variant(
                "Role",
                obj([("role", role.to_value()), ("verb", verb.to_value())]),
            ),
        }
    }
    fn from_value(value: &Value) -> Result<Self, Error> {
        let fields = value
            .as_object()
            .filter(|f| f.len() == 1)
            .ok_or_else(|| Error::new(0, "InputNeed must be a one-key variant object"))?;
        match (&*fields[0].0, &fields[0].1) {
            ("Arg", payload) => {
                require_fields(payload, &["name", "kind"])?;
                Ok(Self::Arg {
                    name: read(payload, "name")?,
                    kind: read(payload, "kind")?,
                })
            }
            ("Role", payload) => {
                require_fields(payload, &["role", "verb"])?;
                let verb: VerbId = read(payload, "verb")?;
                commands::validate_verb_name(verb.as_str()).map_err(err)?;
                Ok(Self::Role {
                    role: read(payload, "role")?,
                    verb,
                })
            }
            _ => Err(Error::new(0, "unknown InputNeed variant")),
        }
    }
}
impl Canonical for StaleRef {
    fn to_value(&self) -> Value {
        obj([
            ("id", self.id.to_value()),
            ("expected", self.expected.to_value()),
            ("current", self.current.to_value()),
        ])
    }
    fn from_value(value: &Value) -> Result<Self, Error> {
        require_fields(value, &["id", "expected", "current"])?;
        let result = Self {
            id: read(value, "id")?,
            expected: read(value, "expected")?,
            current: read(value, "current")?,
        };
        commands::validate_stale(&result).map_err(err)?;
        Ok(result)
    }
}
impl Canonical for RefusalRow {
    fn to_value(&self) -> Value {
        obj([
            ("code", self.code.to_value()),
            ("name", self.name.to_value()),
            ("exit", self.exit.to_value()),
            ("retryable", self.retryable.to_value()),
            ("retry_after_s", self.retry_after_s.to_value()),
            ("owner", self.owner.to_value()),
            ("fix_cmd", self.fix_cmd.to_value()),
            ("docs", self.docs.to_value()),
            ("what", self.what.to_value()),
            ("fix_hint", self.fix_hint.to_value()),
            ("alternatives", self.alternatives.to_value()),
            ("alt_exits", self.alt_exits.to_value()),
            ("retired_by", self.retired_by.to_value()),
        ])
    }
    fn from_value(value: &Value) -> Result<Self, Error> {
        require_fields(
            value,
            &[
                "code",
                "name",
                "exit",
                "retryable",
                "retry_after_s",
                "owner",
                "fix_cmd",
                "docs",
                "what",
                "fix_hint",
                "alternatives",
                "alt_exits",
                "retired_by",
            ],
        )?;
        let row = Self {
            code: read(value, "code")?,
            name: read(value, "name")?,
            exit: read(value, "exit")?,
            retryable: read(value, "retryable")?,
            retry_after_s: read(value, "retry_after_s")?,
            owner: read(value, "owner")?,
            fix_cmd: read(value, "fix_cmd")?,
            docs: read(value, "docs")?,
            what: read(value, "what")?,
            fix_hint: read(value, "fix_hint")?,
            alternatives: read(value, "alternatives")?,
            alt_exits: read(value, "alt_exits")?,
            retired_by: read(value, "retired_by")?,
        };
        catalogue::validate_row(&row).map_err(err)?;
        Ok(row)
    }
}

impl Canonical for Refusal {
    fn to_value(&self) -> Value {
        let inner = self.inner.as_ref();
        obj([
            ("code", inner.code.to_value()),
            ("retryable", inner.retryable.to_value()),
            ("retry_after_s", inner.retry_after_s.to_value()),
            ("what", inner.what.to_value()),
            ("where", inner.where_.to_value()),
            ("why", inner.why.to_value()),
            ("stale_refs", inner.stale_refs.to_value()),
            ("fix_cmd", inner.fix_cmd.to_value()),
            ("requires_input", inner.requires_input.to_value()),
            ("fix_hint", inner.fix_hint.to_value()),
            ("alternatives", inner.alternatives.to_value()),
            ("docs", inner.docs.to_value()),
        ])
    }
    fn from_value(value: &Value) -> Result<Self, Error> {
        read_refusal(value, VerbTable::embedded())
    }
}
fn read_refusal(value: &Value, verbs: &VerbTable) -> Result<Refusal, Error> {
    require_fields(
        value,
        &[
            "code",
            "retryable",
            "retry_after_s",
            "what",
            "where",
            "why",
            "stale_refs",
            "fix_cmd",
            "requires_input",
            "fix_hint",
            "alternatives",
            "docs",
        ],
    )?;
    let refusal = Refusal {
        inner: Box::new(super::RefusalInner {
            code: read(value, "code")?,
            retryable: read(value, "retryable")?,
            retry_after_s: read(value, "retry_after_s")?,
            what: read(value, "what")?,
            where_: read(value, "where")?,
            why: read(value, "why")?,
            stale_refs: read(value, "stale_refs")?,
            fix_cmd: read(value, "fix_cmd")?,
            requires_input: read(value, "requires_input")?,
            fix_hint: read(value, "fix_hint")?,
            alternatives: read(value, "alternatives")?,
            docs: read(value, "docs")?,
        }),
    };
    commands::validate_refusal(&refusal, verbs).map_err(err)?;
    Ok(refusal)
}
pub(super) fn encode_with(refusal: &Refusal, verbs: &VerbTable) -> Result<Vec<u8>, Error> {
    let value = refusal.to_value();
    read_refusal(&value, verbs)?;
    canonical::encode(&value)
}
pub(super) fn decode_with(bytes: &[u8], verbs: &VerbTable) -> Result<Refusal, Error> {
    let refusal = read_refusal(&canonical::decode(bytes)?, verbs)?;
    if encode_with(&refusal, verbs)? != bytes {
        return Err(Error::new(0, "non-canonical refusal representation"));
    }
    Ok(refusal)
}

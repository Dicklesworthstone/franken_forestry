//! P-8 canonical JSON for persisted forestry data (§30.6 and §10.6, BD-058).
//!
//! This is a pure, std-only byte codec. Object keys sort by raw UTF-8 bytes,
//! without Unicode normalization; arrays retain order. Integers in i64..=u64
//! are unquoted, wider integers are decimal strings, and finite binary64 values
//! use the ES2015 shortest representation. Negative zero is written as zero.
//! This deliberately differs from RFC 8785's UTF-16 key ordering.
//!
//! Decoding rejects alternate spellings instead of silently rewriting them.
//! Every failure maps to FFOREST-REF-218 (exit 8). Both directions limit nesting
//! to 128 containers; callers should bound total input/output size at their I/O
//! boundary. Hashing and format-specific validation belong to the caller.

use std::collections::BTreeSet;
use std::fmt;

#[path = "canonical/float.rs"]
mod float;
pub use float::format_f64;

#[path = "canonical/time.rs"]
mod time;
pub use time::forest_time;

#[path = "canonical/ids.rs"]
mod ids;
#[path = "canonical/units.rs"]
mod units;

/// The canonical-data refusal, DigestMismatch.
pub const REFUSAL_CODE: u16 = 218;
/// Maximum object/array nesting accepted by both encoder and decoder.
pub const MAX_DEPTH: usize = 128;

/// A JSON value before or after canonicalization.
///
/// BigInt and BigUInt are encoder conveniences; decoding them yields Str,
/// because a bare JSON string cannot identify the DTO's intended integer type.
/// Int covers i64::MIN..=u64::MAX, preserving native integer fields exactly.
/// Objects retain duplicate keys so encode can reject them, never overwrite them.
#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Null,
    Bool(bool),
    Int(i128),
    BigInt(i128),
    BigUInt(u128),
    Float(f64),
    Str(String),
    Array(Vec<Value>),
    Object(Vec<(String, Value)>),
}

/// A canonical-data refusal with a byte position (zero for DTO shape errors).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Error {
    pub at: usize,
    pub message: String,
}

impl Error {
    pub fn new(at: usize, message: impl Into<String>) -> Self {
        Self {
            at,
            message: message.into(),
        }
    }

    pub const fn code(&self) -> u16 {
        REFUSAL_CODE
    }
    pub const fn exit_code(&self) -> u8 {
        8
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "FFOREST-REF-218 DigestMismatch: P-8 byte {}: {}",
            self.at, self.message
        )
    }
}

impl std::error::Error for Error {}

impl Value {
    pub fn str(s: impl Into<String>) -> Self {
        Self::Str(s.into())
    }

    /// Construct an object without losing duplicated keys. encode validates it.
    pub fn object<K: Into<String>>(pairs: impl IntoIterator<Item = (K, Value)>) -> Self {
        Self::Object(pairs.into_iter().map(|(k, v)| (k.into(), v)).collect())
    }

    pub fn opt_str(s: Option<&str>) -> Self {
        s.map_or(Self::Null, Self::str)
    }

    pub fn as_str(&self) -> Option<&str> {
        if let Self::Str(s) = self {
            Some(s)
        } else {
            None
        }
    }
    pub fn as_int(&self) -> Option<i128> {
        if let Self::Int(n) = self {
            Some(*n)
        } else {
            None
        }
    }
    pub fn as_bool(&self) -> Option<bool> {
        if let Self::Bool(b) = self {
            Some(*b)
        } else {
            None
        }
    }
    pub fn as_array(&self) -> Option<&[Value]> {
        if let Self::Array(v) = self {
            Some(v)
        } else {
            None
        }
    }
    pub fn as_object(&self) -> Option<&[(String, Value)]> {
        if let Self::Object(v) = self {
            Some(v)
        } else {
            None
        }
    }
    pub fn get(&self, key: &str) -> Option<&Value> {
        self.as_object()?
            .iter()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v)
    }
}

/// Convert a typed DTO to and from the §10.6 forms.
///
/// Implementations must check exact field sets and their own invariants. None
/// is null, one-field newtypes use their inner form, unit variants use a string,
/// other variants use a one-key object. Byte arrays use lowercase hexadecimal.
pub trait Canonical: Sized {
    fn to_value(&self) -> Value;
    fn from_value(value: &Value) -> Result<Self, Error>;
}

/// Validate the typed representation before emitting canonical bytes.
///
/// Public DTO fields can bypass checked constructors. Reusing the decoder's
/// invariant checks here also validates nested Option, Vec and set members;
/// These checks enforce DTO invariants. Context-dependent registry admission
/// remains the consuming boundary's responsibility.
pub fn to_bytes<T: Canonical>(value: &T) -> Result<Vec<u8>, Error> {
    let wire = value.to_value();
    T::from_value(&wire)?;
    encode(&wire)
}

/// Decode and verify the typed representation as well as the JSON syntax.
///
/// This second check catches alternate representations admitted by a DTO
/// implementation, e.g. a floating field read from a native integer that would
/// round to a different number, or a reduced rational from unreduced inputs.
pub fn from_bytes<T: Canonical>(bytes: &[u8]) -> Result<T, Error> {
    let value = T::from_value(&decode(bytes)?)?;
    if to_bytes(&value)? != bytes {
        return Err(Error::new(0, "non-canonical representation for this DTO"));
    }
    Ok(value)
}

/// Encode a value into its unique P-8 spelling. Duplicate keys, nonfinite
/// floats, out-of-range native integers and excessive nesting refuse 218.
pub fn encode(value: &Value) -> Result<Vec<u8>, Error> {
    let mut out = String::new();
    write(value, &mut out, 0)?;
    Ok(out.into_bytes())
}

fn write(value: &Value, out: &mut String, depth: usize) -> Result<(), Error> {
    match value {
        Value::Null => out.push_str("null"),
        Value::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
        Value::Int(n) => {
            if !(i128::from(i64::MIN)..=i128::from(u64::MAX)).contains(n) {
                return Err(Error::new(
                    out.len(),
                    "native integer is outside i64..=u64; use a quoted decimal",
                ));
            }
            out.push_str(&n.to_string());
        }
        Value::BigInt(n) => write_str(&n.to_string(), out),
        Value::BigUInt(n) => write_str(&n.to_string(), out),
        Value::Float(x) => {
            let s = format_f64(*x).map_err(|mut e| {
                e.at = out.len();
                e
            })?;
            out.push_str(&s);
        }
        Value::Str(s) => write_str(s, out),
        Value::Array(items) => {
            check_depth(depth, out.len())?;
            out.push('[');
            for (i, item) in items.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                write(item, out, depth + 1)?;
            }
            out.push(']');
        }
        Value::Object(items) => {
            check_depth(depth, out.len())?;
            let mut sorted: Vec<_> = items.iter().collect();
            sorted.sort_unstable_by(|a, b| a.0.as_bytes().cmp(b.0.as_bytes()));
            if let Some(pair) = sorted.windows(2).find(|p| p[0].0 == p[1].0) {
                return Err(Error::new(
                    out.len(),
                    format!("duplicate key {:?}", pair[0].0),
                ));
            }
            out.push('{');
            for (i, (key, item)) in sorted.into_iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                write_str(key, out);
                out.push(':');
                write(item, out, depth + 1)?;
            }
            out.push('}');
        }
    }
    Ok(())
}

fn check_depth(depth: usize, at: usize) -> Result<(), Error> {
    if depth >= MAX_DEPTH {
        Err(Error::new(at, "nesting exceeds 128 containers"))
    } else {
        Ok(())
    }
}

fn write_str(s: &str, out: &mut String) {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\u{8}' => out.push_str("\\b"),
            '\u{c}' => out.push_str("\\f"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if c < '\u{20}' => {
                let n = c as usize;
                out.push_str("\\u00");
                out.push(HEX[n >> 4] as char);
                out.push(HEX[n & 15] as char);
            }
            c => out.push(c),
        }
    }
    out.push('"');
}

/// Accept only canonical bytes, with no whitespace, BOM, duplicate keys,
/// needless escaping or alternative number spelling.
pub fn decode(bytes: &[u8]) -> Result<Value, Error> {
    let text =
        std::str::from_utf8(bytes).map_err(|e| Error::new(e.valid_up_to(), "invalid UTF-8"))?;
    let mut parser = Parser { text, pos: 0 };
    let value = parser.value(0)?;
    if parser.pos != text.len() {
        return Err(Error::new(parser.pos, "trailing bytes after value"));
    }
    // Parsing preserves exact native integers. Floats and escaped strings are
    // compared with their canonical bytes; a schema cannot recover data that
    // was rounded or silently rewritten on the way in.
    let canonical = encode(&value)?;
    if canonical != bytes {
        let at = canonical
            .iter()
            .zip(bytes)
            .position(|(a, b)| a != b)
            .unwrap_or(canonical.len().min(bytes.len()));
        return Err(Error::new(at, "bytes are not the canonical P-8 encoding"));
    }
    Ok(value)
}

struct Parser<'a> {
    text: &'a str,
    pos: usize,
}

impl Parser<'_> {
    fn peek(&self) -> Option<u8> {
        self.text.as_bytes().get(self.pos).copied()
    }

    fn expect(&mut self, byte: u8) -> Result<(), Error> {
        if self.peek() == Some(byte) {
            self.pos += 1;
            Ok(())
        } else {
            Err(Error::new(self.pos, format!("expected '{}'", byte as char)))
        }
    }

    fn value(&mut self, depth: usize) -> Result<Value, Error> {
        match self.peek() {
            Some(b'n') => self.word("null", Value::Null),
            Some(b't') => self.word("true", Value::Bool(true)),
            Some(b'f') => self.word("false", Value::Bool(false)),
            Some(b'"') => Ok(Value::Str(self.string()?)),
            Some(b'[') => {
                check_depth(depth, self.pos)?;
                self.pos += 1;
                let mut items = Vec::new();
                if self.peek() == Some(b']') {
                    self.pos += 1;
                    return Ok(Value::Array(items));
                }
                loop {
                    items.push(self.value(depth + 1)?);
                    match self.peek() {
                        Some(b',') => self.pos += 1,
                        Some(b']') => {
                            self.pos += 1;
                            return Ok(Value::Array(items));
                        }
                        _ => return Err(Error::new(self.pos, "expected ',' or ']'")),
                    }
                }
            }
            Some(b'{') => {
                check_depth(depth, self.pos)?;
                self.pos += 1;
                let mut items: Vec<(String, Value)> = Vec::new();
                if self.peek() == Some(b'}') {
                    self.pos += 1;
                    return Ok(Value::Object(items));
                }
                loop {
                    let at = self.pos;
                    let key = self.string()?;
                    if items
                        .last()
                        .is_some_and(|(previous, _)| previous.as_bytes() >= key.as_bytes())
                    {
                        return Err(Error::new(
                            at,
                            "keys must be unique and sorted by raw UTF-8 bytes",
                        ));
                    }
                    self.expect(b':')?;
                    let value = self.value(depth + 1)?;
                    items.push((key, value));
                    match self.peek() {
                        Some(b',') => self.pos += 1,
                        Some(b'}') => {
                            self.pos += 1;
                            return Ok(Value::Object(items));
                        }
                        _ => return Err(Error::new(self.pos, "expected ',' or '}'")),
                    }
                }
            }
            Some(b'-' | b'0'..=b'9') => self.number(),
            _ => Err(Error::new(self.pos, "expected a JSON value")),
        }
    }

    fn word(&mut self, word: &str, value: Value) -> Result<Value, Error> {
        if self.text[self.pos..].starts_with(word) {
            self.pos += word.len();
            Ok(value)
        } else {
            Err(Error::new(self.pos, format!("expected {word}")))
        }
    }

    fn digits(&mut self) -> usize {
        let start = self.pos;
        while matches!(self.peek(), Some(b'0'..=b'9')) {
            self.pos += 1;
        }
        self.pos - start
    }

    fn number(&mut self) -> Result<Value, Error> {
        let start = self.pos;
        if self.peek() == Some(b'-') {
            self.pos += 1;
        }
        let integer_start = self.pos;
        let n = self.digits();
        if n == 0 {
            return Err(Error::new(self.pos, "expected a digit"));
        }
        if n > 1 && self.text.as_bytes()[integer_start] == b'0' {
            return Err(Error::new(integer_start, "leading zero"));
        }
        let mut integral = true;
        if self.peek() == Some(b'.') {
            integral = false;
            self.pos += 1;
            if self.digits() == 0 {
                return Err(Error::new(self.pos, "missing fraction digits"));
            }
        }
        if matches!(self.peek(), Some(b'e' | b'E')) {
            integral = false;
            self.pos += 1;
            if matches!(self.peek(), Some(b'+' | b'-')) {
                self.pos += 1;
            }
            if self.digits() == 0 {
                return Err(Error::new(self.pos, "missing exponent digits"));
            }
        }
        let token = &self.text[start..self.pos];
        if integral
            && let Ok(n) = token.parse::<i128>()
            && (i128::from(i64::MIN)..=i128::from(u64::MAX)).contains(&n)
        {
            return Ok(Value::Int(n));
        }
        let x: f64 = token
            .parse()
            .map_err(|_| Error::new(start, "unparseable number"))?;
        if !x.is_finite() {
            return Err(Error::new(start, "number is not finite"));
        }
        Ok(Value::Float(x))
    }

    fn string(&mut self) -> Result<String, Error> {
        self.expect(b'"')?;
        let mut out = String::new();
        loop {
            let at = self.pos;
            let c = self.text[self.pos..]
                .chars()
                .next()
                .ok_or_else(|| Error::new(at, "unterminated string"))?;
            self.pos += c.len_utf8();
            match c {
                '"' => return Ok(out),
                '\\' => {
                    let e = self
                        .peek()
                        .ok_or_else(|| Error::new(at, "unterminated escape"))?;
                    self.pos += 1;
                    match e {
                        b'"' => out.push('"'),
                        b'\\' => out.push('\\'),
                        b'b' => out.push('\u{8}'),
                        b'f' => out.push('\u{c}'),
                        b'n' => out.push('\n'),
                        b'r' => out.push('\r'),
                        b't' => out.push('\t'),
                        b'u' => {
                            let hex = self
                                .text
                                .as_bytes()
                                .get(self.pos..self.pos + 4)
                                .ok_or_else(|| Error::new(at, "short Unicode escape"))?;
                            if hex[0] != b'0' || hex[1] != b'0' {
                                return Err(Error::new(
                                    at,
                                    "non-control Unicode and surrogates must not be escaped",
                                ));
                            }
                            let hi = lower_hex(hex[2])
                                .ok_or_else(|| Error::new(at, "invalid lowercase hex escape"))?;
                            let lo = lower_hex(hex[3])
                                .ok_or_else(|| Error::new(at, "invalid lowercase hex escape"))?;
                            let b = hi * 16 + lo;
                            if b >= 0x20 || matches!(b, 8 | 9 | 10 | 12 | 13) {
                                return Err(Error::new(at, "non-minimal string escape"));
                            }
                            self.pos += 4;
                            out.push(char::from(b));
                        }
                        _ => return Err(Error::new(at, "non-canonical string escape")),
                    }
                }
                c if c < '\u{20}' => return Err(Error::new(at, "literal control character")),
                c => out.push(c),
            }
        }
    }
}

fn lower_hex(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        _ => None,
    }
}

/// §10.6 object helper. Duplicates are retained and refused by encode.
pub fn obj<K: Into<String>>(fields: impl IntoIterator<Item = (K, Value)>) -> Value {
    Value::object(fields)
}
pub fn unit_variant(name: impl Into<String>) -> Value {
    Value::str(name)
}
pub fn variant(name: impl Into<String>, payload: Value) -> Value {
    obj([(name, payload)])
}

pub fn hex_bytes(bytes: &[u8]) -> Value {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len().saturating_mul(2));
    for &byte in bytes {
        out.push(HEX[(byte >> 4) as usize] as char);
        out.push(HEX[(byte & 15) as usize] as char);
    }
    Value::Str(out)
}

pub fn read_hex_bytes(value: &Value) -> Result<Vec<u8>, Error> {
    let text = value
        .as_str()
        .ok_or_else(|| Error::new(0, "expected lowercase hex string"))?;
    if text.len() % 2 != 0 {
        return Err(Error::new(0, "odd hex length"));
    }
    text.as_bytes()
        .as_chunks::<2>()
        .0
        .iter()
        .map(|pair| {
            let hi = lower_hex(pair[0]).ok_or_else(|| Error::new(0, "invalid lowercase hex"))?;
            let lo = lower_hex(pair[1]).ok_or_else(|| Error::new(0, "invalid lowercase hex"))?;
            Ok(hi * 16 + lo)
        })
        .collect()
}

/// Reject missing, repeated or unknown fields before a DTO reads its members.
pub fn require_fields<'a>(
    value: &'a Value,
    names: &[&str],
) -> Result<&'a [(String, Value)], Error> {
    let fields = value
        .as_object()
        .ok_or_else(|| Error::new(0, "expected an object"))?;
    if fields.len() != names.len() {
        return Err(Error::new(
            0,
            "object has missing, repeated or unknown fields",
        ));
    }
    let mut seen = BTreeSet::new();
    for (key, _) in fields {
        if !names.contains(&key.as_str()) || !seen.insert(key) {
            return Err(Error::new(0, format!("unknown or repeated field {key:?}")));
        }
    }
    Ok(fields)
}

impl Canonical for Value {
    fn to_value(&self) -> Value {
        self.clone()
    }
    fn from_value(value: &Value) -> Result<Self, Error> {
        Ok(value.clone())
    }
}

macro_rules! native_integer {
    ($($t:ty),+ $(,)?) => {$(
        impl Canonical for $t {
            fn to_value(&self) -> Value { Value::Int(i128::from(*self)) }
            fn from_value(value: &Value) -> Result<Self, Error> {
                let n = value.as_int().ok_or_else(|| Error::new(0, concat!("expected unquoted ", stringify!($t))))?;
                <$t>::try_from(n).map_err(|_| Error::new(0, concat!(stringify!($t), " out of range")))
            }
        }
    )+};
}
native_integer!(i8, i16, i32, i64, u8, u16, u32, u64);

macro_rules! quoted_integer {
    ($t:ty, $variant:ident) => {
        impl Canonical for $t {
            fn to_value(&self) -> Value {
                Value::Str(self.to_string())
            }
            fn from_value(value: &Value) -> Result<Self, Error> {
                let s = value
                    .as_str()
                    .ok_or_else(|| Error::new(0, concat!("expected quoted ", stringify!($t))))?;
                let n: $t = s
                    .parse()
                    .map_err(|_| Error::new(0, "invalid decimal integer"))?;
                if n.to_string() != s {
                    return Err(Error::new(0, "non-canonical decimal integer"));
                }
                Ok(n)
            }
        }
    };
}
quoted_integer!(i128, BigInt);
quoted_integer!(u128, BigUInt);

impl Canonical for String {
    fn to_value(&self) -> Value {
        Value::Str(self.clone())
    }
    fn from_value(value: &Value) -> Result<Self, Error> {
        value
            .as_str()
            .map(str::to_owned)
            .ok_or_else(|| Error::new(0, "expected a string"))
    }
}
impl Canonical for bool {
    fn to_value(&self) -> Value {
        Value::Bool(*self)
    }
    fn from_value(value: &Value) -> Result<Self, Error> {
        value
            .as_bool()
            .ok_or_else(|| Error::new(0, "expected a bool"))
    }
}
impl Canonical for f64 {
    fn to_value(&self) -> Value {
        Value::Float(*self)
    }
    fn from_value(value: &Value) -> Result<Self, Error> {
        match value {
            Value::Float(x) if x.is_finite() => Ok(*x),
            Value::Int(n) if (i128::from(i64::MIN)..=i128::from(u64::MAX)).contains(n) => {
                Ok(*n as f64)
            }
            _ => Err(Error::new(0, "expected a finite number")),
        }
    }
}
impl<T: Canonical> Canonical for Option<T> {
    fn to_value(&self) -> Value {
        self.as_ref().map_or(Value::Null, Canonical::to_value)
    }
    fn from_value(value: &Value) -> Result<Self, Error> {
        if *value == Value::Null {
            Ok(None)
        } else {
            T::from_value(value).map(Some)
        }
    }
}
impl<T: Canonical> Canonical for Vec<T> {
    fn to_value(&self) -> Value {
        Value::Array(self.iter().map(Canonical::to_value).collect())
    }
    fn from_value(value: &Value) -> Result<Self, Error> {
        value
            .as_array()
            .ok_or_else(|| Error::new(0, "expected an array"))?
            .iter()
            .map(T::from_value)
            .collect()
    }
}
impl<T: Canonical + Ord> Canonical for BTreeSet<T> {
    fn to_value(&self) -> Value {
        Value::Array(self.iter().map(Canonical::to_value).collect())
    }
    fn from_value(value: &Value) -> Result<Self, Error> {
        let items = Vec::<T>::from_value(value)?;
        if items.windows(2).any(|pair| pair[0] >= pair[1]) {
            return Err(Error::new(
                0,
                "set members must be unique and ascending by Ord",
            ));
        }
        Ok(items.into_iter().collect())
    }
}

#[cfg(test)]
#[path = "canonical/tests.rs"]
mod tests;

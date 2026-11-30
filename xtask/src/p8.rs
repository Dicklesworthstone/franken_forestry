//! P-8 canonical JSON (§30.6), std only: the bytes FMT-GATE-1 and FMT-GATEREC-1 hash. xtask keeps its own codec
//! because it links no forestry crate (B3D-WP-00-10); BD-058's `fforest-core::canonical` must reproduce these bytes.
//!
//! Compact UTF-8, no BOM, no insignificant whitespace, no trailing newline, no Unicode normalization. Object keys
//! sort by raw UTF-8 bytes (`BTreeMap<String, _>` orders `String`s bytewise). Strings escape only `"`, `\`, `\b`,
//! `\f`, `\n`, `\r`, `\t` and `\u00xx` (lowercase) for the other controls below 0x20. Integers are base 10 in the
//! native range `i64::MIN..=u64::MAX` (wider ones travel as quoted decimals). Finite `f64` only, `-0.0` as `0`,
//! ES2015 shortest round-trip form. The decoder accepts exactly the bytes the encoder emits; anything else refuses
//! FFOREST-REF-218.

use std::collections::BTreeMap;
use std::fmt;

/// FFOREST-REF-218 DigestMismatch: the P-8 decoder's refusal (exit 8).
pub const REFUSAL_CODE: u16 = 218;

/// A P-8 value.
#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Null,
    Bool(bool),
    /// An integer in `i64::MIN..=u64::MAX`.
    Int(i128),
    Float(f64),
    Str(String),
    Array(Vec<Value>),
    Object(BTreeMap<String, Value>),
}

/// A P-8 refusal: the byte offset and what is wrong there.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Error {
    pub at: usize,
    pub message: String,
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

fn error(at: usize, message: impl Into<String>) -> Error {
    Error {
        at,
        message: message.into(),
    }
}

impl Value {
    /// A string value.
    pub fn str(s: impl Into<String>) -> Value {
        Value::Str(s.into())
    }

    /// An object from `(key, value)` pairs; a repeated key keeps the last value.
    pub fn object<K: Into<String>>(pairs: impl IntoIterator<Item = (K, Value)>) -> Value {
        Value::Object(pairs.into_iter().map(|(k, v)| (k.into(), v)).collect())
    }

    /// `Some(s)` as a string, `None` as null.
    pub fn opt_str(s: Option<&str>) -> Value {
        s.map_or(Value::Null, Value::str)
    }

    pub fn as_str(&self) -> Option<&str> {
        match self {
            Value::Str(s) => Some(s),
            _ => None,
        }
    }

    pub fn as_int(&self) -> Option<i128> {
        match self {
            Value::Int(i) => Some(*i),
            _ => None,
        }
    }

    pub fn as_bool(&self) -> Option<bool> {
        match self {
            Value::Bool(b) => Some(*b),
            _ => None,
        }
    }

    pub fn as_array(&self) -> Option<&[Value]> {
        match self {
            Value::Array(items) => Some(items),
            _ => None,
        }
    }

    pub fn as_object(&self) -> Option<&BTreeMap<String, Value>> {
        match self {
            Value::Object(map) => Some(map),
            _ => None,
        }
    }

    /// The member `key` of an object.
    pub fn get(&self, key: &str) -> Option<&Value> {
        self.as_object().and_then(|m| m.get(key))
    }
}

/// The canonical bytes of `value`. Refuses (218) NaN, ±∞ and integers outside the native range.
pub fn encode(value: &Value) -> Result<Vec<u8>, Error> {
    let mut out = String::new();
    write(value, &mut out)?;
    Ok(out.into_bytes())
}

fn write(value: &Value, out: &mut String) -> Result<(), Error> {
    match value {
        Value::Null => out.push_str("null"),
        Value::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
        Value::Int(i) => {
            if *i < i128::from(i64::MIN) || *i > i128::from(u64::MAX) {
                return Err(error(
                    out.len(),
                    format!("integer {i} outside i64..=u64; quote it as a decimal string"),
                ));
            }
            out.push_str(&i.to_string());
        }
        Value::Float(x) => out.push_str(&format_f64(*x).map_err(|m| error(out.len(), m))?),
        Value::Str(s) => write_str(s, out),
        Value::Array(items) => {
            out.push('[');
            for (i, item) in items.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                write(item, out)?;
            }
            out.push(']');
        }
        Value::Object(map) => {
            out.push('{');
            for (i, (key, item)) in map.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                write_str(key, out);
                out.push(':');
                write(item, out)?;
            }
            out.push('}');
        }
    }
    Ok(())
}

fn write_str(s: &str, out: &mut String) {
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
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
}

/// ES2015 `Number::toString` (RFC 8785 §3.2.2.3) of a finite `f64`: shortest round-trip digits, fixed notation
/// for `1e-6 <= |x| < 1e21`, otherwise `d[.ddd]e±n`; `-0.0` is `0`.
pub fn format_f64(x: f64) -> Result<String, String> {
    if !x.is_finite() {
        return Err(format!("{x} is not a finite number"));
    }
    if x == 0.0 {
        return Ok("0".to_owned());
    }
    // `{:e}` prints the shortest digits that round-trip, as `d[.ddd]e<exp>`.
    let sci = format!("{:e}", x.abs());
    let (mantissa, exp) = sci
        .split_once('e')
        .ok_or("float formatting lost its exponent")?;
    let exp: i32 = exp
        .parse()
        .map_err(|_| "float formatting gave a bad exponent")?;
    let digits: String = mantissa.chars().filter(|c| *c != '.').collect();
    let k = digits.len() as i32;
    let n = exp + 1;
    let mut s = String::new();
    if x < 0.0 {
        s.push('-');
    }
    if k <= n && n <= 21 {
        s.push_str(&digits);
        s.push_str(&"0".repeat((n - k) as usize));
    } else if 0 < n && n <= 21 {
        s.push_str(&digits[..n as usize]);
        s.push('.');
        s.push_str(&digits[n as usize..]);
    } else if -6 < n && n <= 0 {
        s.push_str("0.");
        s.push_str(&"0".repeat((-n) as usize));
        s.push_str(&digits);
    } else {
        let e = n - 1;
        s.push_str(&digits[..1]);
        if k > 1 {
            s.push('.');
            s.push_str(&digits[1..]);
        }
        s.push('e');
        s.push(if e >= 0 { '+' } else { '-' });
        s.push_str(&e.abs().to_string());
    }
    Ok(s)
}

/// Decode canonical P-8 bytes. Any byte sequence the encoder would not emit for the decoded value refuses 218:
/// whitespace, a BOM, a trailing newline, unsorted or duplicate keys, a needless escape, `1.0`, `-0`, `1E5`.
pub fn decode(bytes: &[u8]) -> Result<Value, Error> {
    let value = parse_lenient(bytes)?;
    let canonical = encode(&value)?;
    if canonical != bytes {
        let at = canonical
            .iter()
            .zip(bytes)
            .position(|(a, b)| a != b)
            .unwrap_or(canonical.len().min(bytes.len()));
        return Err(error(
            at,
            "bytes are not the canonical P-8 encoding of their value",
        ));
    }
    Ok(value)
}

/// Parse any RFC 8259 JSON text (for reading tool output such as `cargo metadata`). Duplicate keys and unpaired
/// surrogates still refuse; canonical form is not required.
pub fn parse_lenient(bytes: &[u8]) -> Result<Value, Error> {
    let text = std::str::from_utf8(bytes).map_err(|e| error(e.valid_up_to(), "invalid UTF-8"))?;
    let mut p = Parser { text, pos: 0 };
    p.skip_ws();
    let value = p.value(0)?;
    p.skip_ws();
    if p.pos != text.len() {
        return Err(error(p.pos, "trailing bytes after the value"));
    }
    Ok(value)
}

struct Parser<'a> {
    text: &'a str,
    pos: usize,
}

const MAX_DEPTH: usize = 128;

impl Parser<'_> {
    fn peek(&self) -> Option<u8> {
        self.text.as_bytes().get(self.pos).copied()
    }

    fn skip_ws(&mut self) {
        while matches!(self.peek(), Some(b' ' | b'\t' | b'\n' | b'\r')) {
            self.pos += 1;
        }
    }

    fn expect(&mut self, b: u8) -> Result<(), Error> {
        if self.peek() == Some(b) {
            self.pos += 1;
            Ok(())
        } else {
            Err(error(self.pos, format!("expected `{}`", b as char)))
        }
    }

    fn value(&mut self, depth: usize) -> Result<Value, Error> {
        if depth > MAX_DEPTH {
            return Err(error(self.pos, "nesting deeper than 128"));
        }
        match self.peek() {
            Some(b'n') => self.word("null", Value::Null),
            Some(b't') => self.word("true", Value::Bool(true)),
            Some(b'f') => self.word("false", Value::Bool(false)),
            Some(b'"') => Ok(Value::Str(self.string()?)),
            Some(b'[') => {
                self.pos += 1;
                let mut items = Vec::new();
                self.skip_ws();
                if self.peek() == Some(b']') {
                    self.pos += 1;
                    return Ok(Value::Array(items));
                }
                loop {
                    self.skip_ws();
                    items.push(self.value(depth + 1)?);
                    self.skip_ws();
                    match self.peek() {
                        Some(b',') => self.pos += 1,
                        Some(b']') => {
                            self.pos += 1;
                            return Ok(Value::Array(items));
                        }
                        _ => return Err(error(self.pos, "expected `,` or `]`")),
                    }
                }
            }
            Some(b'{') => {
                self.pos += 1;
                let mut map = BTreeMap::new();
                self.skip_ws();
                if self.peek() == Some(b'}') {
                    self.pos += 1;
                    return Ok(Value::Object(map));
                }
                loop {
                    self.skip_ws();
                    let at = self.pos;
                    if self.peek() != Some(b'"') {
                        return Err(error(at, "expected a string key"));
                    }
                    let key = self.string()?;
                    self.skip_ws();
                    self.expect(b':')?;
                    self.skip_ws();
                    let item = self.value(depth + 1)?;
                    if map.insert(key.clone(), item).is_some() {
                        return Err(error(at, format!("duplicate key {key:?}")));
                    }
                    self.skip_ws();
                    match self.peek() {
                        Some(b',') => self.pos += 1,
                        Some(b'}') => {
                            self.pos += 1;
                            return Ok(Value::Object(map));
                        }
                        _ => return Err(error(self.pos, "expected `,` or `}`")),
                    }
                }
            }
            Some(b'-' | b'0'..=b'9') => self.number(),
            _ => Err(error(self.pos, "expected a JSON value")),
        }
    }

    fn word(&mut self, word: &str, value: Value) -> Result<Value, Error> {
        if self.text[self.pos..].starts_with(word) {
            self.pos += word.len();
            Ok(value)
        } else {
            Err(error(self.pos, format!("expected `{word}`")))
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
        let int_start = self.pos;
        match self.digits() {
            0 => return Err(error(self.pos, "expected a digit")),
            n if n > 1 && self.text.as_bytes()[int_start] == b'0' => {
                return Err(error(int_start, "leading zero"));
            }
            _ => {}
        }
        let mut integral = true;
        if self.peek() == Some(b'.') {
            integral = false;
            self.pos += 1;
            if self.digits() == 0 {
                return Err(error(self.pos, "expected a fraction digit"));
            }
        }
        if matches!(self.peek(), Some(b'e' | b'E')) {
            integral = false;
            self.pos += 1;
            if matches!(self.peek(), Some(b'+' | b'-')) {
                self.pos += 1;
            }
            if self.digits() == 0 {
                return Err(error(self.pos, "expected an exponent digit"));
            }
        }
        let token = &self.text[start..self.pos];
        if integral
            && let Ok(i) = token.parse::<i128>()
            && i >= i128::from(i64::MIN)
            && i <= i128::from(u64::MAX)
        {
            return Ok(Value::Int(i));
        }
        let x: f64 = token
            .parse()
            .map_err(|_| error(start, "unparseable number"))?;
        if !x.is_finite() {
            return Err(error(start, "number overflows f64"));
        }
        Ok(Value::Float(x))
    }

    fn hex4(&mut self) -> Result<u32, Error> {
        let at = self.pos;
        let hex = self
            .text
            .get(self.pos..self.pos + 4)
            .ok_or_else(|| error(at, "short \\u escape"))?;
        if !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err(error(at, "bad \\u escape"));
        }
        self.pos += 4;
        u32::from_str_radix(hex, 16).map_err(|_| error(at, "bad \\u escape"))
    }

    fn string(&mut self) -> Result<String, Error> {
        self.expect(b'"')?;
        let mut out = String::new();
        loop {
            let at = self.pos;
            let c = self.text[self.pos..]
                .chars()
                .next()
                .ok_or_else(|| error(at, "unterminated string"))?;
            self.pos += c.len_utf8();
            match c {
                '"' => return Ok(out),
                '\\' => {
                    let e = self
                        .peek()
                        .ok_or_else(|| error(at, "unterminated escape"))?;
                    self.pos += 1;
                    match e {
                        b'"' => out.push('"'),
                        b'\\' => out.push('\\'),
                        b'/' => out.push('/'),
                        b'b' => out.push('\u{8}'),
                        b'f' => out.push('\u{c}'),
                        b'n' => out.push('\n'),
                        b'r' => out.push('\r'),
                        b't' => out.push('\t'),
                        b'u' => {
                            let hi = self.hex4()?;
                            let code = if (0xD800..0xDC00).contains(&hi) {
                                if !self.text[self.pos..].starts_with("\\u") {
                                    return Err(error(at, "unpaired surrogate"));
                                }
                                self.pos += 2;
                                let lo = self.hex4()?;
                                if !(0xDC00..0xE000).contains(&lo) {
                                    return Err(error(at, "unpaired surrogate"));
                                }
                                0x10000 + ((hi - 0xD800) << 10) + (lo - 0xDC00)
                            } else if (0xDC00..0xE000).contains(&hi) {
                                return Err(error(at, "unpaired surrogate"));
                            } else {
                                hi
                            };
                            out.push(
                                char::from_u32(code).ok_or_else(|| error(at, "bad code point"))?,
                            );
                        }
                        _ => return Err(error(at, "unknown escape")),
                    }
                }
                c if (c as u32) < 0x20 => {
                    return Err(error(at, "raw control character in a string"));
                }
                c => out.push(c),
            }
        }
    }
}

#[cfg(test)]
mod tests;

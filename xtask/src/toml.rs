//! §30.6 registry subset: a closed, std-only TOML 1.0.0 subset reader and its canonical registry bytes (BD-028).
//!
//! Accepted: UTF-8; single-line basic and literal strings; bare and dotted bare keys; tables; arrays of tables
//! (including subtables of the last element); arrays (multi-line, trailing comma, comments between elements);
//! decimal `i64` integers; finite decimal or exponent floats; booleans; dates only as quoted strings; `#` comments;
//! LF or CRLF line endings. Everything else is refused with FFOREST-REF-527 RegistryOutsideSubset (exit 8), naming
//! file, line and construct: inline tables, multi-line strings, date/time literals, inf/nan, quoted keys, `_` digit
//! separators, hex/octal/binary integers, a leading `+`, duplicate keys or tables, array-table collisions, invalid
//! UTF-8, and (as `Other`) anything else outside the grammar, including a table header that reaches into a table
//! made by dotted keys. Nothing is ever repaired: input either parses exactly or is refused.
//!
//! This file is byte-identical in `fforest-core/src/registry.rs` and `xtask/src/toml.rs` (B3D-WP-00-10: xtask links
//! no forestry crate, so it carries its own copy of the one grammar). A test in each copy enforces the identity.

use std::collections::HashMap;
use std::fmt;

/// FFOREST-REF-527 RegistryOutsideSubset.
pub const REFUSAL_CODE: u16 = 527;
/// Spine §S10 exit code for 527 (verification failure).
pub const EXIT_CODE: i32 = 8;

/// A parsed registry value.
#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Str(String),
    Int(i64),
    Float(f64),
    Bool(bool),
    Array(Vec<Value>),
    Table(Table),
}

/// A table: entries in source order. A dotted key (`a.b = 1`) is one entry whose key keeps its dotted spelling.
/// An array of tables is one entry whose value is an array of `Value::Table`.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Table {
    pub entries: Vec<(String, Value)>,
}

impl Table {
    /// The value of `key` (exact spelling, dotted keys included).
    pub fn get(&self, key: &str) -> Option<&Value> {
        self.entries.iter().find(|(k, _)| k == key).map(|(_, v)| v)
    }
}

/// A parsed registry file.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Document {
    pub root: Table,
}

/// The construct that put a file outside the subset.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Construct {
    InlineTable,
    MultilineString,
    DateLiteral,
    Inf,
    Nan,
    QuotedKey,
    DigitSeparator,
    NonDecimalInteger,
    LeadingPlus,
    DuplicateKey,
    DuplicateTable,
    ArrayTableCollision,
    InvalidUtf8,
    Other(String),
}

impl Construct {
    /// The variant name, as fixture expectations spell it.
    pub fn name(&self) -> &str {
        match self {
            Construct::InlineTable => "InlineTable",
            Construct::MultilineString => "MultilineString",
            Construct::DateLiteral => "DateLiteral",
            Construct::Inf => "Inf",
            Construct::Nan => "Nan",
            Construct::QuotedKey => "QuotedKey",
            Construct::DigitSeparator => "DigitSeparator",
            Construct::NonDecimalInteger => "NonDecimalInteger",
            Construct::LeadingPlus => "LeadingPlus",
            Construct::DuplicateKey => "DuplicateKey",
            Construct::DuplicateTable => "DuplicateTable",
            Construct::ArrayTableCollision => "ArrayTableCollision",
            Construct::InvalidUtf8 => "InvalidUtf8",
            Construct::Other(_) => "Other",
        }
    }
}

impl fmt::Display for Construct {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Construct::Other(why) => write!(f, "Other({why})"),
            c => f.write_str(c.name()),
        }
    }
}

/// A refusal: code 527, the file, the 1-based line and the construct.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SubsetViolation {
    pub code: u16,
    pub file: String,
    pub line: u32,
    pub construct: Construct,
}

impl fmt::Display for SubsetViolation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "FFOREST-REF-{} RegistryOutsideSubset: {}:{}: {} (rewrite in the §30.6 registry subset)",
            self.code, self.file, self.line, self.construct
        )
    }
}

impl std::error::Error for SubsetViolation {}

/// Parse one registry file. `file` is the name reported in a refusal.
pub fn parse(file: &str, bytes: &[u8]) -> Result<Document, SubsetViolation> {
    let text = match std::str::from_utf8(bytes) {
        Ok(text) => text,
        Err(e) => {
            let line = 1 + bytes[..e.valid_up_to()]
                .iter()
                .filter(|&&b| b == b'\n')
                .count();
            return Err(violation(file, line as u32, Construct::InvalidUtf8));
        }
    };
    Parser::new(file, text).run()
}

/// Canonical registry bytes: UTF-8, LF, one final newline, no comments or blank lines; headers and keys in file
/// order within each table (a table's subtables, and all elements of one array of tables, are written together where
/// the first of them appeared), `key = value` with single spaces, dotted keys keeping their spelling; every string a
/// basic string escaping
/// only `\"`, `\\`, `\b`, `\f`, `\n`, `\r`, `\t` and `\u00xx` (lowercase hex) for other control characters; integers
/// base 10; floats in P-8 shortest round-trip digits with `.0` appended to an integral value; arrays on one line.
/// A table with no keys of its own and at least one subtable gets no header of its own (its subtables imply it).
///
/// Precondition: `doc` came from [`parse`], or obeys what `parse` produces: bare-key names, no table inside a plain
/// array, and each table's own keys contiguous (first, for the root and for array-of-tables elements).
///
/// # Panics
///
/// On a `Value::Table` inside a plain array, which the subset cannot express and `parse` never builds.
pub fn to_canonical(doc: &Document) -> Vec<u8> {
    let mut out = String::new();
    write_table(&mut out, &doc.root, &mut Vec::new(), Header::Root);
    out.into_bytes()
}

fn violation(file: &str, line: u32, construct: Construct) -> SubsetViolation {
    SubsetViolation {
        code: REFUSAL_CODE,
        file: file.to_owned(),
        line,
        construct,
    }
}

fn other(why: &str) -> Construct {
    Construct::Other(why.to_owned())
}

/// What a dotted path (with array-of-tables element indices) has been defined as.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    Value,
    /// A table created only by dotted keys; its keys live as dotted entries of the parent.
    DottedTable,
    /// A table created as the parent of a header; it may be defined explicitly once later.
    ImplicitTable,
    ExplicitTable,
    /// An array of tables with this many elements.
    ArrayOfTables(usize),
}

struct Parser<'a> {
    file: &'a str,
    text: &'a str,
    pos: usize,
    line: u32,
    doc: Document,
    kinds: HashMap<String, Kind>,
    /// Navigation from the root to the current table (an array of tables resolves to its last element).
    current: Vec<String>,
    /// The absolute path id of the current table.
    current_id: String,
}

type Step<T> = Result<T, SubsetViolation>;

impl<'a> Parser<'a> {
    fn new(file: &'a str, text: &'a str) -> Self {
        Parser {
            file,
            text,
            pos: 0,
            line: 1,
            doc: Document::default(),
            kinds: HashMap::new(),
            current: Vec::new(),
            current_id: String::new(),
        }
    }

    fn err(&self, construct: Construct) -> SubsetViolation {
        violation(self.file, self.line, construct)
    }

    fn err_at(&self, line: u32, construct: Construct) -> SubsetViolation {
        violation(self.file, line, construct)
    }

    fn peek(&self) -> Option<u8> {
        self.text.as_bytes().get(self.pos).copied()
    }

    fn peek_at(&self, ahead: usize) -> Option<u8> {
        self.text.as_bytes().get(self.pos + ahead).copied()
    }

    fn run(mut self) -> Step<Document> {
        if self.text.starts_with('\u{feff}') {
            return Err(self.err(other("byte order mark")));
        }
        loop {
            self.skip_blank();
            match self.peek() {
                None => break,
                Some(b'\n') | Some(b'\r') => self.newline()?,
                Some(b'#') => self.comment()?,
                Some(b'[') => {
                    self.header()?;
                    self.end_of_line()?;
                }
                Some(_) => {
                    self.key_value()?;
                    self.end_of_line()?;
                }
            }
        }
        Ok(self.doc)
    }

    fn skip_blank(&mut self) {
        while matches!(self.peek(), Some(b' ') | Some(b'\t')) {
            self.pos += 1;
        }
    }

    /// Consume one LF or CRLF.
    fn newline(&mut self) -> Step<()> {
        match (self.peek(), self.peek_at(1)) {
            (Some(b'\n'), _) => self.pos += 1,
            (Some(b'\r'), Some(b'\n')) => self.pos += 2,
            _ => return Err(self.err(other("bare carriage return"))),
        }
        self.line += 1;
        Ok(())
    }

    fn comment(&mut self) -> Step<()> {
        let text = self.text;
        let rest = &text[self.pos + 1..];
        let end = rest.find('\n').unwrap_or(rest.len());
        let body = rest[..end].strip_suffix('\r').unwrap_or(&rest[..end]);
        if body.chars().any(|c| c.is_ascii_control() && c != '\t') {
            return Err(self.err(other("control character in comment")));
        }
        self.pos += 1 + body.len();
        Ok(())
    }

    fn end_of_line(&mut self) -> Step<()> {
        self.skip_blank();
        if self.peek() == Some(b'#') {
            self.comment()?;
        }
        match self.peek() {
            None => Ok(()),
            Some(b'\n') | Some(b'\r') => self.newline(),
            Some(_) => Err(self.err(other("expected end of line"))),
        }
    }

    /// A bare or dotted bare key. Quoted keys refuse.
    fn key(&mut self) -> Step<Vec<String>> {
        let mut segments = Vec::new();
        loop {
            self.skip_blank();
            match self.peek() {
                Some(b'"') | Some(b'\'') => return Err(self.err(Construct::QuotedKey)),
                Some(c) if is_bare(c) => {
                    let start = self.pos;
                    while self.peek().is_some_and(is_bare) {
                        self.pos += 1;
                    }
                    segments.push(self.text[start..self.pos].to_owned());
                }
                _ => return Err(self.err(other("expected a bare key"))),
            }
            self.skip_blank();
            if self.peek() == Some(b'.') {
                self.pos += 1;
            } else {
                return Ok(segments);
            }
        }
    }

    fn header(&mut self) -> Step<()> {
        let line = self.line;
        self.pos += 1; // '['
        let array = self.peek() == Some(b'[');
        if array {
            self.pos += 1;
        }
        let segments = self.key()?;
        if self.peek() != Some(b']') {
            return Err(self.err(other("expected ] closing the table header")));
        }
        self.pos += 1;
        if array {
            if self.peek() != Some(b']') {
                return Err(self.err(other("expected ]] closing the array-of-tables header")));
            }
            self.pos += 1;
        }
        self.open_table(&segments, array, line)
    }

    fn open_table(&mut self, segments: &[String], array: bool, line: u32) -> Step<()> {
        let mut nav: Vec<String> = Vec::new();
        let mut id = String::new();
        for (i, segment) in segments.iter().enumerate() {
            let last = i + 1 == segments.len();
            let child = join(&id, segment);
            match self.kinds.get(&child).copied() {
                None => {
                    let parent = table_mut(&mut self.doc.root, &nav);
                    if last && array {
                        parent.entries.push((
                            segment.clone(),
                            Value::Array(vec![Value::Table(Table::default())]),
                        ));
                        self.kinds.insert(child.clone(), Kind::ArrayOfTables(1));
                        id = format!("{child}[0]");
                    } else {
                        parent
                            .entries
                            .push((segment.clone(), Value::Table(Table::default())));
                        let kind = if last {
                            Kind::ExplicitTable
                        } else {
                            Kind::ImplicitTable
                        };
                        self.kinds.insert(child.clone(), kind);
                        id = child;
                    }
                }
                Some(Kind::ImplicitTable) => {
                    if last {
                        if array {
                            return Err(self.err_at(line, Construct::ArrayTableCollision));
                        }
                        self.kinds.insert(child.clone(), Kind::ExplicitTable);
                    }
                    id = child;
                }
                Some(Kind::ExplicitTable) => {
                    if last {
                        let construct = if array {
                            Construct::ArrayTableCollision
                        } else {
                            Construct::DuplicateTable
                        };
                        return Err(self.err_at(line, construct));
                    }
                    id = child;
                }
                Some(Kind::ArrayOfTables(n)) => {
                    if last {
                        if !array {
                            return Err(self.err_at(line, Construct::ArrayTableCollision));
                        }
                        let parent = table_mut(&mut self.doc.root, &nav);
                        if let Some(Value::Array(items)) = entry_mut(parent, segment) {
                            items.push(Value::Table(Table::default()));
                        }
                        self.kinds.insert(child.clone(), Kind::ArrayOfTables(n + 1));
                        id = format!("{child}[{n}]");
                    } else {
                        id = format!("{child}[{}]", n - 1);
                    }
                }
                Some(Kind::DottedTable) => {
                    return Err(self.err_at(
                        line,
                        other("table header reaches into a table made by dotted keys"),
                    ));
                }
                Some(Kind::Value) => {
                    let construct = if last && array {
                        Construct::ArrayTableCollision
                    } else {
                        Construct::DuplicateTable
                    };
                    return Err(self.err_at(line, construct));
                }
            }
            nav.push(segment.clone());
        }
        self.current = nav;
        self.current_id = id;
        Ok(())
    }

    fn key_value(&mut self) -> Step<()> {
        let line = self.line;
        let segments = self.key()?;
        if self.peek() != Some(b'=') {
            return Err(self.err(other("expected = after the key")));
        }
        self.pos += 1;
        self.skip_blank();
        let value = self.value()?;
        let mut id = self.current_id.clone();
        for (i, segment) in segments.iter().enumerate() {
            let last = i + 1 == segments.len();
            let child = join(&id, segment);
            match self.kinds.get(&child).copied() {
                None => {
                    let kind = if last { Kind::Value } else { Kind::DottedTable };
                    self.kinds.insert(child.clone(), kind);
                }
                Some(Kind::DottedTable) if !last => {}
                Some(_) => return Err(self.err_at(line, Construct::DuplicateKey)),
            }
            id = child;
        }
        table_mut(&mut self.doc.root, &self.current)
            .entries
            .push((segments.join("."), value));
        Ok(())
    }

    fn value(&mut self) -> Step<Value> {
        match self.peek() {
            Some(b'"') => self.basic_string().map(Value::Str),
            Some(b'\'') => self.literal_string().map(Value::Str),
            Some(b'[') => self.array(),
            Some(b'{') => Err(self.err(Construct::InlineTable)),
            Some(_) => self.scalar(),
            None => Err(self.err(other("expected a value"))),
        }
    }

    fn basic_string(&mut self) -> Step<String> {
        let text = self.text;
        if text[self.pos..].starts_with("\"\"\"") {
            return Err(self.err(Construct::MultilineString));
        }
        self.pos += 1;
        let mut out = String::new();
        let mut chars = text[self.pos..].char_indices();
        while let Some((i, c)) = chars.next() {
            match c {
                '"' => {
                    self.pos += i + 1;
                    return Ok(out);
                }
                '\\' => {
                    let (_, e) = chars
                        .next()
                        .ok_or_else(|| self.err(other("unterminated string")))?;
                    match e {
                        'b' => out.push('\u{8}'),
                        't' => out.push('\t'),
                        'n' => out.push('\n'),
                        'f' => out.push('\u{c}'),
                        'r' => out.push('\r'),
                        '"' => out.push('"'),
                        '\\' => out.push('\\'),
                        'u' | 'U' => {
                            let width = if e == 'u' { 4 } else { 8 };
                            let mut hex = String::new();
                            for _ in 0..width {
                                let (_, h) = chars
                                    .next()
                                    .ok_or_else(|| self.err(other("short unicode escape")))?;
                                hex.push(h);
                            }
                            let scalar = u32::from_str_radix(&hex, 16)
                                .ok()
                                .and_then(char::from_u32)
                                .ok_or_else(|| self.err(other("invalid unicode escape")))?;
                            out.push(scalar);
                        }
                        _ => return Err(self.err(other("invalid escape"))),
                    }
                }
                '\n' => return Err(self.err(other("unterminated string"))),
                c if c.is_ascii_control() && c != '\t' => {
                    return Err(self.err(other("unescaped control character")));
                }
                c => out.push(c),
            }
        }
        Err(self.err(other("unterminated string")))
    }

    fn literal_string(&mut self) -> Step<String> {
        let text = self.text;
        if text[self.pos..].starts_with("'''") {
            return Err(self.err(Construct::MultilineString));
        }
        self.pos += 1;
        for (i, c) in text[self.pos..].char_indices() {
            match c {
                '\'' => {
                    let s = text[self.pos..self.pos + i].to_owned();
                    self.pos += i + 1;
                    return Ok(s);
                }
                '\n' => return Err(self.err(other("unterminated string"))),
                c if c.is_ascii_control() && c != '\t' => {
                    return Err(self.err(other("unescaped control character")));
                }
                _ => {}
            }
        }
        Err(self.err(other("unterminated string")))
    }

    fn array(&mut self) -> Step<Value> {
        self.pos += 1; // '['
        let mut items = Vec::new();
        loop {
            self.skip_array_space()?;
            if self.peek() == Some(b']') {
                self.pos += 1;
                return Ok(Value::Array(items));
            }
            items.push(self.value()?);
            self.skip_array_space()?;
            match self.peek() {
                Some(b',') => self.pos += 1,
                Some(b']') => {
                    self.pos += 1;
                    return Ok(Value::Array(items));
                }
                _ => return Err(self.err(other("expected , or ] in an array"))),
            }
        }
    }

    /// Whitespace, newlines and comments between array elements.
    fn skip_array_space(&mut self) -> Step<()> {
        loop {
            self.skip_blank();
            match self.peek() {
                Some(b'\n') | Some(b'\r') => self.newline()?,
                Some(b'#') => self.comment()?,
                _ => return Ok(()),
            }
        }
    }

    fn scalar(&mut self) -> Step<Value> {
        let start = self.pos;
        while let Some(c) = self.peek() {
            if matches!(c, b' ' | b'\t' | b'\r' | b'\n' | b',' | b']' | b'#') {
                break;
            }
            self.pos += 1;
        }
        classify(&self.text[start..self.pos]).map_err(|c| self.err(c))
    }
}

/// Classify one unquoted scalar token.
fn classify(token: &str) -> Result<Value, Construct> {
    match token {
        "true" => return Ok(Value::Bool(true)),
        "false" => return Ok(Value::Bool(false)),
        "" => return Err(other("expected a value")),
        _ => {}
    }
    let (sign, body) = match token.as_bytes()[0] {
        b'+' => (Some('+'), &token[1..]),
        b'-' => (Some('-'), &token[1..]),
        _ => (None, token),
    };
    match body {
        "inf" => return Err(Construct::Inf),
        "nan" => return Err(Construct::Nan),
        _ => {}
    }
    if sign.is_none() && is_date_or_time(body) {
        return Err(Construct::DateLiteral);
    }
    if !body.starts_with(|c: char| c.is_ascii_digit()) {
        return Err(Construct::Other(format!("invalid value `{token}`")));
    }
    if sign == Some('+') {
        return Err(Construct::LeadingPlus);
    }
    let b = body.as_bytes();
    if b.len() > 1 && b[0] == b'0' && matches!(b[1], b'x' | b'o' | b'b') {
        return Err(Construct::NonDecimalInteger);
    }
    if body.contains('_') {
        return Err(Construct::DigitSeparator);
    }
    if b.iter().all(u8::is_ascii_digit) {
        if b.len() > 1 && b[0] == b'0' {
            return Err(other("integer with a leading zero"));
        }
        return token
            .parse::<i64>()
            .map(Value::Int)
            .map_err(|_| other("integer outside the i64 range"));
    }
    if is_float_syntax(body) {
        let f: f64 = token.parse().map_err(|_| other("invalid float"))?;
        let mantissa = body.split(['e', 'E']).next().unwrap_or(body);
        let underflow = f == 0.0 && mantissa.bytes().any(|c| matches!(c, b'1'..=b'9'));
        if !f.is_finite() || underflow {
            return Err(other("float outside the f64 range"));
        }
        return Ok(Value::Float(f));
    }
    Err(Construct::Other(format!("invalid value `{token}`")))
}

/// `YYYY-MM-DD…` or `HH:MM…`: a TOML date, time or date-time literal.
fn is_date_or_time(s: &str) -> bool {
    let b = s.as_bytes();
    let digits =
        |r: std::ops::Range<usize>| b.get(r).is_some_and(|x| x.iter().all(u8::is_ascii_digit));
    let date = digits(0..4)
        && b.get(4) == Some(&b'-')
        && digits(5..7)
        && b.get(7) == Some(&b'-')
        && digits(8..10);
    let time = digits(0..2) && b.get(2) == Some(&b':') && digits(3..5);
    date || time
}

/// TOML 1.0 decimal float: int part (no leading zero), then `.digits`, an exponent, or both.
fn is_float_syntax(s: &str) -> bool {
    let b = s.as_bytes();
    let mut i = 0;
    while i < b.len() && b[i].is_ascii_digit() {
        i += 1;
    }
    if i == 0 || (i > 1 && b[0] == b'0') {
        return false;
    }
    let mut fraction_or_exponent = false;
    if i < b.len() && b[i] == b'.' {
        let start = i + 1;
        i = start;
        while i < b.len() && b[i].is_ascii_digit() {
            i += 1;
        }
        if i == start {
            return false;
        }
        fraction_or_exponent = true;
    }
    if i < b.len() && (b[i] == b'e' || b[i] == b'E') {
        i += 1;
        if i < b.len() && (b[i] == b'+' || b[i] == b'-') {
            i += 1;
        }
        let start = i;
        while i < b.len() && b[i].is_ascii_digit() {
            i += 1;
        }
        if i == start {
            return false;
        }
        fraction_or_exponent = true;
    }
    fraction_or_exponent && i == b.len()
}

fn is_bare(c: u8) -> bool {
    c.is_ascii_alphanumeric() || c == b'_' || c == b'-'
}

fn join(id: &str, segment: &str) -> String {
    if id.is_empty() {
        segment.to_owned()
    } else {
        format!("{id}.{segment}")
    }
}

fn is_array_of_tables(items: &[Value]) -> bool {
    !items.is_empty() && items.iter().all(|v| matches!(v, Value::Table(_)))
}

fn entry_mut<'t>(table: &'t mut Table, key: &str) -> Option<&'t mut Value> {
    table
        .entries
        .iter_mut()
        .find(|(k, _)| k == key)
        .map(|(_, v)| v)
}

/// The table at `nav` (an array of tables resolves to its last element). Callers only pass validated paths.
fn table_mut<'t>(root: &'t mut Table, nav: &[String]) -> &'t mut Table {
    let mut table = root;
    for segment in nav {
        table = match entry_mut(table, segment) {
            Some(Value::Table(t)) => t,
            Some(Value::Array(items)) => match items.last_mut() {
                Some(Value::Table(t)) => t,
                _ => unreachable!("validated path {segment} is an array of tables"),
            },
            _ => unreachable!("validated path {segment} exists"),
        };
    }
    table
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Header {
    Root,
    Table,
    ArrayElement,
}

fn write_table(out: &mut String, table: &Table, path: &mut Vec<String>, header: Header) {
    let mut opened = match header {
        Header::Root => true,
        Header::ArrayElement => {
            write_header(out, path, true);
            true
        }
        Header::Table => false,
    };
    if !opened && table.entries.is_empty() {
        write_header(out, path, false);
    }
    for (key, value) in &table.entries {
        match value {
            Value::Table(sub) => {
                path.push(key.clone());
                write_table(out, sub, path, Header::Table);
                path.pop();
            }
            Value::Array(items) if is_array_of_tables(items) => {
                path.push(key.clone());
                for item in items {
                    if let Value::Table(sub) = item {
                        write_table(out, sub, path, Header::ArrayElement);
                    }
                }
                path.pop();
            }
            _ => {
                if !opened {
                    write_header(out, path, false);
                    opened = true;
                }
                out.push_str(key);
                out.push_str(" = ");
                write_value(out, value);
                out.push('\n');
            }
        }
    }
}

fn write_header(out: &mut String, path: &[String], array: bool) {
    out.push_str(if array { "[[" } else { "[" });
    out.push_str(&path.join("."));
    out.push_str(if array { "]]\n" } else { "]\n" });
}

fn write_value(out: &mut String, value: &Value) {
    match value {
        Value::Str(s) => write_string(out, s),
        Value::Int(i) => out.push_str(&i.to_string()),
        Value::Float(f) => out.push_str(&format_float(*f)),
        Value::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
        Value::Array(items) => {
            out.push('[');
            for (i, item) in items.iter().enumerate() {
                if i > 0 {
                    out.push_str(", ");
                }
                write_value(out, item);
            }
            out.push(']');
        }
        Value::Table(_) => {
            panic!("to_canonical precondition: a table inside a plain array is outside the subset")
        }
    }
}

fn write_string(out: &mut String, s: &str) {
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
            c if c.is_ascii_control() => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
}

/// P-8 number text (ES2015 / RFC 8785 §3.2.2.3 shortest round-trip: fixed for 1e-6 <= |x| < 1e21, otherwise
/// `d[.ddd]e±n`), with `-0.0` written as zero and `.0` appended when the text would otherwise read as an integer.
fn format_float(f: f64) -> String {
    if f == 0.0 {
        return "0.0".to_owned();
    }
    let shortest = format!("{:e}", f.abs());
    let (mantissa, exponent) = shortest
        .split_once('e')
        .expect("LowerExp output has an exponent");
    let digits: String = mantissa.chars().filter(|c| *c != '.').collect();
    let k = digits.len() as i32;
    let n = exponent
        .parse::<i32>()
        .expect("LowerExp exponent is an integer")
        + 1;
    let mut s = String::new();
    if f < 0.0 {
        s.push('-');
    }
    if (k..=21).contains(&n) {
        s.push_str(&digits);
        s.push_str(&"0".repeat((n - k) as usize));
    } else if (1..=21).contains(&n) {
        s.push_str(&digits[..n as usize]);
        s.push('.');
        s.push_str(&digits[n as usize..]);
    } else if (-5..=0).contains(&n) {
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
        s.push(if e < 0 { '-' } else { '+' });
        s.push_str(&e.abs().to_string());
    }
    if !s.contains('.') && !s.contains('e') {
        s.push_str(".0");
    }
    s
}

#[cfg(test)]
mod prop;
#[cfg(test)]
mod tests;

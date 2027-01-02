//! Structured, catalogue-backed refusals (BD-040, §11.4 and §29.7).
//!
//! Refusal codes are stable identifiers, never HTTP statuses. Constructors
//! derive teaching text, retry policy and exits from the checked catalogue.
//! Suggested commands are data: this module performs no I/O and executes none.

use std::collections::BTreeMap;
use std::fmt;
use std::sync::LazyLock;

use crate::ids::{
    AnchorError, Digest32, IdError, IdRegistryError, RealizationSpaceId, RegistryRef, RoleId,
    TypedId, VerbId,
};

mod absence;
mod availability;
mod calendar;
mod catalogue;
mod codec;
mod commands;
mod conservation;
mod domain;
mod ensemble;
mod forecast;
mod landbase;
mod logrule;
mod read_moves;
#[rustfmt::skip]
mod rows;
mod uu;
pub use conservation::{ConservationContext, ConservationKind};
#[cfg(test)]
mod tests;

pub use catalogue::parse_owned_catalogue;
pub use commands::{Milestone, VerbKind, VerbSpec, VerbTable, within_one_edit};
pub use rows::*;

/// The tuple representation remains compatible with existing IDs and units.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct RefusalCode(pub u16);

impl fmt::Display for RefusalCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "FFOREST-REF-{:03}", self.0)
    }
}

impl RefusalCode {
    /// Check an exact registered spelling. Tombstones remain readable as
    /// catalogue references, but cannot be emitted as Refusal envelopes.
    pub fn parse(value: &str) -> Result<Self, RefusalError> {
        let n = value
            .strip_prefix("FFOREST-REF-")
            .filter(|s| s.len() == 3 && s.bytes().all(|b| b.is_ascii_digit()))
            .and_then(|s| s.parse::<u16>().ok())
            .ok_or_else(|| invalid("code", "expected FFOREST-REF-nnn"))?;
        if rows::REGISTERED_CODES.binary_search(&n).is_err() {
            return Err(invalid("code", "unknown refusal code"));
        }
        Ok(Self(n))
    }
    pub fn is_retired(self) -> bool {
        rows::RETIRED_CODES.binary_search(&self.0).is_ok()
    }
}

/// Select a completed, live code at compile time.
///
/// Unknown, row-less and retired codes do not compile in const expressions, while
/// live completed data-lane codes (`275`, `276`, `410`, `553`) compile cleanly:
///
/// ```
/// const REVOKED: fforest_core::refusal::RefusalCode = fforest_core::refusal::code(275);
/// const CONFLICT: fforest_core::refusal::RefusalCode = fforest_core::refusal::code(276);
/// assert_eq!(REVOKED, fforest_core::refusal::REF_275);
/// assert_eq!(CONFLICT, fforest_core::refusal::REF_276);
/// ```
/// ~~~compile_fail
/// const INVALID: fforest_core::refusal::RefusalCode = fforest_core::refusal::code(112);
/// ~~~
/// ~~~compile_fail
/// const RETIRED: fforest_core::refusal::RefusalCode = fforest_core::refusal::code(227);
/// ~~~
/// ~~~compile_fail
/// const UNREGISTERED_277: fforest_core::refusal::RefusalCode = fforest_core::refusal::code(277);
/// ~~~
/// ~~~compile_fail
/// const ROWLESS_556: fforest_core::refusal::RefusalCode = fforest_core::refusal::code(556);
/// ~~~
/// ~~~compile_fail
/// const RETIRED_263: fforest_core::refusal::RefusalCode = fforest_core::refusal::code(263);
/// ~~~
pub const fn code(n: u16) -> RefusalCode {
    let mut i = 0;
    while i < rows::OWNED_CODES.len() {
        if rows::OWNED_CODES[i] == n && n != 227 {
            return RefusalCode(n);
        }
        i += 1;
    }
    panic!("unknown, retired or incomplete refusal code");
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RefusalError {
    pub field: String,
    pub message: String,
}
impl fmt::Display for RefusalError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.field, self.message)
    }
}
impl std::error::Error for RefusalError {}
pub(super) fn invalid(field: &str, message: impl Into<String>) -> RefusalError {
    RefusalError {
        field: field.into(),
        message: message.into(),
    }
}

fn key_ok(value: &str) -> bool {
    !value.is_empty() && value.trim() == value && !value.chars().any(char::is_control)
}
fn locator_ok(value: &str) -> bool {
    key_ok(value)
        && !value.chars().any(char::is_whitespace)
        && value.split('.').all(|s| !s.is_empty())
}
fn docs_ok(value: &str) -> bool {
    value.strip_prefix("robot-docs#").is_some_and(|s| {
        !s.is_empty() && !s.contains('#') && !s.chars().any(|c| c.is_control() || c.is_whitespace())
    })
}
fn prefix_ok(value: &str) -> bool {
    matches!(
        value,
        "CAMP"
            | "CERT"
            | "C"
            | "COL"
            | "CTR"
            | "CARD"
            | "EFF"
            | "CUT"
            | "FC"
            | "JOB"
            | "LB"
            | "M"
            | "OBL"
            | "OCC"
            | "PLAN"
            | "POL"
            | "REC"
            | "REQ"
            | "RSV"
            | "TKT"
            | "TEN"
            | "W"
    )
}
fn arg_ok(value: &str) -> bool {
    !value.is_empty() && !value.chars().any(char::is_control)
}
pub(super) fn why_ok(value: &str) -> bool {
    let Some((path, anchor)) = value.split_once('#') else {
        return false;
    };
    let Some(file) = path
        .strip_prefix("registries/")
        .and_then(|s| s.strip_suffix(".toml"))
    else {
        return false;
    };
    !file.is_empty()
        && file
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-'))
        && key_ok(anchor)
        && !anchor.contains('#')
}

macro_rules! string_type {
    ($name:ident, $check:path, $description:literal) => {
        #[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
        pub struct $name(pub String);
        impl $name {
            pub fn new(value: impl Into<String>) -> Result<Self, RefusalError> {
                let value = value.into();
                if $check(&value) {
                    Ok(Self(value))
                } else {
                    Err(invalid(stringify!($name), $description))
                }
            }
            pub fn as_str(&self) -> &str {
                &self.0
            }
        }
    };
}
string_type!(
    Locator,
    locator_ok,
    "expected a nonempty dotted input locator"
);
string_type!(DocAnchor, docs_ok, "expected robot-docs#anchor");
string_type!(
    ArgName,
    commands::arg_name_ok,
    "expected a declared --flag or <positional> name"
);
string_type!(
    IdPrefix,
    prefix_ok,
    "expected a registered ID prefix without a hyphen"
);
string_type!(CeilingId, key_ok, "expected a nonempty ceiling ID");
string_type!(
    Arg,
    arg_ok,
    "expected one nonempty argv token without control characters"
);

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct ExitCode(pub u8);
impl ExitCode {
    pub fn new(value: u8) -> Result<Self, RefusalError> {
        if matches!(value, 0 | 2..=9) {
            Ok(Self(value))
        } else {
            Err(invalid("exit", "expected one of 0,2,3,4,5,6,7,8,9"))
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CommandRef {
    pub verb: VerbId,
    pub argv: Vec<Arg>,
}
impl CommandRef {
    pub fn validate_for(&self, verbs: &VerbTable) -> Result<(), RefusalError> {
        commands::validate_command(self, verbs)
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum InputNeed {
    Arg {
        name: ArgName,
        kind: Option<IdPrefix>,
    },
    Role {
        role: RoleId,
        verb: VerbId,
    },
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct StaleRef {
    pub id: TypedId,
    pub expected: Digest32,
    pub current: Digest32,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RefusalRow {
    pub code: RefusalCode,
    pub name: String,
    pub exit: ExitCode,
    pub retryable: bool,
    pub retry_after_s: Option<u32>,
    pub owner: String,
    pub fix_cmd: Option<String>,
    pub docs: DocAnchor,
    pub what: String,
    pub fix_hint: String,
    pub alternatives: Vec<String>,
    pub alt_exits: Vec<ExitCode>,
    pub retired_by: Vec<RefusalCode>,
}

static ROWS: LazyLock<Vec<RefusalRow>> = LazyLock::new(rows::generated_rows);
/// Completed catalogue rows, including the 227 tombstone.
pub fn catalogue() -> &'static [RefusalRow] {
    &ROWS
}
pub fn row(code: RefusalCode) -> Option<&'static RefusalRow> {
    ROWS.binary_search_by_key(&code, |row| row.code)
        .ok()
        .map(|i| &ROWS[i])
}
fn live_row(code: RefusalCode) -> Result<&'static RefusalRow, RefusalError> {
    if code.is_retired() {
        return Err(invalid("code", "retired refusal cannot be emitted"));
    }
    row(code).ok_or_else(|| invalid("code", "unknown or incomplete refusal catalogue row"))
}

/// An admitted refusal. Catalogue-derived fields are read-only, so callers
/// cannot accidentally change a code's exit, retry policy or teaching text.
///
/// The payload is boxed so `Result<T, Refusal>` stays compact on the stack.
#[derive(Clone, Eq, PartialEq)]
pub struct Refusal {
    inner: Box<RefusalInner>,
}

#[derive(Clone, Eq, PartialEq)]
struct RefusalInner {
    code: RefusalCode,
    retryable: bool,
    retry_after_s: Option<u32>,
    what: String,
    where_: Locator,
    why: RegistryRef,
    stale_refs: Vec<StaleRef>,
    fix_cmd: Option<CommandRef>,
    requires_input: Vec<InputNeed>,
    fix_hint: String,
    alternatives: Vec<CommandRef>,
    docs: DocAnchor,
}

impl fmt::Debug for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let inner = self.inner.as_ref();
        f.debug_struct("Refusal")
            .field("code", &inner.code)
            .field("retryable", &inner.retryable)
            .field("retry_after_s", &inner.retry_after_s)
            .field("what", &inner.what)
            .field("where_", &inner.where_)
            .field("why", &inner.why)
            .field("stale_refs", &inner.stale_refs)
            .field("fix_cmd", &inner.fix_cmd)
            .field("requires_input", &inner.requires_input)
            .field("fix_hint", &inner.fix_hint)
            .field("alternatives", &inner.alternatives)
            .field("docs", &inner.docs)
            .finish()
    }
}

impl Refusal {
    /// G-TIME-1 with exact calendar and aggregate context. Decoding reconstructs
    /// the nearest-boundary hint and rejects arbitrary edits to teaching text.
    pub fn calendar_boundary_mismatch(
        calendar: crate::time::CalendarRef<'_>,
        declared: &crate::time::AggregatePeriod,
    ) -> Result<Self, RefusalError> {
        Self::at(REF_118, calendar::locator(calendar, declared)?)
    }

    /// G-TIME-2 with validated numeric context. Teaching text is
    /// deterministically reconstructed on decode; commands and retry policy
    /// remain fixed by the catalogue.
    pub fn availability_lookahead(
        record: &crate::time::RecordRef,
        available: &crate::time::TimeBounds,
        decision: crate::time::ForestTime,
    ) -> Result<Self, RefusalError> {
        Self::at(REF_108, availability::locator(record, available, decision)?)
    }

    /// G-UU (BD-048, §7.5) with validated reason and measurand-family context.
    /// Decoding reconstructs teaching text and repair command/input needs deterministically.
    pub fn unbudgeted_unknowns(
        reason: &str,
        family: &str,
        verbs: &VerbTable,
    ) -> Result<Self, RefusalError> {
        let loc = Locator::new(uu::locator(reason, family)?)?;
        let why = RegistryRef(format!("registries/refusals.toml#{REF_490}"));
        Self::builder_with(REF_490, loc, why, verbs)?.build()
    }

    /// INV-CLAIM-5 (`FFOREST-REF-244`, exit 3; BD-050): ensemble inputs on
    /// different `RealizationSpaceId`s or misaligned realization index `r`.
    /// Decoding deterministically reconstructs `what` and `fix_hint` naming
    /// both space IDs and the first misaligned `r`.
    pub fn ensemble_space_mismatch(
        space_a: RealizationSpaceId,
        space_b: RealizationSpaceId,
        first_misaligned_r: u64,
    ) -> Result<Self, RefusalError> {
        Self::at(REF_244, ensemble::locator(space_a, space_b, first_misaligned_r))
    }

    /// `FFOREST-REF-210` (`NoClaimInDomain`, exit 3; BD-050) carrying an
    /// explicit admitted range edge (`domain.<field>/lo=<lo>/hi=<hi>`) so
    /// `fix_hint` deterministically names the range edge.
    pub fn domain_range_edge(field: &str, lo: &str, hi: &str) -> Result<Self, RefusalError> {
        Self::at(REF_210, domain::range_locator(field, lo, hi)?)
    }

    /// `FFOREST-REF-109` (`UnregisteredConversion`, exit 3; §8.7, OPEN-UNIT-1,
    /// BD-036) emitted when rendering an unpinned log-rule edition. Names the
    /// family and edition in `where_`, explains the `OPEN-UNIT-1` default in
    /// `fix_hint`, and binds row 109's `fforest units cards --from <from> --to <to>`
    /// repair command template.
    pub fn unpinned_log_rule(family: &str, edition: &str) -> Result<Self, RefusalError> {
        Self::builder_at(REF_109, logrule::locator(family, edition)?)?
            .held("from", TypedId(format!("logscale-{family}")))?
            .held("to", TypedId("solid-volume".into()))?
            .build()
    }

    /// `FFOREST-REF-104` (`NonIdentifiable`, exit 3; §7.5, BD-051) naming the
    /// separating measurement (such as a check cruise) in `fix_hint`.
    pub fn non_identifiable(measurement: &str) -> Result<Self, RefusalError> {
        Self::at(REF_104, read_moves::non_identifiable_locator(measurement)?)
    }

    /// `FFOREST-REF-211` (`NotObservable`, exit 3; §7.5, BD-051; only when a
    /// verb demands a number) naming the observing effort in `fix_hint`.
    pub fn not_observable(effort: &str) -> Result<Self, RefusalError> {
        Self::at(REF_211, read_moves::not_observable_locator(effort)?)
    }

    /// `FFOREST-REF-213` (`CalibrationRequired`, exit 3; §7.5, BD-051) naming
    /// the calibration lane and prospective resolutions still needed.
    pub fn calibration_required(
        lane: &str,
        resolutions_needed: u32,
    ) -> Result<Self, RefusalError> {
        Self::at(
            REF_213,
            read_moves::calibration_required_locator(lane, resolutions_needed)?,
        )
    }

    /// `FFOREST-REF-215` (`ConflictedSources`, exit 3; §7.5, ADR-CLAIM-09,
    /// BD-051) naming both conflicting claim digests and opening a §24
    /// reconciliation.
    pub fn conflicted_sources(
        claim_a: Digest32,
        claim_b: Digest32,
    ) -> Result<Self, RefusalError> {
        Self::at(
            REF_215,
            read_moves::conflicted_sources_locator(&claim_a.to_hex(), &claim_b.to_hex())?,
        )
    }

    /// `FFOREST-REF-216` (`RedactedInput`, exit 3; §7.5, BD-051) naming the
    /// coarser published aggregate that would satisfy the request.
    pub fn redacted_input(aggregate: &str) -> Result<Self, RefusalError> {
        Self::at(REF_216, read_moves::redacted_input_locator(aggregate)?)
    }

    pub fn at(code: RefusalCode, where_: impl Into<String>) -> Result<Self, RefusalError> {
        Self::builder_at(code, where_)?.build()
    }
    pub fn new(code: RefusalCode, where_: Locator, why: RegistryRef) -> Result<Self, RefusalError> {
        Self::builder(code, where_, why)?.build()
    }
    pub fn builder_at(
        code: RefusalCode,
        where_: impl Into<String>,
    ) -> Result<RefusalBuilder<'static>, RefusalError> {
        Self::builder(
            code,
            Locator::new(where_)?,
            RegistryRef(format!("registries/refusals.toml#{code}")),
        )
    }
    pub fn builder(
        code: RefusalCode,
        where_: Locator,
        why: RegistryRef,
    ) -> Result<RefusalBuilder<'static>, RefusalError> {
        Self::builder_with(code, where_, why, VerbTable::embedded())
    }
    pub fn builder_with<'a>(
        code: RefusalCode,
        where_: Locator,
        why: RegistryRef,
        verbs: &'a VerbTable,
    ) -> Result<RefusalBuilder<'a>, RefusalError> {
        let row = live_row(code)?;
        Locator::new(where_.0.clone())?;
        if !why_ok(why.as_str()) {
            return Err(invalid("why", "expected registries/file.toml#key"));
        }
        Ok(RefusalBuilder {
            row,
            where_,
            why,
            verbs,
            held: BTreeMap::new(),
            stale_refs: Vec::new(),
            role: None,
            typo: None,
        })
    }
    pub fn code(&self) -> RefusalCode {
        self.inner.code
    }
    pub fn exit(&self) -> ExitCode {
        row(self.inner.code).expect("admitted refusal row").exit
    }
    pub fn retryable(&self) -> bool {
        self.inner.retryable
    }
    pub fn retry_after_s(&self) -> Option<u32> {
        self.inner.retry_after_s
    }
    pub fn what(&self) -> &str {
        &self.inner.what
    }
    pub fn where_(&self) -> &Locator {
        &self.inner.where_
    }
    pub fn why(&self) -> &RegistryRef {
        &self.inner.why
    }
    pub fn stale_refs(&self) -> &[StaleRef] {
        &self.inner.stale_refs
    }
    pub fn fix_cmd(&self) -> Option<&CommandRef> {
        self.inner.fix_cmd.as_ref()
    }
    pub fn requires_input(&self) -> &[InputNeed] {
        &self.inner.requires_input
    }
    pub fn fix_hint(&self) -> &str {
        &self.inner.fix_hint
    }
    pub fn alternatives(&self) -> &[CommandRef] {
        &self.inner.alternatives
    }
    pub fn docs(&self) -> &DocAnchor {
        &self.inner.docs
    }

    /// Encode against an explicitly admitted verb registry/milestone.
    /// The Canonical implementation uses the embedded M0 registry instead.
    pub fn to_canonical_with(&self, verbs: &VerbTable) -> Result<Vec<u8>, crate::canonical::Error> {
        codec::encode_with(self, verbs)
    }
    pub fn from_canonical_with(
        bytes: &[u8],
        verbs: &VerbTable,
    ) -> Result<Self, crate::canonical::Error> {
        codec::decode_with(bytes, verbs)
    }
}
impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} at {}: {}. {}",
            self.inner.code, self.inner.where_.0, self.inner.what, self.inner.fix_hint
        )
    }
}
impl std::error::Error for Refusal {}

pub struct RefusalBuilder<'a> {
    row: &'static RefusalRow,
    where_: Locator,
    why: RegistryRef,
    verbs: &'a VerbTable,
    held: BTreeMap<String, TypedId>,
    stale_refs: Vec<StaleRef>,
    role: Option<(RoleId, VerbId)>,
    typo: Option<CommandRef>,
}
impl RefusalBuilder<'_> {
    /// Bind an ID already held by the caller. A token is never shell-split.
    pub fn held(mut self, name: impl Into<String>, id: TypedId) -> Result<Self, RefusalError> {
        let name = name.into();
        if !commands::placeholder_name_ok(&name) {
            return Err(invalid("held", "invalid placeholder name"));
        }
        commands::held_id_ok(&id)?;
        if self.held.insert(name, id).is_some() {
            return Err(invalid("held", "duplicate placeholder binding"));
        }
        Ok(self)
    }
    pub fn stale(mut self, reference: StaleRef) -> Result<Self, RefusalError> {
        commands::validate_stale(&reference)?;
        if self.stale_refs.iter().any(|s| s.id == reference.id) {
            return Err(invalid("stale_refs", "duplicate stale ID"));
        }
        self.stale_refs.push(reference);
        Ok(self)
    }
    pub fn role_required(mut self, role: RoleId, verb: VerbId) -> Result<Self, RefusalError> {
        if !matches!(self.row.code, REF_330 | REF_258 | REF_270) {
            return Err(invalid(
                "requires_input",
                "role needs belong to refusals 330, 258, or 270",
            ));
        }
        RoleId::new(role.0.clone()).map_err(|_| invalid("role", "invalid role ID"))?;
        commands::validate_verb_name(verb.as_str())?;
        if self.role.replace((role, verb)).is_some() {
            return Err(invalid("requires_input", "duplicate role requirement"));
        }
        Ok(self)
    }
    /// Suggest one unambiguous registered flag within Damerau-Levenshtein
    /// distance one. The original invalid token is never copied into prose.
    pub fn typo(mut self, verb: VerbId, token: &str) -> Result<Self, RefusalError> {
        if self.row.code != REF_110 {
            return Err(invalid("fix_cmd", "typo suggestions belong to refusal 110"));
        }
        self.typo = commands::suggest_flag(&verb, token, self.verbs)?;
        Ok(self)
    }
    pub fn build(self) -> Result<Refusal, RefusalError> {
        if self.row.code == REF_330 && self.role.is_none() {
            return Err(invalid(
                "requires_input",
                "RoleRequired needs the explicit role and verb",
            ));
        }
        let resolved = commands::resolve_row(self.row, &self.held, self.verbs)?;
        let (uu_fix_cmd, uu_needs) = match uu::repair(self.row.code, &self.where_, self.verbs)? {
            Some((cmd, needs)) => (Some(cmd), Some(needs)),
            None => (None, None),
        };
        let mut requires_input = uu_needs.unwrap_or(resolved.requires_input);
        if let Some((role, verb)) = self.role {
            requires_input.push(InputNeed::Role { role, verb });
        }
        let teaching = context_teaching(self.row.code, &self.where_)?;
        let (what, fix_hint) =
            teaching.unwrap_or_else(|| (self.row.what.clone(), resolved.fix_hint));
        let fix_cmd = if let Some(cmd) = uu_fix_cmd {
            cmd
        } else {
            self.typo.or(resolved.fix_cmd)
        };
        let retry_after_s =
            dynamic_retry_after_s(self.row.code, &self.where_)?.or(self.row.retry_after_s);
        let refusal = Refusal {
            inner: Box::new(RefusalInner {
                code: self.row.code,
                retryable: self.row.retryable,
                retry_after_s,
                what,
                where_: self.where_,
                why: self.why,
                stale_refs: self.stale_refs,
                fix_cmd,
                requires_input,
                fix_hint,
                alternatives: resolved.alternatives,
                docs: self.row.docs.clone(),
            }),
        };
        commands::validate_refusal(&refusal, self.verbs)?;
        Ok(refusal)
    }
}

pub(super) fn dynamic_retry_after_s(
    code: RefusalCode,
    where_: &Locator,
) -> Result<Option<u32>, RefusalError> {
    if code != RefusalCode(629) {
        return Ok(None);
    }
    let mut found: Option<u32> = None;
    for seg in where_.as_str().split('.') {
        if let Some(raw) = seg.strip_prefix("retry_after_s=") {
            if found.is_some() {
                return Err(invalid("retry_after_s", "duplicate retry_after_s segment"));
            }
            let secs: u32 = raw
                .parse()
                .map_err(|_| invalid("retry_after_s", "expected canonical u32 seconds"))?;
            if secs.to_string() != raw {
                return Err(invalid("retry_after_s", "expected canonical u32 seconds"));
            }
            found = Some(secs);
        }
    }
    Ok(found)
}

fn context_teaching(
    code: RefusalCode,
    where_: &Locator,
) -> Result<Option<(String, String)>, RefusalError> {
    if let Some(teaching) = availability::teaching(code, where_)? {
        return Ok(Some(teaching));
    }
    if let Some(teaching) = calendar::teaching(code, where_)? {
        return Ok(Some(teaching));
    }
    if let Some(teaching) = conservation::teaching(code, where_)? {
        return Ok(Some(teaching));
    }
    if let Some(teaching) = absence::teaching(code, where_)? {
        return Ok(Some(teaching));
    }
    if let Some(teaching) = ensemble::teaching(code, where_)? {
        return Ok(Some(teaching));
    }
    if let Some(teaching) = domain::teaching(code, where_)? {
        return Ok(Some(teaching));
    }
    if let Some(teaching) = logrule::teaching(code, where_)? {
        return Ok(Some(teaching));
    }
    if let Some(teaching) = read_moves::teaching(code, where_)? {
        return Ok(Some(teaching));
    }
    if let Some(teaching) = forecast::teaching(code, where_)? {
        return Ok(Some(teaching));
    }
    if let Some(teaching) = landbase::teaching(code, where_)? {
        return Ok(Some(teaching));
    }
    uu::teaching(code, where_)
}

// Existing ID errors carry no original input locator. Preserve a fixed,
// teachable catalogue message rather than inventing or echoing that input.
impl From<IdError> for Refusal {
    fn from(_: IdError) -> Self {
        Self::at(REF_110, "argument").expect("built-in refusal")
    }
}
impl From<IdRegistryError> for Refusal {
    fn from(_: IdRegistryError) -> Self {
        Self::at(REF_218, "registry.ids").expect("built-in refusal")
    }
}
impl From<AnchorError> for Refusal {
    fn from(_: AnchorError) -> Self {
        Self::at(REF_218, "ledger.anchor").expect("built-in refusal")
    }
}
impl From<crate::canonical::Error> for Refusal {
    fn from(_: crate::canonical::Error) -> Self {
        Self::at(REF_218, "canonical").expect("built-in refusal")
    }
}

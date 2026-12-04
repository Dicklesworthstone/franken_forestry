//! G-NOCLAIM-1 lexical no-claim wording lint over `registries/noclaim_allowlist.toml`
//! (§11.5, B3D-WP-01b-13; FFOREST-REF-491, exit 3).
//!
//! Pure std-only implementation (no external unicode crates):
//! - NFC normalization (canonical combining class ordering + Latin & Hangul
//!   canonical composition);
//! - Unicode default case folding;
//! - UAX #29 word boundaries (WB4/WB5/WB6/WB7/WB8/WB9/WB10/WB13a/WB13b);
//! - Inside an entry, `-` matches only U+002D, U+2010 or U+2011, and ` `
//!   matches any non-empty run of `White_Space`;
//! - Allowlisted `[[phrase]]` spans are masked longest-first before matching;
//! - Exemptions go strictly by [`TextSegment`] type; quotation marks inside
//!   [`TextSegment::SystemText`] exempt nothing.

use std::fmt;

use fforest_core::canonical::{self, Canonical, obj};
use fforest_core::ids::{Digest32, VerbId};
use fforest_core::refusal::{ExitCode, REF_218, REF_491, Refusal, RefusalCode};
use fforest_core::registry::{self, SubsetViolation, Table, Value as TomlValue};

/// The 11 banned §11.5 no-claim entries (already lowercase ASCII canonical form).
pub const BANNED_ENTRIES: [(&str, &str); 11] = [
    ("compliant", "compliant"),
    ("certified", "certified"),
    ("conformant", "conformant"),
    ("verified", "verified"),
    ("additional", "additional"),
    ("consulted", "consulted"),
    ("fire-safe", "fire_safe"),
    ("low risk", "low_risk"),
    ("resilient", "resilient"),
    ("appraised value", "appraised_value"),
    ("fair market value", "fair_market_value"),
];

/// Domain-separated BLAKE3 context for `NoClaimTemplate.digest` (B3D-WP-01b-13).
pub const NOCLAIM_TEMPLATE_DIGEST_DOMAIN: &str = "FMT-ENV-1/noclaim-template";

/// `[[template]]` row in `registries/noclaim_allowlist.toml` (§11.4, §11.5).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct NoClaimTemplate {
    pub verb: VerbId,
    pub template: String,
    pub digest: Digest32,
}

impl NoClaimTemplate {
    /// Compute `BLAKE3 derive_key("FMT-ENV-1/noclaim-template")` over P-8
    /// `{"template": template, "verb": verb}` (B3D-WP-01b-13).
    pub fn compute_digest(verb: &VerbId, template: &str) -> Digest32 {
        let preimage = canonical::encode(&obj([
            ("template", template.to_owned().to_value()),
            ("verb", verb.to_value()),
        ]))
        .expect("NoClaimTemplate P-8 preimage always encodes");
        Digest32::derive(NOCLAIM_TEMPLATE_DIGEST_DOMAIN, &preimage)
    }

    /// Construct a `NoClaimTemplate` with its derived canonical digest.
    pub fn new(verb: VerbId, template: impl Into<String>) -> Self {
        let template = template.into();
        let digest = Self::compute_digest(&verb, &template);
        Self {
            verb,
            template,
            digest,
        }
    }
}

/// `[[phrase]]` row in `registries/noclaim_allowlist.toml` (§11.4, §11.5).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct NoClaimPhrase {
    pub phrase: String,
    pub technical_object: String,
    pub rationale: String,
}

/// Loaded `registries/noclaim_allowlist.toml` containing `[[phrase]]` and
/// `[[template]]` rows.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct NoClaimAllowlist {
    pub phrases: Vec<NoClaimPhrase>,
    pub templates: Vec<NoClaimTemplate>,
}

/// Error returned by [`NoClaimAllowlist::load`].
///
/// Matches [`crate::uu::RefClassLoadError`]:
/// - TOML outside the §30.6 closed subset refuses `FFOREST-REF-527` (exit 8);
/// - malformed rows or template digest mismatches refuse `FFOREST-REF-218` (exit 8).
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum AllowlistLoadError {
    Subset(SubsetViolation),
    InvalidData(Refusal),
}

impl AllowlistLoadError {
    pub fn code(&self) -> RefusalCode {
        match self {
            Self::Subset(v) => RefusalCode(v.code),
            Self::InvalidData(r) => r.code(),
        }
    }

    pub fn exit(&self) -> ExitCode {
        match self {
            Self::Subset(_) => ExitCode(registry::EXIT_CODE as u8),
            Self::InvalidData(r) => r.exit(),
        }
    }
}

impl fmt::Display for AllowlistLoadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Subset(v) => write!(f, "{v}"),
            Self::InvalidData(r) => write!(f, "{r}"),
        }
    }
}

impl std::error::Error for AllowlistLoadError {}

fn invalid218(loc: &str) -> AllowlistLoadError {
    AllowlistLoadError::InvalidData(Refusal::at(REF_218, loc).expect("registered 218 refusal"))
}

fn require_nonempty_str<'a>(t: &'a Table, key: &str, loc: &str) -> Result<&'a str, AllowlistLoadError> {
    match t.get(key) {
        Some(TomlValue::Str(s)) if !s.trim().is_empty() => Ok(s.as_str()),
        _ => Err(invalid218(loc)),
    }
}

impl NoClaimAllowlist {
    /// Parse `registries/noclaim_allowlist.toml` through the §30.6 closed TOML
    /// subset (refusing `527` outside the subset, `218` on malformed rows or
    /// template digest mismatch).
    pub fn load(bytes: &[u8]) -> Result<Self, AllowlistLoadError> {
        let doc = registry::parse("registries/noclaim_allowlist.toml", bytes)
            .map_err(AllowlistLoadError::Subset)?;
        for (k, _) in &doc.root.entries {
            if k != "phrase" && k != "template" {
                return Err(invalid218("noclaim_allowlist.unknown_key"));
            }
        }

        let mut phrases = Vec::new();
        if let Some(raw_phrases) = doc.root.get("phrase") {
            let TomlValue::Array(items) = raw_phrases else {
                return Err(invalid218("noclaim_allowlist.phrase_array"));
            };
            for item in items {
                let TomlValue::Table(t) = item else {
                    return Err(invalid218("noclaim_allowlist.phrase_table"));
                };
                if t.entries
                    .iter()
                    .any(|(k, _)| !["phrase", "technical_object", "rationale"].contains(&k.as_str()))
                {
                    return Err(invalid218("noclaim_allowlist.phrase_field"));
                }
                let phrase =
                    require_nonempty_str(t, "phrase", "noclaim_allowlist.phrase")?.to_owned();
                let technical_object =
                    require_nonempty_str(t, "technical_object", "noclaim_allowlist.technical_object")?
                        .to_owned();
                let rationale =
                    require_nonempty_str(t, "rationale", "noclaim_allowlist.rationale")?.to_owned();
                phrases.push(NoClaimPhrase {
                    phrase,
                    technical_object,
                    rationale,
                });
            }
        }

        let mut templates = Vec::new();
        if let Some(raw_templates) = doc.root.get("template") {
            let TomlValue::Array(items) = raw_templates else {
                return Err(invalid218("noclaim_allowlist.template_array"));
            };
            for item in items {
                let TomlValue::Table(t) = item else {
                    return Err(invalid218("noclaim_allowlist.template_table"));
                };
                if t.entries
                    .iter()
                    .any(|(k, _)| !["verb", "template", "digest"].contains(&k.as_str()))
                {
                    return Err(invalid218("noclaim_allowlist.template_field"));
                }
                let verb = VerbId(
                    require_nonempty_str(t, "verb", "noclaim_allowlist.template_verb")?.to_owned(),
                );
                let template =
                    require_nonempty_str(t, "template", "noclaim_allowlist.template_body")?
                        .to_owned();
                let digest_hex =
                    require_nonempty_str(t, "digest", "noclaim_allowlist.template_digest")?;
                let digest = Digest32::from_hex_full(digest_hex)
                    .map_err(|_| invalid218("noclaim_allowlist.template_digest_hex"))?;
                let expected = NoClaimTemplate::compute_digest(&verb, &template);
                if digest != expected {
                    return Err(invalid218("noclaim_allowlist.template_digest_mismatch"));
                }
                templates.push(NoClaimTemplate {
                    verb,
                    template,
                    digest,
                });
            }
        }

        Ok(Self { phrases, templates })
    }
}

/// Segment classification for render-time G-NOCLAIM-1 linting (B3D-WP-01b-13).
///
/// Exemptions are strictly by segment type, never by spotting quotation marks.
/// Only [`TextSegment::SystemText`] is scanned.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum TextSegment<'a> {
    /// System-authored prose/narrative — scanned by G-NOCLAIM-1.
    SystemText(&'a str),
    /// Typed identifier (e.g. P4 `Compliant`) — exempt by segment type.
    Identifier(&'a str),
    /// Quoted `Untrusted<Text>` payload — exempt by segment type.
    UntrustedPayload(&'a str),
    /// Attributed `Assertion` source payload — exempt by segment type.
    AssertionPayload(&'a str),
    /// One of the six frozen §11.4 flag keys — exempt by segment type.
    FlagKey(&'a str),
    /// The frozen §11.4 disclaimer text — exempt by segment type.
    Disclaimer(&'a str),
}

/// Segmented rendered copy passed to [`lint_text`].
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct SystemText<'a> {
    pub segments: Vec<TextSegment<'a>>,
}

impl<'a> SystemText<'a> {
    pub fn plain(text: &'a str) -> Self {
        Self {
            segments: vec![TextSegment::SystemText(text)],
        }
    }

    pub fn from_segments(segments: Vec<TextSegment<'a>>) -> Self {
        Self { segments }
    }
}

// ---------------------------------------------------------------------------
// Std-only NFC normalization + Unicode default case folding + UAX #29 boundaries
// ---------------------------------------------------------------------------

/// Canonical Combining Class (CCC) for common combining marks (0 = starter).
fn combining_class(c: char) -> u8 {
    match c as u32 {
        0x0300..=0x0314 | 0x033D..=0x0344 | 0x0346 | 0x034A..=0x034C | 0x0350..=0x0352
        | 0x0357 | 0x035B | 0x0363..=0x036F => 230, // Above
        0x0316..=0x0319 | 0x031C..=0x0320 | 0x0323..=0x0326 | 0x0329..=0x0333
        | 0x0339..=0x033C | 0x0347..=0x0349 | 0x034D..=0x034E | 0x0353..=0x0356
        | 0x0359..=0x035A => 220, // Below
        0x031B | 0x0321..=0x0322 | 0x0327..=0x0328 => 202, // Attached below
        0x0334..=0x0338 => 1, // Overlay
        0x0345 => 240, // Iota subscript
        _ => 0,
    }
}

/// Canonical composition table for common Latin base + combining diacritics
/// plus Hangul LV/LVT algorithmic composition.
fn canonical_compose(base: char, comb: char) -> Option<char> {
    // Hangul Jamo composition (Unicode §3.12).
    let b = base as u32;
    let c = comb as u32;
    if (0x1100..=0x1112).contains(&b) && (0x1161..=0x1175).contains(&c) {
        let s = 0xAC00 + ((b - 0x1100) * 21 + (c - 0x1161)) * 28;
        return char::from_u32(s);
    }
    if (0xAC00..=0xD7A3).contains(&b) && (b - 0xAC00) % 28 == 0 && (0x11A8..=0x11C2).contains(&c) {
        return char::from_u32(b + (c - 0x11A7));
    }

    match (base, comb) {
        // Grave U+0300
        ('A', '\u{0300}') => Some('\u{00C0}'),
        ('E', '\u{0300}') => Some('\u{00C8}'),
        ('I', '\u{0300}') => Some('\u{00CC}'),
        ('O', '\u{0300}') => Some('\u{00D2}'),
        ('U', '\u{0300}') => Some('\u{00D9}'),
        ('a', '\u{0300}') => Some('\u{00E0}'),
        ('e', '\u{0300}') => Some('\u{00E8}'),
        ('i', '\u{0300}') => Some('\u{00EC}'),
        ('o', '\u{0300}') => Some('\u{00F2}'),
        ('u', '\u{0300}') => Some('\u{00F9}'),
        // Acute U+0301
        ('A', '\u{0301}') => Some('\u{00C1}'),
        ('C', '\u{0301}') => Some('\u{0106}'),
        ('E', '\u{0301}') => Some('\u{00C9}'),
        ('I', '\u{0301}') => Some('\u{00CD}'),
        ('N', '\u{0301}') => Some('\u{0143}'),
        ('O', '\u{0301}') => Some('\u{00D3}'),
        ('S', '\u{0301}') => Some('\u{015A}'),
        ('U', '\u{0301}') => Some('\u{00DA}'),
        ('Y', '\u{0301}') => Some('\u{00DD}'),
        ('Z', '\u{0301}') => Some('\u{0179}'),
        ('a', '\u{0301}') => Some('\u{00E1}'),
        ('c', '\u{0301}') => Some('\u{0107}'),
        ('e', '\u{0301}') => Some('\u{00E9}'),
        ('i', '\u{0301}') => Some('\u{00ED}'),
        ('n', '\u{0301}') => Some('\u{0144}'),
        ('o', '\u{0301}') => Some('\u{00F3}'),
        ('s', '\u{0301}') => Some('\u{015B}'),
        ('u', '\u{0301}') => Some('\u{00FA}'),
        ('y', '\u{0301}') => Some('\u{00FD}'),
        ('z', '\u{0301}') => Some('\u{017A}'),
        // Circumflex U+0302
        ('A', '\u{0302}') => Some('\u{00C2}'),
        ('E', '\u{0302}') => Some('\u{00CA}'),
        ('I', '\u{0302}') => Some('\u{00CE}'),
        ('O', '\u{0302}') => Some('\u{00D4}'),
        ('U', '\u{0302}') => Some('\u{00DB}'),
        ('a', '\u{0302}') => Some('\u{00E2}'),
        ('e', '\u{0302}') => Some('\u{00EA}'),
        ('i', '\u{0302}') => Some('\u{00EE}'),
        ('o', '\u{0302}') => Some('\u{00F4}'),
        ('u', '\u{0302}') => Some('\u{00FB}'),
        // Tilde U+0303
        ('A', '\u{0303}') => Some('\u{00C3}'),
        ('N', '\u{0303}') => Some('\u{00D1}'),
        ('O', '\u{0303}') => Some('\u{00D5}'),
        ('a', '\u{0303}') => Some('\u{00E3}'),
        ('n', '\u{0303}') => Some('\u{00F1}'),
        ('o', '\u{0303}') => Some('\u{00F5}'),
        // Dot above U+0307
        ('I', '\u{0307}') => Some('\u{0130}'),
        // Diaeresis U+0308
        ('A', '\u{0308}') => Some('\u{00C4}'),
        ('E', '\u{0308}') => Some('\u{00CB}'),
        ('I', '\u{0308}') => Some('\u{00CF}'),
        ('O', '\u{0308}') => Some('\u{00D6}'),
        ('U', '\u{0308}') => Some('\u{00DC}'),
        ('Y', '\u{0308}') => Some('\u{0178}'),
        ('a', '\u{0308}') => Some('\u{00E4}'),
        ('e', '\u{0308}') => Some('\u{00EB}'),
        ('i', '\u{0308}') => Some('\u{00EF}'),
        ('o', '\u{0308}') => Some('\u{00F6}'),
        ('u', '\u{0308}') => Some('\u{00FC}'),
        ('y', '\u{0308}') => Some('\u{00FF}'),
        // Ring above U+030A
        ('A', '\u{030A}') => Some('\u{00C5}'),
        ('a', '\u{030A}') => Some('\u{00E5}'),
        // Cedilla U+0327
        ('C', '\u{0327}') => Some('\u{00C7}'),
        ('c', '\u{0327}') => Some('\u{00E7}'),
        _ => None,
    }
}

/// Normalize `s` to NFC (canonical combining order + canonical composition).
pub fn normalize_nfc(s: &str) -> String {
    let mut chars: Vec<char> = s.chars().collect();
    // Canonical ordering of combining sequences.
    let mut i = 1;
    while i < chars.len() {
        let ccc = combining_class(chars[i]);
        if ccc != 0 {
            let mut j = i;
            while j > 0 {
                let prev_ccc = combining_class(chars[j - 1]);
                if prev_ccc > ccc {
                    chars.swap(j - 1, j);
                    j -= 1;
                } else {
                    break;
                }
            }
        }
        i += 1;
    }

    // Canonical composition.
    let mut out: Vec<char> = Vec::with_capacity(chars.len());
    let mut starter_idx: Option<usize> = None;
    let mut last_ccc: u8 = 0;
    for ch in chars {
        let ccc = combining_class(ch);
        if let Some(si) = starter_idx {
            let blocked = last_ccc != 0 && last_ccc >= ccc;
            if !blocked {
                if let Some(composed) = canonical_compose(out[si], ch) {
                    out[si] = composed;
                    continue;
                }
            }
        }
        if ccc == 0 {
            starter_idx = Some(out.len());
            last_ccc = 0;
        } else {
            last_ccc = ccc;
        }
        out.push(ch);
    }
    out.into_iter().collect()
}

/// Unicode default case folding (after NFC normalization; B3D-WP-01b-13).
pub fn nfc_case_fold(s: &str) -> Vec<char> {
    let nfc = normalize_nfc(s);
    let mut folded = String::with_capacity(nfc.len());
    for ch in nfc.chars() {
        match ch {
            'ß' | 'ẞ' => folded.push_str("ss"),
            '\u{0130}' => folded.push_str("i\u{0307}"),
            '\u{017F}' => folded.push('s'),
            '\u{03C2}' => folded.push('\u{03C3}'),
            '\u{00B5}' => folded.push('\u{03BC}'),
            '\u{FB00}' => folded.push_str("ff"),
            '\u{FB01}' => folded.push_str("fi"),
            '\u{FB02}' => folded.push_str("fl"),
            '\u{FB03}' => folded.push_str("ffi"),
            '\u{FB04}' => folded.push_str("ffl"),
            '\u{FB05}' | '\u{FB06}' => folded.push_str("st"),
            _ => {
                for lc in ch.to_lowercase() {
                    folded.push(lc);
                }
            }
        }
    }
    normalize_nfc(&folded).chars().collect()
}

#[derive(Clone, Copy, Eq, PartialEq)]
enum WbClass {
    ALetter,
    Numeric,
    ExtendNumLet,
    MidLetter,
    MidNum,
    MidNumLetQ,
    Extend,
    Other,
}

fn wb_class(c: char) -> WbClass {
    if c == '\u{001F}' {
        return WbClass::Other;
    }
    if c == '_' {
        return WbClass::ExtendNumLet;
    }
    if combining_class(c) != 0 || matches!(c as u32, 0x200C | 0x200D | 0x00AD) {
        return WbClass::Extend;
    }
    if c == '\'' || c == '\u{2019}' || c == '.' {
        return WbClass::MidNumLetQ;
    }
    if c == ':' || c == '\u{00B7}' {
        return WbClass::MidLetter;
    }
    if c == ',' || c == ';' {
        return WbClass::MidNum;
    }
    if c.is_numeric() {
        return WbClass::Numeric;
    }
    if c.is_alphabetic() {
        return WbClass::ALetter;
    }
    WbClass::Other
}

/// Compute UAX #29 word-boundary positions (`wb.len() == chars.len() + 1`).
/// `wb[i] == true` iff there is a word boundary immediately before `chars[i]`.
fn word_boundaries(chars: &[char]) -> Vec<bool> {
    let n = chars.len();
    let mut wb = vec![true; n + 1];
    if n <= 1 {
        return wb;
    }
    let classes: Vec<WbClass> = chars.iter().copied().map(wb_class).collect();

    // Effective class looking backward skipping WB4 Extend/Format.
    let prev_eff = |mut i: usize| -> WbClass {
        while i > 0 && classes[i] == WbClass::Extend {
            i -= 1;
        }
        classes[i]
    };
    let next_eff = |mut i: usize| -> Option<WbClass> {
        while i < n && classes[i] == WbClass::Extend {
            i += 1;
        }
        (i < n).then(|| classes[i])
    };

    for i in 1..n {
        let cur = classes[i];
        // WB4: never break before Extend/Format.
        if cur == WbClass::Extend {
            wb[i] = false;
            continue;
        }
        let prev = prev_eff(i - 1);
        // WB5/WB8/WB9/WB10: keep ALetter and Numeric runs together.
        if matches!(prev, WbClass::ALetter | WbClass::Numeric)
            && matches!(cur, WbClass::ALetter | WbClass::Numeric)
        {
            wb[i] = false;
            continue;
        }
        // WB13a / WB13b: ExtendNumLet (`_`) joins with ALetter/Numeric/ExtendNumLet.
        if matches!(
            prev,
            WbClass::ALetter | WbClass::Numeric | WbClass::ExtendNumLet
        ) && cur == WbClass::ExtendNumLet
        {
            wb[i] = false;
            continue;
        }
        if prev == WbClass::ExtendNumLet
            && matches!(
                cur,
                WbClass::ALetter | WbClass::Numeric | WbClass::ExtendNumLet
            )
        {
            wb[i] = false;
            continue;
        }
        // WB6: ALetter × (MidLetter | MidNumLetQ) ALetter
        if prev == WbClass::ALetter
            && matches!(cur, WbClass::MidLetter | WbClass::MidNumLetQ)
            && next_eff(i + 1) == Some(WbClass::ALetter)
        {
            wb[i] = false;
            continue;
        }
        // WB7: ALetter (MidLetter | MidNumLetQ) × ALetter
        if matches!(prev, WbClass::MidLetter | WbClass::MidNumLetQ)
            && cur == WbClass::ALetter
            && i >= 2
            && prev_eff(i - 2) == WbClass::ALetter
        {
            wb[i] = false;
            continue;
        }
        // WB11 / WB12: Numeric × (MidNum | MidNumLetQ) Numeric
        if prev == WbClass::Numeric
            && matches!(cur, WbClass::MidNum | WbClass::MidNumLetQ)
            && next_eff(i + 1) == Some(WbClass::Numeric)
        {
            wb[i] = false;
            continue;
        }
        if matches!(prev, WbClass::MidNum | WbClass::MidNumLetQ)
            && cur == WbClass::Numeric
            && i >= 2
            && prev_eff(i - 2) == WbClass::Numeric
        {
            wb[i] = false;
            continue;
        }
    }
    wb
}

fn is_entry_hyphen(c: char) -> bool {
    matches!(c, '\u{002D}' | '\u{2010}' | '\u{2011}')
}

/// Try to match a folded `pattern` against `haystack` starting at `start`,
/// requiring UAX #29 word boundaries at both `start` and `end`.
///
/// Inside `pattern`:
/// - `'-'` matches `U+002D`, `U+2010`, or `U+2011`;
/// - `' '` matches any run of 1+ `White_Space` characters;
/// - masked sentinel `\u{001F}` never matches.
fn match_at(haystack: &[char], wb: &[bool], start: usize, pattern: &[char]) -> Option<usize> {
    if !wb[start] || pattern.is_empty() {
        return None;
    }
    let mut hi = start;
    let mut pi = 0;
    while pi < pattern.len() {
        if hi >= haystack.len() || haystack[hi] == '\u{001F}' {
            return None;
        }
        let pc = pattern[pi];
        if pc == ' ' {
            if !haystack[hi].is_whitespace() {
                return None;
            }
            while hi < haystack.len() && haystack[hi].is_whitespace() {
                hi += 1;
            }
            // Collapse any consecutive spaces in the pattern itself.
            while pi < pattern.len() && pattern[pi] == ' ' {
                pi += 1;
            }
            continue;
        }
        if is_entry_hyphen(pc) {
            if !is_entry_hyphen(haystack[hi]) {
                return None;
            }
            hi += 1;
            pi += 1;
            continue;
        }
        if haystack[hi] != pc {
            return None;
        }
        hi += 1;
        pi += 1;
    }
    if wb[hi] { Some(hi) } else { None }
}

/// Scan one system-authored string under G-NOCLAIM-1 (B3D-WP-01b-13).
pub(crate) fn lint_system_str(text: &str, allowlist: &NoClaimAllowlist) -> Result<(), Refusal> {
    let mut chars = nfc_case_fold(text);
    if chars.is_empty() {
        return Ok(());
    }
    let wb = word_boundaries(&chars);

    // 1. Mask allowlisted [[phrase]] spans longest-first (B3D-WP-01b-13).
    let mut folded_phrases: Vec<Vec<char>> = allowlist
        .phrases
        .iter()
        .map(|p| nfc_case_fold(&p.phrase))
        .filter(|p| !p.is_empty())
        .collect();
    folded_phrases.sort_by(|a, b| b.len().cmp(&a.len()).then_with(|| a.cmp(b)));

    for phrase in &folded_phrases {
        let mut i = 0;
        while i < chars.len() {
            if let Some(end) = match_at(&chars, &wb, i, phrase) {
                for ch in &mut chars[i..end] {
                    *ch = '\u{001F}';
                }
                i = end;
            } else {
                i += 1;
            }
        }
    }

    // Recompute boundaries after masking so partial remainders cannot bridge across masked spans.
    let wb_masked = word_boundaries(&chars);

    // 2. Scan for the 11 banned entries on UAX #29 word boundaries.
    for (entry, slug) in BANNED_ENTRIES {
        let pat = nfc_case_fold(entry);
        for i in 0..chars.len() {
            if match_at(&chars, &wb_masked, i, &pat).is_some() {
                return Err(
                    Refusal::at(REF_491, format!("noclaim.banned.{slug}"))
                        .expect("registered 491 refusal"),
                );
            }
        }
    }

    Ok(())
}

/// Build-time G-NOCLAIM-1 lint of a [`NoClaimTemplate`] (§11.5).
///
/// Verifies the template's canonical digest (`218` on mismatch) and checks its
/// text against the 11 banned entries after longest-first `[[phrase]]` masking
/// (`491`, exit 3 on violation).
pub fn lint_template(
    template: &NoClaimTemplate,
    allowlist: &NoClaimAllowlist,
) -> Result<(), Refusal> {
    let expected = NoClaimTemplate::compute_digest(&template.verb, &template.template);
    if template.digest != expected {
        return Err(
            Refusal::at(REF_218, "noclaim.template.digest_mismatch")
                .expect("registered 218 refusal"),
        );
    }
    lint_system_str(&template.template, allowlist)
}

/// Render-time G-NOCLAIM-1 lint over typed [`SystemText`] segments (§11.5,
/// B3D-WP-01b-13).
///
/// Only [`TextSegment::SystemText`] segments are scanned. `Identifier`,
/// `UntrustedPayload`, `AssertionPayload`, `FlagKey`, and `Disclaimer` segments
/// are exempt strictly by segment type; quotation marks typed inside
/// `SystemText` exempt nothing.
pub fn lint_text(text: &SystemText<'_>, allowlist: &NoClaimAllowlist) -> Result<(), Refusal> {
    for seg in &text.segments {
        if let TextSegment::SystemText(s) = seg {
            lint_system_str(s, allowlist)?;
        }
    }
    Ok(())
}

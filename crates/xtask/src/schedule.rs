//! `xtask schedule [--root DIR] [--json]`: the §41.2 schedule model (review A09, BD-627; B3D-WP-00-23, -26, -27, -39,
//! -45). A forecast report, not an `xtask ci` step.
//!
//! Inputs: the owner-set constants in `registries/schedule.toml` (`seed`, `runs`, `rework_q`, `default_p50`,
//! `default_p90`, `[caps]` `agent`, `owner`, `specialist`; a missing key exits 8 naming it, a malformed value or a
//! non-reduced or out-of-[0, 1] `rework_q` refuses FFOREST-REF-218); the br export (labels `p50:<n>`, `p90:<n>` in
//! whole agent-days and `res:<class>`; `blocks` edges with dependency metadata `{"kind": …}`); the §40.8
//! `registries/partners.toml` rows and the `registries/capabilities.toml` `beads` (both absent at M0: zero rows).
//!
//! Model: day 0 is the UTC date of the default branch's root commit, and "now" is the export's latest timestamp, so a
//! report depends only on its inputs. One calendar day per agent-day. Each open bead's duration is lognormal with its
//! p50 as median and p90 as 90th percentile (σ = (ln p90 − ln p50) / z₀.₉₀); for each technical edge into it, with
//! probability `rework_q`, it takes one more independent draw. A bead starts at now or later, once its blockers have
//! finished and a slot of its class is free (caps from `[caps]`; partner and calendar uncapped); waiting beads take
//! freed slots in plan-id order. Closed beads finish at their close. Epics with no `blocks` edge are containers and
//! are not scheduled. A partner row is an uncapped `partner` node from `requested` with a `legal` edge to each
//! dependent; a ratified row adds no delay; an unratified row `lead_time_days[1]` days past `requested` is late, and
//! its duration is drawn conditional on exceeding the elapsed days. A run's bottleneck is the class with the largest
//! queue wait on the realised critical path into the last milestone closer present. Refit: per class with at least 10
//! closed beads whose observed duration is usable, the lognormal MLE of observed/p50 rescales that class's open beads.
//! The RNG is SplitMix64 seeded by `seed`. Every report line says the dates are forecasts.

use std::cmp::{Ordering, Reverse};
use std::collections::{BTreeMap, BTreeSet, BinaryHeap};
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use crate::artifacts;
use crate::capabilities::{self, CapabilityRow};
use crate::gates::Ratio;
use crate::p8;
use crate::pins;
use crate::sha256;
use crate::toml::{self, Value};

pub mod agreements;

use agreements::{AgreementLine, CivilDate, ZERO_AGREEMENTS_LINE};

/// The owner-set constants, relative to the repository root.
pub const FILE: &str = "registries/schedule.toml";
/// The §40.8 agreement register.
pub const PARTNERS: &str = "registries/partners.toml";
/// z₀.₉₀, the standard normal 90th percentile.
pub const Z90: f64 = 1.281_551_565_544_600_4;
/// Each milestone and its closer (B3D-WP-00-27).
pub const MILESTONES: [(&str, &str); 5] = [
    ("M0", "BD-330"),
    ("M1", "BD-349"),
    ("M2", "BD-348"),
    ("M3", "BD-499"),
    ("M4", "BD-529"),
];
/// The fewest usable closed beads for which a class is refitted.
pub const REFIT_MIN: usize = 10;
/// FFOREST-REF-218 DigestMismatch: a malformed constant, label, edge kind or partner row.
pub const MALFORMED: u16 = 218;
/// Exit code for a refusal.
pub const EXIT: u8 = 8;
/// The statement every report carries.
pub const FORECAST: &str =
    "dates are forecasts and decision review points, not commitments (§40.1)";

// ------------------------------------------------------------------------------------------------ errors

/// Why no report: exit 5 when an input cannot be read, else exit 8 with one FFOREST-REF line per defect.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Refusal {
    pub exit: u8,
    pub lines: Vec<String>,
}

fn malformed(lines: Vec<String>) -> Refusal {
    Refusal {
        exit: EXIT,
        lines: lines
            .into_iter()
            .map(|l| format!("FFOREST-REF-{MALFORMED} DigestMismatch: {l}"))
            .collect(),
    }
}

fn unreadable(line: String) -> Refusal {
    Refusal {
        exit: 5,
        lines: vec![format!("schedule: {line}")],
    }
}

// ------------------------------------------------------------------------------------------------ classes and kinds

/// A resource class (`res:<class>`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Class {
    Agent,
    Owner,
    Specialist,
    Partner,
    Calendar,
}

impl Class {
    pub const ALL: [Class; 5] = [
        Class::Agent,
        Class::Owner,
        Class::Specialist,
        Class::Partner,
        Class::Calendar,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Class::Agent => "agent",
            Class::Owner => "owner",
            Class::Specialist => "specialist",
            Class::Partner => "partner",
            Class::Calendar => "calendar",
        }
    }

    pub fn parse(s: &str) -> Option<Class> {
        Class::ALL.into_iter().find(|c| c.name() == s)
    }

    fn index(self) -> usize {
        self as usize
    }
}

/// A prerequisite kind (br dependency metadata `kind`, B3D-WP-00-26).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Kind {
    Epistemic,
    Legal,
    Technical,
    Sequencing,
}

impl Kind {
    pub fn parse(s: &str) -> Option<Kind> {
        match s {
            "epistemic" => Some(Kind::Epistemic),
            "legal" => Some(Kind::Legal),
            "technical" => Some(Kind::Technical),
            "sequencing" => Some(Kind::Sequencing),
            _ => None,
        }
    }
}

// ------------------------------------------------------------------------------------------------ constants

/// The decoded `registries/schedule.toml`.
#[derive(Debug, Clone, PartialEq)]
pub struct Config {
    pub seed: u64,
    pub runs: u32,
    pub rework_q: Ratio,
    pub default_p50: u32,
    pub default_p90: u32,
    /// Concurrent beads per class; `None` is uncapped (partner, calendar).
    pub caps: [Option<u32>; 5],
    /// SHA-256 of the file's bytes, recorded in every report.
    pub sha256: String,
}

/// The fence's keys in order, with the type a missing one is named with.
const KEYS: [(&str, &str); 8] = [
    ("seed", "u64, owner-set"),
    ("runs", "integer"),
    ("rework_q", "reduced ratio \"<n>/<d>\" in [0, 1], owner-set"),
    ("default_p50", "whole agent-days"),
    ("default_p90", "whole agent-days, owner-set"),
    ("caps.agent", "concurrent beads, owner-set"),
    ("caps.owner", "concurrent beads"),
    ("caps.specialist", "concurrent beads, owner-set"),
];

/// Decode `registries/schedule.toml`; `file` names it in refusals.
pub fn parse_config(file: &str, bytes: &[u8]) -> Result<Config, Refusal> {
    let doc = toml::parse(file, bytes).map_err(|e| Refusal {
        exit: EXIT,
        lines: vec![e.to_string()],
    })?;
    let mut errs = Vec::new();
    let root_keys = [
        "seed",
        "runs",
        "rework_q",
        "default_p50",
        "default_p90",
        "caps",
    ];
    for (k, _) in &doc.root.entries {
        if !root_keys.contains(&k.as_str()) {
            errs.push(format!(
                "{file}: unknown key `{k}` (the §41.2 fence holds only {})",
                fence_keys()
            ));
        }
    }
    let caps = match doc.root.get("caps") {
        None => None,
        Some(Value::Table(t)) => {
            for (k, _) in &t.entries {
                if !["agent", "owner", "specialist"].contains(&k.as_str()) {
                    errs.push(format!(
                        "{file}: unknown key `caps.{k}` (partner and calendar are uncapped)"
                    ));
                }
            }
            Some(t)
        }
        Some(_) => {
            errs.push(format!("{file}: `caps` is not a table"));
            None
        }
    };
    let get = |key: &str| match key.strip_prefix("caps.") {
        Some(k) => caps.and_then(|t| t.get(k)),
        None => doc.root.get(key),
    };
    let mut missing = false;
    for (key, ty) in KEYS {
        if get(key).is_none() {
            errs.push(format!("{file}: missing key `{key}` ({ty})"));
            missing = true;
        }
    }
    let int = |key: &str, min: i64, errs: &mut Vec<String>| -> Option<i64> {
        match get(key) {
            None => None,
            Some(Value::Int(i)) if *i >= min => Some(*i),
            Some(v) => {
                errs.push(format!(
                    "{file}: `{key}` = {v:?} is not an integer >= {min}"
                ));
                None
            }
        }
    };
    let seed = int("seed", 0, &mut errs);
    let runs = int("runs", 1, &mut errs).and_then(|r| {
        u32::try_from(r)
            .map_err(|_| errs.push(format!("{file}: `runs` = {r} exceeds {}", u32::MAX)))
            .ok()
    });
    let p50 = int("default_p50", 1, &mut errs);
    let p90 = int("default_p90", 1, &mut errs);
    if let (Some(a), Some(b)) = (p50, p90)
        && a > b
    {
        errs.push(format!(
            "{file}: `default_p50` = {a} exceeds `default_p90` = {b}"
        ));
    }
    let cap =
        |key: &str, errs: &mut Vec<String>| int(key, 1, errs).and_then(|c| u32::try_from(c).ok());
    let agent = cap("caps.agent", &mut errs);
    let owner = cap("caps.owner", &mut errs);
    let specialist = cap("caps.specialist", &mut errs);
    let rework_q = match get("rework_q") {
        None => None,
        Some(Value::Str(s)) => match Ratio::parse(s) {
            Ok(r) if r.num <= r.den => Some(r),
            Ok(_) => {
                errs.push(format!("{file}: `rework_q` = \"{s}\" is outside [0, 1]"));
                None
            }
            Err(e) => {
                errs.push(format!("{file}: `rework_q`: {e}"));
                None
            }
        },
        Some(v) => {
            errs.push(format!(
                "{file}: `rework_q` = {v:?} is not a \"<n>/<d>\" string"
            ));
            None
        }
    };
    if !errs.is_empty() {
        let mut r = malformed(errs);
        if missing {
            r.lines.push(format!(
                "schedule: {file} is owner-set and frozen before the first report; agents never fill it (B3D-WP-00-27)"
            ));
        }
        return Err(r);
    }
    match (seed, runs, rework_q, p50, p90, agent, owner, specialist) {
        (
            Some(seed),
            Some(runs),
            Some(rework_q),
            Some(p50),
            Some(p90),
            Some(a),
            Some(o),
            Some(s),
        ) => Ok(Config {
            seed: seed as u64,
            runs,
            rework_q,
            default_p50: p50 as u32,
            default_p90: p90 as u32,
            caps: [Some(a), Some(o), Some(s), None, None],
            sha256: sha256::hex(bytes),
        }),
        _ => Err(malformed(vec![format!("{file}: unreadable constants")])),
    }
}

fn fence_keys() -> String {
    KEYS.iter().map(|(k, _)| *k).collect::<Vec<_>>().join(", ")
}

// ------------------------------------------------------------------------------------------------ time

/// Days since 1970-01-01 of a proleptic Gregorian date.
pub fn days_from_civil(y: i64, m: u32, d: u32) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let m = i64::from(m);
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + i64::from(d) - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// `YYYY-MM-DD` of days since 1970-01-01.
pub fn civil(days: i64) -> String {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!("{y:04}-{m:02}-{d:02}")
}

fn date_parts(s: &str) -> Option<(i64, u32, u32)> {
    let b = s.as_bytes();
    if b.len() < 10 || b[4] != b'-' || b[7] != b'-' {
        return None;
    }
    let y = s.get(0..4)?.parse::<i64>().ok()?;
    let m = s.get(5..7)?.parse::<u32>().ok()?;
    let d = s.get(8..10)?.parse::<u32>().ok()?;
    ((1..=12).contains(&m) && (1..=31).contains(&d)).then_some((y, m, d))
}

/// Days since 1970-01-01 of a `YYYY-MM-DD` date.
pub fn date_days(s: &str) -> Option<i64> {
    if s.len() != 10 {
        return None;
    }
    let (y, m, d) = date_parts(s)?;
    Some(days_from_civil(y, m, d))
}

/// Seconds since the epoch of an RFC 3339 timestamp (`YYYY-MM-DDTHH:MM:SS[.frac](Z|±HH:MM)`).
pub fn unix_seconds(s: &str) -> Option<f64> {
    let (y, m, d) = date_parts(s)?;
    let b = s.as_bytes();
    if b.len() < 20 || !matches!(b[10], b'T' | b't' | b' ') || b[13] != b':' || b[16] != b':' {
        return None;
    }
    let hh = s.get(11..13)?.parse::<i64>().ok()?;
    let mm = s.get(14..16)?.parse::<i64>().ok()?;
    let ss = s.get(17..19)?.parse::<i64>().ok()?;
    let mut rest = s.get(19..)?;
    let mut frac = 0.0;
    if let Some(r) = rest.strip_prefix('.') {
        let n = r.bytes().take_while(u8::is_ascii_digit).count();
        if n == 0 {
            return None;
        }
        frac = format!("0.{}", &r[..n]).parse::<f64>().ok()?;
        rest = &r[n..];
    }
    let offset = match rest {
        "Z" | "z" => 0,
        _ => {
            let sign = match rest.as_bytes().first()? {
                b'+' => 1,
                b'-' => -1,
                _ => return None,
            };
            if rest.len() != 6 || rest.as_bytes()[3] != b':' {
                return None;
            }
            let oh = rest.get(1..3)?.parse::<i64>().ok()?;
            let om = rest.get(4..6)?.parse::<i64>().ok()?;
            sign * (oh * 3600 + om * 60)
        }
    };
    let secs = days_from_civil(y, m, d) * 86_400 + hh * 3600 + mm * 60 + ss - offset;
    Some(secs as f64 + frac)
}

/// Day 0: the UTC date (days since the epoch) of the default branch's root commit (`main`, else `HEAD`); the
/// earliest when there are several roots.
pub fn day0(root: &Path) -> Result<i64, Refusal> {
    let root_canon = root.canonicalize().unwrap_or_else(|_| root.to_path_buf());
    let ceiling = root_canon.parent().map(Path::to_path_buf);
    let git = |args: &[&str]| {
        let mut cmd = pins::Git::default().cmd();
        if let Some(ref c) = ceiling {
            cmd.env("GIT_CEILING_DIRECTORIES", c);
        }
        cmd.arg("-C")
            .arg(&root_canon)
            .args(args)
            .output()
            .map_err(|e| format!("git {args:?}: {e}"))
    };
    let main =
        git(&["rev-parse", "--verify", "-q", "refs/heads/main"]).is_ok_and(|o| o.status.success());
    let rev = if main { "refs/heads/main" } else { "HEAD" };
    let out = git(&["log", "--max-parents=0", "--format=%ct", rev]).map_err(unreadable)?;
    if !out.status.success() {
        return Err(unreadable(format!(
            "day 0 is the root commit's date, and `git log {rev}` in {} failed: {}",
            root.display(),
            String::from_utf8_lossy(&out.stderr).trim()
        )));
    }
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .filter_map(|l| l.trim().parse::<i64>().ok())
        .min()
        .map(|ct| ct.div_euclid(86_400))
        .ok_or_else(|| unreadable(format!("no root commit on {rev}")))
}

// ------------------------------------------------------------------------------------------------ randomness

/// SplitMix64 (Steele, Lea and Flood 2014; Vigna's reference `splitmix64.c`).
#[derive(Debug, Clone)]
pub struct SplitMix64(u64);

impl SplitMix64 {
    pub fn new(seed: u64) -> SplitMix64 {
        SplitMix64(seed)
    }

    pub fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// A uniform in the open interval (0, 1): the top 53 bits, centred.
    pub fn unit(&mut self) -> f64 {
        ((self.next_u64() >> 11) as f64 + 0.5) / 9_007_199_254_740_992.0
    }

    /// True with probability `r` (exact to 2⁻⁶⁴).
    pub fn bernoulli(&mut self, r: Ratio) -> bool {
        let x = u128::from(self.next_u64());
        x * u128::from(r.den) < u128::from(r.num) << 64
    }
}

/// Φ⁻¹, the standard normal quantile (Acklam's rational approximation, relative error below 1.15e-9).
pub fn inv_phi(p: f64) -> f64 {
    const A: [f64; 6] = [
        -3.969_683_028_665_376e1,
        2.209_460_984_245_205e2,
        -2.759_285_104_469_687e2,
        1.383_577_518_672_69e2,
        -3.066_479_806_614_716e1,
        2.506_628_277_459_239,
    ];
    const B: [f64; 5] = [
        -5.447_609_879_822_406e1,
        1.615_858_368_580_409e2,
        -1.556_989_798_598_866e2,
        6.680_131_188_771_972e1,
        -1.328_068_155_288_572e1,
    ];
    const C: [f64; 6] = [
        -7.784_894_002_430_293e-3,
        -3.223_964_580_411_365e-1,
        -2.400_758_277_161_838,
        -2.549_732_539_343_734,
        4.374_664_141_464_968,
        2.938_163_982_698_783,
    ];
    const D: [f64; 4] = [
        7.784_695_709_041_462e-3,
        3.224_671_290_700_398e-1,
        2.445_134_137_142_996,
        3.754_408_661_907_416,
    ];
    const LOW: f64 = 0.024_25;
    let tail = |q: f64| {
        (((((C[0] * q + C[1]) * q + C[2]) * q + C[3]) * q + C[4]) * q + C[5])
            / ((((D[0] * q + D[1]) * q + D[2]) * q + D[3]) * q + 1.0)
    };
    if p < LOW {
        tail((-2.0 * p.ln()).sqrt())
    } else if p <= 1.0 - LOW {
        let q = p - 0.5;
        let r = q * q;
        (((((A[0] * r + A[1]) * r + A[2]) * r + A[3]) * r + A[4]) * r + A[5]) * q
            / (((((B[0] * r + B[1]) * r + B[2]) * r + B[3]) * r + B[4]) * r + 1.0)
    } else {
        -tail((-2.0 * (1.0 - p).ln()).sqrt())
    }
}

/// erfc (Numerical Recipes' Chebyshev fit, fractional error below 1.2e-7 everywhere).
pub fn erfc(x: f64) -> f64 {
    let z = x.abs();
    let t = 1.0 / (1.0 + 0.5 * z);
    let poly = -z * z - 1.265_512_23
        + t * (1.000_023_68
            + t * (0.374_091_96
                + t * (0.096_784_18
                    + t * (-0.186_288_06
                        + t * (0.278_868_07
                            + t * (-1.135_203_98
                                + t * (1.488_515_87 + t * (-0.822_152_23 + t * 0.170_872_77))))))));
    let ans = t * poly.exp();
    if x >= 0.0 { ans } else { 2.0 - ans }
}

/// σ of the lognormal with median `p50` and 90th percentile `p90`.
pub fn sigma(p50: f64, p90: f64) -> f64 {
    (p90.ln() - p50.ln()) / Z90
}

/// The lognormal (median `p50`, 90th percentile `p90`) at uniform `u`; `p50` exactly when p50 = p90.
pub fn lognormal(p50: f64, p90: f64, u: f64) -> f64 {
    let s = sigma(p50, p90);
    if s == 0.0 {
        p50
    } else {
        (p50.ln() + s * inv_phi(u)).exp()
    }
}

/// The same lognormal conditional on exceeding `elapsed`, by inverse CDF on [F(elapsed), 1): with the upper tail
/// Q = P(D > elapsed), the draw is the (1 − Q·u) quantile. Always strictly above `elapsed`.
pub fn conditional(p50: f64, p90: f64, elapsed: f64, u: f64) -> f64 {
    let floor = elapsed.max(0.0).next_up();
    let s = sigma(p50, p90);
    if s == 0.0 || elapsed <= 0.0 {
        return lognormal(p50, p90, u).max(floor);
    }
    let z = (elapsed.ln() - p50.ln()) / s;
    let q = 0.5 * erfc(z / std::f64::consts::SQRT_2) * u;
    if q <= 0.0 {
        return floor;
    }
    (p50.ln() - s * inv_phi(q)).exp().max(floor)
}

// ------------------------------------------------------------------------------------------------ inputs

/// One §40.8 row as the model reads it.
#[derive(Debug, Clone, PartialEq)]
pub struct Partner {
    pub id: String,
    /// Days since the epoch.
    pub requested: i64,
    pub lead_time_days: (u32, u32),
    pub dependents: Vec<String>,
    pub ratified: bool,
}

/// Decode `registries/partners.toml`'s fields this model uses (`id`, `requested`, `lead_time_days`, `dependents`,
/// `ratified`); every other field is check-partners' (BD-620).
pub fn parse_partners(file: &str, bytes: &[u8]) -> Result<Vec<Partner>, Refusal> {
    let doc = toml::parse(file, bytes).map_err(|e| Refusal {
        exit: EXIT,
        lines: vec![e.to_string()],
    })?;
    let rows = match doc.root.get("partner") {
        None => return Ok(Vec::new()),
        Some(Value::Array(rows)) => rows,
        Some(_) => {
            return Err(malformed(vec![format!(
                "{file}: `partner` is not an array of tables"
            )]));
        }
    };
    let mut out = Vec::new();
    let mut errs = Vec::new();
    for (i, row) in rows.iter().enumerate() {
        let Value::Table(t) = row else {
            errs.push(format!("{file}: partner row {} is not a table", i + 1));
            continue;
        };
        let name = match t.get("id") {
            Some(Value::Str(s)) => s.clone(),
            _ => format!("row {}", i + 1),
        };
        let mut bad = |what: &str| errs.push(format!("{file}: partner `{name}`: {what}"));
        let id = match t.get("id") {
            Some(Value::Str(s)) => Some(s.clone()),
            _ => {
                bad("missing string `id`");
                None
            }
        };
        let requested = match t.get("requested") {
            Some(Value::Str(s)) => date_days(s).or_else(|| {
                bad("`requested` is not a YYYY-MM-DD date");
                None
            }),
            _ => {
                bad("missing `requested` date");
                None
            }
        };
        let lead = match t.get("lead_time_days") {
            Some(Value::Array(v)) => match v.as_slice() {
                [Value::Int(a), Value::Int(b)] if 0 < *a && a <= b && *b <= i64::from(u32::MAX) => {
                    Some((*a as u32, *b as u32))
                }
                _ => {
                    bad("`lead_time_days` is not a [p50, p90] pair with 0 < p50 <= p90");
                    None
                }
            },
            _ => {
                bad("missing `lead_time_days`");
                None
            }
        };
        let dependents = match t.get("dependents") {
            Some(Value::Array(v)) if v.iter().all(|d| matches!(d, Value::Str(_))) => Some(
                v.iter()
                    .filter_map(|d| match d {
                        Value::Str(s) => Some(s.clone()),
                        _ => None,
                    })
                    .collect::<Vec<_>>(),
            ),
            _ => {
                bad("missing string-array `dependents`");
                None
            }
        };
        let ratified = match t.get("ratified") {
            Some(Value::Bool(b)) => Some(*b),
            _ => {
                bad("missing bool `ratified`");
                None
            }
        };
        if let (Some(id), Some(requested), Some(lead_time_days), Some(dependents), Some(ratified)) =
            (id, requested, lead, dependents, ratified)
        {
            out.push(Partner {
                id,
                requested,
                lead_time_days,
                dependents,
                ratified,
            });
        }
    }
    if errs.is_empty() {
        Ok(out)
    } else {
        Err(malformed(errs))
    }
}

/// Everything the model reads, already loaded.
#[derive(Debug, Clone)]
pub struct Inputs<'a> {
    pub tracker_file: &'a str,
    pub tracker: &'a str,
    pub partners: &'a [Partner],
    pub capabilities: &'a [CapabilityRow],
    /// Day 0, in days since the epoch.
    pub day0: i64,
}

// ------------------------------------------------------------------------------------------------ model

/// One scheduled node: a bead or an agreement.
#[derive(Debug, Clone, PartialEq)]
pub struct Node {
    /// The plan id (`BD-330`), else the br id; `partner:<id>` for an agreement.
    pub key: String,
    pub class: Class,
    /// The p50 and p90 the simulation draws from (after any refit).
    pub p50: f64,
    pub p90: f64,
    /// A closed bead's finish (days after day 0).
    pub fixed: Option<f64>,
    /// The agreement this node models (index into `Model::agreements`).
    pub agreement: Option<usize>,
    /// Blockers and the edge kind.
    pub preds: Vec<(usize, Kind)>,
}

/// An agreement row in the model.
#[derive(Debug, Clone, PartialEq)]
pub struct Agreement {
    pub id: String,
    /// Days after day 0.
    pub requested: f64,
    pub lead_time_days: (u32, u32),
    pub ratified: bool,
    /// Days from `requested` to now.
    pub elapsed: f64,
    pub late: bool,
    /// The dependents' node keys (capability ids expanded).
    pub dependents: Vec<String>,
}

/// A class's refit: the lognormal MLE (μ̂, σ̂) of observed/p50 over `n` closed beads.
#[derive(Debug, Clone, PartialEq)]
pub struct Refit {
    pub class: Class,
    pub n: usize,
    /// Closed beads of the class whose observed duration was unusable (a blocker still open, or ≤ 0 days).
    pub skipped: usize,
    pub mu: f64,
    pub sigma: f64,
}

/// The built model.
#[derive(Debug, Clone, PartialEq)]
pub struct Model {
    pub nodes: Vec<Node>,
    pub succs: Vec<Vec<usize>>,
    pub agreements: Vec<Agreement>,
    pub day0: i64,
    /// Now: the export's latest timestamp, in days after day 0.
    pub now: f64,
    pub refits: Vec<Refit>,
    /// Classes with closed beads but fewer than [`REFIT_MIN`] usable ones: (class, usable, skipped).
    pub not_refit: Vec<(Class, usize, usize)>,
    pub unestimated_beads: Vec<String>,
    pub unestimated_edges: Vec<String>,
    /// Epics with no `blocks` edge (containers, not scheduled).
    pub epics: usize,
    pub default_p50: u32,
    pub default_p90: u32,
}

struct Row {
    br: String,
    key: String,
    status: String,
    epic: bool,
    class: Class,
    p50: u32,
    p90: u32,
    created: Option<f64>,
    closed: Option<f64>,
    blockers: Vec<(String, Kind)>,
}

/// Plan-id order: `BD-<n>` by number, then other keys by spelling.
fn order_key(key: &str) -> (u8, u64, String) {
    match key.strip_prefix("BD-").and_then(|n| n.parse::<u64>().ok()) {
        Some(n) => (0, n, key.to_owned()),
        None if key.starts_with("partner:") => (2, 0, key.to_owned()),
        None => (1, 0, key.to_owned()),
    }
}

fn whole(s: &str) -> Option<u32> {
    (!s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()) && !s.starts_with('0'))
        .then(|| s.parse().ok())
        .flatten()
}

/// Build the model: decode the tracker, apply defaults and labels, add agreement nodes, refit.
pub fn build(cfg: &Config, inp: &Inputs<'_>) -> Result<Model, Refusal> {
    build_as_of(cfg, inp, None)
}

/// Build the model with an optional explicit UTC civil `as_of` override (days since 1970-01-01).
pub fn build_as_of(cfg: &Config, inp: &Inputs<'_>, as_of: Option<i64>) -> Result<Model, Refusal> {
    let file = inp.tracker_file;
    let issues = artifacts::parse_issues(file, inp.tracker).map_err(|e| Refusal {
        exit: e.exit,
        lines: vec![format!("schedule: {}", e.message)],
    })?;
    let day = |secs: f64| secs / 86_400.0 - inp.day0 as f64;
    // Timestamps and issue types: a second pass over the same lines.
    let mut times: BTreeMap<String, (Option<f64>, Option<f64>, bool)> = BTreeMap::new();
    let mut latest: Option<f64> = None;
    for line in inp.tracker.lines().filter(|l| !l.trim().is_empty()) {
        let v =
            p8::parse_lenient(line.as_bytes()).map_err(|e| unreadable(format!("{file}: {e:?}")))?;
        let s = |k: &str| v.get(k).and_then(p8::Value::as_str).map(str::to_owned);
        let at = |k: &str| s(k).and_then(|t| unix_seconds(&t));
        for k in ["created_at", "updated_at", "closed_at"] {
            if let Some(t) = at(k) {
                latest = Some(latest.map_or(t, |l: f64| l.max(t)));
            }
        }
        if let Some(id) = s("id") {
            times.insert(
                id,
                (
                    at("created_at").map(day),
                    at("closed_at").map(day),
                    s("issue_type").as_deref() == Some("epic"),
                ),
            );
        }
    }
    let now = match as_of {
        Some(days) => (days - inp.day0) as f64,
        None => latest.map_or(0.0, day),
    };
    let as_of_days = as_of.unwrap_or_else(|| inp.day0 + day_of(now));
    let mut errs = Vec::new();
    let mut rows = Vec::new();
    let mut unestimated_beads = Vec::new();
    let mut unestimated_edges = Vec::new();
    for is in &issues {
        let who = is.display();
        let label = |prefix: &str| {
            is.labels
                .iter()
                .filter_map(|l| l.strip_prefix(prefix))
                .collect::<Vec<_>>()
        };
        let (p50s, p90s, res) = (label("p50:"), label("p90:"), label("res:"));
        for (name, v) in [("p50:", &p50s), ("p90:", &p90s), ("res:", &res)] {
            if v.len() > 1 {
                errs.push(format!("{file}: {who}: more than one `{name}` label"));
            }
        }
        let class = match res.first() {
            None => Class::Agent,
            Some(c) => Class::parse(c).unwrap_or_else(|| {
                errs.push(format!(
                    "{file}: {who}: `res:{c}` is not a class (agent, owner, specialist, partner, calendar)"
                ));
                Class::Agent
            }),
        };
        let parse = |v: Option<&&str>, name: &str, errs: &mut Vec<String>| {
            v.and_then(|s| {
                whole(s).or_else(|| {
                    errs.push(format!(
                        "{file}: {who}: `{name}{s}` is not a whole number of agent-days >= 1"
                    ));
                    None
                })
            })
        };
        let (p50, p90) = (
            parse(p50s.first(), "p50:", &mut errs),
            parse(p90s.first(), "p90:", &mut errs),
        );
        let (p50, p90, estimated) = match (p50s.is_empty(), p90s.is_empty(), p50, p90) {
            (true, true, _, _) => (cfg.default_p50, cfg.default_p90, false),
            (false, false, Some(a), Some(b)) if a <= b => (a, b, true),
            (false, false, Some(a), Some(b)) => {
                errs.push(format!("{file}: {who}: `p50:{a}` exceeds `p90:{b}`"));
                (a, b, true)
            }
            (false, false, _, _) => (cfg.default_p50, cfg.default_p90, true),
            _ => {
                errs.push(format!("{file}: {who}: `p50:` and `p90:` come together"));
                (cfg.default_p50, cfg.default_p90, true)
            }
        };
        let key = if is.plan_id.is_empty() {
            is.id.clone()
        } else {
            is.plan_id.clone()
        };
        let mut blockers = Vec::new();
        for d in is.deps.iter().filter(|d| d.dep_type == "blocks") {
            let kind = match d.kind.as_deref() {
                None => {
                    unestimated_edges.push((key.clone(), d.on.clone()));
                    Kind::Technical
                }
                Some(k) => Kind::parse(k).unwrap_or_else(|| {
                    errs.push(format!(
                        "{file}: {who}: edge from {} has kind `{k}` (epistemic, legal, technical, sequencing)",
                        d.on
                    ));
                    Kind::Technical
                }),
            };
            blockers.push((d.on.clone(), kind));
        }
        let (created, closed, epic) = times.get(&is.id).cloned().unwrap_or((None, None, false));
        if !estimated {
            unestimated_beads.push(key.clone());
        }
        rows.push(Row {
            br: is.id.clone(),
            key,
            status: is.status.clone(),
            epic,
            class,
            p50,
            p90,
            created,
            closed: if is.status == "closed" { closed } else { None },
            blockers,
        });
    }
    // br ids to keys, for edge ends; edges name br ids.
    let key_of: BTreeMap<&str, &str> = rows
        .iter()
        .map(|r| (r.br.as_str(), r.key.as_str()))
        .collect();
    let unestimated_edges: Vec<String> = unestimated_edges
        .into_iter()
        .map(|(to, from)| {
            format!(
                "{}->{to}",
                key_of.get(from.as_str()).copied().unwrap_or(from.as_str())
            )
        })
        .collect();
    let mut has_edge: BTreeSet<&str> = BTreeSet::new();
    for r in &rows {
        if !r.blockers.is_empty() {
            has_edge.insert(r.br.as_str());
        }
        for (b, _) in &r.blockers {
            has_edge.insert(b.as_str());
            if !key_of.contains_key(b.as_str()) {
                errs.push(format!(
                    "{file}: {} is blocked by {b}, which is not in the export",
                    r.key
                ));
            }
        }
    }
    // Agreements.
    let bead_keys: BTreeSet<&str> = rows.iter().map(|r| r.key.as_str()).collect();
    let mut agreements = Vec::new();
    for p in inp.partners {
        let mut deps = Vec::new();
        for d in &p.dependents {
            if bead_keys.contains(d.as_str()) {
                deps.push(d.clone());
            } else if let Some(c) = inp.capabilities.iter().find(|c| c.id == *d) {
                for b in &c.beads {
                    if bead_keys.contains(b.as_str()) {
                        deps.push(b.clone());
                    } else {
                        errs.push(format!(
                            "{PARTNERS}: partner `{}`: capability `{d}` names bead `{b}`, which is not in the export",
                            p.id
                        ));
                    }
                }
            } else {
                errs.push(format!(
                    "{PARTNERS}: partner `{}`: dependent `{d}` is neither a bead plan id nor a capability id",
                    p.id
                ));
            }
        }
        deps.sort();
        deps.dedup();
        let requested = (p.requested - inp.day0) as f64;
        let elapsed = (as_of_days - p.requested) as f64;
        let due_days = p.requested + i64::from(p.lead_time_days.1);
        agreements.push(Agreement {
            id: p.id.clone(),
            requested,
            lead_time_days: p.lead_time_days,
            ratified: p.ratified,
            elapsed,
            late: !p.ratified && as_of_days > due_days,
            dependents: deps,
        });
    }
    if !errs.is_empty() {
        return Err(malformed(errs));
    }
    // Refit per class from closed beads.
    let closed_at: BTreeMap<&str, Option<f64>> =
        rows.iter().map(|r| (r.br.as_str(), r.closed)).collect();
    let mut obs: BTreeMap<Class, (Vec<f64>, usize)> = BTreeMap::new();
    for r in rows.iter().filter(|r| r.status == "closed" && !r.epic) {
        let entry = obs.entry(r.class).or_default();
        let blockers: Option<Vec<f64>> = r
            .blockers
            .iter()
            .map(|(b, _)| closed_at.get(b.as_str()).copied().flatten())
            .collect();
        let (Some(closed), Some(created), Some(blockers)) = (r.closed, r.created, blockers) else {
            entry.1 += 1;
            continue;
        };
        let from = blockers.into_iter().fold(created, f64::max);
        let observed = closed - from;
        if observed > 0.0 {
            entry.0.push(observed / f64::from(r.p50));
        } else {
            entry.1 += 1;
        }
    }
    let mut refits = Vec::new();
    let mut not_refit = Vec::new();
    for (class, (xs, skipped)) in obs {
        if xs.len() < REFIT_MIN {
            not_refit.push((class, xs.len(), skipped));
            continue;
        }
        let n = xs.len() as f64;
        let mu = xs.iter().map(|x| x.ln()).sum::<f64>() / n;
        let var = xs.iter().map(|x| (x.ln() - mu).powi(2)).sum::<f64>() / n;
        refits.push(Refit {
            class,
            n: xs.len(),
            skipped,
            mu,
            sigma: var.sqrt(),
        });
    }
    // Nodes, in plan-id order (the tie-break order).
    let mut nodes: Vec<Node> = Vec::new();
    let excluded: BTreeSet<&str> = rows
        .iter()
        .filter(|r| r.epic && !has_edge.contains(r.br.as_str()))
        .map(|r| r.key.as_str())
        .collect();
    let epics = excluded.len();
    let unestimated_beads: Vec<String> = unestimated_beads
        .into_iter()
        .filter(|k| !excluded.contains(k.as_str()))
        .collect();
    for r in &rows {
        if excluded.contains(r.key.as_str()) {
            continue;
        }
        let (mut p50, mut p90) = (f64::from(r.p50), f64::from(r.p90));
        if r.status != "closed"
            && let Some(f) = refits.iter().find(|f| f.class == r.class)
        {
            p50 *= f.mu.exp();
            p90 = p50 * (Z90 * f.sigma).exp();
        }
        nodes.push(Node {
            key: r.key.clone(),
            class: r.class,
            p50,
            p90,
            fixed: if r.status == "closed" {
                Some(r.closed.unwrap_or(now))
            } else {
                None
            },
            agreement: None,
            preds: Vec::new(),
        });
    }
    for (i, a) in agreements.iter().enumerate().filter(|(_, a)| !a.ratified) {
        nodes.push(Node {
            key: format!("partner:{}", a.id),
            class: Class::Partner,
            p50: f64::from(a.lead_time_days.0),
            p90: f64::from(a.lead_time_days.1),
            fixed: None,
            agreement: Some(i),
            preds: Vec::new(),
        });
    }
    nodes.sort_by_key(|n| order_key(&n.key));
    let index: BTreeMap<String, usize> = nodes
        .iter()
        .enumerate()
        .map(|(i, n)| (n.key.clone(), i))
        .collect();
    for r in &rows {
        let Some(&to) = index.get(&r.key) else {
            continue;
        };
        let mut preds: Vec<(usize, Kind)> = r
            .blockers
            .iter()
            .filter_map(|(b, k)| {
                key_of
                    .get(b.as_str())
                    .and_then(|bk| index.get(*bk))
                    .map(|&i| (i, *k))
            })
            .collect();
        preds.sort();
        nodes[to].preds = preds;
    }
    for a in agreements.iter().filter(|a| !a.ratified) {
        let from = index[&format!("partner:{}", a.id)];
        for d in &a.dependents {
            if let Some(&to) = index.get(d) {
                nodes[to].preds.push((from, Kind::Legal));
                nodes[to].preds.sort();
            }
        }
    }
    let mut succs = vec![Vec::new(); nodes.len()];
    for (i, n) in nodes.iter().enumerate() {
        for &(p, _) in &n.preds {
            succs[p].push(i);
        }
    }
    // A cycle would leave beads unscheduled; br refuses cycles, so this is a decode defect.
    let mut indeg: Vec<usize> = nodes.iter().map(|n| n.preds.len()).collect();
    let mut stack: Vec<usize> = (0..nodes.len()).filter(|&i| indeg[i] == 0).collect();
    let mut seen = 0;
    while let Some(i) = stack.pop() {
        seen += 1;
        for &s in &succs[i] {
            indeg[s] -= 1;
            if indeg[s] == 0 {
                stack.push(s);
            }
        }
    }
    if seen != nodes.len() {
        let cyc: Vec<&str> = (0..nodes.len())
            .filter(|&i| indeg[i] > 0)
            .map(|i| nodes[i].key.as_str())
            .collect();
        return Err(malformed(vec![format!(
            "{file}: the blocks edges hold a cycle through {}",
            cyc.join(", ")
        )]));
    }
    Ok(Model {
        nodes,
        succs,
        agreements,
        day0: inp.day0,
        now,
        refits,
        not_refit,
        unestimated_beads,
        unestimated_edges,
        epics,
        default_p50: cfg.default_p50,
        default_p90: cfg.default_p90,
    })
}

// ------------------------------------------------------------------------------------------------ simulation

/// One run's realised schedule.
#[derive(Debug, Clone, PartialEq)]
pub struct RunOut {
    pub ready: Vec<f64>,
    pub start: Vec<f64>,
    pub finish: Vec<f64>,
    /// The blocker whose finish set the ready time (none when now did).
    pub binding: Vec<Option<usize>>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct Time(f64);

impl Eq for Time {}

impl PartialOrd for Time {
    fn partial_cmp(&self, o: &Self) -> Option<Ordering> {
        Some(self.cmp(o))
    }
}

impl Ord for Time {
    fn cmp(&self, o: &Self) -> Ordering {
        self.0.total_cmp(&o.0)
    }
}

/// Sample every open node's duration (fixed consumption order), then list-schedule. `conditional_off` names an
/// agreement drawn unconditionally (its lateness removed) for the P90-shift comparison; the draws are otherwise
/// identical (common random numbers).
pub fn run_once(
    m: &Model,
    cfg: &Config,
    rng: &mut SplitMix64,
    conditional_off: Option<usize>,
) -> RunOut {
    let n = m.nodes.len();
    let mut dur = vec![0.0; n];
    let mut finish = vec![f64::NAN; n];
    for (i, node) in m.nodes.iter().enumerate() {
        if node.fixed.is_some() {
            continue;
        }
        let u = rng.unit();
        if let Some(a) = node.agreement {
            let ag = &m.agreements[a];
            let d = if ag.late && conditional_off != Some(a) {
                conditional(node.p50, node.p90, ag.elapsed, u)
            } else {
                lognormal(node.p50, node.p90, u)
            };
            finish[i] = (ag.requested + d).max(m.now);
            continue;
        }
        let mut d = lognormal(node.p50, node.p90, u);
        for &(_, kind) in &node.preds {
            if kind == Kind::Technical && rng.bernoulli(cfg.rework_q) {
                d += lognormal(node.p50, node.p90, rng.unit());
            }
        }
        dur[i] = d;
    }
    let mut ready = vec![m.now; n];
    let mut start = vec![f64::NAN; n];
    let mut binding: Vec<Option<usize>> = vec![None; n];
    let mut remaining: Vec<usize> = m.nodes.iter().map(|x| x.preds.len()).collect();
    let mut heap: BinaryHeap<Reverse<(Time, usize)>> = BinaryHeap::new();
    let mut waiting: Vec<BTreeSet<usize>> = vec![BTreeSet::new(); Class::ALL.len()];
    let mut busy = [0u32; 5];
    for (i, node) in m.nodes.iter().enumerate() {
        if let Some(f) = node.fixed {
            finish[i] = f;
            start[i] = f;
            ready[i] = f;
            heap.push(Reverse((Time(f), i)));
        } else if let Some(a) = node.agreement {
            start[i] = m.agreements[a].requested;
            ready[i] = start[i];
            heap.push(Reverse((Time(finish[i]), i)));
        } else if node.preds.is_empty() {
            waiting[node.class.index()].insert(i);
        }
    }
    let mut t = m.now;
    loop {
        for c in Class::ALL {
            let ci = c.index();
            while let Some(&i) = waiting[ci].first() {
                if cfg.caps[ci].is_some_and(|k| busy[ci] >= k) {
                    break;
                }
                waiting[ci].remove(&i);
                busy[ci] += 1;
                start[i] = t;
                finish[i] = t + dur[i];
                heap.push(Reverse((Time(finish[i]), i)));
            }
        }
        let Some(Reverse((Time(next), _))) = heap.peek().copied() else {
            break;
        };
        t = next.max(m.now);
        while let Some(Reverse((Time(ft), i))) = heap.peek().copied() {
            if ft.max(m.now) > t {
                break;
            }
            heap.pop();
            let node = &m.nodes[i];
            if node.fixed.is_none() && node.agreement.is_none() {
                busy[node.class.index()] -= 1;
            }
            for &s in &m.succs[i] {
                remaining[s] -= 1;
                // A closed bead keeps its close as its finish; it is never started again.
                if remaining[s] == 0 && m.nodes[s].fixed.is_none() {
                    // The blocker whose finish binds (the latest; the lowest plan id on a tie).
                    let (b, bf) = m.nodes[s].preds.iter().map(|&(p, _)| (p, finish[p])).fold(
                        (usize::MAX, f64::NEG_INFINITY),
                        |acc, x| {
                            if x.1 > acc.1 || (x.1 == acc.1 && x.0 < acc.0) {
                                x
                            } else {
                                acc
                            }
                        },
                    );
                    ready[s] = bf.max(m.now);
                    binding[s] = (bf >= m.now && b != usize::MAX).then_some(b);
                    waiting[m.nodes[s].class.index()].insert(s);
                }
            }
        }
    }
    RunOut {
        ready,
        start,
        finish,
        binding,
    }
}

/// The class with the largest total queue wait on the path into `end` (following binding blockers), or `None` when
/// no bead on it waited.
pub fn bottleneck(m: &Model, out: &RunOut, end: usize) -> Option<Class> {
    let mut wait = [0.0f64; 5];
    let mut at = Some(end);
    while let Some(i) = at {
        let node = &m.nodes[i];
        if node.fixed.is_none() && node.agreement.is_none() {
            wait[node.class.index()] += out.start[i] - out.ready[i];
        }
        at = out.binding[i];
    }
    let (best, w) =
        Class::ALL
            .into_iter()
            .map(|c| (c, wait[c.index()]))
            .fold(
                (Class::Agent, 0.0),
                |acc, x| if x.1 > acc.1 { x } else { acc },
            );
    (w > 0.0).then_some(best)
}

// ------------------------------------------------------------------------------------------------ report

/// P10/P50/P90 of a milestone closer's finish (days after day 0).
#[derive(Debug, Clone, PartialEq)]
pub struct MilestoneRow {
    pub milestone: &'static str,
    pub closer: &'static str,
    /// `None` when the closer is not in the export.
    pub days: Option<[f64; 3]>,
}

/// A late agreement and each dependent's P90 with and without the late draw.
#[derive(Debug, Clone, PartialEq)]
pub struct LateRow {
    pub id: String,
    pub requested: f64,
    pub elapsed: f64,
    pub lead_time_days: (u32, u32),
    /// (dependent, P90 with the late draw, P90 without lateness).
    pub dependents: Vec<(String, f64, f64)>,
}

/// The forecast.
#[derive(Debug, Clone, PartialEq)]
pub struct Report {
    pub seed: u64,
    pub runs: u32,
    pub schedule_sha256: String,
    pub day0: i64,
    pub now: f64,
    pub milestones: Vec<MilestoneRow>,
    /// Runs per bottleneck class (`none`: no wait on the path); sums to `runs`.
    pub bottleneck: Vec<(String, u32)>,
    pub late: Vec<LateRow>,
    pub ratified: Vec<String>,
    /// All §40.8 agreement-clock rows (on time, late, and ratified), sorted by `(due, id)` (BD-623).
    pub agreements: Vec<AgreementLine>,
    pub refits: Vec<Refit>,
    pub not_refit: Vec<(Class, usize, usize)>,
    pub unestimated_beads: Vec<String>,
    pub unestimated_edges: Vec<String>,
    pub epics: usize,
    pub default_p50: u32,
    pub default_p90: u32,
}

/// The nearest-rank `p`th percentile of `v` (sorted ascending, non-empty).
fn percentile(v: &[f64], p: usize) -> f64 {
    let n = v.len();
    let rank = (p * n).div_ceil(100).max(1);
    v[rank - 1]
}

fn sorted(mut v: Vec<f64>) -> Vec<f64> {
    v.sort_by(f64::total_cmp);
    v
}

/// Run the simulation `cfg.runs` times and summarise.
pub fn simulate(m: &Model, cfg: &Config) -> Report {
    let closers: Vec<Option<usize>> = MILESTONES
        .iter()
        .map(|(_, c)| m.nodes.iter().position(|n| n.key == *c))
        .collect();
    let end = closers.iter().rev().flatten().next().copied();
    let late: Vec<usize> = (0..m.agreements.len())
        .filter(|&a| m.agreements[a].late)
        .collect();
    let dependents = |a: usize| -> Vec<usize> {
        m.agreements[a]
            .dependents
            .iter()
            .filter_map(|d| m.nodes.iter().position(|n| n.key == *d))
            .collect()
    };
    let mut per_closer: Vec<Vec<f64>> = vec![Vec::new(); closers.len()];
    let mut late_finishes: Vec<Vec<Vec<f64>>> = late
        .iter()
        .map(|&a| vec![Vec::new(); dependents(a).len()])
        .collect();
    let mut shares: BTreeMap<String, u32> = BTreeMap::new();
    let mut rng = SplitMix64::new(cfg.seed);
    for _ in 0..cfg.runs {
        let out = run_once(m, cfg, &mut rng, None);
        for (k, c) in closers.iter().enumerate() {
            if let Some(i) = c {
                per_closer[k].push(out.finish[*i]);
            }
        }
        let b = end
            .and_then(|e| bottleneck(m, &out, e))
            .map_or("none", Class::name);
        *shares.entry(b.to_owned()).or_default() += 1;
        for (j, &a) in late.iter().enumerate() {
            for (k, d) in dependents(a).into_iter().enumerate() {
                late_finishes[j][k].push(out.finish[d]);
            }
        }
    }
    let mut late_rows = Vec::new();
    for (j, &a) in late.iter().enumerate() {
        let deps = dependents(a);
        let mut base: Vec<Vec<f64>> = vec![Vec::new(); deps.len()];
        let mut rng = SplitMix64::new(cfg.seed);
        for _ in 0..cfg.runs {
            let out = run_once(m, cfg, &mut rng, Some(a));
            for (k, &d) in deps.iter().enumerate() {
                base[k].push(out.finish[d]);
            }
        }
        let ag = &m.agreements[a];
        late_rows.push(LateRow {
            id: ag.id.clone(),
            requested: ag.requested,
            elapsed: ag.elapsed,
            lead_time_days: ag.lead_time_days,
            dependents: deps
                .iter()
                .enumerate()
                .map(|(k, &d)| {
                    (
                        m.nodes[d].key.clone(),
                        percentile(&sorted(late_finishes[j][k].clone()), 90),
                        percentile(&sorted(base[k].clone()), 90),
                    )
                })
                .collect(),
        });
    }
    let milestones = MILESTONES
        .iter()
        .enumerate()
        .map(|(k, (ms, closer))| MilestoneRow {
            milestone: ms,
            closer,
            days: closers[k].map(|_| {
                let v = sorted(per_closer[k].clone());
                [percentile(&v, 10), percentile(&v, 50), percentile(&v, 90)]
            }),
        })
        .collect();
    let mut bottleneck: Vec<(String, u32)> = Class::ALL
        .iter()
        .map(|c| c.name())
        .chain(["none"])
        .filter_map(|c| shares.get(c).map(|&n| (c.to_owned(), n)))
        .collect();
    bottleneck.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    let as_of = CivilDate::from_days(m.day0 + day_of(m.now));
    let agreements = agreements::from_model(&m.agreements, m.day0, as_of, &late_rows);
    Report {
        seed: cfg.seed,
        runs: cfg.runs,
        schedule_sha256: cfg.sha256.clone(),
        day0: m.day0,
        now: m.now,
        milestones,
        bottleneck,
        late: late_rows,
        ratified: m
            .agreements
            .iter()
            .filter(|a| a.ratified)
            .map(|a| a.id.clone())
            .collect(),
        agreements,
        refits: m.refits.clone(),
        not_refit: m.not_refit.clone(),
        unestimated_beads: m.unestimated_beads.clone(),
        unestimated_edges: m.unestimated_edges.clone(),
        epics: m.epics,
        default_p50: m.default_p50,
        default_p90: m.default_p90,
    }
}

/// Whole days after day 0 (the calendar day a finish falls on).
fn day_of(x: f64) -> i64 {
    x.floor() as i64
}

fn when(day0: i64, x: f64) -> String {
    format!("day {} ({})", day_of(x), civil(day0 + day_of(x)))
}

/// The text report; every line says the dates are forecasts.
pub fn render_text(r: &Report) -> String {
    let mut out = Vec::new();
    out.push(format!(
        "schedule: forecast from day 0 {} (root commit) as of {} (latest tracker timestamp), seed {}, {} runs, {FILE} sha256 {}",
        civil(r.day0),
        when(r.day0, r.now),
        r.seed,
        r.runs,
        r.schedule_sha256
    ));
    for m in &r.milestones {
        out.push(match m.days {
            Some([p10, p50, p90]) => format!(
                "schedule: forecast {} ({}): P10 {}, P50 {}, P90 {}",
                m.milestone,
                m.closer,
                when(r.day0, p10),
                when(r.day0, p50),
                when(r.day0, p90)
            ),
            None => format!(
                "schedule: forecast {} ({}): no forecast, the closer is not in the tracker export",
                m.milestone, m.closer
            ),
        });
    }
    let shares: Vec<String> = r
        .bottleneck
        .iter()
        .map(|(c, n)| format!("{c} {n}/{}", r.runs))
        .collect();
    out.push(format!(
        "schedule: forecast bottleneck resource (largest queue wait on the realised critical path), share of runs: {}",
        shares.join(", ")
    ));
    if r.agreements.is_empty() {
        out.push(format!("schedule: forecast {ZERO_AGREEMENTS_LINE}"));
    } else {
        for a in &r.agreements {
            let shifts = if a.p90_shift_days.is_empty() {
                String::new()
            } else {
                let s: Vec<String> = a
                    .p90_shift_days
                    .iter()
                    .map(|(dep, d)| format!("{dep} {d:+}d"))
                    .collect();
                format!("; p90_shift {}", s.join(", "))
            };
            out.push(format!(
                "schedule: forecast agreement {}: status {}, requested {}, due {}, lead_time_days [{}, {}], elapsed {}d, dependents [{}]{shifts}",
                a.id,
                a.status_label(),
                a.requested,
                a.due,
                a.p50,
                a.p90,
                a.elapsed_days,
                a.dependents.join(", "),
            ));
        }
    }
    for l in &r.late {
        let deps: Vec<String> = l
            .dependents
            .iter()
            .map(|(d, with, without)| {
                format!(
                    "{d} P90 {} ({:+.1} days)",
                    when(r.day0, *with),
                    with - without
                )
            })
            .collect();
        out.push(format!(
            "schedule: forecast late agreement {}: requested {}, {:.1} days elapsed past lead_time_days p90 {}; {}",
            l.id,
            civil(r.day0 + day_of(l.requested)),
            l.elapsed,
            l.lead_time_days.1,
            if deps.is_empty() { "no dependents".to_owned() } else { deps.join(", ") }
        ));
    }
    if !r.ratified.is_empty() {
        out.push(format!(
            "schedule: forecast ratified agreements (no delay): {}",
            r.ratified.join(", ")
        ));
    }
    for f in &r.refits {
        out.push(format!(
            "schedule: forecast refit {}: {} closed beads ({} skipped), mu {:.4}, sigma {:.4}: open p50 x{:.4}, p90 = p50 x{:.4} (declared default p50 {}, p90 {})",
            f.class.name(),
            f.n,
            f.skipped,
            f.mu,
            f.sigma,
            f.mu.exp(),
            (Z90 * f.sigma).exp(),
            r.default_p50,
            r.default_p90
        ));
    }
    for (c, n, s) in &r.not_refit {
        out.push(format!(
            "schedule: forecast no refit for {}: {n} usable closed beads ({s} skipped), fewer than {REFIT_MIN}",
            c.name()
        ));
    }
    out.push(format!(
        "schedule: forecast unestimated beads ({}, default p50 {} p90 {}): {}",
        r.unestimated_beads.len(),
        r.default_p50,
        r.default_p90,
        r.unestimated_beads.join(", ")
    ));
    out.push(format!(
        "schedule: forecast edges without a kind ({}, counted technical): {}",
        r.unestimated_edges.len(),
        r.unestimated_edges.join(", ")
    ));
    if r.epics > 0 {
        out.push(format!(
            "schedule: forecast excludes {} epics with no blocks edge (containers)",
            r.epics
        ));
    }
    out.push(format!("schedule: forecast: {FORECAST}"));
    out.join("\n") + "\n"
}

fn int(x: impl Into<i128>) -> p8::Value {
    p8::Value::Int(x.into())
}

fn strs(v: &[String]) -> p8::Value {
    p8::Value::Array(v.iter().map(|s| p8::Value::str(s.as_str())).collect())
}

/// The report as P-8 JSON (`--json`).
pub fn render_json(r: &Report) -> p8::Value {
    let day = |x: f64| {
        p8::Value::object([
            ("day", int(day_of(x))),
            ("date", p8::Value::str(civil(r.day0 + day_of(x)))),
        ])
    };
    p8::Value::object([
        ("forecast", p8::Value::str(FORECAST)),
        ("seed", int(r.seed)),
        ("runs", int(r.runs)),
        (
            "schedule_sha256",
            p8::Value::str(r.schedule_sha256.as_str()),
        ),
        ("day0", p8::Value::str(civil(r.day0))),
        ("as_of", day(r.now)),
        (
            "milestones",
            p8::Value::Array(
                r.milestones
                    .iter()
                    .map(|m| {
                        let mut pairs = vec![
                            ("milestone", p8::Value::str(m.milestone)),
                            ("closer", p8::Value::str(m.closer)),
                        ];
                        match m.days {
                            Some([a, b, c]) => {
                                pairs.push(("p10", day(a)));
                                pairs.push(("p50", day(b)));
                                pairs.push(("p90", day(c)));
                            }
                            None => pairs.push(("p50", p8::Value::Null)),
                        }
                        p8::Value::object(pairs)
                    })
                    .collect(),
            ),
        ),
        (
            "bottleneck",
            p8::Value::Array(
                r.bottleneck
                    .iter()
                    .map(|(c, n)| {
                        p8::Value::object([
                            ("class", p8::Value::str(c.as_str())),
                            ("runs", int(*n)),
                        ])
                    })
                    .collect(),
            ),
        ),
        (
            "late_agreements",
            p8::Value::Array(
                r.late
                    .iter()
                    .map(|l| {
                        p8::Value::object([
                            ("id", p8::Value::str(l.id.as_str())),
                            (
                                "requested",
                                p8::Value::str(civil(r.day0 + day_of(l.requested))),
                            ),
                            ("elapsed_days", p8::Value::str(format!("{:.1}", l.elapsed))),
                            (
                                "lead_time_days",
                                p8::Value::Array(vec![
                                    int(l.lead_time_days.0),
                                    int(l.lead_time_days.1),
                                ]),
                            ),
                            (
                                "dependents",
                                p8::Value::Array(
                                    l.dependents
                                        .iter()
                                        .map(|(d, with, without)| {
                                            p8::Value::object([
                                                ("id", p8::Value::str(d.as_str())),
                                                ("p90", day(*with)),
                                                ("p90_without_lateness", day(*without)),
                                                (
                                                    "p90_shift_days",
                                                    p8::Value::str(format!(
                                                        "{:+.1}",
                                                        with - without
                                                    )),
                                                ),
                                            ])
                                        })
                                        .collect(),
                                ),
                            ),
                        ])
                    })
                    .collect(),
            ),
        ),
        ("ratified_agreements", strs(&r.ratified)),
        (
            "agreements",
            p8::Value::Array(
                r.agreements
                    .iter()
                    .map(|a| {
                        p8::Value::object([
                            ("id", p8::Value::str(a.id.as_str())),
                            ("requested", p8::Value::str(a.requested.to_iso())),
                            ("p50", int(a.p50)),
                            ("p90", int(a.p90)),
                            ("due", p8::Value::str(a.due.to_iso())),
                            ("ratified", p8::Value::Bool(a.ratified)),
                            ("late", p8::Value::Bool(a.late)),
                            ("status", p8::Value::str(a.status_label())),
                            ("elapsed_days", int(a.elapsed_days)),
                            ("dependents", strs(&a.dependents)),
                            (
                                "p90_shift_days",
                                p8::Value::Array(
                                    a.p90_shift_days
                                        .iter()
                                        .map(|(dep, d)| {
                                            p8::Value::object([
                                                ("id", p8::Value::str(dep.as_str())),
                                                ("shift_days", int(*d)),
                                            ])
                                        })
                                        .collect(),
                                ),
                            ),
                        ])
                    })
                    .collect(),
            ),
        ),
        (
            "agreements_note",
            if r.agreements.is_empty() {
                p8::Value::str(ZERO_AGREEMENTS_LINE)
            } else {
                p8::Value::Null
            },
        ),
        (
            "refit",
            p8::Value::Array(
                r.refits
                    .iter()
                    .map(|f| {
                        p8::Value::object([
                            ("class", p8::Value::str(f.class.name())),
                            ("n", int(f.n as u64)),
                            ("skipped", int(f.skipped as u64)),
                            ("mu", p8::Value::str(format!("{:.4}", f.mu))),
                            ("sigma", p8::Value::str(format!("{:.4}", f.sigma))),
                        ])
                    })
                    .collect(),
            ),
        ),
        (
            "declared_defaults",
            p8::Value::object([("p50", int(r.default_p50)), ("p90", int(r.default_p90))]),
        ),
        ("unestimated_beads", strs(&r.unestimated_beads)),
        ("unestimated_edges", strs(&r.unestimated_edges)),
        ("epics_not_scheduled", int(r.epics as u64)),
    ])
}

// ------------------------------------------------------------------------------------------------ command

fn read_optional(path: &Path) -> Result<Option<Vec<u8>>, Refusal> {
    match fs::read(path) {
        Ok(b) => Ok(Some(b)),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
        Err(e) => Err(unreadable(format!("{}: {e}", path.display()))),
    }
}

/// Load every input under `root` and produce the report.
pub fn report(root: &Path) -> Result<Report, Refusal> {
    report_as_of(root, None)
}

/// Load every input under `root` with an optional explicit `as_of` UTC civil date (days since epoch).
pub fn report_as_of(root: &Path, as_of: Option<i64>) -> Result<Report, Refusal> {
    let bytes = fs::read(root.join(FILE)).map_err(|e| unreadable(format!("{FILE}: {e}")))?;
    let cfg = parse_config(FILE, &bytes)?;
    let tracker_path = artifacts::tracker_export(root);
    let tracker = fs::read_to_string(&tracker_path)
        .map_err(|e| unreadable(format!("{}: {e}", tracker_path.display())))?;
    let partners = match read_optional(&root.join(PARTNERS))? {
        Some(b) => parse_partners(PARTNERS, &b)?,
        None => Vec::new(),
    };
    let caps = capabilities::load(root).map_err(|e| Refusal {
        exit: e.exit,
        lines: vec![e.message],
    })?;
    let day0 = day0(root)?;
    let file = tracker_path.strip_prefix(root).map_or_else(
        |_| tracker_path.display().to_string(),
        |p| p.display().to_string(),
    );
    let model = build_as_of(
        &cfg,
        &Inputs {
            tracker_file: &file,
            tracker: &tracker,
            partners: &partners,
            capabilities: &caps,
            day0,
        },
        as_of,
    )?;
    Ok(simulate(&model, &cfg))
}

/// `xtask schedule [--root DIR] [--as-of YYYY-MM-DD] [--json]`: 0 with the report on stdout; 8 with refusal lines
/// (a missing or malformed constant, label, edge kind or partner row); 5 when an input cannot be read; 2 usage.
pub fn check_command(args: &[String]) -> u8 {
    let mut root = PathBuf::from(".");
    let mut as_of: Option<i64> = None;
    let mut json = false;
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--json" => json = true,
            "--root" => match it.next() {
                Some(v) => root = PathBuf::from(v),
                None => {
                    eprintln!("usage: xtask schedule [--root DIR] [--as-of YYYY-MM-DD] [--json]");
                    return 2;
                }
            },
            "--as-of" => match it.next().and_then(|v| CivilDate::parse(v)) {
                Some(d) => as_of = Some(d.days()),
                None => {
                    eprintln!("usage: xtask schedule [--root DIR] [--as-of YYYY-MM-DD] [--json]");
                    return 2;
                }
            },
            _ => {
                eprintln!("usage: xtask schedule [--root DIR] [--as-of YYYY-MM-DD] [--json]");
                return 2;
            }
        }
    }
    match report_as_of(&root, as_of) {
        Ok(r) => {
            if json {
                match p8::encode(&render_json(&r)) {
                    Ok(b) => println!("{}", String::from_utf8_lossy(&b)),
                    Err(e) => {
                        eprintln!("schedule: P-8 encoding failed: {e:?}");
                        return 5;
                    }
                }
            } else {
                print!("{}", render_text(&r));
            }
            0
        }
        Err(e) => {
            for l in &e.lines {
                eprintln!("{l}");
            }
            e.exit
        }
    }
}

#[cfg(test)]
mod tests;

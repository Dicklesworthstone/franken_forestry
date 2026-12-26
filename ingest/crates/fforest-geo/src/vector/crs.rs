//! Vector CRS evidence checks (`BD-135` Scope §5, `B3D-WP-04-63`).
//!
//! Compares source CRS evidence (GeoPackage `gpkg_spatial_ref_sys` or ESRI WKT1 `.prj`) against
//! the declared `FMT-DIALECT-1` EPSG code looked up via [`CrsRows`], requiring exact rational
//! equality of ellipsoid `a` and `1/f`, prime meridian, projection method, and every projection
//! parameter (zero float tolerance).

use std::collections::BTreeMap;

use fforest_core::refusal::{REF_132, Refusal};
use fforest_core::units::Ratio;

use super::model::CrsEvidence;

fn ref_132(locator: &str) -> Refusal {
    Refusal::at(REF_132, locator).expect("registered REF_132")
}

/// One registered CRS definition returned by `registries/crs.toml` (`BD-136`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CrsDef {
    pub code: String,
    pub ellipsoid_a: Ratio,
    pub ellipsoid_inv_f: Ratio,
    pub prime_meridian_deg: Ratio,
    /// Canonical EPSG projection method name (`None` for geographic CRS).
    pub projection_method: Option<String>,
    /// Canonical lower-case parameter name → exact rational parameter value (degrees or metres).
    pub params: BTreeMap<String, Ratio>,
}

/// Lookup bridge to `BD-136`'s `registries/crs.toml` rows and ESRI→EPSG method-name table.
pub trait CrsRows {
    fn row(&self, code: &str) -> Option<CrsDef>;
    fn esri_method(&self, name: &str) -> Option<String>;
}

/// Outcome of checking vector [`CrsEvidence`] against a declared CRS (`B3D-WP-04-63`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CrsCheck {
    Matched,
    DeclaredOnly,
}

/// Verify vector [`CrsEvidence`] against `declared` (`"EPSG:<n>"`) using `rows`.
///
/// Refuses `FFOREST-REF-132` (`UnregisteredCrs`, exit 3) on missing/unregistered declaration,
/// non-EPSG GeoPackage organization, GeoPackage id mismatch, unparseable `.prj`, or any rational
/// parameter discrepancy.
pub fn check_declared_crs(
    ev: &CrsEvidence,
    declared: &str,
    rows: &dyn CrsRows,
) -> Result<CrsCheck, Refusal> {
    if declared.trim().is_empty() {
        return Err(ref_132("geo.vector.crs.empty_declaration"));
    }
    let Some(def) = rows.row(declared) else {
        return Err(ref_132("geo.vector.crs.unregistered_declaration"));
    };

    match ev {
        CrsEvidence::None => Ok(CrsCheck::DeclaredOnly),
        CrsEvidence::GpkgSrs {
            organization,
            organization_coordsys_id,
            ..
        } => {
            if !organization.eq_ignore_ascii_case("EPSG") {
                return Err(ref_132("geo.vector.crs.gpkg_non_epsg_org"));
            }
            let Some(declared_num) = declared
                .strip_prefix("EPSG:")
                .and_then(|n| n.parse::<i32>().ok())
            else {
                return Err(ref_132("geo.vector.crs.declared_not_epsg"));
            };
            if *organization_coordsys_id != declared_num {
                return Err(ref_132("geo.vector.crs.gpkg_id_mismatch"));
            }
            Ok(CrsCheck::Matched)
        }
        CrsEvidence::Prj(wkt) => {
            let parsed = parse_esri_wkt1(wkt)?;
            if parsed.ellipsoid_a != def.ellipsoid_a {
                return Err(ref_132("geo.vector.crs.prj_ellipsoid_a_mismatch"));
            }
            if parsed.ellipsoid_inv_f != def.ellipsoid_inv_f {
                return Err(ref_132("geo.vector.crs.prj_ellipsoid_inv_f_mismatch"));
            }
            if parsed.prime_meridian_deg != def.prime_meridian_deg {
                return Err(ref_132("geo.vector.crs.prj_prime_meridian_mismatch"));
            }
            match (&def.projection_method, &parsed.esri_projection) {
                (None, None) => {
                    if !parsed.params.is_empty() || !def.params.is_empty() {
                        return Err(ref_132("geo.vector.crs.prj_unexpected_params"));
                    }
                }
                (Some(want_method), Some(esri_name)) => {
                    let mapped = rows
                        .esri_method(esri_name)
                        .ok_or_else(|| ref_132("geo.vector.crs.prj_unknown_method"))?;
                    if mapped != *want_method {
                        return Err(ref_132("geo.vector.crs.prj_method_mismatch"));
                    }
                    if parsed.params != def.params {
                        return Err(ref_132("geo.vector.crs.prj_params_mismatch"));
                    }
                }
                _ => return Err(ref_132("geo.vector.crs.prj_kind_mismatch")),
            }
            Ok(CrsCheck::Matched)
        }
    }
}

// ----------------------------------------------------------------------------- Exact rational WKT1 `.prj` parser

#[derive(Debug)]
struct ParsedPrj {
    ellipsoid_a: Ratio,
    ellipsoid_inv_f: Ratio,
    prime_meridian_deg: Ratio,
    esri_projection: Option<String>,
    params: BTreeMap<String, Ratio>,
}

#[derive(Debug)]
enum WktNode {
    Str(String),
    Num(String),
    Call(String, Vec<WktNode>),
}

struct Wkt1Lexer<'a> {
    src: &'a str,
    pos: usize,
}

impl<'a> Wkt1Lexer<'a> {
    fn new(src: &'a str) -> Self {
        Self { src, pos: 0 }
    }

    fn skip_ws(&mut self) {
        while let Some(&b) = self.src.as_bytes().get(self.pos) {
            if b.is_ascii_whitespace() {
                self.pos += 1;
            } else {
                break;
            }
        }
    }

    fn peek(&mut self) -> Option<u8> {
        self.skip_ws();
        self.src.as_bytes().get(self.pos).copied()
    }

    fn parse_node(&mut self) -> Result<WktNode, Refusal> {
        let Some(b) = self.peek() else {
            return Err(ref_132("geo.vector.crs.prj_eof"));
        };
        if b == b'"' {
            self.pos += 1;
            let start = self.pos;
            while let Some(&ch) = self.src.as_bytes().get(self.pos) {
                if ch == b'"' {
                    let s = self.src[start..self.pos].to_owned();
                    self.pos += 1;
                    return Ok(WktNode::Str(s));
                }
                self.pos += 1;
            }
            return Err(ref_132("geo.vector.crs.prj_unterminated_string"));
        }
        if b.is_ascii_digit() || matches!(b, b'+' | b'-' | b'.') {
            let start = self.pos;
            while let Some(&ch) = self.src.as_bytes().get(self.pos) {
                if ch.is_ascii_digit() || matches!(ch, b'+' | b'-' | b'.' | b'e' | b'E') {
                    self.pos += 1;
                } else {
                    break;
                }
            }
            return Ok(WktNode::Num(self.src[start..self.pos].to_owned()));
        }
        if b.is_ascii_alphabetic() || b == b'_' {
            let start = self.pos;
            while let Some(&ch) = self.src.as_bytes().get(self.pos) {
                if ch.is_ascii_alphanumeric() || ch == b'_' {
                    self.pos += 1;
                } else {
                    break;
                }
            }
            let name = self.src[start..self.pos].to_ascii_uppercase();
            if self.peek() != Some(b'[') {
                return Err(ref_132("geo.vector.crs.prj_expected_lbracket"));
            }
            self.pos += 1;
            let mut args = Vec::new();
            if self.peek() != Some(b']') {
                loop {
                    args.push(self.parse_node()?);
                    match self.peek() {
                        Some(b',') => self.pos += 1,
                        Some(b']') => break,
                        _ => return Err(ref_132("geo.vector.crs.prj_expected_delim")),
                    }
                }
            }
            self.pos += 1; // consume ']'
            return Ok(WktNode::Call(name, args));
        }
        Err(ref_132("geo.vector.crs.prj_unexpected_token"))
    }
}

/// Parse an exact decimal literal (e.g. `"298.257222101"`, `"-96.0"`, `"6378137"`) into a
/// reduced [`Ratio`] without going through IEEE-754 floating point.
pub fn parse_exact_decimal_ratio(s: &str) -> Result<Ratio, Refusal> {
    let t = s.trim();
    if t.is_empty() {
        return Err(ref_132("geo.vector.crs.prj_empty_number"));
    }
    let (neg, rest) = if let Some(r) = t.strip_prefix('-') {
        (true, r)
    } else if let Some(r) = t.strip_prefix('+') {
        (false, r)
    } else {
        (false, t)
    };
    if rest.is_empty() || rest.contains('e') || rest.contains('E') {
        return Err(ref_132("geo.vector.crs.prj_number_syntax"));
    }
    let (int_part, frac_part) = match rest.split_once('.') {
        Some((a, b)) => (a, b),
        None => (rest, ""),
    };
    if (int_part.is_empty() && frac_part.is_empty())
        || !int_part.bytes().all(|b| b.is_ascii_digit())
        || !frac_part.bytes().all(|b| b.is_ascii_digit())
    {
        return Err(ref_132("geo.vector.crs.prj_number_digits"));
    }
    let frac_trimmed = frac_part.trim_end_matches('0');
    let mut num: i128 = 0;
    for b in int_part.bytes().chain(frac_trimmed.bytes()) {
        num = num
            .checked_mul(10)
            .and_then(|v| v.checked_add(i128::from(b - b'0')))
            .ok_or_else(|| ref_132("geo.vector.crs.prj_number_overflow"))?;
    }
    let mut den: u128 = 1;
    for _ in 0..frac_trimmed.len() {
        den = den
            .checked_mul(10)
            .ok_or_else(|| ref_132("geo.vector.crs.prj_den_overflow"))?;
    }
    let g = gcd_u128(num.unsigned_abs(), den);
    let r_num = (num / (g as i128)) * if neg { -1 } else { 1 };
    let r_den = den / g;
    let num_i64 = i64::try_from(r_num).map_err(|_| ref_132("geo.vector.crs.prj_ratio_num_range"))?;
    let den_i64 = i64::try_from(r_den).map_err(|_| ref_132("geo.vector.crs.prj_ratio_den_range"))?;
    Ratio::new(num_i64, den_i64).map_err(|_| ref_132("geo.vector.crs.prj_ratio_build"))
}

fn gcd_u128(mut a: u128, mut b: u128) -> u128 {
    while b != 0 {
        let r = a % b;
        a = b;
        b = r;
    }
    if a == 0 { 1 } else { a }
}

fn parse_esri_wkt1(wkt: &str) -> Result<ParsedPrj, Refusal> {
    let mut lex = Wkt1Lexer::new(wkt);
    let root = lex.parse_node()?;
    lex.skip_ws();
    if lex.pos != wkt.len() {
        return Err(ref_132("geo.vector.crs.prj_trailing_text"));
    }

    let mut ellipsoid_a: Option<Ratio> = None;
    let mut ellipsoid_inv_f: Option<Ratio> = None;
    let mut prime_meridian_deg: Option<Ratio> = None;
    let mut esri_projection: Option<String> = None;
    let mut params: BTreeMap<String, Ratio> = BTreeMap::new();

    fn walk_geogcs(
        args: &[WktNode],
        a_out: &mut Option<Ratio>,
        invf_out: &mut Option<Ratio>,
        pm_out: &mut Option<Ratio>,
    ) -> Result<(), Refusal> {
        for node in args {
            if let WktNode::Call(tag, sub) = node {
                match tag.as_str() {
                    "DATUM" => {
                        for d_node in sub {
                            if let WktNode::Call(sp, sp_args) = d_node
                                && sp == "SPHEROID"
                            {
                                if sp_args.len() < 3 {
                                    return Err(ref_132("geo.vector.crs.prj_spheroid_arity"));
                                }
                                let WktNode::Num(ref a_s) = sp_args[1] else {
                                    return Err(ref_132("geo.vector.crs.prj_spheroid_a"));
                                };
                                let WktNode::Num(ref f_s) = sp_args[2] else {
                                    return Err(ref_132("geo.vector.crs.prj_spheroid_f"));
                                };
                                *a_out = Some(parse_exact_decimal_ratio(a_s)?);
                                *invf_out = Some(parse_exact_decimal_ratio(f_s)?);
                            }
                        }
                    }
                    "PRIMEM" => {
                        if sub.len() < 2 {
                            return Err(ref_132("geo.vector.crs.prj_primem_arity"));
                        }
                        let WktNode::Num(ref pm_s) = sub[1] else {
                            return Err(ref_132("geo.vector.crs.prj_primem_val"));
                        };
                        *pm_out = Some(parse_exact_decimal_ratio(pm_s)?);
                    }
                    _ => {}
                }
            }
        }
        Ok(())
    }

    match root {
        WktNode::Call(tag, args) if tag == "GEOGCS" => {
            walk_geogcs(&args, &mut ellipsoid_a, &mut ellipsoid_inv_f, &mut prime_meridian_deg)?;
        }
        WktNode::Call(tag, args) if tag == "PROJCS" => {
            for node in &args {
                if let WktNode::Call(sub_tag, sub_args) = node {
                    match sub_tag.as_str() {
                        "GEOGCS" => walk_geogcs(
                            sub_args,
                            &mut ellipsoid_a,
                            &mut ellipsoid_inv_f,
                            &mut prime_meridian_deg,
                        )?,
                        "PROJECTION" => {
                            let Some(WktNode::Str(p_name)) = sub_args.first() else {
                                return Err(ref_132("geo.vector.crs.prj_projection_name"));
                            };
                            esri_projection = Some(p_name.clone());
                        }
                        "PARAMETER" => {
                            if sub_args.len() != 2 {
                                return Err(ref_132("geo.vector.crs.prj_param_arity"));
                            }
                            let (WktNode::Str(k), WktNode::Num(v)) = (&sub_args[0], &sub_args[1])
                            else {
                                return Err(ref_132("geo.vector.crs.prj_param_types"));
                            };
                            let key = k.to_ascii_lowercase();
                            if params.insert(key, parse_exact_decimal_ratio(v)?).is_some() {
                                return Err(ref_132("geo.vector.crs.prj_duplicate_param"));
                            }
                        }
                        _ => {}
                    }
                }
            }
            if esri_projection.is_none() {
                return Err(ref_132("geo.vector.crs.prj_missing_projection"));
            }
        }
        _ => return Err(ref_132("geo.vector.crs.prj_root_not_cs")),
    }

    Ok(ParsedPrj {
        ellipsoid_a: ellipsoid_a.ok_or_else(|| ref_132("geo.vector.crs.prj_missing_spheroid"))?,
        ellipsoid_inv_f: ellipsoid_inv_f
            .ok_or_else(|| ref_132("geo.vector.crs.prj_missing_inv_f"))?,
        prime_meridian_deg: prime_meridian_deg
            .ok_or_else(|| ref_132("geo.vector.crs.prj_missing_primem"))?,
        esri_projection,
        params,
    })
}

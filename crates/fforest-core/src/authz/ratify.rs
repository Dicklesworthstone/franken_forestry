//! §28.6 S0 ratification wire (`FMT-RATIFY-1`) and plan-line references (BD-813).
//!
//! This S0 module holds no signing or verification keys and exposes no signing or
//! verification APIs (INV-P1; LEAD DECISION B3D-LEAD-06). `HumanRoot` values are
//! decode-only at S0 and minted only inside the M2 authority crates (`fforest-authd`).
//!
//! ## No-signing compile-fail guards
//!
//! `HumanRoot` has no public constructor taking a signature:
//!
//! ```compile_fail
//! use fforest_core::authz::{AnchoredTime, HumanRoot, Signature};
//! use fforest_core::ids::{CanonicalTermsDigest, Digest32, HumanId, KeyId};
//! use fforest_core::time::ForestTime;
//! let _ = HumanRoot::new(
//!     HumanId::new("alice").unwrap(),
//!     KeyId(Digest32([1; 32])),
//!     CanonicalTermsDigest(Digest32([2; 32])),
//!     Signature([3; 64]),
//!     AnchoredTime { at: ForestTime::EPOCH, witness: None },
//! );
//! ```
//!
//! Neither `sign` nor `verify` exists in `fforest_core::authz`:
//!
//! ```compile_fail
//! let _ = fforest_core::authz::sign;
//! ```
//!
//! ```compile_fail
//! let _ = fforest_core::authz::verify;
//! ```

use std::fmt;

use crate::canonical::{
    Canonical, Error as P8Error, Value, hex_bytes, obj, read_hex_bytes, require_fields, to_bytes,
};
use crate::ids::{
    CanonicalTermsDigest, Digest32, HumanId, IdError, KeyId, PlanLineId, parse_uint, valid_key,
};
use crate::time::ForestTime;

/// Domain separation context for `Ratification` (`FMT-RATIFY-1`).
pub const FMT_RATIFY_DOMAIN: &str = "FMT-RATIFY-1";
/// Domain separation context for standalone `PlanLineRef` digests (B3D-WP-01b-27).
pub const FMT_RATIFY_PLAN_LINE_DOMAIN: &str = "FMT-RATIFY-1/plan-line";

/// Content digest of a §26 `PlanOfRecord`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PlanDigest(pub Digest32);

impl PlanDigest {
    pub fn to_hex(self) -> String {
        self.0.to_hex()
    }

    pub fn from_hex_full(s: &str) -> Result<Self, IdError> {
        Digest32::from_hex_full(s).map(Self)
    }
}

impl Canonical for PlanDigest {
    fn to_value(&self) -> Value {
        self.0.to_value()
    }

    fn from_value(value: &Value) -> Result<Self, P8Error> {
        Digest32::from_value(value).map(Self)
    }
}

/// Detached 64-byte asymmetric signature wire container (Ed25519 design pending OPEN-AUTH-1).
///
/// Key-free wire data only; S0 never signs or verifies.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Signature(pub [u8; 64]);

impl Signature {
    pub fn to_hex(&self) -> String {
        const HEX: &[u8; 16] = b"0123456789abcdef";
        let mut out = String::with_capacity(128);
        for &b in &self.0 {
            out.push(HEX[(b >> 4) as usize] as char);
            out.push(HEX[(b & 15) as usize] as char);
        }
        out
    }
}

impl Canonical for Signature {
    fn to_value(&self) -> Value {
        hex_bytes(&self.0)
    }

    fn from_value(value: &Value) -> Result<Self, P8Error> {
        let bytes = read_hex_bytes(value)?;
        let arr: [u8; 64] = bytes
            .try_into()
            .map_err(|_| P8Error::new(0, "Signature must be 64 bytes (128 lowercase hex chars)"))?;
        Ok(Self(arr))
    }
}

/// Timestamp paired with an optional ledger witness digest (§28.6).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct AnchoredTime {
    pub at: ForestTime,
    pub witness: Option<Digest32>,
}

impl Canonical for AnchoredTime {
    fn to_value(&self) -> Value {
        obj([
            ("at", self.at.to_value()),
            ("witness", self.witness.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, P8Error> {
        require_fields(value, &["at", "witness"])?;
        let at = ForestTime::from_value(value.get("at").expect("at"))?;
        let witness = Option::<Digest32>::from_value(value.get("witness").expect("witness"))?;
        Ok(Self { at, witness })
    }
}

/// Human cryptographic approval root (§28.6; minted only in `fforest-authd`).
///
/// S0 is strictly decode-only: there is no public constructor accepting a [`Signature`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HumanRoot {
    signer: HumanId,
    key: KeyId,
    terms: CanonicalTermsDigest,
    sig: Signature,
    at: AnchoredTime,
}

impl HumanRoot {
    pub fn signer(&self) -> &HumanId {
        &self.signer
    }

    pub fn key(&self) -> KeyId {
        self.key
    }

    pub fn terms(&self) -> CanonicalTermsDigest {
        self.terms
    }

    pub fn sig(&self) -> &Signature {
        &self.sig
    }

    pub fn at(&self) -> AnchoredTime {
        self.at
    }

    #[cfg(test)]
    pub(crate) fn fixture(
        signer: HumanId,
        key: KeyId,
        terms: CanonicalTermsDigest,
        sig: Signature,
        at: AnchoredTime,
    ) -> Self {
        Self {
            signer,
            key,
            terms,
            sig,
            at,
        }
    }
}

impl Canonical for HumanRoot {
    fn to_value(&self) -> Value {
        obj([
            ("at", self.at.to_value()),
            ("key", self.key.to_value()),
            ("sig", self.sig.to_value()),
            ("signer", self.signer.to_value()),
            ("terms", self.terms.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, P8Error> {
        require_fields(value, &["at", "key", "sig", "signer", "terms"])?;
        Ok(Self {
            at: AnchoredTime::from_value(value.get("at").expect("at"))?,
            key: KeyId::from_value(value.get("key").expect("key"))?,
            sig: Signature::from_value(value.get("sig").expect("sig"))?,
            signer: HumanId::from_value(value.get("signer").expect("signer"))?,
            terms: CanonicalTermsDigest::from_value(value.get("terms").expect("terms"))?,
        })
    }
}

fn validate_plan_line_id(line: &str) -> Result<(), IdError> {
    if !valid_key(line) || line.contains('@') || line.contains('#') {
        return Err(IdError::BadGrammar {
            kind: "PlanLineRef".into(),
        });
    }
    Ok(())
}

/// Reference to one line of a versioned `PlanOfRecord` (§28.6, B3D-WP-01b-27).
///
/// CLI form: `<64-hex plan digest>@<canonical u32 version>#<line>`.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PlanLineRef {
    pub plan: PlanDigest,
    pub version: u32,
    pub line: PlanLineId,
}

impl PlanLineRef {
    pub fn new(plan: PlanDigest, version: u32, line: PlanLineId) -> Result<Self, IdError> {
        validate_plan_line_id(line.as_str())?;
        Ok(Self {
            plan,
            version,
            line,
        })
    }

    /// Parse the full-hex CLI form `<plan>@<v>#<line>`; any malformed form refuses 110.
    pub fn parse_cli(input: &str) -> Result<Self, IdError> {
        let Some((plan_str, rest)) = input.split_once('@') else {
            return Err(IdError::BadGrammar {
                kind: "PlanLineRef".into(),
            });
        };
        let Some((ver_str, line_str)) = rest.split_once('#') else {
            return Err(IdError::BadGrammar {
                kind: "PlanLineRef".into(),
            });
        };
        let plan = PlanDigest::from_hex_full(plan_str)?;
        let version = parse_uint(ver_str)?;
        validate_plan_line_id(line_str)?;
        let line = PlanLineId::new(line_str)?;
        Ok(Self {
            plan,
            version,
            line,
        })
    }

    /// Render the canonical CLI form `<plan>@<v>#<line>`.
    pub fn render_cli(&self) -> String {
        format!("{}@{}#{}", self.plan.to_hex(), self.version, self.line.as_str())
    }

    /// Standalone `PlanLineRef` digest (`derive_key("FMT-RATIFY-1/plan-line")`, B3D-WP-01b-27).
    pub fn digest(&self) -> Result<Digest32, P8Error> {
        let bytes = to_bytes(self)?;
        Ok(Digest32::derive(FMT_RATIFY_PLAN_LINE_DOMAIN, &bytes))
    }
}

impl fmt::Display for PlanLineRef {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.render_cli())
    }
}

impl Canonical for PlanLineRef {
    fn to_value(&self) -> Value {
        obj([
            ("line", self.line.to_value()),
            ("plan", self.plan.to_value()),
            ("version", self.version.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, P8Error> {
        require_fields(value, &["line", "plan", "version"])?;
        let line = PlanLineId::from_value(value.get("line").expect("line"))?;
        if validate_plan_line_id(line.as_str()).is_err() {
            return Err(P8Error::new(
                0,
                "PlanLineId in PlanLineRef must not contain '@' or '#'",
            ));
        }
        Ok(Self {
            line,
            plan: PlanDigest::from_value(value.get("plan").expect("plan"))?,
            version: u32::from_value(value.get("version").expect("version"))?,
        })
    }
}

/// Ratification wire record (`FMT-RATIFY-1`, §28.6).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ratification {
    pub plan: PlanDigest,
    pub version: u32,
    pub roots: Vec<HumanRoot>,
    pub at: AnchoredTime,
}

impl Ratification {
    /// Content digest under `derive_key("FMT-RATIFY-1")`.
    pub fn digest(&self) -> Result<Digest32, P8Error> {
        let bytes = to_bytes(self)?;
        Ok(Digest32::derive(FMT_RATIFY_DOMAIN, &bytes))
    }
}

impl Canonical for Ratification {
    fn to_value(&self) -> Value {
        obj([
            ("at", self.at.to_value()),
            ("plan", self.plan.to_value()),
            ("roots", self.roots.to_value()),
            ("version", self.version.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, P8Error> {
        require_fields(value, &["at", "plan", "roots", "version"])?;
        Ok(Self {
            at: AnchoredTime::from_value(value.get("at").expect("at"))?,
            plan: PlanDigest::from_value(value.get("plan").expect("plan"))?,
            roots: Vec::<HumanRoot>::from_value(value.get("roots").expect("roots"))?,
            version: u32::from_value(value.get("version").expect("version"))?,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::canonical::from_bytes;
    use crate::refusal::RefusalCode;

    fn sample_root(tag: u8, witness: Option<Digest32>) -> HumanRoot {
        HumanRoot::fixture(
            HumanId::new(format!("signer-{tag}")).unwrap(),
            KeyId(Digest32([tag; 32])),
            CanonicalTermsDigest(Digest32([tag.wrapping_add(1); 32])),
            Signature([tag.wrapping_add(2); 64]),
            AnchoredTime {
                at: ForestTime::from_micros(1_735_689_600_000_000 + i64::from(tag)),
                witness,
            },
        )
    }

    fn sample_ratification(witness: Option<Digest32>) -> Ratification {
        Ratification {
            plan: PlanDigest(Digest32([0xaa; 32])),
            version: 3,
            roots: vec![sample_root(0x10, None), sample_root(0x20, witness)],
            at: AnchoredTime {
                at: ForestTime::from_micros(1_735_689_600_000_000),
                witness,
            },
        }
    }

    #[test]
    fn ratification_golden() {
        let r_null = sample_ratification(None);
        let b_null = to_bytes(&r_null).unwrap();
        assert_eq!(from_bytes::<Ratification>(&b_null).unwrap(), r_null);
        assert!(String::from_utf8_lossy(&b_null).contains("\"witness\":null"));
        let d_null = r_null.digest().unwrap();

        let r_wit = sample_ratification(Some(Digest32([0xee; 32])));
        let b_wit = to_bytes(&r_wit).unwrap();
        assert_eq!(from_bytes::<Ratification>(&b_wit).unwrap(), r_wit);
        assert!(String::from_utf8_lossy(&b_wit).contains(&"ee".repeat(32)));
        let d_wit = r_wit.digest().unwrap();

        assert_ne!(b_null, b_wit);
        assert_ne!(d_null, d_wit);
        assert_eq!(d_null, Digest32::derive("FMT-RATIFY-1", &b_null));
        assert_eq!(d_wit, Digest32::derive("FMT-RATIFY-1", &b_wit));
    }

    #[test]
    fn digest_changes_with_plan() {
        let a = sample_ratification(None);
        let mut b = a.clone();
        b.plan = PlanDigest(Digest32([0xab; 32]));
        assert_ne!(a.digest().unwrap(), b.digest().unwrap());
    }

    #[test]
    fn digest_changes_with_version() {
        let a = sample_ratification(None);
        let mut b = a.clone();
        b.version = 4;
        assert_ne!(a.digest().unwrap(), b.digest().unwrap());
    }

    #[test]
    fn digest_changes_with_roots() {
        let a = sample_ratification(None);
        let mut b = a.clone();
        b.roots.reverse();
        assert_ne!(to_bytes(&a).unwrap(), to_bytes(&b).unwrap());
        assert_ne!(a.digest().unwrap(), b.digest().unwrap());
    }

    #[test]
    fn plan_line_ref_digest_golden() {
        let hex = "11".repeat(32);
        let cli = format!("{hex}@3#L-0007");
        let plr = PlanLineRef::parse_cli(&cli).unwrap();
        assert_eq!(plr.render_cli(), cli);
        let bytes = to_bytes(&plr).unwrap();
        let want_json = format!("{{\"line\":\"L-0007\",\"plan\":\"{hex}\",\"version\":3}}");
        assert_eq!(String::from_utf8(bytes.clone()).unwrap(), want_json);
        assert_eq!(from_bytes::<PlanLineRef>(&bytes).unwrap(), plr);
        assert_eq!(
            plr.digest().unwrap(),
            Digest32::derive("FMT-RATIFY-1/plan-line", &bytes)
        );
    }

    #[test]
    fn plan_line_ref_digest_changes_with_plan() {
        let a = PlanLineRef::parse_cli(&format!("{}@3#L-0007", "11".repeat(32))).unwrap();
        let b = PlanLineRef::parse_cli(&format!("{}@3#L-0007", "22".repeat(32))).unwrap();
        assert_ne!(a.digest().unwrap(), b.digest().unwrap());
    }

    #[test]
    fn plan_line_ref_digest_changes_with_version() {
        let a = PlanLineRef::parse_cli(&format!("{}@3#L-0007", "11".repeat(32))).unwrap();
        let b = PlanLineRef::parse_cli(&format!("{}@4#L-0007", "11".repeat(32))).unwrap();
        assert_ne!(a.digest().unwrap(), b.digest().unwrap());
    }

    #[test]
    fn plan_line_ref_digest_changes_with_line() {
        let a = PlanLineRef::parse_cli(&format!("{}@3#L-0007", "11".repeat(32))).unwrap();
        let b = PlanLineRef::parse_cli(&format!("{}@3#L-0008", "11".repeat(32))).unwrap();
        assert_ne!(a.digest().unwrap(), b.digest().unwrap());
    }

    #[test]
    fn plan_line_ref_context_distinct() {
        let plr = PlanLineRef::parse_cli(&format!("{}@3#L-0007", "11".repeat(32))).unwrap();
        let bytes = to_bytes(&plr).unwrap();
        assert_ne!(
            Digest32::derive(FMT_RATIFY_DOMAIN, &bytes),
            Digest32::derive(FMT_RATIFY_PLAN_LINE_DOMAIN, &bytes)
        );
    }

    #[test]
    fn human_root_roundtrip() {
        let root = sample_root(0x42, Some(Digest32([0x99; 32])));
        let bytes = to_bytes(&root).unwrap();
        let text = String::from_utf8(bytes.clone()).unwrap();
        assert!(text.contains(&root.sig().to_hex()));
        assert_eq!(root.sig().to_hex().len(), 128);
        assert_eq!(from_bytes::<HumanRoot>(&bytes).unwrap(), root);
    }

    #[test]
    fn anchored_time_roundtrip() {
        for wit in [None, Some(Digest32([0x5a; 32]))] {
            let at = AnchoredTime {
                at: ForestTime::from_micros(-123_456),
                witness: wit,
            };
            let bytes = to_bytes(&at).unwrap();
            assert_eq!(from_bytes::<AnchoredTime>(&bytes).unwrap(), at);
        }
    }

    #[test]
    fn cli_form_parse_render() {
        let hex = "ab".repeat(32);
        let ok = format!("{hex}@3#L-0007");
        let parsed = PlanLineRef::parse_cli(&ok).unwrap();
        assert_eq!(parsed.render_cli(), ok);
        assert_eq!(parsed.to_string(), ok);

        for bad in [
            format!("{hex}@03#L-0007"),
            format!("{hex}@-1#L-0007"),
            format!("{hex}@4294967296#L-0007"),
            format!("{hex}@3L-0007"),
            format!("{hex}@3#"),
            format!("{hex}@3#L-\n0007"),
            format!("{hex}@3#L@0007"),
            format!("{hex}@3#L#0007"),
            "short@3#L-0007".to_owned(),
        ] {
            let err = PlanLineRef::parse_cli(&bad).unwrap_err();
            assert_eq!(err.code(), RefusalCode(110), "expected 110 for {bad:?}");
        }
    }

    #[test]
    fn no_key_dependency() {
        const MANIFEST: &str = include_str!("../../Cargo.toml");
        for forbidden in ["ed25519", "ring", "rsa", "signature", "secp256k1"] {
            assert!(
                !MANIFEST.contains(forbidden),
                "fforest-core must hold no signing crate ({forbidden})"
            );
        }
    }

    #[test]
    fn ratify_props_roundtrip_distinct_and_order_sensitive() {
        let mut s = 0x5eed_0813_cafe_u64;
        fn next(st: &mut u64) -> u64 {
            *st ^= *st << 13;
            *st ^= *st >> 7;
            *st ^= *st << 17;
            *st
        }
        let mut seen = std::collections::BTreeSet::new();
        for i in 0..200u32 {
            let p_byte = (next(&mut s) & 0xff) as u8;
            let r1 = sample_root(p_byte, None);
            let r2 = sample_root(p_byte.wrapping_add(1), Some(Digest32([p_byte; 32])));
            let rat = Ratification {
                plan: PlanDigest(Digest32([p_byte; 32])),
                version: i,
                roots: vec![r1.clone(), r2.clone()],
                at: AnchoredTime {
                    at: ForestTime::from_micros(i64::from(i) * 1_000_000),
                    witness: (i % 2 == 0).then_some(Digest32([p_byte; 32])),
                },
            };
            let bytes = to_bytes(&rat).unwrap();
            assert_eq!(from_bytes::<Ratification>(&bytes).unwrap(), rat);
            let dig = rat.digest().unwrap();
            assert!(seen.insert(dig), "duplicate digest at iter {i}");

            let mut swapped = rat.clone();
            swapped.roots = vec![r2, r1];
            assert_ne!(to_bytes(&swapped).unwrap(), bytes);
            assert_ne!(swapped.digest().unwrap(), dig);
        }
    }
}

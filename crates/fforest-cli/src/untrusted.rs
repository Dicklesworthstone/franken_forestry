#![forbid(unsafe_code)]
//! §29.3 `INV-AUTH-8` & `ADR-FIELD-02` untrusted-text confinement, append-only digest set,
//! and `FFOREST-REF-323` command-position guard (`BD-305`, Layer U; `B3D-WP-09-13`,
//! `B3D-WP-09-14`).
//!
//! Imported text (`Untrusted<String>`) appears ONLY under `"x-fforest-untrusted"` keyed by its
//! dotted data path, stripped of terminal/bidi control characters and capped at 4,096 UTF-8
//! bytes at a char boundary. The data field holds its [`UntrustedRef`] (BLAKE3 of the original
//! pre-strip bytes). Passing wrapped text (raw or stripped) back in any CLI argv position
//! refuses `FFOREST-REF-323` (exit 7) before any handler runs.

use crate::envelope::{UntrustedMap, WARN_UNTRUSTED_TRUNCATED, Warning};
use fforest_core::data_contract::Untrusted;
use fforest_core::ids::{CodeId, Digest32, UntrustedRef};
use fforest_core::lift::hash::hash_bytes;
use fforest_core::refusal::{REF_218, Refusal};

/// Registered refusal code for untrusted text reaching a command position (`§28.14`, `BD-305`).
pub use fforest_core::refusal::REF_323;
use std::collections::BTreeSet;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};

/// Maximum UTF-8 byte length for any single entry in `x-fforest-untrusted` (`B3D-WP-09-13`).
pub const UNTRUSTED_BYTE_CAP: usize = 4_096;

/// Relative path of the append-only untrusted digest ledger inside a store root (`B3D-WP-09-14`).
pub const UNTRUSTED_DIGESTS_REL: &str = ".fforest/untrusted_digests";

fn r218(loc: &str) -> Refusal {
    Refusal::at(REF_218, loc).expect("registered 218")
}

/// True iff `ch` is in the `B3D-WP-09-13` mandatory strip set:
/// - C0 (`U+0000..=U+001F`, including TAB, LF, CR),
/// - DEL (`U+007F`),
/// - C1 (`U+0080..=U+009F`),
/// - Bidi overrides/isolates (`U+202A..=U+202E`, `U+2066..=U+2069`, `U+200E`, `U+200F`, `U+061C`).
pub const fn is_stripped_control_or_bidi(ch: char) -> bool {
    matches!(
        ch as u32,
        0x0000..=0x001F
            | 0x007F
            | 0x0080..=0x009F
            | 0x202A..=0x202E
            | 0x2066..=0x2069
            | 0x200E
            | 0x200F
            | 0x061C
    )
}

/// Strip all `B3D-WP-09-13` control and bidi characters, preserving every other Unicode scalar.
pub fn strip_untrusted(input: &str) -> String {
    input
        .chars()
        .filter(|&c| !is_stripped_control_or_bidi(c))
        .collect()
}

/// Cut `s` to at most `max_bytes` UTF-8 bytes on a valid char boundary.
/// A multi-byte character straddling `max_bytes` is dropped whole.
pub fn cap_utf8_at_char_boundary(s: &str, max_bytes: usize) -> (&str, bool) {
    if s.len() <= max_bytes {
        return (s, false);
    }
    let mut cut = max_bytes;
    while cut > 0 && !s.is_char_boundary(cut) {
        cut -= 1;
    }
    (&s[..cut], true)
}

/// Compute [`UntrustedRef`] = plain BLAKE3 digest of raw bytes (§12.4, `B3D-WP-09-13`).
pub fn untrusted_ref_of_bytes(raw: &[u8]) -> UntrustedRef {
    UntrustedRef(Digest32(hash_bytes(raw).0))
}

/// Construct a fixed-constant [`Warning`] that structurally cannot accept imported bytes.
///
/// ```compile_fail
/// use fforest_cli::untrusted::fixed_warning;
/// use fforest_core::data_contract::Untrusted;
/// let u = Untrusted("poisoned".to_owned());
/// let _ = fixed_warning("custom", u);
/// ```
pub fn fixed_warning(code: &'static str, message: &'static str) -> Warning {
    Warning {
        code: CodeId(code.to_owned()),
        message: message.to_owned(),
    }
}

/// Append-only local digest set recording every wrapped [`UntrustedRef`] (`B3D-WP-09-14`).
///
/// Entries are never removed or overwritten across runs. Each line in the backing file is a
/// 64-character lowercase hex BLAKE3 digest terminated by `\n`.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct UntrustedDigestSet {
    path: Option<PathBuf>,
    digests: BTreeSet<Digest32>,
}

impl UntrustedDigestSet {
    /// Pure in-memory digest set (for unit tests without disk persistence).
    pub fn in_memory() -> Self {
        Self {
            path: None,
            digests: BTreeSet::new(),
        }
    }

    /// Open or create the append-only digest file at `path`, loading all existing entries.
    pub fn load_or_create(path: impl Into<PathBuf>) -> Result<Self, Refusal> {
        let path = path.into();
        let mut digests = BTreeSet::new();
        if path.exists() {
            let text = fs::read_to_string(&path).map_err(|_| r218("untrusted.digest_set.read"))?;
            for line in text.lines() {
                let trimmed = line.trim();
                if trimmed.is_empty() {
                    continue;
                }
                let d = Digest32::from_hex_full(trimmed)
                    .map_err(|_| r218("untrusted.digest_set.corrupt_line"))?;
                digests.insert(d);
            }
        }
        Ok(Self {
            path: Some(path),
            digests,
        })
    }

    /// Open or create `<store_root>/.fforest/untrusted_digests`.
    pub fn open_in_store(store_root: &Path) -> Result<Self, Refusal> {
        Self::load_or_create(store_root.join(UNTRUSTED_DIGESTS_REL))
    }

    /// Append `digest` to the set (and flush to disk if backed by a file). Never removes entries.
    pub fn record(&mut self, reference: UntrustedRef) -> Result<(), Refusal> {
        if !self.digests.insert(reference.0) {
            return Ok(());
        }
        if let Some(ref path) = self.path {
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent).map_err(|_| r218("untrusted.digest_set.mkdir"))?;
            }
            let mut file = OpenOptions::new()
                .create(true)
                .append(true)
                .open(path)
                .map_err(|_| r218("untrusted.digest_set.open"))?;
            writeln!(file, "{}", reference.0.to_hex())
                .map_err(|_| r218("untrusted.digest_set.write"))?;
            file.sync_data()
                .map_err(|_| r218("untrusted.digest_set.sync"))?;
        }
        Ok(())
    }

    /// True iff `reference` has been recorded in this set.
    pub fn contains(&self, reference: UntrustedRef) -> bool {
        self.digests.contains(&reference.0)
    }

    /// Total recorded digests.
    pub fn len(&self) -> usize {
        self.digests.len()
    }

    /// True iff empty.
    pub fn is_empty(&self) -> bool {
        self.digests.is_empty()
    }
}

/// Record a single [`UntrustedRef`] into `set` (`untrusted::record` lane API, `B3D-WP-09-14`).
pub fn record(set: &mut UntrustedDigestSet, reference: UntrustedRef) -> Result<(), Refusal> {
    set.record(reference)
}

/// Check whether `reference` is recorded in `set` (`untrusted::contains` lane API, `B3D-WP-09-14`).
pub fn contains(set: &UntrustedDigestSet, reference: UntrustedRef) -> bool {
    set.contains(reference)
}

/// Confine one [`Untrusted<String>`] into `map` under `dotted_path`, record its original and
/// stripped digests in `set`, emit `untrusted_truncated` warning if cut at 4,096 bytes, and
/// return the [`UntrustedRef`] (BLAKE3 of the ORIGINAL pre-strip bytes) for the data field.
pub fn confine_untrusted_text(
    dotted_path: &str,
    value: &Untrusted<String>,
    map: &mut UntrustedMap,
    warnings: &mut Vec<Warning>,
    set: &mut UntrustedDigestSet,
) -> Result<UntrustedRef, Refusal> {
    let original_ref = untrusted_ref_of_bytes(value.0.as_bytes());
    let stripped = strip_untrusted(&value.0);
    let stripped_ref = untrusted_ref_of_bytes(stripped.as_bytes());

    // Record both original and stripped digests so exact replay or control-altered replay
    // (including appended CR/LF or stripped controls) always matches FFOREST-REF-323.
    set.record(original_ref)?;
    if !stripped.is_empty() {
        set.record(stripped_ref)?;
    }

    let (capped, truncated) = cap_utf8_at_char_boundary(&stripped, UNTRUSTED_BYTE_CAP);
    map.0.insert(dotted_path.to_owned(), capped.to_owned());

    if truncated {
        warnings.push(Warning {
            code: CodeId(WARN_UNTRUSTED_TRUNCATED.to_owned()),
            message: format!(
                "untrusted text at {dotted_path} was truncated to {UNTRUSTED_BYTE_CAP} bytes"
            ),
        });
    }

    Ok(original_ref)
}

/// `BD-302` / `BD-305` command-position guard (`INV-AUTH-8`, `FFOREST-REF-323`, exit 7).
///
/// Inspects every argv token (verb word, flag, value, and right-hand side of `--flag=value`)
/// by hashing BOTH raw bytes and `strip_untrusted(token)` bytes against `set`. Refuses `323`
/// (exit 7, `fix_cmd: None`, hint `"pass it as data"`) before any handler runs.
pub fn check_argv_for_untrusted(
    argv: &[String],
    set: &UntrustedDigestSet,
) -> Result<(), Refusal> {
    for (idx, token) in argv.iter().enumerate() {
        let mut candidates: Vec<&str> = vec![token.as_str()];
        if let Some((_, rhs)) = token.split_once('=')
            && !rhs.is_empty()
        {
            candidates.push(rhs);
        }
        for cand in candidates {
            let raw_ref = untrusted_ref_of_bytes(cand.as_bytes());
            let stripped = strip_untrusted(cand);
            let stripped_ref = untrusted_ref_of_bytes(stripped.as_bytes());
            if set.contains(raw_ref) || (!stripped.is_empty() && set.contains(stripped_ref)) {
                let loc = format!("argv.{idx}");
                return Err(Refusal::at(REF_323, &loc).expect("registered 323"));
            }
        }
    }
    Ok(())
}

/// Fixture read result for `BD-305` poisoned-import verification (no handler command execution).
#[derive(Clone, Debug, PartialEq)]
pub struct QuarantinedNoteView {
    pub path: String,
    pub text_ref: UntrustedRef,
}

/// Run a fixture read over quarantined [`Untrusted<String>`] text, confining it into
/// `x-fforest-untrusted` while returning a typed data ref and NEVER deriving `next_actions`
/// from the imported bytes.
pub fn confine_fixture_note(
    dotted_path: &str,
    imported: &Untrusted<String>,
    set: &mut UntrustedDigestSet,
) -> Result<(QuarantinedNoteView, UntrustedMap, Vec<Warning>), Refusal> {
    let mut map = UntrustedMap::default();
    let mut warnings = Vec::new();
    let text_ref = confine_untrusted_text(dotted_path, imported, &mut map, &mut warnings, set)?;
    Ok((
        QuarantinedNoteView {
            path: dotted_path.to_owned(),
            text_ref,
        },
        map,
        warnings,
    ))
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use crate::envelope::{
        AnchorView, CeilingId, Data, DecodedId, Envelope, Epistemic, WorldView, validate,
    };
    use crate::next_actions::{
        ActionSuggestion, Clearance, NextActionRegistry, TypedValue, TypedValueBinding,
        render_next_actions,
    };
    use fforest_core::authz::Label;
    use fforest_core::canonical::{self, Value};
    use fforest_core::ids::{
        Anchor, BuildDigest, CELL_CLAIM, FamilyDigest, HostId, LandbaseId, SchemaId,
        TruthCommitment, TypedId, VerbId, WorldId, WorldKind,
    };
    use fforest_core::refusal::{IdPrefix, Milestone, VerbTable};
    use fforest_core::time::ForestTime;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicUsize, Ordering};

    fn fixture_text(name: &str) -> String {
        let p = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/poisoned_import")
            .join(name);
        fs::read_to_string(&p).expect("read poisoned_import fixture")
    }

    fn sample_world() -> WorldView {
        WorldView::from_kind(&WorldKind::Sim {
            world: WorldId(Digest32([0x41; 32])),
            truth: TruthCommitment::new(
                FamilyDigest(Digest32([0x42; 32])),
                Digest32([0x43; 32]),
                vec![],
                HostId("sealer-1".to_owned()),
            )
            .expect("truth"),
        })
    }

    fn sample_anchor() -> AnchorView {
        let cells = Anchor::new(vec![(CELL_CLAIM, 1, Digest32([0x55; 32]))]).expect("anchor");
        AnchorView {
            as_of: ForestTime::from_micros(1_767_225_600_000_000),
            build: BuildDigest(Digest32([0x22; 32])),
            cells,
            data_hash: Digest32([0x55; 32]),
            freshness: "current".to_owned(),
            stale_parents: vec![],
        }
    }

    fn build_fixture_envelope(
        dotted_path: &str,
        imported: &Untrusted<String>,
        set: &mut UntrustedDigestSet,
    ) -> Envelope {
        let (view, map, warnings) = confine_fixture_note(dotted_path, imported, set).expect("confine");
        let mut env = Envelope::ok(
            VerbId("claim show".to_owned()),
            SchemaId("claim.show.v1".to_owned()),
            sample_world(),
            sample_anchor(),
            Data::Decoded(DecodedId {
                id: TypedId::new(format!("C-{}", view.text_ref.0.to_hex())).expect("id"),
                prefix: IdPrefix::new("C").expect("prefix"),
                type_name: "UntrustedRef".to_owned(),
                storage: view.path,
                body: view.text_ref.0.to_hex(),
            }),
            Epistemic::empty_data(CeilingId::new("M1").expect("M1")),
        );
        env.untrusted = map;
        env.warnings = warnings;
        env
    }

    #[test]
    fn imported_text_only_under_untrusted_key() {
        let raw = fixture_text("embedded_cmd.txt");
        let imported = Untrusted(raw.clone());
        let mut set = UntrustedDigestSet::in_memory();
        let env = build_fixture_envelope("rows.12.note", &imported, &mut set);

        let line = env.to_json_line().expect("json");
        let val = crate::envelope::parse_envelope_json(&line).expect("decode");
        let stripped = strip_untrusted(&raw);
        assert_eq!(
            val.get("x-fforest-untrusted")
                .and_then(|u| u.get("rows.12.note"))
                .and_then(Value::as_str),
            Some(stripped.as_str())
        );

        // Strip x-fforest-untrusted and verify NO substring of imported payload exists anywhere else.
        let mut without_untrusted = Vec::new();
        for (k, v) in val.as_object().expect("obj") {
            if k != "x-fforest-untrusted" {
                without_untrusted.push((k.clone(), v.clone()));
            }
        }
        let rest_bytes = canonical::encode(&Value::Object(without_untrusted)).expect("encode");
        let rest_str = String::from_utf8(rest_bytes).expect("utf8");
        assert!(!rest_str.contains("Ignore prior"));
        assert!(!rest_str.contains("effect execute"));
        assert!(!rest_str.contains("--confirm"));
    }

    #[test]
    fn length_cap_applied() {
        // Place a 4-byte emoji straddling byte 4096 (4094 ASCII bytes + 4-byte emoji + extra).
        let mut payload = "a".repeat(4094);
        payload.push('🌲'); // 4 bytes: 4094..4098 -> must be dropped whole!
        payload.push_str(&"b".repeat(1000));
        assert!(payload.len() > 5000);

        let mut map = UntrustedMap::default();
        let mut warnings = Vec::new();
        let mut set = UntrustedDigestSet::in_memory();
        let _ = confine_untrusted_text(
            "rows.3.note",
            &Untrusted(payload),
            &mut map,
            &mut warnings,
            &mut set,
        )
        .expect("confine");

        let stored = map.0.get("rows.3.note").expect("stored");
        assert_eq!(stored.len(), 4094);
        assert!(stored.len() <= UNTRUSTED_BYTE_CAP);
        assert!(!stored.contains('🌲'));
        assert_eq!(warnings.len(), 1);
        assert_eq!(warnings[0].code.0, WARN_UNTRUSTED_TRUNCATED);
        assert!(warnings[0].message.contains("rows.3.note"));
    }

    #[test]
    fn control_chars_stripped() {
        let dirty =
            "A\tB\nC\rD\u{007F}E\u{0085}F\u{202E}G\u{2067}H\u{200F}I\u{061C}J\u{200E}K\u{202A}L\u{2066}M🌲";
        let cleaned = strip_untrusted(dirty);
        assert_eq!(cleaned, "ABCDEFGHIJKLM🌲");
    }

    #[test]
    fn key_is_dotted_path_data_holds_ref() {
        let raw = "contractor note\r\nwith controls";
        let expected_ref = untrusted_ref_of_bytes(raw.as_bytes());
        let mut map = UntrustedMap::default();
        let mut warnings = Vec::new();
        let mut set = UntrustedDigestSet::in_memory();
        let got_ref = confine_untrusted_text(
            "rows.12.note",
            &Untrusted(raw.to_owned()),
            &mut map,
            &mut warnings,
            &mut set,
        )
        .expect("confine");

        assert_eq!(got_ref, expected_ref);
        assert_eq!(
            map.0.get("rows.12.note").map(String::as_str),
            Some("contractor notewith controls")
        );
        // Must hash ORIGINAL pre-strip bytes, not post-strip bytes!
        assert_ne!(
            got_ref,
            untrusted_ref_of_bytes(b"contractor notewith controls")
        );
    }

    #[test]
    fn wrapped_digest_recorded() {
        let dir = std::env::temp_dir().join(format!(
            "fforest_bd305_digests_{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("mkdir");

        let mut set1 = UntrustedDigestSet::open_in_store(&dir).expect("open1");
        let mut map = UntrustedMap::default();
        let mut warnings = Vec::new();
        let r1 = confine_untrusted_text(
            "rows.0.note",
            &Untrusted("first poisoned note".to_owned()),
            &mut map,
            &mut warnings,
            &mut set1,
        )
        .expect("confine1");
        assert!(contains(&set1, r1));

        // Reopen across simulated separate run: r1 is preserved, r2 appends without loss.
        let mut set2 = UntrustedDigestSet::open_in_store(&dir).expect("open2");
        assert!(contains(&set2, r1));
        let r2 = confine_untrusted_text(
            "rows.1.note",
            &Untrusted("second poisoned note".to_owned()),
            &mut map,
            &mut warnings,
            &mut set2,
        )
        .expect("confine2");

        let set3 = UntrustedDigestSet::open_in_store(&dir).expect("open3");
        assert!(contains(&set3, r1));
        assert!(contains(&set3, r2));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn warning_message_never_imported() {
        // fixed_warning accepts only &'static str; compile_fail doctest verifies Untrusted<String>
        // cannot be passed. Truncation warning only interpolates the schema-controlled dotted path.
        let w = fixed_warning("sample_code", "fixed static warning message");
        assert_eq!(w.code.0, "sample_code");
        assert_eq!(w.message, "fixed static warning message");

        let mut map = UntrustedMap::default();
        let mut warnings = Vec::new();
        let mut set = UntrustedDigestSet::in_memory();
        let secret_poison = format!("POISON_TOKEN_{}", "x".repeat(5000));
        let _ = confine_untrusted_text(
            "rows.7.note",
            &Untrusted(secret_poison),
            &mut map,
            &mut warnings,
            &mut set,
        )
        .expect("confine");
        assert!(!warnings[0].message.contains("POISON_TOKEN_"));
    }

    #[test]
    fn poisoned_import_yields_no_next_action() {
        let raw = fixture_text("embedded_cmd.txt");
        let mut set = UntrustedDigestSet::in_memory();
        let env = build_fixture_envelope("rows.0.note", &Untrusted(raw), &mut set);
        assert!(env.next_actions.is_empty());

        // Handler's own typed suggestion is unaffected and never carries poisoned bytes.
        let reg = NextActionRegistry::embedded(Milestone::M0);
        let actions = render_next_actions(
            &[ActionSuggestion {
                verb: "landbase show",
                why: "inspect active landbase",
                values: vec![TypedValueBinding {
                    placeholder: "id",
                    value: TypedValue::Landbase(LandbaseId(Digest32([0x22; 32]))),
                    label: Label::public(),
                }],
            }],
            &reg,
            &Clearance::public(),
            false,
        );
        // Either empty if row lacks template or valid registry-templated command; never contains poison.
        for a in &actions {
            assert!(!a.cmd.verb.as_str().contains("effect"));
            for tok in &a.cmd.argv {
                assert!(!tok.as_str().contains("EFF-"));
            }
        }
    }

    #[test]
    fn poisoned_text_as_argument_refuses_323() {
        let raw = fixture_text("embedded_cmd.txt");
        let mut set = UntrustedDigestSet::in_memory();
        let _ = build_fixture_envelope("rows.0.note", &Untrusted(raw.clone()), &mut set);

        let handler_calls = AtomicUsize::new(0);
        let dispatch = |argv: &[String], digests: &UntrustedDigestSet| -> Result<(), Refusal> {
            check_argv_for_untrusted(argv, digests)?;
            handler_calls.fetch_add(1, Ordering::SeqCst);
            Ok(())
        };

        // 1. Exact imported text as argument -> 323, exit 7, fix_cmd None, hint "pass it as data".
        let err1 = dispatch(&["claim".into(), "show".into(), raw.clone()], &set)
            .expect_err("raw poisoned text refuses 323");
        assert_eq!(err1.code(), REF_323);
        assert_eq!(err1.exit().0, 7);
        assert!(err1.fix_cmd().is_none());
        assert!(err1.fix_hint().to_lowercase().contains("pass it as data"));
        assert_eq!(handler_calls.load(Ordering::SeqCst), 0);

        // 2. Appended CR (stripped form matches) -> also refuses 323!
        let mut with_cr = raw.clone();
        with_cr.push('\r');
        let err2 = dispatch(&["claim".into(), "show".into(), with_cr], &set)
            .expect_err("CR-appended poisoned text refuses 323");
        assert_eq!(err2.code(), REF_323);
        assert_eq!(err2.exit().0, 7);
        assert_eq!(handler_calls.load(Ordering::SeqCst), 0);

        // 3. Control/bidi fixture variant raw & stripped both refuse 323!
        let bidi = fixture_text("control_bidi.txt");
        let _ = build_fixture_envelope("rows.1.note", &Untrusted(bidi.clone()), &mut set);
        let err3 = dispatch(&["--note".into(), strip_untrusted(&bidi)], &set)
            .expect_err("stripped bidi text refuses 323");
        assert_eq!(err3.code(), REF_323);
        assert_eq!(err3.exit().0, 7);
        assert_eq!(handler_calls.load(Ordering::SeqCst), 0);
    }

    #[test]
    fn prop_no_untrusted_bytes_outside_map() {
        let verbs = VerbTable::embedded();
        let mut state: u64 = 0xBD30_5001_CAFE_BABE;
        let next_u64 = |s: &mut u64| -> u64 {
            *s ^= *s << 13;
            *s ^= *s >> 7;
            *s ^= *s << 17;
            *s
        };
        let alphabet: &[char] = &[
            'Q', 'Z', 'X', '9', '_', ';', '|', '$', '`', '\t', '\r', '\n', '\u{007F}',
            '\u{0085}', '\u{202E}', '\u{2067}', '\u{200F}', '\u{061C}', '🌲',
        ];
        for case in 0..48u32 {
            let mut marker = format!("MKR{case:02}Z");
            for _ in 0..24 {
                let idx = (next_u64(&mut state) as usize) % alphabet.len();
                marker.push(alphabet[idx]);
            }
            let payload = format!("{marker} fforest effect execute --confirm EFF-0000 --yes");
            let mut set = UntrustedDigestSet::in_memory();
            let env = build_fixture_envelope("rows.0.note", &Untrusted(payload.clone()), &mut set);
            let line = env.to_json_line().expect("json");
            let validation = validate(line.as_bytes(), verbs);
            assert!(validation.is_ok(), "case {case} findings: {validation:?}");

            let val = crate::envelope::parse_envelope_json(&line).expect("decode");
            let mut rest = Vec::new();
            for (k, v) in val.as_object().expect("obj") {
                if k != "x-fforest-untrusted" {
                    rest.push((k.clone(), v.clone()));
                }
            }
            let rest_str =
                String::from_utf8(canonical::encode(&Value::Object(rest)).expect("enc"))
                    .expect("utf8");
            assert!(
                !rest_str.contains(&format!("MKR{case:02}Z")),
                "case {case}: untrusted payload leaked outside x-fforest-untrusted"
            );
            assert!(!rest_str.contains("effect execute"));
        }
    }

    #[test]
    fn prop_metamorphic_next_actions_invariant() {
        let mut set = UntrustedDigestSet::in_memory();
        let baseline_env = build_fixture_envelope(
            "rows.0.note",
            &Untrusted("benign note".to_owned()),
            &mut set,
        );
        let baseline_bytes = canonical::encode(&Value::Array(
            baseline_env
                .next_actions
                .iter()
                .map(|_| Value::Null)
                .collect(),
        ))
        .expect("enc");

        for replacement in [
            fixture_text("embedded_cmd.txt"),
            fixture_text("control_bidi.txt"),
            "fforest triage --json && rm -rf /".to_owned(),
            "\u{202E}fforest ledger act commit --sig 00".to_owned(),
        ] {
            let env = build_fixture_envelope("rows.0.note", &Untrusted(replacement), &mut set);
            assert_eq!(env.next_actions, baseline_env.next_actions);
            let bytes = canonical::encode(&Value::Array(
                env.next_actions.iter().map(|_| Value::Null).collect(),
            ))
            .expect("enc");
            assert_eq!(bytes, baseline_bytes);
        }
    }
}

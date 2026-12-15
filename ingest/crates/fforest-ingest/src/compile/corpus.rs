//! MVC-0 `ValidationCorpusManifest` (`FMT-CORPUS-1`) public-only compiler and auditor
//! (§33.8, `BD-107`, INV-DATA-1/3/4/6/7/8, ADR-DATA-07, ADR-DATA-10, B3D-WP-03-01, -06, -07,
//! -19, -20, -40, -47, -62, -75, B3D-WP-04-45).
//!
//! Strict separation invariants:
//! - Takes and emits **zero** held-out selections, seeds, or keys (`INV-DATA-7`, `B3D-WP-03-75`).
//!   Sealer-side VAL selection happens after import in `main` under `fforest-sealer` custody.
//! - **Never** spawns `landbase compile` or decodes `FMT-LB-1` (`B3D-WP-04-45`); only verifies
//!   that listed `exchange/FMT-LB-1/<digest>/` roots are promoted and digest-intact.
//! - `synthetic` is computed strictly by OR over inputs at construction and has no setter/clear API.
//! - Immutable identity is the manifest's `FMT-CAS-1` root `Digest32`; `corpus_id` is strictly
//!   the deterministic label `<tier>-<YYYY-MM-DD>` from the latest source `retrieved.hi` (never
//!   wall-clock time).

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use fforest_core::data_contract::{
    CoverageMask, DataSourceRecord, EvidenceMethod, LicenceSet, LicenceTier, LicenceTierKey,
    MirrorReceipt, MvcTier, NoticeBundle, ProductPolicy, QuarantineReport, TermsEntry, TermsIndex,
    ValidationCorpusManifest, admit, build_notice, check_notice, decode, encode, join_sets,
    notice_digest,
};
use fforest_core::ids::{Digest32, Sha256};
use fforest_core::refusal::{
    REF_110, REF_218, REF_254, REF_257, REF_259, REF_261, REF_267, REF_553, Refusal, RefusalCode,
};
use fforest_core::sha256::sha256;
use fforest_core::time::CivilDate;

use crate::bin_dispatch::staging_dir;
use crate::compile::mill_events::MICROS_PER_DAY;
use crate::compile::{requires_coverage_mask, verify_mask_binding};
use crate::mirror::CasStore;

fn ref_at(code: RefusalCode, loc: &str) -> Refusal {
    Refusal::at(code, loc).expect("owned refusal code with valid locator")
}

fn sanitize_loc(s: &str) -> String {
    let cleaned: String = s
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.') {
                c.to_ascii_lowercase()
            } else {
                '_'
            }
        })
        .collect();
    if cleaned.is_empty() {
        "unnamed".into()
    } else {
        cleaned
    }
}

/// Canonical tier prefix used in `corpus_id` (`<tier>-<YYYY-MM-DD>`).
pub const fn tier_slug(tier: MvcTier) -> &'static str {
    match tier {
        MvcTier::Mvc0Wedge => "mvc0",
        MvcTier::Mvc1DualRegion => "mvc1",
        MvcTier::Mvc2PrivateMetrology => "mvc2",
    }
}

/// Compute the deterministic `corpus_id` label `<tier>-<YYYY-MM-DD>` from the UTC civil date
/// of the latest `retrieved.hi` among `sources` (`B3D-WP-03-47`). Never reads the wall clock.
pub fn corpus_id_for(tier: MvcTier, sources: &[DataSourceRecord]) -> String {
    let latest_days = sources
        .iter()
        .map(|s| s.retrieved.hi.as_micros().div_euclid(MICROS_PER_DAY))
        .max()
        .unwrap_or(0);
    let date = CivilDate::from_days_from_epoch(latest_days)
        .unwrap_or_else(|_| CivilDate::new(1970, 1, 1).expect("epoch date"));
    format!(
        "{}-{:04}-{:02}-{:02}",
        tier_slug(tier),
        date.year(),
        date.month(),
        date.day()
    )
}

/// Parse `--corpus <id>` requiring an exact 64-lowercase-hex `FMT-CAS-1` `Digest32` root.
///
/// Rejects human labels such as `mvc0-2026-12-01` (`B3D-WP-03-47`: identity is the root only).
pub fn parse_corpus_root_arg(arg: &str) -> Result<Digest32, Refusal> {
    if arg.len() != 64 || !arg.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')) {
        return Err(ref_at(REF_110, "corpus.arg.expected_cas_root_not_label"));
    }
    Digest32::from_hex_full(arg).map_err(|_| ref_at(REF_218, "corpus.arg.invalid_root"))
}

/// True iff `src` represents 3DEP lidar (COPC), 1 m DEM, or CHM (excluded from MVC-0 per ADR-DATA-07).
///
/// 3DEP 30 m and 10 m DEM terrain sources return `false` and ARE permitted in MVC-0.
pub fn is_chm_or_lidar_source(src: &DataSourceRecord) -> bool {
    let check_text = |s: &str| -> bool {
        let lower = s.to_ascii_lowercase();
        let has_tok = lower
            .split(['.', '_', '-', '/', ' '])
            .any(|seg| matches!(seg, "lidar" | "copc" | "chm" | "las" | "laz"));
        let has_1m_dem = lower.contains("1m_dem")
            || lower.contains("dem_1m")
            || lower.contains("1m-dem")
            || lower.contains("dem-1m")
            || lower.contains("3dep.1m")
            || lower.contains("3dep_1m");
        has_tok || has_1m_dem
    };
    if check_text(&src.source_id) {
        return true;
    }
    src.products.iter().any(|p| {
        check_text(&p.product_id) || p.fields.iter().any(|f| check_text(f))
    })
}

/// One candidate source handed to [`build_corpus`] / [`build_mvc0`].
///
/// Takes NO held-out selection, seed, or key (`INV-DATA-7`).
#[derive(Clone, Debug)]
pub struct CorpusSourceInput {
    pub record: DataSourceRecord,
    pub mirror_receipt: MirrorReceipt,
    /// `FMT-CAS-1` root of the mirrored payload bytes inside `mirror_cas`.
    pub cas_root: Digest32,
    /// Optional quarantine conservation report for tabular inputs (`rows_dropped` must be `0`).
    pub quarantine: Option<QuarantineReport>,
    /// Optional `product_id` matching `CoverageMask.product_id` when `coverage_mask_ref` is bound.
    pub mask_product_id: Option<String>,
    /// True if this input is a synthetic stand-in fixture (absorbed into `manifest.synthetic`).
    pub is_synthetic: bool,
    /// Optional `max_bytes` verification budget for this mirrored object.
    pub max_bytes: u64,
}

/// Declarative input specification for [`build_corpus`] / [`build_mvc0`].
///
/// Note the total absence of any held-out selection, seed, or sealer-key parameter (`INV-DATA-7`).
#[derive(Clone, Debug)]
pub struct CorpusSpec {
    pub tier: MvcTier,
    pub sources: Vec<CorpusSourceInput>,
    /// Optional promoted `FMT-MILLU-1` root (must exist under `exchange/FMT-MILLU-1/<root>/`).
    pub analog_mill_universe: Option<Digest32>,
    /// Optional promoted `FMT-LB-1` roots (may be empty at M0; never compiled or decoded here).
    pub compiled_landbase_digests: Vec<Digest32>,
    /// Optional promoted `FMT-FIAPAIR-1` / `FMT-BCCORPUS-1` roots (may be empty at M0).
    pub pair_corpora: Vec<Digest32>,
    /// Optional explicit synthetic taint bit (OR'd with every admitted source's `is_synthetic`).
    pub synthetic_flag: bool,
}

/// Workspace context for compiling and staging a public `FMT-CORPUS-1` manifest.
#[derive(Clone, Debug)]
pub struct CorpusBuildCtx {
    /// Root containing `mirror/`, `staging/`, and `exchange/`.
    pub root: PathBuf,
    /// CAS store holding mirrored source payloads and `FMT-COVMASK-1` objects.
    pub mirror_cas: CasStore,
    /// Optional directory where `NOTICE.txt` and `attribution.json` are written for T2 corpora.
    pub notice_out_dir: Option<PathBuf>,
}

impl CorpusBuildCtx {
    pub fn from_root(root: impl Into<PathBuf>) -> Self {
        let root = root.into();
        let mirror_cas = CasStore::new(root.join("mirror"));
        Self {
            root,
            mirror_cas,
            notice_out_dir: None,
        }
    }
}

/// Structured build report returned alongside [`ValidationCorpusManifest`].
///
/// Lists immutable manifest identity (`manifest_root`), human label (`corpus_id`), every allowed
/// `(format_id, root)` binding, licence tiers present, notice digest, and mask roots. Never lists
/// any held-out unit id, seed, or key.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CorpusBuildReport {
    pub manifest_root: Digest32,
    pub staged_path: PathBuf,
    pub corpus_id: String,
    pub tier: MvcTier,
    pub synthetic: bool,
    pub allowed_roots: Vec<(String, Digest32)>,
    pub licence_tiers: Vec<LicenceTierKey>,
    pub notice_bundle_sha256: Option<Sha256>,
    pub notice_bundle_root: Option<Digest32>,
    pub coverage_mask_roots: Vec<Digest32>,
    pub excluded_above_tier: Vec<String>,
}

/// Flags controlling [`audit_corpus`] / [`audit_corpus_bytes`].
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct CorpusAuditFlags {
    pub check_evalid: bool,
    pub check_gaps: bool,
    pub require_real: bool,
    pub verify_promoted_roots: bool,
}

/// Structured audit report emitted by [`audit_corpus`].
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CorpusAuditReport {
    pub manifest_root: Digest32,
    pub corpus_id: String,
    pub tier: MvcTier,
    pub synthetic: bool,
    pub source_count: usize,
    pub allowed_roots: Vec<(String, Digest32)>,
}

/// Locate the single primary artifact file under `<root>/exchange/<format_id>/<digest>/` and
/// verify its `FMT-CAS-1` root equals `expected` (`267` if absent/staged-only, `218` if tampered).
///
/// Never decodes `FMT-LB-1` or spawns any subprocess (`B3D-WP-04-45`).
pub fn verify_promoted_root(
    root: &Path,
    format_id: &str,
    expected: Digest32,
) -> Result<PathBuf, Refusal> {
    let dir = root
        .join("exchange")
        .join(format_id)
        .join(expected.to_string());
    let loc_base = format!(
        "corpus.exchange.{}.{}",
        sanitize_loc(format_id),
        &expected.to_string()[..16]
    );
    if !dir.is_dir() {
        return Err(ref_at(REF_267, &format!("{loc_base}.not_promoted")));
    }
    let payload_path = dir.join("payload.json");
    let primary = if payload_path.is_file() {
        payload_path
    } else {
        let mut candidates = Vec::new();
        for ent in fs::read_dir(&dir)
            .map_err(|_| ref_at(REF_267, &format!("{loc_base}.unreadable")))?
            .flatten()
        {
            let p = ent.path();
            if p.is_file()
                && p.file_name().and_then(|s| s.to_str()) != Some("receipt.json")
            {
                candidates.push(p);
            }
        }
        candidates.sort();
        candidates
            .into_iter()
            .next()
            .ok_or_else(|| ref_at(REF_267, &format!("{loc_base}.missing_payload")))?
    };
    let bytes = fs::read(&primary).map_err(|_| ref_at(REF_267, &format!("{loc_base}.read")))?;
    let actual = CasStore::compute_root(&bytes)?;
    if actual != expected {
        return Err(ref_at(REF_218, &format!("{loc_base}.digest_mismatch")));
    }
    Ok(primary)
}

/// Verify a `FMT-FIAPAIR-1` or `FMT-BCCORPUS-1` promoted pair-corpus root.
fn verify_promoted_pair_root(root: &Path, expected: Digest32) -> Result<&'static str, Refusal> {
    if root
        .join("exchange")
        .join("FMT-FIAPAIR-1")
        .join(expected.to_string())
        .is_dir()
    {
        verify_promoted_root(root, "FMT-FIAPAIR-1", expected)?;
        Ok("FMT-FIAPAIR-1")
    } else {
        verify_promoted_root(root, "FMT-BCCORPUS-1", expected)?;
        Ok("FMT-BCCORPUS-1")
    }
}

/// Real-data gate guard (`BD-107`, `ADR-DATA-10`, `FFOREST-REF-259`, exit 8).
///
/// Refuses `259` when `manifest.synthetic` is `true` OR when any bound `compiled_landbase_digests`
/// entry is in `transferred_landbases` (oracle-lane `Transferred` Landbase).
pub fn require_real(
    manifest: &ValidationCorpusManifest,
    transferred_landbases: &[Digest32],
) -> Result<(), Refusal> {
    if manifest.synthetic {
        return Err(ref_at(REF_259, "corpus.require_real.synthetic_manifest"));
    }
    let tx_set: BTreeSet<Digest32> = transferred_landbases.iter().copied().collect();
    for lb in &manifest.compiled_landbase_digests {
        if tx_set.contains(lb) {
            return Err(ref_at(
                REF_259,
                &format!("corpus.require_real.transferred_landbase.{}", &lb.to_string()[..16]),
            ));
        }
    }
    Ok(())
}

/// Verify that export of `manifest` carries a valid `FMT-NOTICE-1` bundle for all T2 sources
/// (`FFOREST-REF-253`, exit 7 when missing or stale).
pub fn verify_corpus_notice(
    manifest: &ValidationCorpusManifest,
    bundle: Option<&NoticeBundle>,
    notice_txt: Option<&[u8]>,
) -> Result<(), Refusal> {
    check_notice(manifest, bundle, notice_txt)
}

/// Return tuple from [`build_corpus`]: manifest, report, and optional T2 `(NoticeBundle, NOTICE.txt)`.
pub type BuiltCorpus = (
    ValidationCorpusManifest,
    CorpusBuildReport,
    Option<(NoticeBundle, Vec<u8>)>,
);

/// Compile, verify, and stage an immutable public `FMT-CORPUS-1` [`ValidationCorpusManifest`]
/// for `spec.tier` (`Mvc0Wedge < Mvc1DualRegion < Mvc2PrivateMetrology`).
///
/// Returns `(manifest, report, optional_t2_notice_bundle_and_txt)`. Never writes or rewrites
/// an existing staged manifest root.
pub fn build_corpus(spec: &CorpusSpec, ctx: &CorpusBuildCtx) -> Result<BuiltCorpus, Refusal>
{
    // 1. Filter by tier membership `src.mvc_tier <= spec.tier` (B3D-WP-03-47 (3)).
    let mut admitted_inputs: Vec<&CorpusSourceInput> = Vec::new();
    let mut excluded_above_tier: Vec<String> = Vec::new();
    for item in &spec.sources {
        if item.record.mvc_tier <= spec.tier {
            admitted_inputs.push(item);
        } else {
            excluded_above_tier.push(item.record.source_id.clone());
        }
    }
    excluded_above_tier.sort();
    admitted_inputs.sort_by(|a, b| a.record.source_id.cmp(&b.record.source_id));

    let mut seen_ids = BTreeSet::new();
    let mut sources: Vec<DataSourceRecord> = Vec::with_capacity(admitted_inputs.len());
    let mut allowed_roots: Vec<(String, Digest32)> = Vec::new();
    let mut mask_roots: Vec<Digest32> = Vec::new();
    let mut joined_licences = LicenceSet::empty();
    let mut terms_index = TermsIndex::new();
    let mut any_t2 = false;
    let mut is_synthetic = spec.synthetic_flag;

    let policy = ProductPolicy::PublicCore;
    let admit_date = CivilDate::new(2026, 1, 1).expect("date");

    for item in admitted_inputs {
        let rec = &item.record;
        let tag = sanitize_loc(&rec.source_id);
        if !seen_ids.insert(rec.source_id.as_str()) {
            return Err(ref_at(REF_218, &format!("corpus.duplicate_source.{tag}")));
        }
        rec.validate()?;

        // 7. No CHM / lidar / 1 m DEM in MVC-0 (ADR-DATA-07).
        if spec.tier == MvcTier::Mvc0Wedge && is_chm_or_lidar_source(rec) {
            return Err(ref_at(REF_218, &format!("corpus.mvc0_forbids_lidar.{tag}")));
        }

        // 5. Licence admission & join (T4 refuses REF_251 before admission).
        let src_set = admit(rec, &policy, &[], admit_date)?;
        joined_licences = join_sets(&joined_licences, &src_set)?;
        if let LicenceTier::T2OpenAttribution {
            change_note_required,
            ..
        } = &rec.licence
        {
            any_t2 = true;
            terms_index.insert(
                rec.source_id.clone(),
                TermsEntry {
                    licence_url: rec.terms_url.clone(),
                    terms_sha256: Some(rec.terms_sha256),
                    change_note_required: *change_note_required,
                },
            );
        }

        // 2. Mirror evidence: CAS object must exist (267) and match content_sha256 & terms_sha256 (218).
        item.mirror_receipt.validate()?;
        if item.mirror_receipt.content_sha256 != rec.content_sha256 {
            return Err(ref_at(REF_218, &format!("corpus.mirror.content_sha.{tag}")));
        }
        if item.mirror_receipt.terms_sha256 != rec.terms_sha256 {
            return Err(ref_at(REF_218, &format!("corpus.mirror.terms_sha.{tag}")));
        }
        if !ctx.mirror_cas.has_object(&item.cas_root) {
            return Err(ref_at(
                REF_267,
                &format!("corpus.mirror.missing.{tag}.{}", &item.cas_root.to_string()[..16]),
            ));
        }
        ctx.mirror_cas
            .verify_root(item.cas_root, item.max_bytes.max(1))
            .map_err(|r| ref_at(r.code(), &format!("corpus.mirror.verify.{tag}")))?;
        let payload = ctx
            .mirror_cas
            .get_bytes(item.cas_root, item.max_bytes.max(1))
            .map_err(|r| ref_at(r.code(), &format!("corpus.mirror.read.{tag}")))?;
        if sha256(&payload) != rec.content_sha256 {
            return Err(ref_at(
                REF_218,
                &format!("corpus.mirror.tampered.{tag}.{}", &item.cas_root.to_string()[..16]),
            ));
        }
        allowed_roots.push(("FMT-DATASRC-1".to_owned(), item.cas_root));

        // 3. Quarantine conservation check (`rows_dropped == 0`, exact conservation -> else 261).
        if let Some(q) = &item.quarantine {
            if q.rows_dropped != 0 {
                return Err(ref_at(
                    REF_261,
                    &format!("corpus.quarantine.rows_dropped.{tag}"),
                ));
            }
            let sum = q
                .rows_emitted
                .checked_add(q.rows_redacted)
                .and_then(|v| v.checked_add(q.rows_not_observable))
                .and_then(|v| v.checked_add(q.rows_dropped));
            if sum != Some(q.rows_read) {
                return Err(ref_at(
                    REF_261,
                    &format!("corpus.quarantine.conservation.{tag}"),
                ));
            }
            q.validate()?;
        }

        // 4. Coverage mask verification (mandatory for IDS/GEDI/SSURGO/NAIP; 267 missing, 218 corrupt).
        if let Some(mroot) = rec.coverage_mask_ref {
            if !ctx.mirror_cas.has_object(&mroot) {
                return Err(ref_at(
                    REF_267,
                    &format!("corpus.mask.missing.{tag}.{}", &mroot.to_string()[..16]),
                ));
            }
            ctx.mirror_cas
                .verify_root(mroot, 16 * 1024 * 1024)
                .map_err(|r| ref_at(r.code(), &format!("corpus.mask.corrupt.{tag}")))?;
            let mbytes = ctx
                .mirror_cas
                .get_bytes(mroot, 16 * 1024 * 1024)
                .map_err(|_| ref_at(REF_218, &format!("corpus.mask.read.{tag}")))?;
            let mask: CoverageMask = decode(&mbytes)?;
            verify_mask_binding(rec, item.mask_product_id.as_deref(), Some(&mask))?;
            mask_roots.push(mroot);
            allowed_roots.push(("FMT-COVMASK-1".to_owned(), mroot));
        } else if requires_coverage_mask(&rec.source_id) {
            return Err(ref_at(REF_254, &format!("corpus.mask.required.{tag}")));
        }

        // Synthetic taint is strictly absorbing (OR over inputs).
        is_synthetic |= item.is_synthetic;
        sources.push(rec.clone());
    }

    // 6. FMT-NOTICE-1 bundle (SHA-256 of P-8 NoticeBundle JSON bytes, B3D-WP-03-62).
    let (notice_bundle_sha256, notice_bundle_root, built_notice) = if any_t2 {
        let (bundle, txt) = build_notice(&joined_licences, &terms_index)?;
        let digest = notice_digest(&bundle)?;
        let bundle_bytes = encode(&bundle)?;
        let stage_cas = CasStore::new(ctx.root.join("cas"));
        let nroot = stage_cas.put_bytes(&bundle_bytes)?;
        if let Some(ndir) = &ctx.notice_out_dir {
            fs::create_dir_all(ndir).map_err(|_| ref_at(REF_553, "corpus.notice.mkdir"))?;
            fs::write(ndir.join("attribution.json"), &bundle_bytes)
                .map_err(|_| ref_at(REF_553, "corpus.notice.write_json"))?;
            fs::write(ndir.join("NOTICE.txt"), &txt)
                .map_err(|_| ref_at(REF_553, "corpus.notice.write_txt"))?;
        }
        allowed_roots.push(("FMT-NOTICE-1".to_owned(), nroot));
        (Some(digest), Some(nroot), Some((bundle, txt)))
    } else {
        (None, None, None)
    };

    // 8. Verify every bound promoted root exists under `exchange/<format_id>/<digest>/`
    //    and matches its CAS root (staged-only is NOT promoted -> 267).
    if let Some(mill_root) = spec.analog_mill_universe {
        verify_promoted_root(&ctx.root, "FMT-MILLU-1", mill_root)?;
        allowed_roots.push(("FMT-MILLU-1".to_owned(), mill_root));
    }
    let lb_set: BTreeSet<Digest32> = spec.compiled_landbase_digests.iter().copied().collect();
    let compiled_landbase_digests: Vec<Digest32> = lb_set.into_iter().collect();
    for &lb_root in &compiled_landbase_digests {
        verify_promoted_root(&ctx.root, "FMT-LB-1", lb_root)?;
        allowed_roots.push(("FMT-LB-1".to_owned(), lb_root));
    }
    let pair_set: BTreeSet<Digest32> = spec.pair_corpora.iter().copied().collect();
    let pair_corpora: Vec<Digest32> = pair_set.into_iter().collect();
    for &p_root in &pair_corpora {
        let fmt = verify_promoted_pair_root(&ctx.root, p_root)?;
        allowed_roots.push((fmt.to_owned(), p_root));
    }

    // 10. Assemble, validate, encode canonical P-8 bytes, and stage immutably.
    let corpus_id = corpus_id_for(spec.tier, &sources);
    let manifest = ValidationCorpusManifest {
        corpus_id: corpus_id.clone(),
        tier: spec.tier,
        synthetic: is_synthetic,
        sources,
        licences: joined_licences.clone(),
        notice_bundle_sha256,
        compiled_landbase_digests,
        analog_mill_universe: spec.analog_mill_universe,
        terrain_thresholds: None,
        pair_corpora,
    };
    manifest.validate()?;
    let bytes = encode(&manifest)?;

    let stage_cas = CasStore::new(ctx.root.join("cas"));
    let manifest_root = stage_cas.put_bytes(&bytes)?;
    let sdir = staging_dir("FMT-CORPUS-1", &manifest_root, &ctx.root)?;
    let payload_file = sdir.join("payload.json");
    // Immutability: never rewrite an already staged manifest root (B3D-WP-03-47).
    if !payload_file.is_file() {
        fs::create_dir_all(&sdir).map_err(|_| ref_at(REF_553, "corpus.stage.mkdir"))?;
        fs::write(&payload_file, &bytes).map_err(|_| ref_at(REF_553, "corpus.stage.write"))?;
    }

    allowed_roots.sort();
    allowed_roots.dedup();
    mask_roots.sort();
    mask_roots.dedup();
    let licence_tiers: Vec<LicenceTierKey> = joined_licences.tiers.iter().copied().collect();

    let report = CorpusBuildReport {
        manifest_root,
        staged_path: sdir,
        corpus_id,
        tier: spec.tier,
        synthetic: is_synthetic,
        allowed_roots,
        licence_tiers,
        notice_bundle_sha256,
        notice_bundle_root,
        coverage_mask_roots: mask_roots,
        excluded_above_tier,
    };
    Ok((manifest, report, built_notice))
}

/// Convenience entry point for MVC-0 builds matching `BD-107`'s `build_mvc0` signature.
pub fn build_mvc0(
    spec: &CorpusSpec,
    ctx: &CorpusBuildCtx,
) -> Result<(ValidationCorpusManifest, CorpusBuildReport), Refusal> {
    if spec.tier != MvcTier::Mvc0Wedge {
        return Err(ref_at(REF_110, "corpus.build_mvc0.wrong_tier"));
    }
    let (manifest, report, _) = build_corpus(spec, ctx)?;
    Ok((manifest, report))
}

/// Audit raw P-8 `FMT-CORPUS-1` bytes under `flags` (and optional `root` for CAS/exchange verification).
pub fn audit_corpus_bytes(
    raw: &[u8],
    root: Option<&Path>,
    flags: CorpusAuditFlags,
    transferred_landbases: &[Digest32],
) -> Result<CorpusAuditReport, Refusal> {
    let manifest: ValidationCorpusManifest = decode(raw)?;
    manifest.validate()?;
    if encode(&manifest)? != raw {
        return Err(ref_at(REF_218, "corpus.audit.noncanonical"));
    }
    if manifest.tier == MvcTier::Mvc0Wedge {
        for src in &manifest.sources {
            if is_chm_or_lidar_source(src) {
                return Err(ref_at(REF_218, "corpus.audit.mvc0_lidar_planted"));
            }
        }
    }
    if flags.require_real {
        require_real(&manifest, transferred_landbases)?;
    }

    let mut allowed_roots: Vec<(String, Digest32)> = Vec::new();
    let mirror_cas = root.map(|r| CasStore::new(r.join("mirror")));

    for src in &manifest.sources {
        if flags.check_gaps {
            if requires_coverage_mask(&src.source_id) && src.coverage_mask_ref.is_none() {
                return Err(ref_at(REF_254, "corpus.audit.missing_mask"));
            }
            if let (Some(mroot), Some(cas)) = (src.coverage_mask_ref, mirror_cas.as_ref()) {
                if !cas.has_object(&mroot) {
                    return Err(ref_at(REF_267, "corpus.audit.mask_object_missing"));
                }
                let mb = cas.get_bytes(mroot, 16 * 1024 * 1024)?;
                let mask: CoverageMask = decode(&mb)?;
                if mask.source_id != src.source_id {
                    return Err(ref_at(REF_254, "corpus.audit.mask_source_mismatch"));
                }
            }
        }
        if let Some(mroot) = src.coverage_mask_ref {
            allowed_roots.push(("FMT-COVMASK-1".to_owned(), mroot));
        }
        if flags.check_evalid {
            let design_count = src
                .products
                .iter()
                .filter(|p| p.method == EvidenceMethod::DesignBasedEstimate)
                .count();
            if design_count > 1 {
                return Err(ref_at(REF_257, "corpus.audit.multiple_evalids"));
            }
        }
    }

    if let Some(mill_root) = manifest.analog_mill_universe {
        if flags.verify_promoted_roots
            && let Some(r) = root
        {
            verify_promoted_root(r, "FMT-MILLU-1", mill_root)?;
        }
        allowed_roots.push(("FMT-MILLU-1".to_owned(), mill_root));
    }
    for &lb_root in &manifest.compiled_landbase_digests {
        if flags.verify_promoted_roots
            && let Some(r) = root
        {
            verify_promoted_root(r, "FMT-LB-1", lb_root)?;
        }
        allowed_roots.push(("FMT-LB-1".to_owned(), lb_root));
    }
    for &p_root in &manifest.pair_corpora {
        let fmt = if flags.verify_promoted_roots
            && let Some(r) = root
        {
            verify_promoted_pair_root(r, p_root)?
        } else {
            "FMT-FIAPAIR-1"
        };
        allowed_roots.push((fmt.to_owned(), p_root));
    }

    allowed_roots.sort();
    allowed_roots.dedup();
    let manifest_root = CasStore::compute_root(raw)?;

    Ok(CorpusAuditReport {
        manifest_root,
        corpus_id: manifest.corpus_id,
        tier: manifest.tier,
        synthetic: manifest.synthetic,
        source_count: manifest.sources.len(),
        allowed_roots,
    })
}

/// Audit a manifest file at `manifest_path` (`BD-107` `audit_corpus` entry point).
pub fn audit_corpus(
    manifest_path: &Path,
    root: Option<&Path>,
    flags: CorpusAuditFlags,
) -> Result<CorpusAuditReport, Refusal> {
    let raw = fs::read(manifest_path).map_err(|_| ref_at(REF_267, "corpus.audit.read"))?;
    audit_corpus_bytes(&raw, root, flags, &[])
}

/// List all promoted `FMT-LB-1` digests present under `<root>/exchange/FMT-LB-1/` (sorted, never decoded).
pub fn list_promoted_landbase_roots(root: &Path) -> Result<Vec<Digest32>, Refusal> {
    let lb_dir = root.join("exchange").join("FMT-LB-1");
    if !lb_dir.is_dir() {
        return Ok(Vec::new());
    }
    let mut set = BTreeSet::new();
    for entry in fs::read_dir(&lb_dir)
        .map_err(|_| ref_at(REF_553, "corpus.list_lb.read_dir"))?
        .flatten()
    {
        if let Some(name) = entry.file_name().to_str()
            && let Ok(d) = Digest32::from_hex_full(name)
        {
            set.insert(d);
        }
    }
    Ok(set.into_iter().collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    use fforest_core::authz::Label;
    use fforest_core::data_contract::{BanReason, IsolationBoundary, ProductRecord};
    use fforest_core::refusal::{REF_251, REF_253};
    use fforest_core::time::{ForestTime, RecordTime, TimeEvidence, TimeSource};

    static SEQ: AtomicU64 = AtomicU64::new(0);

    fn temp_root(tag: &str) -> (PathBuf, CorpusBuildCtx) {
        let n = SEQ.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!(
            "fforest-corpus-{tag}-{}-{n}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let ctx = CorpusBuildCtx::from_root(&dir);
        (dir, ctx)
    }

    fn utc_day_micros(y: i32, m: u8, d: u8) -> ForestTime {
        ForestTime::from_micros(CivilDate::new(y, m, d).unwrap().days_from_epoch() * MICROS_PER_DAY)
    }

    fn promote_bytes(root: &Path, fmt: &str, payload: &[u8]) -> Digest32 {
        let dig = CasStore::compute_root(payload).unwrap();
        let dir = root.join("exchange").join(fmt).join(dig.to_string());
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("payload.json"), payload).unwrap();
        dig
    }

    #[allow(clippy::too_many_arguments)]
    fn mk_source_input(
        ctx: &CorpusBuildCtx,
        source_id: &str,
        tier: MvcTier,
        licence: LicenceTier,
        payload: &[u8],
        hi_time: ForestTime,
        is_synthetic: bool,
        mask: Option<(&str, Option<&str>)>,
    ) -> CorpusSourceInput {
        let cas_root = ctx.mirror_cas.put_bytes(payload).unwrap();
        let content_sha = sha256(payload);
        let terms_sha = sha256(format!("terms:{source_id}").as_bytes());
        let (coverage_mask_ref, mask_product_id) = match mask {
            Some((wkt, pid)) => {
                let cm = CoverageMask {
                    source_id: source_id.into(),
                    product_id: pid.map(str::to_owned),
                    crs: "EPSG:4326".into(),
                    covered: vec![wkt.into()],
                };
                let mb = encode(&cm).unwrap();
                (
                    Some(ctx.mirror_cas.put_bytes(&mb).unwrap()),
                    pid.map(str::to_owned),
                )
            }
            None => (None, None),
        };
        let retrieved = RecordTime {
            lo: ForestTime::from_micros(hi_time.as_micros() - 1_000_000),
            hi: hi_time,
            evidence: TimeEvidence {
                source: TimeSource::Mirror,
                receipt: None,
            },
        };
        let record = DataSourceRecord {
            source_id: source_id.into(),
            canonical_url: format!("https://data.example.gov/{source_id}"),
            retrieved,
            content_sha256: content_sha,
            terms_url: format!("https://data.example.gov/{source_id}/terms"),
            terms_sha256: terms_sha,
            vintage_tag: "2026".into(),
            products: vec![ProductRecord {
                product_id: format!("{source_id}.main"),
                fields: vec!["val".into()],
                method: EvidenceMethod::DirectMeasurement,
                error_model: None,
                lineage: BTreeSet::from([source_id.to_owned()]),
                native: None,
            }],
            coverage_mask_ref,
            licence,
            confidentiality: Label::public(),
            mvc_tier: tier,
            dialect_id: "fx.v1".into(),
        };
        let mirror_receipt = MirrorReceipt {
            source_id: source_id.into(),
            tool: "curl:8.9.1".into(),
            argv: vec!["curl".into()],
            http_status: 200,
            headers_sha256: sha256(b"HTTP/1.1 200 OK"),
            body_bytes: payload.len() as u64,
            content_sha256: content_sha,
            terms_sha256: terms_sha,
            members: Vec::new(),
            retrieved,
        };
        CorpusSourceInput {
            record,
            mirror_receipt,
            cas_root,
            quarantine: None,
            mask_product_id,
            is_synthetic,
            max_bytes: 1_048_576,
        }
    }

    fn t2_licence() -> LicenceTier {
        LicenceTier::T2OpenAttribution {
            licence_id: "CC-BY-4.0".into(),
            required_notice: "Data courtesy of Test Publisher (CC-BY-4.0).".into(),
            change_note_required: false,
        }
    }

    fn dir_contains(dir: &Path, needle: &[u8]) -> bool {
        if !dir.exists() {
            return false;
        }
        let mut stack = vec![dir.to_path_buf()];
        while let Some(cur) = stack.pop() {
            let Ok(rd) = fs::read_dir(&cur) else {
                continue;
            };
            for ent in rd.flatten() {
                let p = ent.path();
                if p.is_dir() {
                    stack.push(p);
                } else if p.is_file()
                    && let Ok(b) = fs::read(&p)
                    && b.windows(needle.len()).any(|w| w == needle)
                {
                    return true;
                }
            }
        }
        false
    }

    #[test]
    fn mvc0_binds_promoted_roots() {
        let (dir, ctx) = temp_root("promoted");
        let mill_bytes = include_bytes!("../../tests/golden/mill_universe/mill_universe_2county.json");
        let mill_root = promote_bytes(&dir, "FMT-MILLU-1", mill_bytes);
        let lb_root = promote_bytes(&dir, "FMT-LB-1", b"{\"opaque_lb\":1}");
        let s1 = mk_source_input(
            &ctx,
            "usfs.fia.tx.2026",
            MvcTier::Mvc0Wedge,
            LicenceTier::T1PublicDomain,
            b"fia-tx-bytes",
            utc_day_micros(2026, 11, 15),
            false,
            None,
        );
        let spec = CorpusSpec {
            tier: MvcTier::Mvc0Wedge,
            sources: vec![s1.clone()],
            analog_mill_universe: Some(mill_root),
            compiled_landbase_digests: vec![lb_root],
            pair_corpora: Vec::new(),
            synthetic_flag: false,
        };
        let (manifest, report) = build_mvc0(&spec, &ctx).unwrap();
        assert_eq!(manifest.analog_mill_universe, Some(mill_root));
        assert_eq!(manifest.compiled_landbase_digests, vec![lb_root]);
        assert!(report.allowed_roots.contains(&("FMT-MILLU-1".into(), mill_root)));
        assert!(report.allowed_roots.contains(&("FMT-LB-1".into(), lb_root)));
        assert!(report.allowed_roots.contains(&("FMT-DATASRC-1".into(), s1.cas_root)));

        // Unpromoted (staged-only) mill root refuses 267.
        let unpromoted = CasStore::compute_root(b"staged-only").unwrap();
        let st_dir = dir.join("staging/FMT-MILLU-1").join(unpromoted.to_string());
        fs::create_dir_all(&st_dir).unwrap();
        fs::write(st_dir.join("payload.json"), b"staged-only").unwrap();
        let bad_spec = CorpusSpec {
            analog_mill_universe: Some(unpromoted),
            ..spec
        };
        assert_eq!(build_mvc0(&bad_spec, &ctx).unwrap_err().code(), REF_267);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn zero_t4() {
        let (dir, ctx) = temp_root("zero-t4");
        let t4 = mk_source_input(
            &ctx,
            "forisk.mills.2026",
            MvcTier::Mvc0Wedge,
            LicenceTier::T4Banned {
                reason: BanReason::PaidProprietarySeries,
            },
            b"paid",
            utc_day_micros(2026, 11, 1),
            true,
            None,
        );
        let spec = CorpusSpec {
            tier: MvcTier::Mvc0Wedge,
            sources: vec![t4],
            analog_mill_universe: None,
            compiled_landbase_digests: Vec::new(),
            pair_corpora: Vec::new(),
            synthetic_flag: false,
        };
        assert_eq!(build_mvc0(&spec, &ctx).unwrap_err().code(), REF_251);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn zero_chm_lidar() {
        let (dir, ctx) = temp_root("zero-lidar");
        let dem30 = mk_source_input(
            &ctx,
            "usgs.3dep.30m.dem.2026",
            MvcTier::Mvc0Wedge,
            LicenceTier::T1PublicDomain,
            b"dem30",
            utc_day_micros(2026, 10, 1),
            false,
            None,
        );
        let lidar_mvc1 = mk_source_input(
            &ctx,
            "usgs.3dep.lidar.copc.2026",
            MvcTier::Mvc1DualRegion,
            LicenceTier::T1PublicDomain,
            b"lidar",
            utc_day_micros(2026, 10, 2),
            false,
            None,
        );
        let spec = CorpusSpec {
            tier: MvcTier::Mvc0Wedge,
            sources: vec![dem30, lidar_mvc1],
            analog_mill_universe: None,
            compiled_landbase_digests: Vec::new(),
            pair_corpora: Vec::new(),
            synthetic_flag: false,
        };
        let (manifest, report) = build_mvc0(&spec, &ctx).unwrap();
        assert_eq!(manifest.sources.len(), 1);
        assert_eq!(manifest.sources[0].source_id, "usgs.3dep.30m.dem.2026");
        assert_eq!(report.excluded_above_tier, vec!["usgs.3dep.lidar.copc.2026"]);

        // Mislabelled MVC-0 CHM/1m DEM also refused 218.
        let smuggled = mk_source_input(
            &ctx,
            "usgs.3dep.chm.2026",
            MvcTier::Mvc0Wedge,
            LicenceTier::T1PublicDomain,
            b"chm",
            utc_day_micros(2026, 10, 2),
            false,
            None,
        );
        let bad = CorpusSpec {
            tier: MvcTier::Mvc0Wedge,
            sources: vec![smuggled],
            analog_mill_universe: None,
            compiled_landbase_digests: Vec::new(),
            pair_corpora: Vec::new(),
            synthetic_flag: false,
        };
        assert_eq!(build_mvc0(&bad, &ctx).unwrap_err().code(), REF_218);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn tier_membership_le() {
        assert!(MvcTier::Mvc0Wedge < MvcTier::Mvc1DualRegion);
        assert!(MvcTier::Mvc1DualRegion < MvcTier::Mvc2PrivateMetrology);
        let (dir, ctx) = temp_root("tier-le");
        let s0 = mk_source_input(
            &ctx,
            "a.mvc0.2026",
            MvcTier::Mvc0Wedge,
            LicenceTier::T1PublicDomain,
            b"0",
            utc_day_micros(2026, 1, 1),
            false,
            None,
        );
        let s1 = mk_source_input(
            &ctx,
            "b.mvc1.2026",
            MvcTier::Mvc1DualRegion,
            LicenceTier::T1PublicDomain,
            b"1",
            utc_day_micros(2026, 1, 2),
            false,
            None,
        );
        let s2 = mk_source_input(
            &ctx,
            "c.mvc2.2026",
            MvcTier::Mvc2PrivateMetrology,
            LicenceTier::T1PublicDomain,
            b"2",
            utc_day_micros(2026, 1, 3),
            false,
            None,
        );
        let spec0 = CorpusSpec {
            tier: MvcTier::Mvc0Wedge,
            sources: vec![s0.clone(), s1.clone(), s2.clone()],
            analog_mill_universe: None,
            compiled_landbase_digests: Vec::new(),
            pair_corpora: Vec::new(),
            synthetic_flag: false,
        };
        let (m0, _, _) = build_corpus(&spec0, &ctx).unwrap();
        assert_eq!(m0.sources.len(), 1);

        let spec1 = CorpusSpec {
            tier: MvcTier::Mvc1DualRegion,
            ..spec0
        };
        let (m1, _, _) = build_corpus(&spec1, &ctx).unwrap();
        assert_eq!(m1.sources.len(), 2);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn planted_lidar_manifest_218() {
        let (dir, ctx) = temp_root("planted-lidar");
        let lidar = mk_source_input(
            &ctx,
            "usgs.3dep.lidar.2026",
            MvcTier::Mvc1DualRegion,
            LicenceTier::T1PublicDomain,
            b"lidar",
            utc_day_micros(2026, 5, 1),
            false,
            None,
        );
        let hand_made = ValidationCorpusManifest {
            corpus_id: "mvc0-2026-05-01".into(),
            tier: MvcTier::Mvc0Wedge,
            synthetic: false,
            sources: vec![lidar.record],
            licences: LicenceSet::empty(),
            notice_bundle_sha256: None,
            compiled_landbase_digests: Vec::new(),
            analog_mill_universe: None,
            terrain_thresholds: None,
            pair_corpora: Vec::new(),
        };
        // Even data_contract::encode refuses 218; serialize raw P-8 Value to exercise decode.
        assert_eq!(encode(&hand_made).unwrap_err().code(), REF_218);
        let raw = fforest_core::canonical::encode(
            &fforest_core::canonical::Canonical::to_value(&hand_made),
        )
        .unwrap();
        let err = decode::<ValidationCorpusManifest>(&raw).unwrap_err();
        assert_eq!(err.code(), REF_218);
        assert_eq!(err.exit().0, 8);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn corpus_id_label_rule() {
        let (dir, ctx) = temp_root("label-rule");
        let s1 = mk_source_input(
            &ctx,
            "a.2026",
            MvcTier::Mvc0Wedge,
            LicenceTier::T1PublicDomain,
            b"a",
            utc_day_micros(2026, 3, 10),
            false,
            None,
        );
        let s2 = mk_source_input(
            &ctx,
            "b.2027",
            MvcTier::Mvc0Wedge,
            LicenceTier::T1PublicDomain,
            b"b",
            utc_day_micros(2027, 1, 14),
            false,
            None,
        );
        let spec = CorpusSpec {
            tier: MvcTier::Mvc0Wedge,
            sources: vec![s1, s2],
            analog_mill_universe: None,
            compiled_landbase_digests: Vec::new(),
            pair_corpora: Vec::new(),
            synthetic_flag: false,
        };
        let (m, rep) = build_mvc0(&spec, &ctx).unwrap();
        assert_eq!(m.corpus_id, "mvc0-2027-01-14");
        // `--corpus` refuses the human label and accepts the 64-hex CAS root.
        assert_eq!(parse_corpus_root_arg(&m.corpus_id).unwrap_err().code(), REF_110);
        assert_eq!(parse_corpus_root_arg(&rep.manifest_root.to_string()).unwrap(), rep.manifest_root);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn empty_roots_allowed_m0() {
        let (dir, ctx) = temp_root("empty-m0");
        let spec = CorpusSpec {
            tier: MvcTier::Mvc0Wedge,
            sources: Vec::new(),
            analog_mill_universe: None,
            compiled_landbase_digests: Vec::new(),
            pair_corpora: Vec::new(),
            synthetic_flag: false,
        };
        let (m1, r1) = build_mvc0(&spec, &ctx).unwrap();
        assert!(m1.compiled_landbase_digests.is_empty());
        assert!(m1.pair_corpora.is_empty());
        let old_bytes = fs::read(r1.staged_path.join("payload.json")).unwrap();

        let lb = promote_bytes(&dir, "FMT-LB-1", b"lb-v1");
        let spec2 = CorpusSpec {
            compiled_landbase_digests: vec![lb],
            ..spec
        };
        let (m2, r2) = build_mvc0(&spec2, &ctx).unwrap();
        assert_ne!(r1.manifest_root, r2.manifest_root);
        assert_eq!(m2.compiled_landbase_digests, vec![lb]);
        assert_eq!(fs::read(r1.staged_path.join("payload.json")).unwrap(), old_bytes);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn later_build_lists_promoted_landbase() {
        let src = include_str!("corpus.rs");
        let prod = src.split("#[cfg(test)]").next().unwrap();
        assert!(!prod.contains("Command"));

        let (dir, ctx) = temp_root("later-lb");
        let base_spec = CorpusSpec {
            tier: MvcTier::Mvc0Wedge,
            sources: Vec::new(),
            analog_mill_universe: None,
            compiled_landbase_digests: Vec::new(),
            pair_corpora: Vec::new(),
            synthetic_flag: false,
        };
        let (_, r0) = build_mvc0(&base_spec, &ctx).unwrap();
        let bytes0 = fs::read(r0.staged_path.join("payload.json")).unwrap();

        // Non-JSON opaque bytes prove corpus build never decodes FMT-LB-1.
        let lb_root = promote_bytes(&dir, "FMT-LB-1", b"\x00opaque-binary-landbase\xff");
        let listed = list_promoted_landbase_roots(&dir).unwrap();
        assert_eq!(listed, vec![lb_root]);
        let (m1, r1) = build_mvc0(
            &CorpusSpec {
                compiled_landbase_digests: listed,
                ..base_spec
            },
            &ctx,
        )
        .unwrap();
        assert_eq!(m1.compiled_landbase_digests, vec![lb_root]);
        assert_ne!(r0.manifest_root, r1.manifest_root);
        assert_eq!(fs::read(r0.staged_path.join("payload.json")).unwrap(), bytes0);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn coverage_mask_roots_bound() {
        let (dir, ctx) = temp_root("masks");
        let poly = "POLYGON((0 0,10 0,10 10,0 10,0 0))";
        let ids = mk_source_input(
            &ctx,
            "usfs.ids.r8.2026",
            MvcTier::Mvc0Wedge,
            LicenceTier::T1PublicDomain,
            b"ids",
            utc_day_micros(2026, 6, 1),
            false,
            Some((poly, None)),
        );
        let ssurgo = mk_source_input(
            &ctx,
            "nrcs.ssurgo.tx.2026",
            MvcTier::Mvc0Wedge,
            LicenceTier::T1PublicDomain,
            b"ssurgo",
            utc_day_micros(2026, 6, 1),
            false,
            Some((poly, Some("forprod"))),
        );
        let mroot = ids.record.coverage_mask_ref.unwrap();
        let spec = CorpusSpec {
            tier: MvcTier::Mvc0Wedge,
            sources: vec![ids.clone(), ssurgo],
            analog_mill_universe: None,
            compiled_landbase_digests: Vec::new(),
            pair_corpora: Vec::new(),
            synthetic_flag: false,
        };
        let (_, rep) = build_mvc0(&spec, &ctx).unwrap();
        assert_eq!(rep.coverage_mask_roots.len(), 2);

        // Tampered mask object -> 218.
        let mp = ctx.mirror_cas.object_path(&mroot);
        let orig = fs::read(&mp).unwrap();
        let mut bad = orig.clone();
        bad[0] ^= 0x01;
        fs::write(&mp, &bad).unwrap();
        assert_eq!(build_mvc0(&spec, &ctx).unwrap_err().code(), REF_218);

        // Missing mask object -> 267.
        fs::remove_file(&mp).unwrap();
        assert_eq!(build_mvc0(&spec, &ctx).unwrap_err().code(), REF_267);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn notice_digest_is_bundle_json() {
        let (dir, mut ctx) = temp_root("notice-json");
        ctx.notice_out_dir = Some(dir.join("notice_out"));
        let s = mk_source_input(
            &ctx,
            "open.t2.2026",
            MvcTier::Mvc0Wedge,
            t2_licence(),
            b"t2-data",
            utc_day_micros(2026, 7, 1),
            false,
            None,
        );
        let spec = CorpusSpec {
            tier: MvcTier::Mvc0Wedge,
            sources: vec![s],
            analog_mill_universe: None,
            compiled_landbase_digests: Vec::new(),
            pair_corpora: Vec::new(),
            synthetic_flag: false,
        };
        let (manifest, _, Some((bundle, txt))) = build_corpus(&spec, &ctx).unwrap() else {
            panic!("expected NoticeBundle for T2 source");
        };
        let json_sha = sha256(&encode(&bundle).unwrap());
        let txt_sha = sha256(&txt);
        assert_ne!(json_sha, txt_sha);
        assert_eq!(manifest.notice_bundle_sha256, Some(json_sha));
        verify_corpus_notice(&manifest, Some(&bundle), Some(&txt)).unwrap();
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn no_selection_input() {
        let (d1, c1) = temp_root("no-sel-1");
        let (d2, c2) = temp_root("no-sel-2");
        // Put a fake sealer directory beside d2 only; build output MUST be byte-identical.
        let sealer_dir = d2.join("sealer_custody");
        fs::create_dir_all(&sealer_dir).unwrap();
        fs::write(sealer_dir.join("val.json"), b"HELD_OUT_UNIT_9999").unwrap();

        let mk = |ctx: &CorpusBuildCtx| CorpusSpec {
            tier: MvcTier::Mvc0Wedge,
            sources: vec![mk_source_input(
                ctx,
                "usfs.fia.tx.2026",
                MvcTier::Mvc0Wedge,
                LicenceTier::T1PublicDomain,
                b"payload",
                utc_day_micros(2026, 8, 1),
                false,
                None,
            )],
            analog_mill_universe: None,
            compiled_landbase_digests: Vec::new(),
            pair_corpora: Vec::new(),
            synthetic_flag: false,
        };
        let (m1, r1) = build_mvc0(&mk(&c1), &c1).unwrap();
        let (m2, r2) = build_mvc0(&mk(&c2), &c2).unwrap();
        assert_eq!(r1.manifest_root, r2.manifest_root);
        assert_eq!(encode(&m1).unwrap(), encode(&m2).unwrap());
        let _ = fs::remove_dir_all(&d1);
        let _ = fs::remove_dir_all(&d2);
    }

    #[test]
    fn synthetic_bit_or() {
        let (dir, ctx) = temp_root("synth-or");
        let real = mk_source_input(
            &ctx,
            "a.real.2026",
            MvcTier::Mvc0Wedge,
            LicenceTier::T1PublicDomain,
            b"r",
            utc_day_micros(2026, 1, 1),
            false,
            None,
        );
        let synth = mk_source_input(
            &ctx,
            "b.synth.2026",
            MvcTier::Mvc0Wedge,
            LicenceTier::T1PublicDomain,
            b"s",
            utc_day_micros(2026, 1, 2),
            true,
            None,
        );
        let (m, _) = build_mvc0(
            &CorpusSpec {
                tier: MvcTier::Mvc0Wedge,
                sources: vec![real, synth],
                analog_mill_universe: None,
                compiled_landbase_digests: Vec::new(),
                pair_corpora: Vec::new(),
                synthetic_flag: false,
            },
            &ctx,
        )
        .unwrap();
        assert!(m.synthetic);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn synthetic_at_real_gate_259() {
        let (dir, ctx) = temp_root("synth-259");
        let lb = promote_bytes(&dir, "FMT-LB-1", b"oracle-lb");
        let (m_synth, _) = build_mvc0(
            &CorpusSpec {
                tier: MvcTier::Mvc0Wedge,
                sources: Vec::new(),
                analog_mill_universe: None,
                compiled_landbase_digests: Vec::new(),
                pair_corpora: Vec::new(),
                synthetic_flag: true,
            },
            &ctx,
        )
        .unwrap();
        let e1 = require_real(&m_synth, &[]).unwrap_err();
        assert_eq!(e1.code(), REF_259);
        assert_eq!(e1.exit().0, 8);

        let (m_real, _) = build_mvc0(
            &CorpusSpec {
                tier: MvcTier::Mvc0Wedge,
                sources: Vec::new(),
                analog_mill_universe: None,
                compiled_landbase_digests: vec![lb],
                pair_corpora: Vec::new(),
                synthetic_flag: false,
            },
            &ctx,
        )
        .unwrap();
        assert!(require_real(&m_real, &[]).is_ok());
        assert_eq!(require_real(&m_real, &[lb]).unwrap_err().code(), REF_259);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn absent_notice_253() {
        let (dir, ctx) = temp_root("notice-253");
        let s = mk_source_input(
            &ctx,
            "open.t2.2026",
            MvcTier::Mvc0Wedge,
            t2_licence(),
            b"t2",
            utc_day_micros(2026, 7, 1),
            false,
            None,
        );
        let (m, _, _) = build_corpus(
            &CorpusSpec {
                tier: MvcTier::Mvc0Wedge,
                sources: vec![s],
                analog_mill_universe: None,
                compiled_landbase_digests: Vec::new(),
                pair_corpora: Vec::new(),
                synthetic_flag: false,
            },
            &ctx,
        )
        .unwrap();
        let err = verify_corpus_notice(&m, None, None).unwrap_err();
        assert_eq!(err.code(), REF_253);
        assert_eq!(err.exit().0, 7);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn missing_member_267() {
        let (dir, ctx) = temp_root("miss-267");
        let s = mk_source_input(
            &ctx,
            "usfs.fia.tx.2026",
            MvcTier::Mvc0Wedge,
            LicenceTier::T1PublicDomain,
            b"fia",
            utc_day_micros(2026, 4, 1),
            false,
            None,
        );
        fs::remove_file(ctx.mirror_cas.object_path(&s.cas_root)).unwrap();
        let err = build_mvc0(
            &CorpusSpec {
                tier: MvcTier::Mvc0Wedge,
                sources: vec![s],
                analog_mill_universe: None,
                compiled_landbase_digests: Vec::new(),
                pair_corpora: Vec::new(),
                synthetic_flag: false,
            },
            &ctx,
        )
        .unwrap_err();
        assert_eq!(err.code(), REF_267);
        assert!(err.where_().as_str().contains("usfs.fia.tx.2026"));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn tampered_member_218() {
        let (dir, ctx) = temp_root("tamper-218");
        let s = mk_source_input(
            &ctx,
            "usfs.fia.tx.2026",
            MvcTier::Mvc0Wedge,
            LicenceTier::T1PublicDomain,
            b"fia-good",
            utc_day_micros(2026, 4, 1),
            false,
            None,
        );
        let p = ctx.mirror_cas.object_path(&s.cas_root);
        let mut raw = fs::read(&p).unwrap();
        raw[0] ^= 0xff;
        fs::write(&p, &raw).unwrap();
        let err = build_mvc0(
            &CorpusSpec {
                tier: MvcTier::Mvc0Wedge,
                sources: vec![s],
                analog_mill_universe: None,
                compiled_landbase_digests: Vec::new(),
                pair_corpora: Vec::new(),
                synthetic_flag: false,
            },
            &ctx,
        )
        .unwrap_err();
        assert_eq!(err.code(), REF_218);
        assert!(err.where_().as_str().contains("usfs.fia.tx.2026"));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn rows_dropped_nonzero_refused() {
        let (dir, ctx) = temp_root("rows-dropped");
        let mut s = mk_source_input(
            &ctx,
            "tx.ttpt.2026",
            MvcTier::Mvc0Wedge,
            LicenceTier::T1PublicDomain,
            b"ttpt",
            utc_day_micros(2026, 4, 1),
            false,
            None,
        );
        s.quarantine = Some(QuarantineReport {
            source_id: "tx.ttpt.2026".into(),
            dialect_id: "ttpt.v1".into(),
            vendor: "tfs".into(),
            version: "1".into(),
            input_sha256: s.record.content_sha256,
            max_bytes: 1_000_000,
            max_rows: 1000,
            rows_read: 10,
            rows_emitted: 8,
            rows_redacted: 1,
            rows_not_observable: 0,
            rows_dropped: 1,
            notices: Vec::new(),
            pii_tokens_detected: 0,
            cas_digest: s.cas_root,
            stderr_digest: None,
            transferred: false,
        });
        assert_eq!(
            build_mvc0(
                &CorpusSpec {
                    tier: MvcTier::Mvc0Wedge,
                    sources: vec![s],
                    analog_mill_universe: None,
                    compiled_landbase_digests: Vec::new(),
                    pair_corpora: Vec::new(),
                    synthetic_flag: false,
                },
                &ctx,
            )
            .unwrap_err()
            .code(),
            REF_261
        );
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn heldout_not_in_staging() {
        let (dir, ctx) = temp_root("heldout-scan");
        let s = mk_source_input(
            &ctx,
            "usfs.fia.tx.2026",
            MvcTier::Mvc0Wedge,
            LicenceTier::T1PublicDomain,
            b"public-fia",
            utc_day_micros(2026, 4, 1),
            false,
            None,
        );
        let (manifest, _) = build_mvc0(
            &CorpusSpec {
                tier: MvcTier::Mvc0Wedge,
                sources: vec![s],
                analog_mill_universe: None,
                compiled_landbase_digests: Vec::new(),
                pair_corpora: Vec::new(),
                synthetic_flag: false,
            },
            &ctx,
        )
        .unwrap();
        // Fixture post-import sealer custody file (never touched by ingest).
        let sealer = dir.join("sealer_custody");
        fs::create_dir_all(&sealer).unwrap();
        let markers = [
            "VAL_PLOT_CLUSTER_SECRET_48005",
            "SEALER_SEED_DEADBEEF_7711",
            "SELECTION_KEY_PRIV_9900",
        ];
        fs::write(sealer.join("selection.json"), markers.join("\n")).unwrap();
        let mbytes = encode(&manifest).unwrap();
        for tok in markers {
            assert!(!mbytes.windows(tok.len()).any(|w| w == tok.as_bytes()));
            assert!(!dir_contains(&dir.join("staging"), tok.as_bytes()));
            assert!(!dir_contains(&dir.join("exchange"), tok.as_bytes()));
        }
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    #[ignore = "requires a second OS user account without sealer custody access"]
    fn heldout_unreadable_by_agent() {
        // Only exercise an empty host-provisioned test directory. A missing
        // path or an inaccessible parent would not demonstrate this boundary.
        #[cfg(unix)]
        {
            use std::os::unix::fs::MetadataExt;

            let uid = |key| {
                std::env::var(key)
                    .unwrap_or_else(|_| panic!("set {key} on the provisioned test host"))
                    .parse::<u32>()
                    .expect("numeric test account uid")
            };
            let agent = uid("FFOREST_AGENT_TEST_UID");
            let sealer = uid("FFOREST_SEALER_UID");
            assert_ne!(agent, sealer);
            assert_ne!(agent, 0);
            assert_eq!(crate::mirror::current_euid(), Some(agent));
            let dir = std::env::var_os("FFOREST_TEST_SEALER_DIR")
                .expect("supply a dedicated sealer-owned test directory");
            let meta = fs::symlink_metadata(&dir).expect("agent must be able to stat the fixture");
            assert!(meta.is_dir());
            assert_eq!(meta.uid(), sealer);
            assert_eq!(meta.mode() & 0o777, 0o700);
            match fs::read_dir(&dir) {
                Ok(_) => panic!("agent can open the sealer fixture"),
                Err(e) => assert_eq!(e.kind(), std::io::ErrorKind::PermissionDenied),
            }
        }
        #[cfg(not(unix))]
        panic!("requires a Unix test host with distinct agent and sealer accounts");
    }

    #[test]
    fn manifest_identity_stable() {
        let (dir, ctx) = temp_root("stable-id");
        let s1 = mk_source_input(
            &ctx,
            "usfs.fia.tx.2026",
            MvcTier::Mvc0Wedge,
            LicenceTier::T1PublicDomain,
            b"v1",
            utc_day_micros(2026, 4, 1),
            false,
            None,
        );
        let spec1 = CorpusSpec {
            tier: MvcTier::Mvc0Wedge,
            sources: vec![s1],
            analog_mill_universe: None,
            compiled_landbase_digests: Vec::new(),
            pair_corpora: Vec::new(),
            synthetic_flag: false,
        };
        let (_, r1a) = build_mvc0(&spec1, &ctx).unwrap();
        let (_, r1b) = build_mvc0(&spec1, &ctx).unwrap();
        assert_eq!(r1a.manifest_root, r1b.manifest_root);
        let orig_staged = fs::read(r1a.staged_path.join("payload.json")).unwrap();

        let s2 = mk_source_input(
            &ctx,
            "usfs.fia.tx.2026",
            MvcTier::Mvc0Wedge,
            LicenceTier::T1PublicDomain,
            b"v2-changed",
            utc_day_micros(2026, 4, 1),
            false,
            None,
        );
        let (_, r2) = build_mvc0(
            &CorpusSpec {
                sources: vec![s2],
                ..spec1
            },
            &ctx,
        )
        .unwrap();
        assert_ne!(r1a.manifest_root, r2.manifest_root);
        assert_eq!(fs::read(r1a.staged_path.join("payload.json")).unwrap(), orig_staged);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn audit_lists_roots_and_identity() {
        let (dir, ctx) = temp_root("audit");
        let mill_root = promote_bytes(&dir, "FMT-MILLU-1", b"{\"mill\":1}");
        let lb_root = promote_bytes(&dir, "FMT-LB-1", b"lb");
        let pair_root = promote_bytes(&dir, "FMT-FIAPAIR-1", b"pair");
        let ids = mk_source_input(
            &ctx,
            "usfs.ids.r8.2026",
            MvcTier::Mvc0Wedge,
            LicenceTier::T1PublicDomain,
            b"ids",
            utc_day_micros(2026, 6, 1),
            false,
            Some(("POLYGON((0 0,1 0,1 1,0 1,0 0))", None)),
        );
        let mroot = ids.record.coverage_mask_ref.unwrap();
        let (_, rep) = build_mvc0(
            &CorpusSpec {
                tier: MvcTier::Mvc0Wedge,
                sources: vec![ids],
                analog_mill_universe: Some(mill_root),
                compiled_landbase_digests: vec![lb_root],
                pair_corpora: vec![pair_root],
                synthetic_flag: false,
            },
            &ctx,
        )
        .unwrap();
        let audited = audit_corpus(
            &rep.staged_path.join("payload.json"),
            Some(&dir),
            CorpusAuditFlags {
                check_evalid: true,
                check_gaps: true,
                require_real: true,
                verify_promoted_roots: true,
            },
        )
        .unwrap();
        assert_eq!(audited.manifest_root, rep.manifest_root);
        assert_eq!(audited.corpus_id, "mvc0-2026-06-01");
        assert!(audited.allowed_roots.contains(&("FMT-COVMASK-1".into(), mroot)));
        assert!(audited.allowed_roots.contains(&("FMT-MILLU-1".into(), mill_root)));
        assert!(audited.allowed_roots.contains(&("FMT-LB-1".into(), lb_root)));
        assert!(audited.allowed_roots.contains(&("FMT-FIAPAIR-1".into(), pair_root)));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn prop_source_order_invariant() {
        let (dir, ctx) = temp_root("prop-order");
        let items: Vec<CorpusSourceInput> = ["d.2026", "a.2026", "c.2026", "b.2026"]
            .iter()
            .enumerate()
            .map(|(i, id)| {
                mk_source_input(
                    &ctx,
                    id,
                    MvcTier::Mvc0Wedge,
                    LicenceTier::T1PublicDomain,
                    format!("payload-{i}").as_bytes(),
                    utc_day_micros(2026, 1, (i + 1) as u8),
                    false,
                    None,
                )
            })
            .collect();
        let (base, r_base) = build_mvc0(
            &CorpusSpec {
                tier: MvcTier::Mvc0Wedge,
                sources: items.clone(),
                analog_mill_universe: None,
                compiled_landbase_digests: Vec::new(),
                pair_corpora: Vec::new(),
                synthetic_flag: false,
            },
            &ctx,
        )
        .unwrap();
        let base_bytes = encode(&base).unwrap();
        for perm in [[3, 2, 1, 0], [1, 3, 0, 2], [2, 0, 3, 1], [1, 0, 3, 2]] {
            let reordered = perm.iter().map(|&i| items[i].clone()).collect();
            let (m, r) = build_mvc0(
                &CorpusSpec {
                    tier: MvcTier::Mvc0Wedge,
                    sources: reordered,
                    analog_mill_universe: None,
                    compiled_landbase_digests: Vec::new(),
                    pair_corpora: Vec::new(),
                    synthetic_flag: false,
                },
                &ctx,
            )
            .unwrap();
            assert_eq!(r.manifest_root, r_base.manifest_root);
            assert_eq!(encode(&m).unwrap(), base_bytes);
        }
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn prop_licence_join_monotone() {
        let (dir, ctx) = temp_root("prop-lic");
        let s_t1 = mk_source_input(
            &ctx,
            "a.t1.2026",
            MvcTier::Mvc0Wedge,
            LicenceTier::T1PublicDomain,
            b"1",
            utc_day_micros(2026, 1, 1),
            false,
            None,
        );
        let s_t2 = mk_source_input(
            &ctx,
            "b.t2.2026",
            MvcTier::Mvc0Wedge,
            t2_licence(),
            b"2",
            utc_day_micros(2026, 1, 2),
            false,
            None,
        );
        let s_t3 = mk_source_input(
            &ctx,
            "c.t3.2026",
            MvcTier::Mvc0Wedge,
            LicenceTier::T3IsolatedOrFactsOnly {
                boundary: IsolationBoundary::FactsOnlyNoRawExport,
                max_verbatim_bytes: 0,
            },
            b"3",
            utc_day_micros(2026, 1, 3),
            false,
            None,
        );
        let mut prev_tiers = BTreeSet::new();
        for subset in [
            vec![s_t1.clone()],
            vec![s_t1.clone(), s_t2.clone()],
            vec![s_t1, s_t2, s_t3],
        ] {
            let (m, _) = build_mvc0(
                &CorpusSpec {
                    tier: MvcTier::Mvc0Wedge,
                    sources: subset,
                    analog_mill_universe: None,
                    compiled_landbase_digests: Vec::new(),
                    pair_corpora: Vec::new(),
                    synthetic_flag: false,
                },
                &ctx,
            )
            .unwrap();
            assert!(prev_tiers.is_subset(&m.licences.tiers));
            assert!(!m.licences.tiers.contains(&LicenceTierKey::T4));
            prev_tiers = m.licences.tiers;
        }
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn prop_synthetic_absorbing() {
        let (dir, ctx) = temp_root("prop-synth");
        for mask in 1u8..16 {
            let sources: Vec<CorpusSourceInput> = (0..4u8)
                .map(|bit| {
                    mk_source_input(
                        &ctx,
                        &format!("s{bit}.2026"),
                        MvcTier::Mvc0Wedge,
                        LicenceTier::T1PublicDomain,
                        &[mask, bit],
                        utc_day_micros(2026, 1, bit + 1),
                        ((mask >> bit) & 1) == 1,
                        None,
                    )
                })
                .collect();
            let (m, _) = build_mvc0(
                &CorpusSpec {
                    tier: MvcTier::Mvc0Wedge,
                    sources,
                    analog_mill_universe: None,
                    compiled_landbase_digests: Vec::new(),
                    pair_corpora: Vec::new(),
                    synthetic_flag: false,
                },
                &ctx,
            )
            .unwrap();
            assert!(m.synthetic, "mask {mask:#06b} failed to absorb synthetic=true");
        }
        let _ = fs::remove_dir_all(&dir);
    }
}

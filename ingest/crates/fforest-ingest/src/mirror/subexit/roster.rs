//! Release membership comes from the reviewed Python handoff, never from staged files.
//! The handoff is an input from the mirror role, not proof of owner approval or of that role.
use super::*;
use fforest_core::data_contract::{decode_resolvers_toml, decode_sources_toml};
use fforest_core::time::TimeBounds;

const GA: &str = "ga.fia.plot_grm";
const LA: &str = "la.ldaf.pine_saw";
const LAUNCH: [&str; 6] = [
    "tx.ttpt.pine_saw",
    LA,
    "bls.ppi.wpu0811",
    "wa.dnr.auction",
    "bc.bcts.auction",
    GA,
];

#[derive(Clone, Debug)]
pub(super) enum Evidence {
    Receipt(Sha256),
    Pending(String),
}

#[derive(Clone, Debug)]
pub(super) struct Binding {
    pub catalog: String,
    pub stream: String,
    pub vintage: String,
    pub terms: Sha256,
    pub status_sha256: Sha256,
    pub protected: bool,
    pub held: Vec<String>,
    pub evidence: Evidence,
}

#[derive(Clone, Debug)]
pub struct Week1Roster {
    pub(super) manifest: Sha256,
    pub(super) releases: BTreeMap<(String, String), Binding>,
}

impl Week1Roster {
    /// Parse capture.py --handoff (without its transport LF). Cross-check the exact
    /// manifest and decode both registries with their full data-contract readers.
    pub fn from_handoff(
        handoff: &[u8],
        manifest: &[u8],
        sources: &[u8],
        resolvers: &[u8],
    ) -> Result<Self, Refusal> {
        let bad = || ref_at(REF_218, "mirror.subexit.invalid_roster");
        let doc = canonical::decode(handoff).map_err(|_| bad())?;
        canonical::require_fields(&doc, &["manifest_sha256", "bindings"]).map_err(|_| bad())?;
        let digest = sha256(manifest);
        if doc.get("manifest_sha256") != Some(&digest.to_value()) {
            return Err(ref_at(REF_218, "mirror.subexit.manifest_changed"));
        }
        let mut expected: BTreeMap<_, _> = decode_week1_manifest_toml(manifest)?
            .into_iter()
            .map(|r| ((r.source_id, r.release), r.terms_sha256))
            .collect();
        let known: BTreeSet<_> = decode_sources_toml(sources)?
            .into_iter()
            .map(|r| r.key)
            .collect();
        let specs = decode_resolvers_toml("resolvers.toml", resolvers, Some(&known))?;
        let mut launch = BTreeMap::new();
        for spec in specs {
            if LAUNCH.contains(&spec.stream_id.as_str())
                && launch.insert(spec.source_key, spec.stream_id).is_some()
            {
                return Err(ref_at(REF_218, "mirror.subexit.ambiguous_resolver"));
            }
        }
        let mut releases = BTreeMap::new();
        let mut seen = BTreeSet::new();
        let mut identities = BTreeSet::new();
        for row in doc
            .get("bindings")
            .and_then(Value::as_array)
            .ok_or_else(bad)?
        {
            let pending = row.get("pending").is_some();
            canonical::require_fields(
                row,
                &[
                    "publisher",
                    "release",
                    "catalog",
                    "stream",
                    "vintage",
                    "protected",
                    "held",
                    "status_sha256",
                    if pending { "pending" } else { "receipt_sha256" },
                ],
            )
            .map_err(|_| bad())?;
            let text = |k| {
                row.get(k)
                    .and_then(Value::as_str)
                    .filter(|s| !s.trim().is_empty() && s.trim() == *s)
                    .ok_or_else(bad)
            };
            let key = (text("publisher")?.to_owned(), text("release")?.to_owned());
            let catalog = text("catalog")?;
            let stream = text("stream")?;
            let held =
                Vec::<String>::from_value(row.get("held").ok_or_else(bad)?).map_err(|_| bad())?;
            let terms = expected.remove(&key).ok_or_else(bad)?;
            if !identities.insert((catalog, text("release")?))
                || !key
                    .1
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
                || !known.contains(catalog)
                || launch.get(catalog).map_or("none", String::as_str) != stream
                || (stream == GA) != (catalog == "fia.fiadb.ga")
                || (stream == LA) != (catalog == LDAF_SOURCE_KEY)
                || (key.0 == LDAF_SOURCE_KEY && stream != LA)
                || !held.iter().any(|h| h == "BD-110")
                || held.iter().any(|h| h.trim().is_empty())
                || held.windows(2).any(|w| w[0] >= w[1])
            {
                return Err(ref_at(REF_218, "mirror.subexit.release_mismatch"));
            }
            seen.insert(stream);
            releases.insert(
                key,
                Binding {
                    catalog: catalog.into(),
                    terms,
                    status_sha256: Sha256::from_hex_full(text("status_sha256")?)
                        .map_err(|_| bad())?,
                    stream: stream.into(),
                    vintage: text("vintage")?.into(),
                    protected: row
                        .get("protected")
                        .and_then(Value::as_bool)
                        .ok_or_else(bad)?,
                    held,
                    evidence: if pending {
                        Evidence::Pending(text("pending")?.into())
                    } else {
                        Evidence::Receipt(
                            Sha256::from_hex_full(text("receipt_sha256")?).map_err(|_| bad())?,
                        )
                    },
                },
            );
        }
        if !expected.is_empty() || LAUNCH.iter().any(|s| !seen.contains(s)) {
            return Err(ref_at(REF_218, "mirror.subexit.incomplete_roster"));
        }
        Ok(Self {
            manifest: digest,
            releases,
        })
    }

    /// Map the publisher row before staging. A pending or non-stream row cannot be staged.
    /// This does not authorize use as a forecast target (in particular, LDAF is VAL-only).
    pub fn snapshot_target(&self, publisher: &str, release: &str) -> Option<(&str, &str)> {
        let binding = self.releases.get(&(publisher.into(), release.into()))?;
        (binding.stream != "none" && matches!(binding.evidence, Evidence::Receipt(_)))
            .then_some((&binding.catalog, &binding.vintage))
    }

    /// Pending rows come from the verified statuses. Never fall back to a leftover
    /// receipt from an earlier successful retrieval of the same release.
    pub fn pending_rows(&self) -> Vec<PendingSubexitInput> {
        self.releases
            .iter()
            .filter_map(|((source, release), b)| {
                let Evidence::Pending(reason) = &b.evidence else {
                    return None;
                };
                Some(PendingSubexitInput {
                    source_id: source.clone(),
                    release: release.clone(),
                    refusal: ref_at(REF_268, "mirror.week1.pending"),
                    missed_release_event: reason.clone(),
                    held: b.held.clone(),
                })
            })
            .collect()
    }

    /// Verify the current receipt and bytes before writing any first marker.
    /// The caller supplies publication bounds separately from the receipt's retrieval clock.
    #[allow(clippy::too_many_arguments)]
    pub fn stage_capture(
        &self,
        staging: &Path,
        caller_is_mirror: bool,
        publisher: &str,
        release: &str,
        raw_receipt: &[u8],
        body: &[u8],
        terms: &[u8],
        published: TimeBounds,
        operator: &str,
    ) -> Result<StagedSnapshotInput, Refusal> {
        if !caller_is_mirror {
            return Err(ref_at(
                fforest_core::refusal::REF_330,
                "mirror.subexit.stage_role",
            ));
        }
        let bad = || ref_at(REF_218, "mirror.subexit.stage_mismatch");
        let b = self
            .releases
            .get(&(publisher.into(), release.into()))
            .ok_or_else(bad)?;
        let receipt: MirrorReceipt = fforest_core::data_contract::decode(raw_receipt)?;
        receipt.validate()?;
        if b.stream == "none"
            || !matches!(b.evidence, Evidence::Receipt(h) if h == sha256(raw_receipt))
            || receipt.source_id != publisher
            || receipt.content_sha256 != sha256(body)
            || receipt.body_bytes != body.len() as u64
            || receipt.terms_sha256 != b.terms
            || sha256(terms) != b.terms
        {
            return Err(bad());
        }
        let (id, root, _) = crate::leaves::stage_snapshot_vintage(
            staging,
            caller_is_mirror,
            &b.stream,
            &b.catalog,
            release,
            &b.vintage,
            body,
            b.terms,
            published,
            receipt.retrieved.hi,
            operator,
        )?;
        let snapshot_p8 = CasStore::new(staging.join("cas")).get_bytes(root, 1024 * 1024)?;
        if Snapshot::from_p8(&snapshot_p8)?.id() != id {
            return Err(bad());
        }
        Ok(StagedSnapshotInput {
            source_id: publisher.into(),
            release: release.into(),
            snapshot_p8,
        })
    }
}

fn read_regular(path: &Path, limit: u64) -> Result<Vec<u8>, Refusal> {
    use std::io::Read;
    let missing = |_| ref_at(REF_267, "mirror.week1.raw_missing");
    if !fs::symlink_metadata(path).map_err(missing)?.is_file() {
        return Err(ref_at(REF_218, "mirror.week1.raw_type"));
    }
    let mut bytes = Vec::new();
    fs::File::open(path)
        .map_err(missing)?
        .take(limit.saturating_add(1))
        .read_to_end(&mut bytes)
        .map_err(missing)?;
    if bytes.len() as u64 > limit {
        return Err(ref_at(REF_218, "mirror.week1.size_limit"));
    }
    Ok(bytes)
}

impl SubexitRequest {
    /// Read the verified Week-1 store under the Python writer's directory lock, in
    /// manifest order. Keep publication evidence separate from retrieval times.
    /// A failed attempt may leave reusable CAS objects but never partial request lists.
    pub fn prepare_week1(
        &mut self,
        staging: &Path,
        operator: &str,
        max_bytes: u64,
        published: &BTreeMap<(String, String), TimeBounds>,
    ) -> Result<(), Refusal> {
        mirror_role_check_uids(self.caller_euid, self.expected_mirror_uid)?;
        super::super::mirror_role_check(self.expected_mirror_uid)?;
        if !matches!(&self.firewall, Some(fw) if fw.verdict == Verdict::Pass) {
            return Err(ref_at(super::REF_240, "mirror.subexit.firewall_required"));
        }
        let mismatch = || ref_at(REF_218, "mirror.week1.stale_handoff");
        if self.roster.manifest != sha256(&self.manifest_bytes)
            || !self.captured.is_empty()
            || !self.pending.is_empty()
            || !self.staged_snapshots.is_empty()
        {
            return Err(mismatch());
        }
        let mirror = self.mirror_store_root.join("week1");
        let lock =
            fs::File::open(&mirror).map_err(|_| ref_at(REF_267, "mirror.week1.missing_store"))?;
        lock.lock_shared()
            .map_err(|_| ref_at(REF_218, "mirror.week1.store_lock"))?;
        let store = CasStore::new(&self.mirror_store_root);
        let mut captures = Vec::new();
        let mut snapshots = Vec::new();
        for row in decode_week1_manifest_toml(&self.manifest_bytes)? {
            let key = (row.source_id, row.release);
            let b = self.roster.releases.get(&key).ok_or_else(mismatch)?;
            if !key
                .0
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || b"._-".contains(&c))
            {
                return Err(mismatch());
            }
            let name = format!("{}__{}.json", key.0, key.1);
            let bytes = read_regular(&mirror.join("status").join(&name), max_bytes)?;
            if sha256(&bytes) != b.status_sha256 {
                return Err(mismatch());
            }
            let status = canonical::decode(&bytes).map_err(|_| mismatch())?;
            if status.get("source_id").and_then(Value::as_str) != Some(key.0.as_str())
                || status.get("release").and_then(Value::as_str) != Some(key.1.as_str())
            {
                return Err(mismatch());
            }
            let state = status.get("status").and_then(Value::as_str);
            let digest = match &b.evidence {
                Evidence::Pending(reason) => {
                    if state != Some("pending")
                        || status
                            .get("refusal")
                            .and_then(|v| v.get("reason"))
                            .and_then(Value::as_str)
                            != Some(reason.as_str())
                    {
                        return Err(mismatch());
                    }
                    continue;
                }
                Evidence::Receipt(sha) => *sha,
            };
            if state != Some("captured")
                || status.get("custody").and_then(Value::as_bool) != Some(b.protected)
                || status.get("receipt_sha256") != Some(&digest.to_value())
                || (row.protected && !b.protected)
            {
                return Err(mismatch());
            }
            let raw = read_regular(&mirror.join("receipts").join(name), max_bytes)?;
            if sha256(&raw) != digest {
                return Err(mismatch());
            }
            let receipt: MirrorReceipt = fforest_core::data_contract::decode(&raw)?;
            receipt.validate()?;
            if receipt.source_id != key.0 || receipt.terms_sha256 != row.terms_sha256 {
                return Err(mismatch());
            }
            let zone = if b.protected {
                &self.custody_root
            } else {
                &self.mirror_store_root
            };
            let payload = format!("week1/raw/{}", receipt.content_sha256);
            let licence = format!("week1/raw/{}", receipt.terms_sha256);
            let body = read_regular(&zone.join(&payload), max_bytes)?;
            let terms = read_regular(&zone.join(&licence), max_bytes)?;
            if receipt.body_bytes != body.len() as u64
                || sha256(&body) != receipt.content_sha256
                || sha256(&terms) != receipt.terms_sha256
            {
                return Err(mismatch());
            }
            if b.stream != "none" {
                let bounds = published
                    .get(&key)
                    .ok_or_else(|| ref_at(REF_267, "mirror.week1.publication_bounds"))?;
                snapshots.push(self.roster.stage_capture(
                    staging, true, &key.0, &key.1, &raw, &body, &terms, *bounds, operator,
                )?);
            }
            captures.push(CapturedSubexitInput {
                manifest_source_id: key.0.clone(),
                manifest_release: key.1.clone(),
                source_id: key.0,
                release: key.1,
                canonical_url: row.url,
                receipt,
                receipt_digest: CasStore::compute_root(&raw)?,
                content_cas_root: (!b.protected).then(|| store.put_bytes(&body)).transpose()?,
                terms_cas_root: (!b.protected)
                    .then(|| store.put_bytes(&terms))
                    .transpose()?,
                custody_locator: b.protected.then(|| format!("custody://{payload}")),
                custody_payload_relpath: b.protected.then_some(payload),
                custody_terms_relpath: b.protected.then_some(licence),
                protected: b.protected,
                synthetic: self.allow_synthetic_fixture,
                vintage: b.vintage.clone(),
                mirror_written: true,
                max_bytes,
            });
        }
        self.captured = captures;
        self.staged_snapshots = snapshots;
        self.pending = self.roster.pending_rows();
        Ok(())
    }
}

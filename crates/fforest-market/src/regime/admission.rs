//! §15.3/§15.8 response-card admission (`BD-181`, `B3D-WP-05b-14`, `FFOREST-REF-143`) and
//! `KILL-REG-LEGAL` frozen reviewed-library fallback (`BD-182`, `B3D-WP-05b-13`).
//!
//! Pure K2 module: wires `fforest-growth::cards::applicable_card` directly into
//! `fforest-market::regime` so every treatment action in a `RegimeSpec` must be covered by an
//! admitted `ResponseCard` matching both the stand's §26.5 `StandClassRule.class_key`
//! (`GrowthValidity.regimes`) and its validity box at the treatment date.

use super::fmt_regime::decode_spec;
use super::legality::{self, SimEditionTable};
use super::types::{Action, LegalityReceipt, RegimeSpec, SitePrepKind, Trigger, read_field};
use fforest_core::canonical::{self, Canonical, Error as CanonicalError, Value, obj, require_fields};
use fforest_core::evidence_outcome::{EvidenceOutcome, KillAssessment};
use fforest_core::ids::{Digest32, KillId, RegimeId, Sha256, WorldKind};
use fforest_core::refusal::{REF_146, REF_218, Refusal};
use fforest_core::sha256::sha256;
use fforest_growth::cards::{CardChoice, CardSet, StandFacts, TreatmentKind, applicable_card};
use std::collections::{BTreeMap, BTreeSet};

/// Registered kill-switch identifier armed by `GATE-REG-LEGAL-01` (§15.8, §36).
pub const KILL_REG_LEGAL_ID: &str = "KILL-REG-LEGAL";

/// Domain label for `GATE-REG-LEGAL-01` reviewed library manifest & kill-assessment digests.
pub const KILL_REG_LEGAL_DOMAIN: &str = "GATE-REG-LEGAL-01/kill-reg-legal";

fn ref_146(locator: &str) -> Refusal {
    Refusal::at(REF_146, locator).expect("registered REF_146")
}

fn ref_218(locator: &str) -> Refusal {
    Refusal::at(REF_218, locator).expect("registered REF_218")
}

/// Six legality families tested by `GATE-REG-LEGAL-01` (§15.8, `BD-182`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum LegalityFamily {
    Order,
    Age,
    RegenerationWindow,
    MissingLawfulExitOrWaste,
    TriggerObservability,
    MissingCard,
}

impl LegalityFamily {
    pub const ALL: [Self; 6] = [
        Self::Order,
        Self::Age,
        Self::RegenerationWindow,
        Self::MissingLawfulExitOrWaste,
        Self::TriggerObservability,
        Self::MissingCard,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Order => "order",
            Self::Age => "age",
            Self::RegenerationWindow => "regeneration_window",
            Self::MissingLawfulExitOrWaste => "missing_lawful_exit_or_waste",
            Self::TriggerObservability => "trigger_observability",
            Self::MissingCard => "missing_card",
        }
    }

    pub fn from_name(s: &str) -> Option<Self> {
        match s {
            "order" => Some(Self::Order),
            "age" => Some(Self::Age),
            "regeneration_window" => Some(Self::RegenerationWindow),
            "missing_lawful_exit_or_waste" => Some(Self::MissingLawfulExitOrWaste),
            "trigger_observability" => Some(Self::TriggerObservability),
            "missing_card" => Some(Self::MissingCard),
            _ => None,
        }
    }

    /// Expected §15.6 refusal code (exit 3) for illegal specs in this family.
    pub const fn expected_refusal_code(self) -> u16 {
        match self {
            Self::Order | Self::Age => 140,
            Self::RegenerationWindow => 141,
            Self::TriggerObservability => 142,
            Self::MissingCard => 143,
            Self::MissingLawfulExitOrWaste => 144,
        }
    }
}

/// Map a §15.4 silvicultural [`Action`] to the §14.4 [`TreatmentKind`] requiring an admitted
/// response card (`BD-181`, `INV-REG-5`).
pub const fn action_treatment_kind(action: &Action) -> Option<TreatmentKind> {
    match action {
        Action::SitePrep { kind } => match kind {
            SitePrepKind::None => None,
            SitePrepKind::MechanicalBed
            | SitePrepKind::ShearPile
            | SitePrepKind::Rip
            | SitePrepKind::ChemicalOnly
            | SitePrepKind::PrescribedBurn => Some(TreatmentKind::SitePrep),
        },
        Action::Herbicide { .. } => Some(TreatmentKind::Herbicide),
        Action::Fertilize { .. } => Some(TreatmentKind::FertilizeNP),
        Action::Thin { .. } => Some(TreatmentKind::Thin),
        Action::Prune { .. } => Some(TreatmentKind::Prune),
        Action::Plant { .. }
        | Action::Defer { .. }
        | Action::FinalHarvest { .. }
        | Action::Regenerate { .. }
        | Action::Retain { .. } => None,
    }
}

/// Caller-supplied stand state and §26.5 `StandClassRule.class_key` (`stand_facts.metrics.regime_class`)
/// for response-card admission at each treatment step (`BD-181`, `B3D-WP-05b-14`).
#[derive(Clone, Debug, PartialEq)]
pub struct StandTreatmentContext {
    pub stand_facts: StandFacts,
}

impl StandTreatmentContext {
    pub fn new(stand_facts: StandFacts) -> Self {
        Self { stand_facts }
    }

    /// Derive stand facts evaluated at a treatment step's date: when the step trigger names an
    /// explicit age `Trigger::Age(age)`, `metrics.age_y` is updated to `Some(age)` so
    /// `GrowthValidity.age_y` is checked at the treatment date (`B3D-WP-05b-14`). For non-age
    /// triggers (`Date`, `Observed`, `PriceBand`), caller-supplied `metrics.age_y` is preserved
    /// verbatim (never fabricating an age when `None`, so `BoxEdge::AgeMissing` refuses `143`).
    pub fn facts_at_step(&self, trigger: &Trigger, _action: &Action) -> StandFacts {
        let mut facts = self.stand_facts.clone();
        if let Trigger::Age(age) = trigger {
            facts.metrics.age_y = Some(*age);
        }
        facts
    }
}

/// Admit response cards for every treatment step in `spec` (`BD-181`, `INV-REG-5`, `B3D-WP-05b-14`).
///
/// Refuses `FFOREST-REF-143` (`NoResponseCard`, exit 3) when any treatment action lacks an
/// admitted card covering the stand's `class_key` (`GrowthValidity.regimes`) and validity box at
/// the treatment date.
#[allow(clippy::result_large_err)]
pub fn admit_regime_cards(
    spec: &RegimeSpec,
    stand: &StandTreatmentContext,
    world: &WorldKind,
    cards: &CardSet,
) -> Result<Vec<CardChoice>, Refusal> {
    let mut chosen = Vec::new();
    for (trigger, action) in &spec.steps {
        let Some(treatment) = action_treatment_kind(action) else {
            continue;
        };
        let facts = stand.facts_at_step(trigger, action);
        let choice = applicable_card(treatment, &facts, world, cards)?;
        chosen.push(choice);
    }
    Ok(chosen)
}

/// Combined legality receipt and admitted treatment response cards for a compiled `RegimeSpec`
/// (`BD-180` + `BD-181`).
#[derive(Clone, Debug, PartialEq)]
pub struct AdmittedRegimeCompilation {
    pub receipt: LegalityReceipt,
    pub cards: Vec<CardChoice>,
}

/// Run fixed-precedence legality checks (`BD-180`, `146/142/218/140/141/144`) followed by
/// response-card class-key and box admission (`BD-181`, `143`).
#[allow(clippy::result_large_err)]
pub fn compile_admit_regime(
    spec: &RegimeSpec,
    world: &WorldKind,
    editions: &SimEditionTable,
    stand: &StandTreatmentContext,
    cards: &CardSet,
) -> Result<AdmittedRegimeCompilation, Refusal> {
    let receipt = legality::check(spec, world, editions)?;
    let chosen = admit_regime_cards(spec, stand, world, cards)?;
    Ok(AdmittedRegimeCompilation {
        receipt,
        cards: chosen,
    })
}

/// One reviewed spec entry in `docs/delivery/gates/GATE-REG-LEGAL-01/library/manifest.json`
/// (`KILL-REG-LEGAL` fallback, `B3D-WP-05b-13`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReviewedLibraryEntry {
    pub spec_name: String,
    pub family: String,
    pub file: String,
    pub sha256: Sha256,
    pub regime_id: RegimeId,
}

impl Canonical for ReviewedLibraryEntry {
    fn to_value(&self) -> Value {
        obj([
            ("family", Value::str(&self.family)),
            ("file", Value::str(&self.file)),
            ("regime_id", self.regime_id.to_value()),
            ("sha256", self.sha256.to_value()),
            ("spec_name", Value::str(&self.spec_name)),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        require_fields(value, &["family", "file", "regime_id", "sha256", "spec_name"])?;
        Ok(Self {
            spec_name: read_field(value, "spec_name")?,
            family: read_field(value, "family")?,
            file: read_field(value, "file")?,
            sha256: read_field(value, "sha256")?,
            regime_id: read_field(value, "regime_id")?,
        })
    }
}

/// Canonical SHA-256 manifest of frozen reviewed `RegimeSpec` P-8 JSON files (`B3D-WP-05b-13`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReviewedLibraryManifest {
    pub gate: String,
    pub entries: Vec<ReviewedLibraryEntry>,
}

impl ReviewedLibraryManifest {
    /// Decode and validate a canonical P-8 `ReviewedLibraryManifest` (`FFOREST-REF-218` on malformed
    /// or unsorted entries).
    #[allow(clippy::result_large_err)]
    pub fn from_p8_bytes(bytes: &[u8]) -> Result<Self, Refusal> {
        let manifest: Self = canonical::from_bytes(bytes)
            .map_err(|_| ref_218("regime.reviewed_library.manifest_decode"))?;
        if manifest.gate != "GATE-REG-LEGAL-01" || manifest.entries.is_empty() {
            return Err(ref_218("regime.reviewed_library.manifest_invalid"));
        }
        let mut seen_names = BTreeSet::new();
        let mut seen_files = BTreeSet::new();
        let mut seen_sha256 = BTreeSet::new();
        let mut seen_regime_ids = BTreeSet::new();
        let mut prev_name: Option<&str> = None;
        for entry in &manifest.entries {
            if entry.spec_name.is_empty()
                || entry.file.is_empty()
                || LegalityFamily::from_name(&entry.family).is_none()
            {
                return Err(ref_218("regime.reviewed_library.manifest_entry_invalid"));
            }
            if let Some(prev) = prev_name
                && entry.spec_name.as_str() <= prev
            {
                return Err(ref_218("regime.reviewed_library.manifest_unsorted"));
            }
            prev_name = Some(entry.spec_name.as_str());
            if !seen_names.insert(entry.spec_name.clone())
                || !seen_files.insert(entry.file.clone())
                || !seen_sha256.insert(entry.sha256)
                || !seen_regime_ids.insert(entry.regime_id)
            {
                return Err(ref_218("regime.reviewed_library.manifest_duplicate"));
            }
        }
        Ok(manifest)
    }

    /// Encode this manifest as canonical P-8 JSON bytes.
    #[allow(clippy::result_large_err)]
    pub fn to_p8_bytes(&self) -> Result<Vec<u8>, Refusal> {
        canonical::to_bytes(self).map_err(|_| ref_218("regime.reviewed_library.manifest_encode"))
    }

    /// Verify a candidate spec's canonical P-8 bytes against the manifest's pinned SHA-256 and
    /// `RegimeId` entries (`B3D-WP-05b-13`).
    pub fn contains_spec_digest(&self, spec_sha256: Sha256, regime_id: RegimeId) -> bool {
        self.entries
            .iter()
            .any(|e| e.sha256 == spec_sha256 && e.regime_id == regime_id)
    }

    /// Verify a candidate spec's canonical P-8 bytes against the manifest's pinned SHA-256,
    /// `RegimeId`, and exact [`LegalityFamily`] (`KILL-REG-LEGAL` cross-family isolation).
    pub fn contains_spec_for_family(
        &self,
        family: LegalityFamily,
        spec_sha256: Sha256,
        regime_id: RegimeId,
    ) -> bool {
        self.entries.iter().any(|e| {
            e.family == family.as_str() && e.sha256 == spec_sha256 && e.regime_id == regime_id
        })
    }

    /// Verify that a file's raw P-8 bytes match its declared manifest row (`SHA-256` and `RegimeId`).
    #[allow(clippy::result_large_err)]
    pub fn verify_entry_bytes(&self, file: &str, bytes: &[u8]) -> Result<&ReviewedLibraryEntry, Refusal> {
        let entry = self
            .entries
            .iter()
            .find(|e| e.file == file)
            .ok_or_else(|| ref_218("regime.reviewed_library.file_not_in_manifest"))?;
        let actual = sha256(bytes);
        if actual != entry.sha256 {
            return Err(ref_218("regime.reviewed_library.sha256_mismatch"));
        }
        let spec = decode_spec(bytes)?;
        if spec.id != entry.regime_id {
            return Err(ref_218("regime.reviewed_library.regime_id_mismatch"));
        }
        Ok(entry)
    }
}

impl Canonical for ReviewedLibraryManifest {
    fn to_value(&self) -> Value {
        obj([
            ("entries", self.entries.to_value()),
            ("gate", Value::str(&self.gate)),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        require_fields(value, &["entries", "gate"])?;
        Ok(Self {
            gate: read_field(value, "gate")?,
            entries: read_field(value, "entries")?,
        })
    }
}

/// Per-family `KILL-REG-LEGAL` compiler switch (`B3D-WP-05b-13`).
///
/// Any family marked killed disables general compilation for that family and admits **only**
/// specs whose canonical P-8 bytes match an entry in the frozen [`ReviewedLibraryManifest`].
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FamilyKillSwitch {
    killed: BTreeSet<LegalityFamily>,
}

impl FamilyKillSwitch {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn mark_killed(&mut self, family: LegalityFamily) {
        self.killed.insert(family);
    }

    pub fn is_killed(&self, family: LegalityFamily) -> bool {
        self.killed.contains(&family)
    }

    pub fn killed_families(&self) -> impl Iterator<Item = LegalityFamily> + '_ {
        self.killed.iter().copied()
    }

    pub fn is_empty(&self) -> bool {
        self.killed.is_empty()
    }

    /// Build one canonical §36.1 [`KillAssessment`] (`KILL-REG-LEGAL`) per family that suffered at
    /// least one misdisposition (`BD-182`).
    #[allow(clippy::result_large_err)]
    pub fn build_kill_assessments(
        misdisposed_by_family: &BTreeMap<LegalityFamily, Vec<String>>,
    ) -> Result<Vec<(LegalityFamily, KillAssessment)>, Refusal> {
        let kill_id = KillId::new(KILL_REG_LEGAL_ID)
            .map_err(|_| ref_218("regime.kill_reg_legal.invalid_kill_id"))?;
        let mut out = Vec::new();
        for (&family, spec_ids) in misdisposed_by_family {
            if spec_ids.is_empty() {
                continue;
            }
            let mut canonical_spec_ids = spec_ids.clone();
            canonical_spec_ids.sort();
            canonical_spec_ids.dedup();
            let support_doc = obj([
                ("family", Value::str(family.as_str())),
                ("gate", Value::str("GATE-REG-LEGAL-01")),
                ("misdisposed_specs", canonical_spec_ids.to_value()),
            ]);
            let support_bytes = canonical::encode(&support_doc)
                .map_err(|_| ref_218("regime.kill_reg_legal.support_encode"))?;
            let disp_doc = obj([
                ("action", Value::str("switch_family_to_frozen_reviewed_library")),
                ("family", Value::str(family.as_str())),
                (
                    "library",
                    Value::str("docs/delivery/gates/GATE-REG-LEGAL-01/library/manifest.json"),
                ),
            ]);
            let disp_bytes = canonical::encode(&disp_doc)
                .map_err(|_| ref_218("regime.kill_reg_legal.disposition_encode"))?;
            let reentry_doc = obj([
                ("condition", Value::str("family_repasses_gate_reg_legal_01_60_of_60")),
                ("family", Value::str(family.as_str())),
            ]);
            let reentry_bytes = canonical::encode(&reentry_doc)
                .map_err(|_| ref_218("regime.kill_reg_legal.reentry_encode"))?;
            out.push((
                family,
                KillAssessment {
                    kill: kill_id.clone(),
                    outcome: EvidenceOutcome::InvalidMechanism,
                    support: Digest32::derive(KILL_REG_LEGAL_DOMAIN, &support_bytes),
                    material_band: None,
                    additional_evidence_cost: None,
                    research_option_value: None,
                    disposition: Digest32::derive(KILL_REG_LEGAL_DOMAIN, &disp_bytes),
                    reentry: Some(Digest32::derive(KILL_REG_LEGAL_DOMAIN, &reentry_bytes)),
                },
            ));
        }
        Ok(out)
    }
}

/// Borrowed `KILL-REG-LEGAL` enforcement policy pairing the per-family switch with its verified
/// reviewed-library manifest (`B3D-WP-05b-13`).
#[derive(Clone, Copy, Debug)]
pub struct KillRegLegalGuard<'a> {
    pub kill_switch: &'a FamilyKillSwitch,
    pub library: &'a ReviewedLibraryManifest,
}

/// Enforce `KILL-REG-LEGAL` before running `compile_admit_regime` (`B3D-WP-05b-13`):
/// - If `family` is NOT killed, compiles normally via [`compile_admit_regime`].
/// - If `family` IS killed, computes SHA-256 of canonical P-8 `encode_spec(spec)` and admits ONLY
///   specs pinned in `guard.library`; any spec outside the manifest refuses `FFOREST-REF-146`
///   (exit 3).
#[allow(clippy::result_large_err)]
pub fn compile_admit_with_kill_switch(
    family: LegalityFamily,
    spec: &RegimeSpec,
    world: &WorldKind,
    editions: &SimEditionTable,
    stand: &StandTreatmentContext,
    cards: &CardSet,
    guard: KillRegLegalGuard<'_>,
) -> Result<AdmittedRegimeCompilation, Refusal> {
    if guard.kill_switch.is_killed(family) {
        let p8_bytes = canonical::to_bytes(spec)
            .map_err(|_| ref_218("regime.kill_reg_legal.spec_encode"))?;
        let digest = sha256(&p8_bytes);
        if !guard
            .library
            .contains_spec_for_family(family, digest, spec.id)
        {
            let loc = format!(
                "regime.kill_reg_legal.{}.not_in_reviewed_library",
                family.as_str()
            );
            return Err(ref_146(&loc));
        }
    }
    compile_admit_regime(spec, world, editions, stand, cards)
}

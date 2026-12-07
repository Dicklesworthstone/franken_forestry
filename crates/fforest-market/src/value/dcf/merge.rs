//! Checked unions retain original cash admissions, including empty sources.
//! No source is authenticated here and no terminal value is supplied.

use super::*;

pub const MAX_CASH_MERGE_PARENTS: usize = 1024;
const MAX_CASH_ADMISSIONS: usize = 4096;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum CashAdmissionKind {
    ContractReplay,
    ScenarioProjection,
    ScenarioCosts,
}

/// Original checked source, retained independently of how unions are grouped.
/// Exclusive source keys identify accounting contributions, not general price
/// documents that several independent contributions may legitimately share.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CashAdmission {
    kind: CashAdmissionKind,
    reference: Digest32,
    declaration: Option<ValueSource>,
    available_at: ForestTime,
    evidence: EvidenceClass,
    draw: Option<ScenarioDrawId>,
    exclusive_sources: Vec<Digest32>,
    rows: usize,
    cash: Digest32,
    extension: Option<ContractCashExtension>,
}
impl CashAdmission {
    pub fn kind(&self) -> CashAdmissionKind {
        self.kind
    }
    pub fn reference(&self) -> Digest32 {
        self.reference
    }
    pub fn declaration(&self) -> Option<&ValueSource> {
        self.declaration.as_ref()
    }
    pub fn available_at(&self) -> ForestTime {
        self.available_at
    }
    pub fn evidence(&self) -> &EvidenceClass {
        &self.evidence
    }
    pub fn draw(&self) -> Option<ScenarioDrawId> {
        self.draw
    }
    pub fn exclusive_sources(&self) -> &[Digest32] {
        &self.exclusive_sources
    }
    pub fn rows(&self) -> usize {
        self.rows
    }
    /// Digest of this leaf's sorted canonical cash rows, including multiplicity.
    pub fn cash_digest(&self) -> Digest32 {
        self.cash
    }
    pub fn contract_extension(&self) -> Option<&ContractCashExtension> {
        self.extension.as_ref()
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CashMergeProof {
    parents: Vec<CashAdmission>,
    available_at: ForestTime,
    evidence: EvidenceClass,
    draw: Option<ScenarioDrawId>,
    scale: u8,
    bytes: Vec<u8>,
    digest: Digest32,
    work_used: u64,
}
impl CashMergeProof {
    pub fn parents(&self) -> &[CashAdmission] {
        &self.parents
    }
    pub fn available_at(&self) -> ForestTime {
        self.available_at
    }
    pub fn evidence(&self) -> &EvidenceClass {
        &self.evidence
    }
    pub fn draw(&self) -> Option<ScenarioDrawId> {
        self.draw
    }
    pub fn currency_scale(&self) -> u8 {
        self.scale
    }
    pub fn p8_bytes(&self) -> &[u8] {
        &self.bytes
    }
    pub fn digest(&self) -> Digest32 {
        self.digest
    }
    /// Bounded admission units: rows, leaf admissions, exclusive source keys,
    /// and canonical output bytes. This is not the discount arithmetic budget.
    pub fn work_used(&self) -> u64 {
        self.work_used
    }
}

impl CashSet {
    /// Join checked contract, physical-projection and supplied-cost cash on
    /// exactly one total-cash world/support/currency/economic basis. Raw
    /// `supplied` inputs have no checked lineage and are refused.
    ///
    /// Original admissions are flattened, making order and grouping immaterial.
    /// The same replay, contract, projection or expense contribution cannot
    /// enter twice, including through a nested union. Equal-valued independent
    /// payments remain additive. Different physical projections for one world
    /// and tree list conservatively conflict; disjoint periods are not inferred.
    /// Projected sale proceeds cannot mix with actual contract cash without a
    /// separate proof that their economic contributions are disjoint.
    pub fn merge_checked(
        parents: &[&CashSet],
        bases: &MoneyBasisBook,
        units: &FaUnitScales,
        work_limit: u64,
    ) -> Result<Self, DcfError> {
        WorkBudget::new(work_limit)?;
        if parents.is_empty() || parents.len() > MAX_CASH_MERGE_PARENTS {
            return Err(merge_error(
                218,
                "parents",
                "nonempty bounded checked parent roster required",
            ));
        }
        let basis = &parents[0].basis;
        check_basis(basis, bases, units)?;
        let scale = units.scale(&basis.unit)?;
        let mut row_count = 0usize;
        let mut leaf_count = 0usize;
        let mut extension_bytes = 0usize;
        for parent in parents {
            if &parent.basis != basis {
                return Err(merge_error(
                    102,
                    "basis",
                    "complete cash world, support, denominator or money basis differs",
                ));
            }
            if parent.admitted_scale.is_none() {
                return Err(merge_error(
                    218,
                    "parent",
                    "parent has no checked cash provenance",
                ));
            }
            if parent.admitted_scale != Some(scale) {
                return Err(merge_error(
                    115,
                    "scale",
                    "checked parent scale differs from the admitted currency",
                ));
            }
            row_count = row_count.saturating_add(parent.lines.len());
            leaf_count =
                leaf_count.saturating_add(parent.merged.as_ref().map_or(1, |m| m.parents.len()));
            if let Some(merged) = &parent.merged {
                for leaf in &merged.parents {
                    extension_bytes = extension_bytes.saturating_add(
                        leaf.extension
                            .as_ref()
                            .map_or(0, |proof| proof.p8_bytes().len()),
                    );
                }
            } else {
                extension_bytes = extension_bytes.saturating_add(
                    parent
                        .replay_extension
                        .as_ref()
                        .map_or(0, |proof| proof.p8_bytes().len()),
                );
            }
        }
        if row_count > MAX_DCF_ROWS
            || leaf_count > MAX_CASH_ADMISSIONS
            || extension_bytes > MAX_DCF_BYTES
            || row_count
                .saturating_add(leaf_count)
                .saturating_add(extension_bytes) as u64
                > work_limit
        {
            return Err(limit_error());
        }

        let mut admissions = Vec::with_capacity(leaf_count);
        for parent in parents {
            if let Some(merged) = &parent.merged {
                admissions.extend(merged.parents.iter().cloned());
            } else {
                admissions.push(leaf_admission(parent)?);
            }
        }
        admissions.sort_by_key(|a| (a.kind, a.reference));
        if admissions
            .iter()
            .any(|a| a.kind == CashAdmissionKind::ContractReplay)
            && admissions
                .iter()
                .any(|a| a.kind == CashAdmissionKind::ScenarioProjection)
        {
            return Err(merge_error(
                218,
                "sources",
                "projected sale proceeds and actual contract cash require a separate disjoint-contribution proof",
            ));
        }
        let mut references = BTreeSet::new();
        let mut exclusive = BTreeSet::new();
        let mut scenario = None;
        let mut latest = admissions[0].available_at;
        let mut class = admissions[0].evidence.clone();
        for admission in &admissions {
            if !references.insert(admission.reference) {
                return Err(merge_error(
                    218,
                    "parents",
                    "same original cash admission appears more than once",
                ));
            }
            for source in &admission.exclusive_sources {
                if !exclusive.insert(*source) {
                    return Err(merge_error(
                        218,
                        "sources",
                        "overlapping contract, physical projection or expense contribution",
                    ));
                }
            }
            if let Some(draw) = admission.draw {
                check_draw(&mut scenario, draw)?;
            }
            latest = latest.max(admission.available_at);
            class = evidence::meet(&class, &admission.evidence);
        }
        let shape = row_count
            .saturating_add(leaf_count)
            .saturating_add(exclusive.len());
        if shape > MAX_DCF_ROWS * 3 || shape as u64 > work_limit {
            return Err(limit_error());
        }

        let zero = Money::from_minor_units(0, basis.unit.clone(), basis.money, bases, units)?;
        let mut occurrences = BTreeSet::new();
        let mut disposals = BTreeSet::new();
        let mut ordered = Vec::with_capacity(row_count);
        for parent in parents {
            for row in &parent.lines {
                check_line_shape(row)?;
                check_amount(&row.cash.amount, &zero, bases, units)?;
                latest = latest.max(row.available_at);
                class = evidence::meet(&class, &row.source.class);
                match row.tag {
                    CashTag::Scenario { draw } => check_draw(&mut scenario, draw)?,
                    CashTag::Realized { occurrence } => {
                        if row.available_at < row.cash.settlement_at {
                            return Err(merge_error(
                                108,
                                "available_at",
                                "realized cash predates its settlement",
                            ));
                        }
                        if !occurrences.insert(occurrence) {
                            return Err(merge_error(
                                218,
                                "occurrence",
                                "one realized receipt occurs in more than one parent",
                            ));
                        }
                    }
                }
                if let CashPurpose::Disposal { rights } = &row.purpose {
                    if rights.is_empty() {
                        return Err(merge_error(218, "rights", "empty disposal scope"));
                    }
                    for right in rights {
                        if !disposals.insert(*right) {
                            return Err(DcfError::TerminalValueDoubleCounted { right: *right });
                        }
                    }
                }
                ordered.push((canonical::encode(&line_value(row))?, row.clone()));
            }
        }
        ordered.sort_by(|a, b| a.0.cmp(&b.0));
        let mut proof = CashMergeProof {
            parents: admissions,
            available_at: latest,
            evidence: class,
            draw: scenario,
            scale,
            bytes: Vec::new(),
            digest: Digest32([0; 32]),
            work_used: 0,
        };
        proof.bytes = bounded_encode(&obj([
            ("method", Value::str("checked-cash-merge-v1")),
            ("basis", basis_value(basis, scale)),
            ("admissions", provenance_value(&proof)),
            (
                "cash",
                Value::Array(ordered.iter().map(|(_, row)| line_value(row)).collect()),
            ),
        ]))?;
        proof.work_used = (shape as u64)
            .saturating_add(extension_bytes as u64)
            .saturating_add(proof.bytes.len() as u64);
        if proof.work_used > work_limit {
            return Err(limit_error());
        }
        proof.digest = Digest32::derive("fforest-market/value/checked-cash-merge-v1", &proof.bytes);
        Ok(Self {
            basis: basis.clone(),
            lines: ordered.into_iter().map(|(_, row)| row).collect(),
            replay: None,
            replay_available_at: None,
            replay_evidence: None,
            scenario_projection: None,
            admitted_scale: Some(scale),
            replay_contract: None,
            replay_extension: None,
            merged: Some(proof),
        })
    }

    /// Admit explicit supplied scenario expenses, including deliberate zeros.
    /// Only nonpositive Operating/Carry rows are accepted, in one Sim world,
    /// total-cash coordinate and draw. Each row's source reference identifies
    /// one economic cost contribution; it must be unique and stable across
    /// revised aggregate declarations. Do not use a shared price document as
    /// that identity. The driver owns completeness and action/interval binding.
    ///
    /// The aggregate source is supplied provenance, not payment authority.
    /// Evidence is capped at Assumed and all availability bounds are retained.
    #[allow(clippy::too_many_arguments)]
    pub fn scenario_costs(
        basis: DcfBasis,
        draw: ScenarioDrawId,
        lines: Vec<CashLine>,
        source: ValueSource,
        available_at: ForestTime,
        bases: &MoneyBasisBook,
        units: &FaUnitScales,
        work_limit: u64,
    ) -> Result<Self, DcfError> {
        WorkBudget::new(work_limit)?;
        if lines.len() > MAX_DCF_ROWS || lines.len() as u64 > work_limit {
            return Err(limit_error());
        }
        check_basis(&basis, bases, units)?;
        if !matches!(basis.world, WorldKind::Sim { .. }) {
            return Err(merge_error(
                114,
                "world",
                "supplied scenario costs require a Sim world",
            ));
        }
        let scale = units.scale(&basis.unit)?;
        let zero = Money::from_minor_units(0, basis.unit.clone(), basis.money, bases, units)?;
        let mut class = evidence::meet(&EvidenceClass::Assumed, &source.class);
        let mut sources = BTreeSet::new();
        sources.insert(source_key(
            "fforest-market/value/scenario-declaration-v1",
            source.reference.digest,
        ));
        let mut contributions = BTreeSet::new();
        let mut ordered = Vec::with_capacity(lines.len());
        for row in lines {
            check_line_shape(&row)?;
            check_amount(&row.cash.amount, &zero, bases, units)?;
            if row.cash.amount.mantissa > 0
                || !matches!(row.purpose, CashPurpose::Operating | CashPurpose::Carry)
            {
                return Err(merge_error(
                    110,
                    "cost",
                    "scenario expense must be nonpositive Operating or Carry cash",
                ));
            }
            if row.tag != (CashTag::Scenario { draw }) {
                return Err(merge_error(
                    123,
                    "draw",
                    "every supplied expense must use the retained scenario draw",
                ));
            }
            check_available(row.available_at, available_at)?;
            if !contributions.insert(row.source.reference.digest) {
                return Err(merge_error(
                    218,
                    "cost.source",
                    "each economic expense contribution requires a unique source identity",
                ));
            }
            sources.insert(source_key(
                "fforest-market/value/scenario-cost-contribution-v1",
                row.source.reference.digest,
            ));
            class = evidence::meet(&class, &row.source.class);
            ordered.push((canonical::encode(&line_value(&row))?, row));
        }
        ordered.sort_by(|a, b| a.0.cmp(&b.0));
        let input = bounded_encode(&obj([
            ("method", Value::str("supplied-scenario-costs-v1")),
            ("basis", basis_value(&basis, scale)),
            ("draw", draw.to_value()),
            ("source", source_value(&source)),
            ("available_at", available_at.to_value()),
            ("evidence", class.to_value()),
            (
                "cash",
                Value::Array(ordered.iter().map(|(_, row)| line_value(row)).collect()),
            ),
        ]))?;
        if (ordered.len() as u64)
            .saturating_add(sources.len() as u64)
            .saturating_add(input.len() as u64)
            > work_limit
        {
            return Err(limit_error());
        }
        Ok(Self {
            basis,
            lines: ordered.into_iter().map(|(_, row)| row).collect(),
            replay: None,
            replay_available_at: None,
            replay_evidence: None,
            replay_contract: None,
            replay_extension: None,
            merged: None,
            admitted_scale: Some(scale),
            scenario_projection: Some(ScenarioAdmission {
                projection: Digest32::derive(
                    "fforest-market/value/supplied-scenario-costs-v1",
                    &input,
                ),
                available_at,
                evidence: class,
                draw,
                kind: CashAdmissionKind::ScenarioCosts,
                exclusive_sources: sources.into_iter().collect(),
                declaration: Some(source),
            }),
        })
    }

    /// An explicitly supplied empty scenario, retaining the episode/source,
    /// draw, currency scale, availability and evidence despite having no rows.
    pub fn empty_scenario(
        basis: DcfBasis,
        draw: ScenarioDrawId,
        source: ValueSource,
        available_at: ForestTime,
        bases: &MoneyBasisBook,
        units: &FaUnitScales,
        work_limit: u64,
    ) -> Result<Self, DcfError> {
        Self::scenario_costs(
            basis,
            draw,
            Vec::new(),
            source,
            available_at,
            bases,
            units,
            work_limit,
        )
    }
    pub fn merge_proof(&self) -> Option<&CashMergeProof> {
        self.merged.as_ref()
    }
    pub fn admitted_currency_scale(&self) -> Option<u8> {
        self.admitted_scale
    }
    pub fn admitted_scenario_draw(&self) -> Option<ScenarioDrawId> {
        self.scenario_projection
            .as_ref()
            .map(|p| p.draw)
            .or_else(|| self.merged.as_ref().and_then(|m| m.draw))
    }
}

fn source_key(domain: &'static str, reference: Digest32) -> Digest32 {
    Digest32::derive(domain, &reference.0)
}

fn leaf_admission(cash: &CashSet) -> Result<CashAdmission, DcfError> {
    let mut leaf = if let Some(source) = &cash.scenario_projection {
        CashAdmission {
            kind: source.kind,
            reference: source.projection,
            declaration: source.declaration.clone(),
            available_at: source.available_at,
            evidence: source.evidence.clone(),
            draw: Some(source.draw),
            exclusive_sources: source.exclusive_sources.clone(),
            rows: cash.lines.len(),
            cash: Digest32([0; 32]),
            extension: None,
        }
    } else if let (Some(reference), Some(contract), Some(available_at), Some(evidence)) = (
        cash.replay,
        cash.replay_contract.as_ref(),
        cash.replay_available_at,
        cash.replay_evidence.as_ref(),
    ) {
        CashAdmission {
            kind: CashAdmissionKind::ContractReplay,
            reference,
            declaration: None,
            available_at,
            evidence: evidence.clone(),
            draw: None,
            exclusive_sources: vec![Digest32::derive(
                "fforest-market/value/contract-cash-source-v1",
                contract.as_str().as_bytes(),
            )],
            rows: cash.lines.len(),
            cash: Digest32([0; 32]),
            extension: cash.replay_extension.clone(),
        }
    } else {
        return Err(merge_error(
            218,
            "parent",
            "parent has no checked cash provenance",
        ));
    };
    let mut rows = Vec::with_capacity(cash.lines.len());
    for row in &cash.lines {
        check_line_shape(row)?;
        rows.push(canonical::encode(&line_value(row))?);
    }
    rows.sort();
    let values = rows
        .iter()
        .map(|r| canonical::decode(r))
        .collect::<Result<Vec<_>, _>>()?;
    leaf.cash = Digest32::derive(
        "fforest-market/value/cash-admission-rows-v1",
        &bounded_encode(&Value::Array(values))?,
    );
    Ok(leaf)
}

fn check_basis(
    basis: &DcfBasis,
    bases: &MoneyBasisBook,
    units: &FaUnitScales,
) -> Result<(), DcfError> {
    if basis.cash.per.is_some() {
        return Err(merge_error(
            102,
            "basis",
            "checked cash unions and expenses require explicit total cash",
        ));
    }
    if basis.unit.code.len() > 32 {
        return Err(limit_error());
    }
    if let WorldKind::Replay { as_of } = &basis.world
        && as_of.anchor().rows().len() > MAX_CASH_MERGE_PARENTS
    {
        return Err(limit_error());
    }
    crate::contracts::check_world(&basis.world)?;
    Money::from_minor_units(0, basis.unit.clone(), basis.money, bases, units)?;
    Ok(())
}
fn check_line_shape(row: &CashLine) -> Result<(), DcfError> {
    if row.cash.amount.unit.code.len() > 32 {
        return Err(limit_error());
    }
    if let CashPurpose::Disposal { rights } = &row.purpose
        && rights.len() > MAX_DCF_ROWS
    {
        return Err(limit_error());
    }
    Ok(())
}
fn merge_error(code: u16, field: &str, detail: &str) -> DcfError {
    invalid(
        refusal::code(code),
        &format!("value.cash_merge.{field}"),
        detail,
    )
}
fn kind_value(kind: CashAdmissionKind) -> Value {
    Value::str(match kind {
        CashAdmissionKind::ContractReplay => "ContractReplay",
        CashAdmissionKind::ScenarioProjection => "ScenarioProjection",
        CashAdmissionKind::ScenarioCosts => "ScenarioCosts",
    })
}
fn leaf_value(value: &CashAdmission) -> Value {
    let mut result = obj([
        ("kind", kind_value(value.kind)),
        ("reference", value.reference.to_value()),
        (
            "declaration",
            value.declaration.as_ref().map_or(Value::Null, source_value),
        ),
        ("available_at", value.available_at.to_value()),
        ("evidence", value.evidence.to_value()),
        ("draw", value.draw.to_value()),
        ("exclusive_sources", value.exclusive_sources.to_value()),
        ("row_count", Value::Int(value.rows as i128)),
        ("cash", value.cash.to_value()),
    ]);
    if let Some(extension) = &value.extension {
        let Value::Object(fields) = &mut result else {
            unreachable!("cash admission is constructed as an object")
        };
        fields.push((
            "contract_cash_extension".into(),
            extension::admission_value(extension),
        ));
    }
    result
}
fn provenance_value(value: &CashMergeProof) -> Value {
    obj([
        (
            "parents",
            Value::Array(value.parents.iter().map(leaf_value).collect()),
        ),
        ("available_at", value.available_at.to_value()),
        ("evidence", value.evidence.to_value()),
        ("draw", value.draw.to_value()),
        ("currency_scale", value.scale.to_value()),
    ])
}
pub(super) fn admission_value(value: &CashMergeProof) -> Value {
    obj([
        ("digest", value.digest.to_value()),
        ("provenance", provenance_value(value)),
    ])
}
fn basis_value(basis: &DcfBasis, scale: u8) -> Value {
    obj([
        ("world", basis.world.to_value()),
        ("cash", cash_basis_value(&basis.cash)),
        ("currency", basis.unit.to_value()),
        ("currency_scale", scale.to_value()),
        ("money_basis", basis.money.to_value()),
    ])
}

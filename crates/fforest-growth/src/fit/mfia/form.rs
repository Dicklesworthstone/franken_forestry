//! Functional form identity for the four M-FIA equations (BD-169).
use super::{
    CONDITION_TERMS, CloglogMortality, Columns, EcoCoding, HEIGHT_TERMS, MfiaDesign,
    PoissonIngrowth, SurvivorGrowth, TREE_TERMS, Term, Wykoff, bad,
};
use crate::families::{FluxAxis, FormLineage};
use crate::fit::contract::FitReceipt;
use crate::inventory::ModelCandidateId;
use crate::inventory::skill::FORM_SPEC_HASH_DOMAIN;
use fforest_core::canonical::{self, Canonical, Value, obj};
use fforest_core::data_contract::FiaHoldoutManifest;
use fforest_core::ids::{Digest32, valid_key};
use fforest_core::refusal::Refusal;

/// One model form shared by the four axes. The order here is also the
/// coefficient order. Diameter includes ln residual SD after its slopes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MfiaForm {
    bytes: Vec<u8>,
    widths: [usize; 4],
}

pub(super) fn term_name(term: Term) -> &'static str {
    match term {
        Term::LogDiameter => "ln(dbh_in)",
        Term::DiameterSquared => "dbh_in^2",
        Term::LogCrown => "ln(crown_fraction)",
        Term::RelativeHeight => "relative_height",
        Term::BasalArea => "ba_ft2_ac",
        Term::LargerBasalArea => "pbal_ft2_ac",
        Term::SiteIndex => "si_ft",
        Term::Slope => "slope_fraction",
        Term::SlopeCosAspect => "slope_fraction*cos(aspect_rad)",
        Term::SlopeSinAspect => "slope_fraction*sin(aspect_rad)",
        Term::EcoUnit => "eco_unit",
        Term::Water => "water_mm_y",
        Term::ReciprocalDiameter => "1/(dbh_in+1)",
    }
}

/// Unknown is either the only training level or the last indicator. A
/// known reference never occurs again among the retained indicators.
fn valid_eco(eco: &EcoCoding) -> bool {
    let Some(reference) = &eco.reference else {
        return eco.indicators.is_empty();
    };
    if !valid_key(&reference.0) {
        return false;
    }
    let mut previous = None;
    for (i, level) in eco.indicators.iter().enumerate() {
        let Some(code) = level else {
            return i + 1 == eco.indicators.len();
        };
        if !valid_key(&code.0) || code == reference || previous.is_some_and(|p| p >= code) {
            return false;
        }
        previous = Some(code);
    }
    true
}

#[allow(clippy::result_large_err)]
fn equation(axis: FluxAxis, columns: &Columns) -> Result<(Value, usize), Refusal> {
    let (candidates, link, offset): (&[Term], _, _) = match axis {
        FluxAxis::DiameterGrowth => (&TREE_TERMS, "ln(DDS_5_inside_bark)", None),
        FluxAxis::HeightGrowth => (&HEIGHT_TERMS, "ln(height_ft-4.5)", None),
        FluxAxis::BackgroundMortality => (&TREE_TERMS, "cloglog", Some("ln(at_risk_y)")),
        FluxAxis::Ingrowth => (
            &CONDITION_TERMS,
            "Poisson log",
            Some("ln(remper_y*condprop)"),
        ),
        _ => return Err(bad("growth.mfia.form_axis")),
    };
    let terms = &columns.terms;
    if (axis == FluxAxis::HeightGrowth && terms.as_slice() != HEIGHT_TERMS)
        || terms
            .iter()
            .enumerate()
            .any(|(i, t)| !candidates.contains(t) || terms[..i].contains(t))
        || !valid_eco(&columns.eco)
        || (!terms.contains(&Term::EcoUnit) && columns.eco != EcoCoding::default())
    {
        return Err(bad("growth.mfia.form_columns"));
    }
    let mut width = 1 + usize::from(axis == FluxAxis::DiameterGrowth);
    for &t in terms {
        width += if t == Term::EcoUnit {
            columns.eco.indicators.len()
        } else {
            1
        };
    }
    let coding = if terms.contains(&Term::EcoUnit) {
        obj([
            ("indicators", columns.eco.indicators.to_value()),
            ("reference", columns.eco.reference.to_value()),
        ])
    } else {
        Value::Null
    };
    let spec = obj([
        ("axis", axis.to_value()),
        ("coding", coding),
        ("intercept", true.to_value()),
        ("link", Value::str(link)),
        ("offset", offset.map_or(Value::Null, Value::str)),
        (
            "terms",
            Value::Array(terms.iter().map(|&t| Value::str(term_name(t))).collect()),
        ),
    ]);
    Ok((spec, width))
}

impl MfiaForm {
    pub const AXES: [FluxAxis; 4] = [
        FluxAxis::DiameterGrowth,
        FluxAxis::HeightGrowth,
        FluxAxis::BackgroundMortality,
        FluxAxis::Ingrowth,
    ];

    /// Hashable description, independent of fitted parameter values,
    /// publisher identities and validation outcomes.
    #[allow(clippy::result_large_err)]
    pub fn from_columns(
        diameter: &Columns,
        height: &Columns,
        mortality: &Columns,
        ingrowth: &Columns,
    ) -> Result<Self, Refusal> {
        let mut equations = Vec::with_capacity(4);
        let mut widths = [0; 4];
        for (i, c) in [diameter, height, mortality, ingrowth]
            .into_iter()
            .enumerate()
        {
            let (value, width) = equation(Self::AXES[i], c)?;
            equations.push(value);
            widths[i] = width;
        }
        let value = obj([
            ("equations", Value::Array(equations)),
            (
                "partial_cycle",
                Value::str("CompoundSurvivalLinearIncrements"),
            ),
        ]);
        let bytes = canonical::encode(&value).map_err(|_| bad("growth.mfia.form_encode"))?;
        Ok(Self { bytes, widths })
    }

    /// Use the final training columns after selection and full-cut refits.
    #[allow(clippy::result_large_err)]
    pub fn from_fits(
        diameter: &SurvivorGrowth,
        height: &Wykoff,
        mortality: &CloglogMortality,
        ingrowth: &PoissonIngrowth,
    ) -> Result<Self, Refusal> {
        let fits = [
            diameter.fit(),
            height.fit(),
            mortality.fit(),
            ingrowth.fit(),
        ];
        let [a, b, c, d] = fits.map(|r| &r.columns);
        let form = Self::from_columns(a, b, c, d)?;
        if form.widths
            != [
                fits[0].coefficients.len() + 1,
                fits[1].coefficients.len(),
                fits[2].coefficients.len(),
                fits[3].coefficients.len(),
            ]
        {
            return Err(bad("growth.mfia.form_width"));
        }
        Ok(form)
    }

    pub fn as_p8(&self) -> &[u8] {
        &self.bytes
    }
    pub fn widths(&self) -> [usize; 4] {
        self.widths
    }
    pub fn digest(&self) -> Digest32 {
        Digest32::derive(FORM_SPEC_HASH_DOMAIN, &self.bytes)
    }
    pub fn lineage(&self) -> FormLineage {
        FormLineage::FiaRefitForm {
            spec: self.digest(),
        }
    }

    /// Verify the exact selected form and width before computing an ID.
    #[allow(clippy::result_large_err)]
    pub fn provisional_id(
        &self,
        design: &MfiaDesign,
        manifest: &FiaHoldoutManifest,
        receipt: &FitReceipt,
        expected_receipt: Digest32,
    ) -> Result<ModelCandidateId, Refusal> {
        if self.digest() != receipt.form
            || self.widths.iter().sum::<usize>() != receipt.params.len()
        {
            return Err(bad("growth.mfia.form_mismatch"));
        }
        design.provisional_id(manifest, receipt, expected_receipt)
    }
}

//! FormSpecHash known answer was computed with compact sorted JSON and
//! b3sum --derive-key FormSpecHash, without a trailing newline.
use super::{Columns, EcoCoding, HEIGHT_TERMS, MfiaForm, Term, eco};
use crate::families::FormLineage;
use crate::state::Variant;
use fforest_core::canonical;
use fforest_core::refusal::REF_218;
use std::collections::BTreeSet;

fn selected() -> [Columns; 4] {
    let columns = |terms| Columns {
        terms,
        eco: EcoCoding::default(),
    };
    [
        columns(vec![Term::LogDiameter, Term::BasalArea, Term::SiteIndex]),
        Columns {
            terms: HEIGHT_TERMS.to_vec(),
            eco: EcoCoding {
                reference: eco("231Ea"),
                indicators: vec![eco("231Ec"), None],
            },
        },
        columns(vec![Term::DiameterSquared, Term::LargerBasalArea]),
        columns(vec![Term::BasalArea]),
    ]
}

fn form([a, b, c, d]: &[Columns; 4]) -> MfiaForm {
    MfiaForm::from_columns(a, b, c, d).unwrap()
}

#[test]
fn mfia_form_distinct_from_fvs() {
    let fitted = form(&selected());
    assert_eq!(fitted.widths(), [5, 8, 3, 2]);
    assert_eq!(
        fitted.digest().to_hex(),
        "85a2ccb548b20682573542e07094dd1a35dacfd3d8f4346ac4dd1c8d46023658"
    );
    let lineage = fitted.lineage();
    assert_eq!(
        lineage,
        FormLineage::FiaRefitForm {
            spec: fitted.digest()
        }
    );
    let bytes = canonical::to_bytes(&lineage).unwrap();
    assert_eq!(
        canonical::from_bytes::<FormLineage>(&bytes).unwrap(),
        lineage
    );
    let lifted = FormLineage::FvsLift {
        variant: Variant("SN".into()),
    };
    assert_eq!(BTreeSet::from([lineage, lifted]).len(), 2);
}

#[test]
fn mfia_form_depends_on_axis_order_terms_and_training_coding() {
    let mut answers = BTreeSet::from([form(&selected()).digest()]);
    for change in 0..7 {
        let mut cs = selected();
        match change {
            0 => cs.swap(0, 2),
            1 => cs[0].terms.swap(0, 1),
            2 => cs[1].eco.reference = eco("231Eb"),
            3 => cs[1].eco.indicators[0] = eco("231Eb"),
            4 => cs[1].eco.indicators.clear(),
            5 => cs[2].terms.push(Term::LogCrown),
            _ => cs[3].terms.clear(),
        }
        assert!(answers.insert(form(&cs).digest()), "{change}");
    }
    let mut cs = selected();
    cs[1].eco = EcoCoding::default();
    assert_eq!(form(&cs).widths(), [5, 6, 3, 2]);
}

#[test]
fn mfia_form_refuses_ambiguous_or_invalid_columns() {
    for change in 0..13 {
        let mut cs = selected();
        match change {
            0 => cs[0].terms.push(Term::LogDiameter),
            1 => cs[3].terms.push(Term::RelativeHeight),
            2 => cs[2].terms.push(Term::ReciprocalDiameter),
            3 => cs[1].terms.swap(0, 1),
            4 => cs[0].eco.reference = eco("231Ea"),
            5 => cs[1].eco.reference = eco(""),
            6 => cs[1].eco.reference = None,
            7 => cs[1].eco.indicators[0] = eco("231Ea"),
            8 => cs[1].eco.indicators[0] = None,
            9 => cs[1].eco.indicators.swap(0, 1),
            10 => cs[1].eco.indicators[1] = eco("231Ec"),
            11 => cs[1].eco.indicators[1] = eco("231Eb"),
            _ => cs[1].eco.indicators[0] = eco(""),
        }
        let [a, b, c, d] = &cs;
        assert_eq!(
            MfiaForm::from_columns(a, b, c, d).unwrap_err().code(),
            REF_218,
            "{change}"
        );
    }
}

//! NL-2 evidence meet and NL-13 conversion ceilings.
use super::EvidenceClass;
use std::cmp::Ordering;

fn level(c: &EvidenceClass) -> u8 {
    match c {
        EvidenceClass::Measured => 6,
        EvidenceClass::Derived => 5,
        EvidenceClass::ModelledCalibrated => 4,
        EvidenceClass::ModelledUncalibrated
        | EvidenceClass::Transferred { .. }
        | EvidenceClass::Elicited => 3,
        EvidenceClass::Assumed => 2,
        EvidenceClass::Assertion => 1,
    }
}

/// Compare only comparable classes. Two different transferred domains are
/// incomparable, just like different members of the plan's braced class group.
pub fn compare(a: &EvidenceClass, b: &EvidenceClass) -> Option<Ordering> {
    if a == b {
        Some(Ordering::Equal)
    } else if level(a) == level(b) {
        None
    } else {
        Some(level(a).cmp(&level(b)))
    }
}

pub fn meet(a: &EvidenceClass, b: &EvidenceClass) -> EvidenceClass {
    match compare(a, b) {
        Some(Ordering::Greater) => b.clone(),
        Some(_) => a.clone(),
        None => EvidenceClass::ModelledUncalibrated,
    }
}

pub fn meet_all<'a>(it: impl IntoIterator<Item = &'a EvidenceClass>) -> Option<EvidenceClass> {
    it.into_iter().cloned().reduce(|a, b| meet(&a, &b))
}

pub fn above_assumed(c: &EvidenceClass) -> bool {
    level(c) > level(&EvidenceClass::Assumed)
}

/// Pure class projection from direct provenance edges. Selection is as
/// restrictive as Value; Audit has no class effect. A separate full Claim
/// constructor must bind these rows to checked claim IDs and join labels over
/// *all* edges before persisting a derived claim.
pub fn compose<'a>(
    inputs: impl IntoIterator<Item = (EdgeKind, &'a EvidenceClass)>,
    ceiling: &EvidenceClass,
) -> EvidenceClass {
    inputs
        .into_iter()
        .filter(|(kind, _)| *kind != EdgeKind::Audit)
        .fold(ceiling.clone(), |a, (_, b)| meet(&a, b))
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum EdgeKind {
    Value,
    Selection,
    Audit,
}

#[cfg(test)]
mod tests {
    use super::*;
    use fforest_core::ids::{AoaId, Digest32};
    fn classes() -> Vec<EvidenceClass> {
        use EvidenceClass::*;
        vec![
            Measured,
            Derived,
            ModelledCalibrated,
            ModelledUncalibrated,
            Transferred {
                aoa: AoaId(Digest32([1; 32])),
            },
            Transferred {
                aoa: AoaId(Digest32([2; 32])),
            },
            Elicited,
            Assumed,
            Assertion,
        ]
    }
    #[test]
    fn complete_meet_table_is_commutative_associative_and_idempotent() {
        for a in classes() {
            for b in classes() {
                assert_eq!(meet(&a, &b), meet(&b, &a));
                assert_eq!(meet(&a, &a), a);
                for c in classes() {
                    assert_eq!(meet(&meet(&a, &b), &c), meet(&a, &meet(&b, &c)));
                }
            }
        }
    }
    #[test]
    fn different_aoa_and_braced_classes_never_choose_a_favored_class() {
        let a = &classes()[4];
        let b = &classes()[5];
        assert_eq!(compare(a, b), None);
        assert_eq!(meet(a, b), EvidenceClass::ModelledUncalibrated);
        assert_eq!(
            meet(a, &EvidenceClass::Elicited),
            EvidenceClass::ModelledUncalibrated
        );
        assert_eq!(meet_all([]), None);
    }
    #[test]
    fn selection_assertions_cap_the_result_but_audit_does_not() {
        use EvidenceClass::*;
        assert_eq!(
            compose(
                [
                    (EdgeKind::Value, &Measured),
                    (EdgeKind::Selection, &Assertion)
                ],
                &Derived
            ),
            Assertion
        );
        assert_eq!(
            compose(
                [(EdgeKind::Value, &Measured), (EdgeKind::Audit, &Assertion)],
                &Derived
            ),
            Derived
        );
        assert_eq!(compose([], &Assertion), Assertion);
        assert!(!above_assumed(&Assumed));
    }
}

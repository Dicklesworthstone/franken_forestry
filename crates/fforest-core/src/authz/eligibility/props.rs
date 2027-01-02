//! Stored goldens, one test per denial cell, and seeded properties for the §28.4 eligibility record and check.

use super::tests::{at, decision, ok_use, real, replay, scope_for, shadow, sim, tenant};
use super::*;
use crate::ids::{PersonId, RoleId};

const DIGESTS: &str = include_str!("../../../tests/golden/authz/realelig/digests.txt");

const KINDS: [RealEligibility; 3] = [
    RealEligibility::RealSourceData,
    RealEligibility::RealOutcomeClaim,
    RealEligibility::RealAction,
];

macro_rules! golden {
    ($name:literal) => {
        (
            $name,
            include_bytes!(concat!("../../../tests/golden/authz/realelig/", $name)).as_slice(),
        )
    };
}

/// The stored digest of one golden file, computed with `b3sum --derive-key`.
fn stored_digest(name: &str) -> &'static str {
    DIGESTS
        .lines()
        .find_map(|line| line.strip_suffix(name)?.strip_suffix("  "))
        .unwrap_or_else(|| panic!("no digest of {name}"))
}
fn hex(digest: Digest32) -> String {
    digest.0.iter().map(|b| format!("{b:02x}")).collect()
}
fn denied(code: u16) -> EligibilityVerdict {
    EligibilityVerdict::Denied(refusal::code(code))
}
/// The world in which a decision of this kind may be used.
fn use_world(kind: RealEligibility) -> WorldKind {
    match kind {
        RealEligibility::RealSourceData => shadow("p-alpha"),
        _ => real("p-alpha"),
    }
}
/// The code for a missing grant, a changed scope, an expiry or a revocation.
fn grant_code(kind: RealEligibility) -> u16 {
    match kind {
        RealEligibility::RealAction => 325,
        _ => 319,
    }
}

#[test]
fn stored_goldens_bind_every_field_and_the_scope() {
    let cases = [
        (
            RealEligibility::RealSourceData,
            "shadow-ingest",
            EligibilitySubject::Snapshot(Digest32([1; 32])),
            golden!("scope_source_data.json"),
            golden!("decision_source_data.json"),
        ),
        (
            RealEligibility::RealOutcomeClaim,
            "valuation",
            EligibilitySubject::Claim(ClaimId(Digest32([2; 32]))),
            golden!("scope_outcome_claim.json"),
            golden!("decision_outcome_claim.json"),
        ),
        (
            RealEligibility::RealAction,
            "trial-release",
            EligibilitySubject::TrialIntent(Digest32([3; 32])),
            golden!("scope_action.json"),
            golden!("decision_action.json"),
        ),
    ];
    for (kind, purpose, subject, (scope_name, scope_bytes), (name, bytes)) in cases {
        let scope = EligibilityScope {
            tenant: tenant("p-alpha"),
            purpose: purpose.into(),
            subject,
        };
        assert_eq!(canonical::to_bytes(&scope).unwrap(), scope_bytes);
        assert_eq!(
            canonical::from_bytes::<EligibilityScope>(scope_bytes).unwrap(),
            scope
        );
        let scope = scope.digest().unwrap();
        assert_eq!(hex(scope), stored_digest(scope_name));

        let record = decision(kind, scope, real("p-alpha"));
        assert_eq!(canonical::to_bytes(&record).unwrap(), bytes);
        assert_eq!(
            canonical::from_bytes::<EligibilityDecision>(bytes).unwrap(),
            record
        );
        assert_eq!(hex(record.digest().unwrap()), stored_digest(name));
    }
}

#[test]
fn another_kind_or_approver_changes_the_digest() {
    let scope = scope_for(
        "p-alpha",
        "valuation",
        EligibilitySubject::Claim(ClaimId(Digest32([2; 32]))),
    );
    let base = decision(RealEligibility::RealOutcomeClaim, scope, real("p-alpha"));
    let human = |person: &str, role: &str| Principal::Human {
        person: PersonId(person.into()),
        role: RoleId(role.into()),
    };
    let mut variants = vec![base.clone(); 5];
    variants[1].kind = RealEligibility::RealAction;
    variants[2].approved_by = human("owner-2", "owner");
    variants[3].approved_by = human("owner-1", "forester");
    variants[4].expires_at.witness = None;
    let digests: std::collections::BTreeSet<_> = variants
        .iter()
        .map(|record| hex(record.digest().unwrap()))
        .collect();
    assert_eq!(digests.len(), variants.len());
}

#[test]
fn each_denial_cell_refuses_alone_with_its_kinds_code() {
    type Change = (&'static str, fn(&mut EligibilityUse<'_>));
    let changes: [Change; 8] = [
        ("signer unknown", |u| u.signer_verified = None),
        ("signer unverified", |u| u.signer_verified = Some(false)),
        ("approver unknown", |u| u.approver_authorized = None),
        ("approver unauthorized", |u| {
            u.approver_authorized = Some(false);
        }),
        ("scope changed", |u| u.scope = Digest32([9; 32])),
        ("expired", |u| u.now = at(1_000)),
        ("rights lapsed", |u| u.rights_current = false),
        ("revoked", |u| u.revoked = true),
    ];
    let scope = Digest32([7; 32]);
    for kind in KINDS {
        let record = decision(kind, scope, real("p-alpha"));
        let world = use_world(kind);
        assert_eq!(
            check_eligibility_traced(&record, &ok_use(kind, scope, &world)),
            (EligibilityVerdict::Eligible, vec![])
        );
        for (name, change) in &changes {
            let mut used = ok_use(kind, scope, &world);
            change(&mut used);
            assert_eq!(
                check_eligibility_traced(&record, &used),
                (
                    denied(grant_code(kind)),
                    vec![refusal::code(grant_code(kind))]
                ),
                "{kind:?}: {name}"
            );
        }

        // A closed deployment stops only an action.
        let mut closed = ok_use(kind, scope, &world);
        closed.deployment_open = false;
        let expected = match kind {
            RealEligibility::RealAction => denied(325),
            _ => EligibilityVerdict::Eligible,
        };
        assert_eq!(check_eligibility(&record, &closed), expected, "{kind:?}");

        // The record's own world must be Real, whatever world uses it.
        for other in [sim(), shadow("syn-alpha"), replay()] {
            let record = decision(kind, scope, other);
            assert_eq!(
                check_eligibility(&record, &ok_use(kind, scope, &world)),
                denied(308),
                "{kind:?}"
            );
        }
        let synthetic = shadow("syn-alpha");
        let code = match kind {
            RealEligibility::RealSourceData => 319,
            _ => 308,
        };
        assert_eq!(
            check_eligibility(&record, &ok_use(kind, scope, &synthetic)),
            denied(code),
            "{kind:?}"
        );
    }
}

#[test]
fn ten_thousand_seeded_uses_are_eligible_only_when_everything_matches() {
    let mut eligible = 0;
    for case in 0..10_000_u64 {
        let draw = Digest32::derive("WP01-TEST/realelig", &case.to_le_bytes()).0;
        // Each of four faults has a one in eight chance, so over half of the cases have none.
        let fault = |n: usize| draw[n].is_multiple_of(8);
        let kind = KINDS[usize::from(draw[0]) % 3];
        let used_kind = if fault(1) {
            KINDS[(usize::from(draw[0]) + 1) % 3]
        } else {
            kind
        };
        let owner = if fault(2) { "p-beta" } else { "p-alpha" };
        let purpose = if fault(3) { "other" } else { "research" };
        let subject = || EligibilitySubject::Snapshot(Digest32([draw[9]; 32]));
        let record = decision(
            kind,
            scope_for("p-alpha", "research", subject()),
            real("p-alpha"),
        );
        let world = match use_world(kind) {
            WorldKind::Shadow { .. } => shadow(owner),
            _ => real(owner),
        };
        let mut used = ok_use(used_kind, scope_for(owner, purpose, subject()), &world);
        let now = i64::from(draw[4]) * 4 + 2;
        used.now = at(now);
        used.revoked = fault(5);

        let verdict = check_eligibility(&record, &used);
        assert_eq!(verdict, check_eligibility(&record, &used), "case {case}");
        let clean = used_kind == kind
            && owner == "p-alpha"
            && purpose == "research"
            && now < 1_000
            && !fault(5);
        assert_eq!(
            verdict == EligibilityVerdict::Eligible,
            clean,
            "case {case}"
        );
        eligible += u32::from(clean);

        // The bytes decode to the same record, and no changed byte keeps its digest or its meaning.
        let bytes = canonical::to_bytes(&record).unwrap();
        assert_eq!(
            canonical::from_bytes::<EligibilityDecision>(&bytes).unwrap(),
            record
        );
        let mut changed = bytes.clone();
        let position = usize::from(u16::from_le_bytes([draw[6], draw[7]])) % bytes.len();
        changed[position] ^= 1 << (draw[8] % 8);
        assert_ne!(
            Digest32::derive(FMT_REALELIG_DOMAIN, &changed),
            record.digest().unwrap()
        );
        if let Ok(other) = canonical::from_bytes::<EligibilityDecision>(&changed) {
            assert_ne!(other, record, "case {case}, byte {position}");
        }
    }
    assert!((2_000..8_000).contains(&eligible), "{eligible} eligible");
}

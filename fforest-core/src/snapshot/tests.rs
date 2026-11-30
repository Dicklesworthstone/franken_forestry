use super::*;
use crate::canonical::{from_bytes, to_bytes};
use crate::data_contract::{BanReason, IsolationBoundary, LicenceTierKey};
use crate::ids::{
    BaselineId, InstitutionId, ModelId, PersonId, RoleId, SemVer, SeriesId, SessionId,
};
use crate::sha256::sha256;
use crate::time::{TimeEvidence, TimeSource};

fn sample() -> Snapshot {
    Snapshot::new(
        SourceId::new("fia").unwrap(),
        VintageRef {
            source: SourceId::new("fia").unwrap(),
            tag: "2024-v1".into(),
        },
        ReleaseId::new("release-1").unwrap(),
        TimeBounds::new(
            ForestTime::from_micros(1),
            ForestTime::from_micros(3),
            TimeEvidence {
                source: TimeSource::Publisher,
                receipt: None,
            },
        )
        .unwrap(),
        Sha256([0xab; 32]),
        ForestTime::from_micros(5),
        Sha256([0xcd; 32]),
        Principal::Reference {
            institution: InstitutionId::new("usfs").unwrap(),
            series: SeriesId::new("fia").unwrap(),
        },
    )
    .unwrap()
}

#[test]
fn fmt_snap_1_golden_and_witness_never_changes_identity() {
    let snapshot = sample();
    let golden = concat!(
        "{\"fetched\":5,\"mirror\":{\"Reference\":{\"institution\":\"usfs\",\"series\":\"fia\"}},",
        "\"published\":{\"evidence\":{\"receipt\":null,\"source\":\"Publisher\"},\"hi\":3,\"lo\":1},",
        "\"release\":\"release-1\",\"sha256\":\"abababababababababababababababababababababababababababababababab\",",
        "\"source\":\"fia\",\"terms_sha256\":\"cdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcd\",",
        "\"vintage\":{\"source\":\"fia\",\"tag\":\"2024-v1\"},\"witness\":null}"
    );
    assert_eq!(snapshot.p8_bytes(), golden.as_bytes());
    assert_eq!(Snapshot::from_p8(golden.as_bytes()).unwrap(), snapshot);
    assert_eq!(
        snapshot.id(),
        SnapshotId(Digest32::derive("FMT-SNAP-1", golden.as_bytes()))
    );
    let id = snapshot.id();
    assert_eq!(
        id.0.to_hex(),
        include_str!("../../tests/golden/snapshot/snapshot_id.txt").trim()
    );
    assert_eq!(
        golden.as_bytes(),
        include_bytes!("../../tests/golden/snapshot/snapshot_witness_null.json")
    );
    for byte in [0, 1, 255] {
        let witnessed = snapshot
            .clone()
            .with_witness(WitnessDigest(Digest32([byte; 32])));
        assert_eq!(witnessed.id(), id);
        assert_ne!(witnessed.p8_bytes(), snapshot.p8_bytes());
        assert_eq!(Snapshot::from_p8(&witnessed.p8_bytes()).unwrap(), witnessed);
    }
}

#[test]
fn release_bounds_and_all_principal_variants_round_trip() {
    let principals = [
        Principal::Reference {
            institution: InstitutionId::new("usfs").unwrap(),
            series: SeriesId::new("fia").unwrap(),
        },
        Principal::Model {
            id: ModelId::new("growth").unwrap(),
            version: SemVer {
                major: 1,
                minor: 2,
                patch: 3,
            },
        },
        Principal::Agent {
            program: "mirror".into(),
            model: "agent".into(),
            version: "1".into(),
            session: SessionId::new("session-1").unwrap(),
        },
        Principal::Human {
            person: PersonId::new("operator").unwrap(),
            role: RoleId::new("mirror").unwrap(),
        },
        Principal::Baseline {
            id: BaselineId::new("BL-1").unwrap(),
        },
    ];
    for source in [
        TimeSource::HostClock,
        TimeSource::Witness,
        TimeSource::Publisher,
        TimeSource::Mirror,
    ] {
        for principal in &principals {
            let mut s = sample();
            s.published = TimeBounds::new(
                ForestTime::MIN,
                ForestTime::MAX,
                TimeEvidence {
                    source,
                    receipt: Some(Digest32([7; 32])),
                },
            )
            .unwrap();
            s.mirror = principal.clone();
            for witness in [None, Some(WitnessDigest(Digest32([9; 32])))] {
                s.witness = witness;
                assert_eq!(Snapshot::from_p8(&s.p8_bytes()).unwrap(), s);
            }
        }
    }
}

#[test]
fn snapshot_external_checksums_use_core_sha256_and_all_identity_fields_are_bound() {
    let mut snapshot = sample();
    snapshot.sha256 = sha256(b"external publication bytes");
    snapshot.terms_sha256 = sha256(b"publication terms");
    let original = sample().id();
    assert_eq!(snapshot.sha256(), sha256(b"external publication bytes"));
    assert_ne!(snapshot.id(), original);
    for field in [
        "release",
        "vintage",
        "published",
        "fetched",
        "mirror",
        "terms",
    ] {
        let mut changed = sample();
        match field {
            "release" => changed.release = ReleaseId::new("release-2").unwrap(),
            "vintage" => changed.vintage.tag = "2024-v2".into(),
            "published" => changed.published.hi = ForestTime::from_micros(4),
            "fetched" => changed.fetched = ForestTime::from_micros(6),
            "mirror" => {
                changed.mirror = Principal::Baseline {
                    id: BaselineId::new("BL-1").unwrap(),
                }
            }
            "terms" => changed.terms_sha256 = Sha256([0x12; 32]),
            _ => unreachable!(),
        }
        assert_ne!(changed.id(), original, "{field}");
    }
}

#[test]
fn noncanonical_or_inconsistent_snapshots_refuse_218() {
    let text = String::from_utf8(sample().p8_bytes()).unwrap();
    for bad in [
        format!(" {text}"),
        text.replace("{\"fetched\":5,\"mirror\":", "{\"fetched\":5, \"mirror\":"),
        text.replace("abab", "ABAB"),
        text.replace("\"tag\":\"2024-v1\"", "\"tag\":\"\""),
        text.replace("\"hi\":3", "\"hi\":0"),
        text.replace("\"hi\":3,\"lo\":1", "\"lo\":1,\"hi\":3"),
        text.replace(
            "\"vintage\":{\"source\":\"fia\"",
            "\"vintage\":{\"source\":\"ttpt\"",
        ),
        text.replace("\"witness\":null", "\"extra\":0,\"witness\":null"),
    ] {
        assert_eq!(
            Snapshot::from_p8(bad.as_bytes()).unwrap_err().code(),
            REF_218
        );
    }
}

#[test]
fn docref_stored_and_reference_only_goldens() {
    let stored = DocRef::Stored {
        cas: Digest32([0xab; 32]),
        locator: Url::parse("https://example.org/a.pdf").unwrap(),
        licence: LicenceTier::T1PublicDomain,
    };
    let reference = DocRef::ReferenceOnly {
        sha256: Sha256([0xcd; 32]),
        locator: Url::parse("https://example.org/b.pdf").unwrap(),
        licence: LicenceTier::T2OpenAttribution {
            licence_id: "CC-BY-4.0".into(),
            required_notice: "Example".into(),
            change_note_required: true,
        },
    };
    let stored_golden = concat!(
        "{\"Stored\":{\"cas\":\"abababababababababababababababababababababababababababababababab\",",
        "\"licence\":\"T1PublicDomain\",\"locator\":\"https://example.org/a.pdf\"}}"
    );
    let reference_golden = concat!(
        "{\"ReferenceOnly\":{\"licence\":{\"T2OpenAttribution\":{\"change_note_required\":true,",
        "\"licence_id\":\"CC-BY-4.0\",\"required_notice\":\"Example\"}},\"locator\":\"https://example.org/b.pdf\",",
        "\"sha256\":\"cdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcd\"}}"
    );
    for (doc, golden) in [(stored, stored_golden), (reference, reference_golden)] {
        assert_eq!(to_bytes(&doc).unwrap(), golden.as_bytes());
        assert_eq!(from_bytes::<DocRef>(golden.as_bytes()).unwrap(), doc);
    }
}

#[test]
fn licence_payloads_round_trip_without_granting_admission() {
    for boundary in [
        IsolationBoundary::SubprocessOnly,
        IsolationBoundary::FactsOnlyNoRawExport,
        IsolationBoundary::OracleLaneTransferred,
    ] {
        let tier = LicenceTier::T3IsolatedOrFactsOnly {
            boundary,
            max_verbatim_bytes: 25,
        };
        assert_eq!(tier.key(), LicenceTierKey::T3);
        assert_eq!(
            from_bytes::<LicenceTier>(&to_bytes(&tier).unwrap()).unwrap(),
            tier
        );
    }
    for reason in [
        BanReason::PaidProprietarySeries,
        BanReason::TmsRepublishedExtension,
        BanReason::ExchangeMarketDataNoLic,
        BanReason::ShareAlikeDatabaseTaint,
        BanReason::NonCommercialPlatformTos,
        BanReason::RestrictedProvincialLicence,
    ] {
        let tier = LicenceTier::T4Banned { reason };
        assert_eq!(tier.key(), LicenceTierKey::T4);
        assert_eq!(
            from_bytes::<LicenceTier>(&to_bytes(&tier).unwrap()).unwrap(),
            tier
        );
    }
    for bad in [
        r#"{"T4Banned":{"reason":"Other"}}"#,
        r#"{"T3IsolatedOrFactsOnly":{"boundary":"SubprocessOnly","max_verbatim_bytes":-1}}"#,
        r#"{"T2OpenAttribution":{"change_note_required":false,"licence_id":"CC-BY-4.0"}}"#,
        r#"{"T1PublicDomain":{}}"#,
    ] {
        assert!(from_bytes::<LicenceTier>(bad.as_bytes()).is_err());
    }
}

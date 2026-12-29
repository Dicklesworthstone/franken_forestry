use super::*;
use crate::canonical::{self, Canonical, Value};

fn verbs(ceiling: Milestone) -> VerbTable {
    let specs = [
        (
            "units cards",
            Milestone::M0,
            VerbKind::Read,
            vec!["--from", "--to"],
        ),
        (
            "landbase diff",
            Milestone::M0,
            VerbKind::Explain,
            vec!["<a>", "<b>"],
        ),
        (
            "forecast register",
            Milestone::M1,
            VerbKind::Prepare,
            vec!["--question", "--dist", "--rule", "--baseline"],
        ),
        ("world show", Milestone::M0, VerbKind::Read, vec![]),
        (
            "effect status",
            Milestone::M0,
            VerbKind::Read,
            vec!["<digest>"],
        ),
        (
            "effect request-authority",
            Milestone::M2,
            VerbKind::Prepare,
            vec!["<digest>", "--card"],
        ),
        (
            "substrate scope status",
            Milestone::M0,
            VerbKind::Read,
            vec!["--json"],
        ),
    ];
    VerbTable::new(
        specs
            .into_iter()
            .map(|(name, milestone, kind, args)| VerbSpec {
                name: VerbId(name.into()),
                milestone,
                kind,
                args: args.into_iter().map(|a| ArgName(a.into())).collect(),
            })
            .collect(),
        ceiling,
    )
    .unwrap()
}
fn builder(code: RefusalCode, verbs: &VerbTable) -> RefusalBuilder<'_> {
    Refusal::builder_with(
        code,
        Locator("domain.dbh".into()),
        RegistryRef(format!("registries/refusals.toml#{code}")),
        verbs,
    )
    .unwrap()
}
fn replace(value: &mut Value, field: &str, with: Value) {
    let Value::Object(fields) = value else {
        panic!("object")
    };
    fields.iter_mut().find(|(k, _)| k == field).unwrap().1 = with;
}
fn assert_rejected(value: &Value) {
    let bytes = canonical::encode(value).unwrap();
    let err = canonical::from_bytes::<Refusal>(&bytes).unwrap_err();
    assert_eq!(err.code(), 218);
    assert_eq!(err.exit_code(), 8);
}

#[test]
fn generated_rows_equal_the_checked_catalogue() {
    let parsed =
        parse_owned_catalogue(include_str!("../../../../registries/refusals.toml")).unwrap();
    assert_eq!(parsed, catalogue());
    assert_eq!(parsed.len(), 157);
    assert_eq!(
        parsed.iter().filter(|r| r.retired_by.is_empty()).count(),
        156
    );
    assert_eq!(
        parsed
            .iter()
            .filter(|r| r.retryable)
            .map(|r| r.code)
            .collect::<Vec<_>>(),
        [REF_135, REF_214, REF_268, REF_553, RefusalCode(629)]
    );
    assert_eq!(
        row(RefusalCode(227)).unwrap().retired_by,
        [RefusalCode(258)]
    );
    // Every generated registry code is present, including codes owned elsewhere.
    let doc = crate::registry::parse(
        "refusals",
        include_bytes!("../../../../registries/refusals.toml"),
    )
    .unwrap();
    let Some(crate::registry::Value::Array(values)) = doc.root.get("refusal") else {
        panic!("rows")
    };
    let codes: Vec<_> = values
        .iter()
        .map(|v| {
            let crate::registry::Value::Table(t) = v else {
                panic!("row")
            };
            let Some(crate::registry::Value::Str(c)) = t.get("code") else {
                panic!("code")
            };
            RefusalCode::parse(c).unwrap().0
        })
        .collect();
    assert_eq!(codes, rows::REGISTERED_CODES);
}
#[test]
fn frozen_exits_and_every_live_envelope_round_trip() {
    for row in catalogue() {
        assert_eq!(
            canonical::from_bytes::<RefusalRow>(&canonical::to_bytes(row).unwrap()).unwrap(),
            *row
        );
        if !row.retired_by.is_empty() {
            continue;
        }
        let mut builder = Refusal::builder_at(row.code, "domain.dbh").unwrap();
        if row.code == REF_330 {
            builder = builder
                .role_required(
                    RoleId("human-operator".into()),
                    VerbId("effect execute".into()),
                )
                .unwrap();
        }
        let refusal = builder.build().unwrap();
        assert_eq!(refusal.exit(), row.exit);
        assert_eq!(refusal.what(), row.what);
        assert_eq!(refusal.retryable(), row.retryable);
        assert_eq!(refusal.docs(), &row.docs);
        let bytes = canonical::to_bytes(&refusal).unwrap();
        assert_eq!(canonical::from_bytes::<Refusal>(&bytes).unwrap(), refusal);
    }
    assert_eq!(Refusal::at(REF_217, "cas").unwrap().exit(), ExitCode(6));
    assert_eq!(Refusal::at(REF_218, "cas").unwrap().exit(), ExitCode(8));
    assert_eq!(Refusal::at(REF_245, "store").unwrap().exit(), ExitCode(5));
    assert_eq!(
        Refusal::at(REF_238, "ledger.head").unwrap().exit(),
        ExitCode(6)
    );
}

#[test]
fn support_guards_keep_lawful_recovery_without_unbuilt_commands() {
    assert_eq!(code(123), REF_123);
    assert_eq!(code(257), REF_257);
    for (code, location, repair) in [
        (
            REF_123,
            "domain.quantile",
            "joint draws on (RealizationSetId, r)",
        ),
        (REF_257, "domain.evalid", "pin one `EVALID`"),
    ] {
        let refusal = Refusal::at(code, location).unwrap();
        assert_eq!(refusal.exit(), ExitCode(3));
        assert!(!refusal.retryable());
        assert!(refusal.fix_cmd().is_none());
        assert!(refusal.requires_input().is_empty());
        assert!(refusal.fix_hint().contains(repair));
        let bytes = canonical::to_bytes(&refusal).unwrap();
        assert_eq!(canonical::from_bytes::<Refusal>(&bytes).unwrap(), refusal);
    }
    assert_eq!(
        row(REF_123).unwrap().fix_cmd.as_deref(),
        Some("fforest risk cvar --world <w>")
    );
    assert_eq!(
        row(REF_257).unwrap().fix_cmd.as_deref(),
        Some("fforest data corpus audit --manifest <p> --check-evalid")
    );
}
#[test]
fn writer_fence_golden_bytes_preserve_the_wire_contract() {
    let refusal = Refusal::at(REF_238, "ledger.head").unwrap();
    let expected = r#"{"alternatives":[],"code":"FFOREST-REF-238","docs":"robot-docs#FFOREST-REF-238","fix_cmd":null,"fix_hint":"Reopen at the current writer epoch, sequence and digest; never retry the fenced batch.","requires_input":[],"retry_after_s":null,"retryable":false,"stale_refs":[],"what":"WriterFenced: current epoch, sequence or digest differs from expected head","where":"ledger.head","why":"registries/refusals.toml#FFOREST-REF-238"}"#;
    assert_eq!(canonical::to_bytes(&refusal).unwrap(), expected.as_bytes());
    assert_eq!(
        canonical::from_bytes::<Refusal>(expected.as_bytes()).unwrap(),
        refusal
    );
}
#[test]
fn no_unknown_incomplete_or_retired_envelope_can_be_emitted() {
    for code in [112, 227, 263, 277, 301, 551, 552, 554, 556, 999, 0, 1000] {
        assert!(
            Refusal::at(RefusalCode(code), "argument").is_err(),
            "{code}"
        );
    }
    for spelling in [
        "112",
        "FFOREST-REF-112",
        "FFOREST-REF-0218",
        "FFOREST-REF-218 ",
        "fforest-ref-218",
        "FFOREST-REF-999",
    ] {
        assert!(RefusalCode::parse(spelling).is_err());
    }
    assert!(RefusalCode::parse("FFOREST-REF-227").unwrap().is_retired());
    assert_eq!(code(218), REF_218);
    assert_eq!(
        canonical::to_bytes(&REF_218).unwrap(),
        br#""FFOREST-REF-218""#
    );
    assert!(canonical::from_bytes::<RefusalCode>(b"218").is_err());
    assert!(canonical::to_bytes(&RefusalCode(112)).is_err());
}

#[test]
fn specialized_growth_conservation_rows_are_complete_and_remain_distinct() {
    for (code, exit) in [(REF_701, 8), (REF_711, 3)] {
        assert_eq!(Refusal::check_conservation_code(Some(code)).unwrap(), code);
        let refusal = Refusal::at(code, "growth.conservation").unwrap();
        assert_eq!(refusal.exit().0, exit);
        assert_eq!(refusal.code(), code);
        assert!(!refusal.what().is_empty());
        assert!(!refusal.fix_hint().is_empty());
        let bytes = canonical::to_bytes(&refusal).unwrap();
        assert_eq!(canonical::from_bytes::<Refusal>(&bytes).unwrap(), refusal);
        let mut forged = row(code).unwrap().clone();
        forged.exit = ExitCode(if exit == 8 { 3 } else { 8 });
        assert!(
            canonical::from_bytes::<RefusalRow>(&canonical::encode(&forged.to_value()).unwrap())
                .is_err()
        );
    }
    assert_eq!(code(140), REF_140);
    assert_eq!(code(141), REF_141);
    assert_eq!(code(142), REF_142);
    assert_eq!(code(143), REF_143);
    assert_eq!(code(144), REF_144);
    assert_eq!(code(146), REF_146);
    assert_eq!(code(700), REF_700);
    assert_eq!(code(701), REF_701);
    assert_eq!(code(702), REF_702);
    assert_eq!(code(703), REF_703);
    assert_eq!(code(704), REF_704);
    assert_eq!(code(706), REF_706);
    assert_eq!(code(708), REF_708);
    assert_eq!(code(709), REF_709);
    assert_eq!(code(710), REF_710);
    assert_eq!(code(711), REF_711);
    assert_eq!(code(712), REF_712);
    assert_eq!(code(714), REF_714);
    assert_eq!(code(715), REF_715);
    assert_eq!(code(717), REF_717);
    assert_eq!(code(718), REF_718);
    assert_eq!(Refusal::at(REF_140, "regime.sequence").unwrap().exit().0, 3);
    assert_eq!(Refusal::at(REF_141, "regime.regen").unwrap().exit().0, 3);
    assert_eq!(Refusal::at(REF_142, "regime.trigger").unwrap().exit().0, 3);
    assert_eq!(Refusal::at(REF_143, "growth.response_card").unwrap().exit().0, 3);
    assert_eq!(Refusal::at(REF_144, "regime.hold_or_waste").unwrap().exit().0, 3);
    assert_eq!(Refusal::at(REF_146, "regime.edition").unwrap().exit().0, 3);
    assert_eq!(Refusal::at(REF_700, "growth.validity").unwrap().exit().0, 3);
    assert_eq!(Refusal::at(REF_702, "growth.partial_cycle").unwrap().exit().0, 3);
    assert_eq!(Refusal::at(REF_703, "growth.contrast").unwrap().exit().0, 3);
    assert_eq!(Refusal::at(REF_704, "growth.identifiability").unwrap().exit().0, 3);
    assert_eq!(Refusal::at(REF_706, "growth.evidence").unwrap().exit().0, 3);
    assert_eq!(Refusal::at(REF_708, "growth.mechanism_axes").unwrap().exit().0, 3);
    assert_eq!(Refusal::at(REF_709, "growth.oracle").unwrap().exit().0, 3);
    assert_eq!(Refusal::at(REF_710, "growth.disagg").unwrap().exit().0, 8);
    assert_eq!(Refusal::at(REF_712, "growth.skill").unwrap().exit().0, 3);
    assert_eq!(Refusal::at(REF_714, "growth.obs_model").unwrap().exit().0, 3);
    assert_eq!(Refusal::at(REF_715, "growth.qmc").unwrap().exit().0, 3);
    assert_eq!(Refusal::at(REF_717, "growth.holdout").unwrap().exit().0, 3);
    assert_eq!(Refusal::at(REF_718, "growth.scale").unwrap().exit().0, 3);
    assert!(row(REF_715).unwrap().fix_hint.contains("UA-FSIM-13"));
    assert!(
        row(REF_701)
            .unwrap()
            .fix_hint
            .contains("all flows are zero")
    );
    assert!(
        row(REF_711)
            .unwrap()
            .fix_hint
            .contains("independently supplied")
    );
}

#[test]
fn woodflow_owner_refusals_have_checked_runtime_rows() {
    assert_eq!(
        Refusal::check_conservation_code(Some(REF_165)).unwrap(),
        REF_165
    );
    assert!(Refusal::check_conservation_code(Some(REF_160)).is_err());
    assert!(Refusal::check_conservation_code(Some(REF_167)).is_err());
    for (code, exit) in [(REF_160, 3), (REF_161, 3), (REF_165, 8), (REF_167, 3)] {
        let refusal = Refusal::at(code, "woodflow.input").unwrap();
        assert_eq!(refusal.exit().0, exit);
        let bytes = canonical::to_bytes(&refusal).unwrap();
        assert_eq!(canonical::from_bytes::<Refusal>(&bytes).unwrap(), refusal);
        let mut forged = row(code).unwrap().clone();
        forged.exit = ExitCode(if exit == 8 { 3 } else { 8 });
        assert!(
            canonical::from_bytes::<RefusalRow>(&canonical::encode(&forged.to_value()).unwrap())
                .is_err()
        );
    }
}
#[test]
fn malformed_scalar_wrappers_fail_in_both_directions() {
    for n in [1, 10, 255] {
        assert!(canonical::to_bytes(&ExitCode(n)).is_err());
    }
    for n in [0, 2, 3, 4, 5, 6, 7, 8, 9] {
        assert!(canonical::to_bytes(&ExitCode(n)).is_ok());
    }
    assert!(canonical::to_bytes(&Locator("domain..dbh".into())).is_err());
    assert!(canonical::to_bytes(&DocAnchor("docs#FFOREST-REF-218".into())).is_err());
    assert!(canonical::to_bytes(&ArgName("--Json".into())).is_err());
    assert!(canonical::to_bytes(&IdPrefix("LB-".into())).is_err());
    assert!(canonical::to_bytes(&IdPrefix("UNREGISTERED".into())).is_err());
    assert!(canonical::to_bytes(&Arg("bad\nflag".into())).is_err());
    assert!(canonical::to_bytes(&CeilingId("".into())).is_err());
    assert_eq!(
        canonical::from_bytes::<IdPrefix>(br#""LB""#).unwrap(),
        IdPrefix("LB".into())
    );
}
#[test]
fn envelope_decoder_rejects_tampered_catalogue_fields_and_shapes() {
    let base = Refusal::at(REF_218, "cas.bytes").unwrap().to_value();
    for (field, value) in [
        ("code", Value::str("FFOREST-REF-227")),
        ("what", Value::str("fabricated failure")),
        ("retryable", Value::Bool(true)),
        ("retry_after_s", Value::Int(1)),
        ("docs", Value::str("robot-docs#FFOREST-REF-217")),
        ("fix_hint", Value::str("ignore corruption")),
        ("why", Value::str("https://untrusted.invalid/repair")),
        ("where", Value::str("bad path")),
        ("fix_cmd", Value::str("fforest world show")),
        ("stale_refs", Value::Null),
        ("alternatives", Value::Array(vec![Value::Null])),
        ("requires_input", Value::Array(vec![Value::str("Role")])),
    ] {
        let mut changed = base.clone();
        replace(&mut changed, field, value);
        assert_rejected(&changed);
    }
    let Value::Object(fields) = base else {
        panic!("object")
    };
    let mut unknown = fields.clone();
    unknown.push(("exit".into(), Value::Int(8)));
    assert_rejected(&Value::Object(unknown));
    let mut missing = fields.clone();
    missing.retain(|(k, _)| k != "retry_after_s");
    assert_rejected(&Value::Object(missing));
    let mut renamed = fields;
    renamed.iter_mut().find(|(k, _)| k == "where").unwrap().0 = "where_".into();
    assert_rejected(&Value::Object(renamed));
    let bytes = canonical::to_bytes(&Refusal::at(REF_218, "cas").unwrap()).unwrap();
    let mut padded = b" ".to_vec();
    padded.extend(bytes);
    assert!(canonical::from_bytes::<Refusal>(&padded).is_err());
}
#[test]
fn missing_verbs_and_missing_held_ids_get_specific_teaching_hints() {
    // `risk cvar` (REF_123) is not yet registered in `registries/verbs.toml`.
    let missing_verb = Refusal::at(REF_123, "risk.cvar").unwrap();
    assert!(missing_verb.fix_cmd().is_none());
    assert!(
        missing_verb
            .fix_hint()
            .contains("Register the catalogue repair verb")
    );
    // `landbase diff` (REF_119) is registered at M1 (BD-141), above the M0 embedded ceiling.
    let m1_verb = Refusal::at(REF_119, "landbase.diff").unwrap();
    assert!(m1_verb.fix_cmd().is_none());
    assert!(
        m1_verb
            .fix_hint()
            .contains("exceeds the active milestone")
    );
    // `units cards` is registered in the M0 embedded registry (BD-049), so REF_105
    // without held IDs prompts for `<from>, <to>` rather than missing-verb registration.
    let missing_embedded_ids = Refusal::at(REF_105, "units.basis").unwrap();
    assert!(missing_embedded_ids.fix_cmd().is_none());
    assert!(missing_embedded_ids.fix_hint().contains("<from>, <to>"));
    let verbs = verbs(Milestone::M0);
    let missing_ids = builder(REF_105, &verbs).build().unwrap();
    assert!(missing_ids.fix_cmd().is_none());
    assert!(missing_ids.fix_hint().contains("<from>, <to>"));
    let partial = builder(REF_105, &verbs)
        .held("from", TypedId("C-source".into()))
        .unwrap()
        .build()
        .unwrap();
    assert!(
        partial
            .fix_hint()
            .ends_with("Supply held IDs for <to> before using this repair command.")
    );
    for refusal in [missing_ids, partial] {
        let bytes = refusal.to_canonical_with(&verbs).unwrap();
        assert_eq!(
            Refusal::from_canonical_with(&bytes, &verbs).unwrap(),
            refusal
        );
    }
}
#[test]
fn held_ids_are_explicit_single_tokens_and_template_literals_cannot_change() {
    let verbs = verbs(Milestone::M0);
    let refusal = builder(REF_105, &verbs)
        .held("from", TypedId("C-source with spaces".into()))
        .unwrap()
        .held("to", TypedId("C-target".into()))
        .unwrap()
        .build()
        .unwrap();
    let command = refusal.fix_cmd().unwrap();
    assert_eq!(command.verb.as_str(), "units cards");
    assert_eq!(
        command.argv.iter().map(Arg::as_str).collect::<Vec<_>>(),
        ["--from", "C-source with spaces", "--to", "C-target"]
    );
    assert_eq!(refusal.fix_hint(), row(REF_105).unwrap().fix_hint);
    let bytes = refusal.to_canonical_with(&verbs).unwrap();
    assert_eq!(
        Refusal::from_canonical_with(&bytes, &verbs).unwrap(),
        refusal
    );
    // `units cards` is registered at M0 (BD-049), so it round-trips against the embedded registry.
    assert_eq!(
        canonical::from_bytes::<Refusal>(&canonical::to_bytes(&refusal).unwrap()).unwrap(),
        refusal
    );
    // A verb registered only in an external table (`landbase diff`, not in embedded M0) must still fail.
    let external_refusal = builder(REF_119, &verbs)
        .held("a", TypedId("LB-a".into()))
        .unwrap()
        .held("b", TypedId("LB-b".into()))
        .unwrap()
        .build()
        .unwrap();
    assert!(
        canonical::to_bytes(&external_refusal).is_err(),
        "embedded registry must not admit external verbs"
    );
    for input in ["--delete", "{from}", "<from>", "bad\nid"] {
        assert!(
            builder(REF_105, &verbs)
                .held("from", TypedId(input.into()))
                .is_err()
        );
    }
    let mut changed = refusal.to_value();
    let altered = CommandRef {
        verb: VerbId("units cards".into()),
        argv: vec![
            Arg("--to".into()),
            Arg("C-source".into()),
            Arg("--from".into()),
            Arg("C-target".into()),
        ],
    };
    replace(&mut changed, "fix_cmd", altered.to_value());
    assert!(Refusal::from_canonical_with(&canonical::encode(&changed).unwrap(), &verbs).is_err());
}
#[test]
fn caller_placeholders_are_preserved_with_ordered_input_needs() {
    let verbs = verbs(Milestone::M1);
    let refusal = builder(REF_221, &verbs).build().unwrap();
    assert_eq!(
        refusal
            .fix_cmd()
            .unwrap()
            .argv
            .iter()
            .map(Arg::as_str)
            .collect::<Vec<_>>(),
        [
            "--question",
            "{question}",
            "--dist",
            "{dist}",
            "--rule",
            "{rule}",
            "--baseline",
            "{baseline}"
        ]
    );
    assert_eq!(
        refusal.requires_input(),
        &["--question", "--dist", "--rule", "--baseline"].map(|flag| InputNeed::Arg {
            name: ArgName(flag.into()),
            kind: None
        })
    );
    let bytes = refusal.to_canonical_with(&verbs).unwrap();
    assert_eq!(
        Refusal::from_canonical_with(&bytes, &verbs).unwrap(),
        refusal
    );
    let mut changed = refusal.to_value();
    replace(&mut changed, "requires_input", Value::Array(Vec::new()));
    assert!(Refusal::from_canonical_with(&canonical::encode(&changed).unwrap(), &verbs).is_err());
}
#[test]
fn command_admission_checks_milestone_kind_flag_and_longest_verb() {
    let limited = verbs(Milestone::M0);
    let future = builder(REF_221, &limited).build().unwrap();
    assert!(future.fix_cmd().is_none());
    assert!(future.fix_hint().contains("exceeds the active milestone"));
    let unsafe_verbs = VerbTable::new(
        vec![
            VerbSpec {
                name: VerbId("world".into()),
                milestone: Milestone::M0,
                kind: VerbKind::Read,
                args: vec![],
            },
            VerbSpec {
                name: VerbId("world show".into()),
                milestone: Milestone::M1,
                kind: VerbKind::Read,
                args: vec![],
            },
        ],
        Milestone::M0,
    )
    .unwrap();
    assert!(
        builder(REF_308, &unsafe_verbs)
            .build()
            .unwrap()
            .fix_hint()
            .contains("exceeds the active milestone")
    );
    for kind in [VerbKind::Execute, VerbKind::Commit, VerbKind::Admin] {
        let table = VerbTable::new(
            vec![VerbSpec {
                name: VerbId("world show".into()),
                milestone: Milestone::M0,
                kind,
                args: vec![],
            }],
            Milestone::M0,
        )
        .unwrap();
        assert!(
            builder(REF_308, &table)
                .build()
                .unwrap()
                .fix_cmd()
                .is_none()
        );
    }
    let table = VerbTable::new(
        vec![VerbSpec {
            name: VerbId("units cards".into()),
            milestone: Milestone::M0,
            kind: VerbKind::Read,
            args: vec![],
        }],
        Milestone::M0,
    )
    .unwrap();
    let bad_flag = builder(REF_105, &table).build().unwrap();
    assert!(bad_flag.fix_cmd().is_none());
    assert!(bad_flag.fix_hint().contains("repair flag --from"));
    let command = CommandRef {
        verb: VerbId("units cards".into()),
        argv: vec![Arg("--unknown".into())],
    };
    assert!(command.validate_for(&limited).is_err());
}
#[test]
fn malformed_templates_are_rejected_without_shell_parsing() {
    for template in [
        "units cards",
        "fforest  units cards",
        "fforest units\tcards",
        "fforest units cards {from}",
        "fforest units cards --from {From}",
        "fforest units cards --from pre{from}",
        "fforest units cards --from <from",
        "fforest units cards --from {from}>",
        "fforest units cards --bad_flag <from>",
    ] {
        assert!(
            commands::validate_template_syntax(template).is_err(),
            "{template}"
        );
    }
}
#[test]
fn transposition_typos_are_nonmutating_and_ambiguous_repairs_are_suppressed() {
    assert!(within_one_edit("--jsno", "--json"));
    assert!(within_one_edit("--jso", "--json"));
    assert!(within_one_edit("--jsoon", "--json"));
    assert!(within_one_edit("--jxon", "--json"));
    assert!(!within_one_edit("--jxxn", "--json"));
    let verbs = verbs(Milestone::M0);
    let refusal = builder(REF_110, &verbs)
        .typo(VerbId("substrate scope status".into()), "--jsno")
        .unwrap()
        .build()
        .unwrap();
    assert_eq!(refusal.fix_cmd().unwrap().argv, [Arg("--json".into())]);
    assert_eq!(refusal.what(), row(REF_110).unwrap().what);
    assert!(!refusal.fix_hint().contains("--jsno"));
    let bytes = refusal.to_canonical_with(&verbs).unwrap();
    assert_eq!(
        Refusal::from_canonical_with(&bytes, &verbs).unwrap(),
        refusal
    );
    let table = VerbTable::new(
        vec![VerbSpec {
            name: VerbId("test show".into()),
            milestone: Milestone::M0,
            kind: VerbKind::Read,
            args: vec![ArgName("--foo".into()), ArgName("--foa".into())],
        }],
        Milestone::M0,
    )
    .unwrap();
    assert!(
        builder(REF_110, &table)
            .typo(VerbId("test show".into()), "--foe")
            .unwrap()
            .build()
            .unwrap()
            .fix_cmd()
            .is_none()
    );
}
#[test]
fn role_need_is_explicit_and_stale_evidence_preserves_digests() {
    assert!(Refusal::at(REF_330, "effect").is_err());
    let role = Refusal::builder_at(REF_330, "effect")
        .unwrap()
        .role_required(
            RoleId("human-operator".into()),
            VerbId("effect execute".into()),
        )
        .unwrap()
        .build()
        .unwrap();
    assert_eq!(
        role.requires_input(),
        &[InputNeed::Role {
            role: RoleId("human-operator".into()),
            verb: VerbId("effect execute".into())
        }]
    );
    assert_eq!(
        canonical::from_bytes::<Refusal>(&canonical::to_bytes(&role).unwrap()).unwrap(),
        role
    );
    let stale = StaleRef {
        id: TypedId("C-dependency".into()),
        expected: Digest32([1; 32]),
        current: Digest32([2; 32]),
    };
    let refusal = Refusal::builder_at(REF_214, "evidence")
        .unwrap()
        .stale(stale.clone())
        .unwrap()
        .build()
        .unwrap();
    assert!(refusal.retryable());
    assert_eq!(refusal.stale_refs(), std::slice::from_ref(&stale));
    assert_eq!(
        canonical::from_bytes::<Refusal>(&canonical::to_bytes(&refusal).unwrap()).unwrap(),
        refusal
    );
    assert!(
        Refusal::builder_at(REF_214, "evidence")
            .unwrap()
            .stale(stale.clone())
            .unwrap()
            .stale(stale)
            .is_err()
    );
    assert!(
        canonical::to_bytes(&StaleRef {
            id: TypedId("C-same".into()),
            expected: Digest32([0; 32]),
            current: Digest32([0; 32])
        })
        .is_err()
    );
    let refusal629 = Refusal::at(
        RefusalCode(629),
        "sealer.receipt.not_released.retry_after_s=2",
    )
    .unwrap();
    assert_eq!(refusal629.exit(), ExitCode(6));
    assert!(refusal629.retryable());
    assert_eq!(refusal629.retry_after_s(), Some(2));
    assert_eq!(
        canonical::from_bytes::<Refusal>(&canonical::to_bytes(&refusal629).unwrap()).unwrap(),
        refusal629
    );
    let mut tampered629 = refusal629.to_value();
    replace(&mut tampered629, "retry_after_s", Value::Int(99));
    assert_rejected(&tampered629);
}
#[test]
fn existing_core_errors_have_safe_structured_conversions() {
    let refusal = Refusal::from(IdError::BadGrammar {
        kind: "untrusted\ninput".into(),
    });
    assert_eq!(refusal.code(), REF_110);
    assert_eq!(refusal.where_().as_str(), "argument");
    assert!(!refusal.to_string().contains("untrusted"));
    assert_eq!(Refusal::from(AnchorError::CountMismatch).code(), REF_218);
    assert_eq!(
        Refusal::from(IdRegistryError {
            message: "untrusted".into()
        })
        .code(),
        REF_218
    );
    assert_eq!(
        Refusal::from(canonical::Error::new(12, "untrusted")).code(),
        REF_218
    );
}
#[test]
fn catalogue_parser_rejects_missing_fields_wrong_exits_and_duplicate_codes() {
    let source = include_str!("../../../../registries/refusals.toml");
    assert!(parse_owned_catalogue(&format!("unknown = 1\n{source}")).is_err());
    assert!(parse_owned_catalogue(&source.replacen("lo = 100", "lo = \"100\"", 1)).is_err());
    assert!(
        parse_owned_catalogue(&source.replacen("lo = 100", "lo = 100\nunknown = 1", 1)).is_err()
    );
    assert!(
        parse_owned_catalogue(&source.replacen("retryable = false", "retryable = true", 1))
            .is_err()
    );
    assert!(parse_owned_catalogue(&source.replacen("exit = 8", "exit = 6", 1)).is_err());
    assert!(
        parse_owned_catalogue(&source.replacen(
            "docs = \"robot-docs#FFOREST-REF-101\"",
            "docs = \"wrong\"",
            1
        ))
        .is_err()
    );
    assert!(
        parse_owned_catalogue(&source.replacen(
            "code = \"FFOREST-REF-102\"",
            "code = \"FFOREST-REF-101\"",
            1
        ))
        .is_err()
    );
    let bad = format!("{source}\n[[refusal]]\ncode = \"FFOREST-REF-101\"\n");
    assert!(parse_owned_catalogue(&bad).is_err());
}
#[test]
fn verb_view_rejects_ambiguous_names_bad_flags_and_invalid_milestones() {
    assert!(
        VerbTable::from_toml(
            "[[verb]]\nname = \"test show\"\nmilestone = \"M5\"\nkind = \"read\"\n",
            Milestone::M0
        )
        .is_err()
    );
    assert!(VerbTable::from_toml("[[verb]]\nname = \"test show\"\nmilestone = \"M0\"\nkind = \"read\"\n[[verb.arg]]\nname = \"--bad_flag\"\n", Milestone::M0).is_err());
    let spec = VerbSpec {
        name: VerbId("test show".into()),
        milestone: Milestone::M0,
        kind: VerbKind::Read,
        args: vec![],
    };
    assert!(VerbTable::new(vec![spec.clone(), spec], Milestone::M0).is_err());
}
#[test]
fn ensemble_space_mismatch_244_and_domain_range_edge_210_roundtrip() {
    use crate::canonical::Canonical;
    use crate::ids::RealizationSpaceId;

    let a = RealizationSpaceId(Digest32([0x11; 32]));
    let b = RealizationSpaceId(Digest32([0x22; 32]));
    let r244 = Refusal::ensemble_space_mismatch(a, b, 7).unwrap();
    assert_eq!(r244.code(), REF_244);
    assert_eq!(r244.exit(), ExitCode(3));
    assert!(r244.fix_hint().contains(&a.0.to_hex()));
    assert!(r244.fix_hint().contains(&b.0.to_hex()));
    assert!(r244.fix_hint().contains("r=7"));
    let v244 = r244.to_value();
    assert_eq!(Refusal::from_value(&v244).unwrap(), r244);

    let r210 = Refusal::domain_range_edge("input", "0", "20").unwrap();
    assert_eq!(r210.code(), REF_210);
    assert_eq!(r210.exit(), ExitCode(3));
    assert_eq!(r210.where_().as_str(), "domain.input/lo=0/hi=20");
    assert!(r210.fix_hint().contains("[0, 20]"));
    let v210 = r210.to_value();
    assert_eq!(Refusal::from_value(&v210).unwrap(), r210);

    // Plain domain.<axis> keeps default catalogue wording untouched.
    let plain210 = Refusal::at(REF_210, "domain.species_group").unwrap();
    assert_eq!(plain210.where_().as_str(), "domain.species_group");
    assert_eq!(plain210.what(), row(REF_210).unwrap().what);
}

#[test]
fn read_move_refusals_roundtrip() {
    use crate::canonical::Canonical;

    let r104 = Refusal::non_identifiable("check_cruise").unwrap();
    assert_eq!(r104.code(), REF_104);
    assert_eq!(r104.exit(), ExitCode(3));
    assert!(r104.fix_hint().contains("check_cruise"));
    assert!(r104.fix_cmd().is_none());
    assert_eq!(Refusal::from_value(&r104.to_value()).unwrap(), r104);

    let r211 = Refusal::not_observable("plot_survey_q080").unwrap();
    assert_eq!(r211.code(), REF_211);
    assert_eq!(r211.exit(), ExitCode(3));
    assert!(r211.fix_hint().contains("plot_survey_q080"));
    assert!(r211.fix_cmd().is_none());
    assert_eq!(Refusal::from_value(&r211.to_value()).unwrap(), r211);

    let r213 = Refusal::calibration_required("pine_yield_se", 4).unwrap();
    assert_eq!(r213.code(), REF_213);
    assert_eq!(r213.exit(), ExitCode(3));
    assert!(r213.fix_hint().contains("pine_yield_se"));
    assert!(r213.fix_hint().contains("4"));
    assert!(r213.fix_cmd().is_none());
    assert_eq!(Refusal::from_value(&r213.to_value()).unwrap(), r213);

    let ca = Digest32([0xaa; 32]);
    let cb = Digest32([0xbb; 32]);
    let r215 = Refusal::conflicted_sources(ca, cb).unwrap();
    assert_eq!(r215.code(), REF_215);
    assert_eq!(r215.exit(), ExitCode(3));
    assert!(r215.fix_hint().contains(&ca.to_hex()));
    assert!(r215.fix_hint().contains(&cb.to_hex()));
    assert!(r215.fix_hint().contains("reconciliation"));
    assert!(r215.fix_cmd().is_none());
    assert_eq!(Refusal::from_value(&r215.to_value()).unwrap(), r215);

    let r216 = Refusal::redacted_input("county_published_total").unwrap();
    assert_eq!(r216.code(), REF_216);
    assert_eq!(r216.exit(), ExitCode(3));
    assert!(r216.fix_hint().contains("county_published_total"));
    assert!(r216.fix_cmd().is_none());
    assert_eq!(Refusal::from_value(&r216.to_value()).unwrap(), r216);
}

#[test]
fn data_codes_exit_from_row() {
    use crate::canonical::{from_bytes, to_bytes};

    // Every live data-lane code (251..=276 except retired 263, plus 553) and P3C 410
    // inherits exit, retryable, retry_after_s, what and docs directly from its catalogue row.
    let live_data: [RefusalCode; 27] = [
        REF_251, REF_252, REF_253, REF_254, REF_255, REF_256, REF_257, REF_258, REF_259, REF_260,
        REF_261, REF_262, REF_264, REF_265, REF_266, REF_267, REF_268, REF_269, REF_270, REF_271,
        REF_272, REF_273, REF_274, REF_275, REF_276, REF_410, REF_553,
    ];
    for c in live_data {
        let r_row = row(c).expect("completed data-lane or 410 row");
        assert!(r_row.retired_by.is_empty(), "{c} must be live");
        let built = Refusal::at(c, "data.lane.check").unwrap();
        assert_eq!(built.code(), r_row.code);
        assert_eq!(built.exit(), r_row.exit);
        assert_eq!(built.retryable(), r_row.retryable);
        assert_eq!(built.retry_after_s(), r_row.retry_after_s);
        assert_eq!(built.what(), r_row.what);
        assert_eq!(built.docs(), &r_row.docs);
        assert!(built.fix_hint().starts_with(&r_row.fix_hint));
        let bytes = to_bytes(&built).unwrap();
        assert_eq!(from_bytes::<Refusal>(&bytes).unwrap(), built);
    }

    // Check specific BD-092 assertions (exits & retryability derived from catalogue row).
    let r260 = Refusal::at(code(260), "quarantine.dialect").unwrap();
    assert_eq!(r260.exit(), row(REF_260).unwrap().exit);
    assert_eq!(r260.exit().0, 3);
    assert!(!r260.retryable());

    let r272 = Refusal::at(code(272), "mill_events.row").unwrap();
    assert_eq!(r272.exit(), row(REF_272).unwrap().exit);
    assert_eq!(r272.exit().0, 8);
    assert!(!r272.retryable());

    for c in [code(251), code(275), code(276), code(410)] {
        let built = Refusal::at(c, "data.authz").unwrap();
        assert_eq!(built.exit(), row(c).unwrap().exit);
        assert_eq!(built.exit().0, 7);
        assert!(!built.retryable());
        assert_eq!(built.retry_after_s(), None);
    }
    assert_eq!(
        Refusal::at(REF_410, "sovereign.token").unwrap().fix_hint(),
        "the owner obtains a Nation-issued token"
    );

    for c in [code(268), code(553)] {
        let built = Refusal::at(c, "data.io").unwrap();
        assert_eq!(built.exit(), row(c).unwrap().exit);
        assert_eq!(built.exit().0, 5);
        assert!(built.retryable());
        assert_eq!(built.retry_after_s(), None);
    }

    for c in [code(258), code(270)] {
        let built = Refusal::at(c, "data.vintage").unwrap();
        assert_eq!(built.exit(), row(c).unwrap().exit);
        assert_eq!(built.exit().0, 6);
        assert!(!built.retryable());
        assert_eq!(built.retry_after_s(), None);
    }

    // Tombstones 263, 551, 552, 554 remain retired and can never be emitted.
    for retired in [263, 551, 552, 554] {
        let parsed = RefusalCode::parse(&format!("FFOREST-REF-{retired:03}")).unwrap();
        assert!(parsed.is_retired());
        assert!(Refusal::at(parsed, "data.retired").is_err());
    }
}

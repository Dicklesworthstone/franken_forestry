#![forbid(unsafe_code)]
//! §29.7 dry-run, `--confirm <digest>`, `PlanInvalidated` (`214`/6), exact-retry (`9` only while
//! `Unknown`), and changed-intent (`Prepared` amend / `Reserved+` `314`/6) dispatcher (`BD-306`,
//! Layer U; `B3D-WP-09-60`, `B3D-WP-09-61`, `B3D-WP-09-63`, `B3D-FINAL-26`).
//!
//! Entry points accept ONLY `&[OsString]` argv from the process, NEVER a [`CommandRef`],
//! enforcing §29.7's structural invariant "A suggestion never runs a verb."

use crate::envelope::{
    AnchorView, CeilingId, Data, DecodedId, Envelope, Epistemic, NextAction, Requires, Status,
    WorldView,
};
use crate::occurrence::{OccurrenceRecord, OccurrenceStore};
use fforest_core::authz::m1_subset::{
    EffectState, EffectStateView, PlanInvalidated, SendOutcome, derive_occurrence_id,
};
use fforest_core::canonical::{self, Canonical, Value, obj};
use fforest_core::ids::{
    Anchor, BuildDigest, CELL_EFFECT, Digest32, OccurrenceId, PlanDigest, SchemaId, ServiceId,
    TypedId, VerbId, WorldKind,
};
use fforest_core::lift::hash::hash_bytes;
use fforest_core::refusal::{Arg, CommandRef, IdPrefix, REF_214, Refusal, StaleRef};
use fforest_core::time::ForestTime;
use std::collections::BTreeMap;
use std::ffi::OsString;

/// Typed suggestion emitted alongside `PlanInvalidated` (`B3D-FINAL-26 (2)`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ReplanSuggestion {
    pub prepare_verb: VerbId,
    pub fresh_plan: PlanDigest,
}

/// Snapshot of ledger head, CAS objects, and outbox rows used to assert dry-run purity.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct SideEffectSnapshot {
    pub ledger_head: Digest32,
    pub cas_roots: Vec<Digest32>,
    pub outbox_entries: usize,
}

/// Deterministic fixture ledger + citation registry backing `BD-306` tests & E2E probe.
#[derive(Clone, Debug, Default)]
pub struct DispatchLedgerFixture {
    pub seq: u64,
    pub head_digest: Digest32,
    pub cas_objects: Vec<Digest32>,
    pub cited_claims: BTreeMap<TypedId, Digest32>,
    pub handler_calls: usize,
}

impl DispatchLedgerFixture {
    pub fn snapshot(&self, outbox_entries: usize) -> SideEffectSnapshot {
        SideEffectSnapshot {
            ledger_head: self.head_digest,
            cas_roots: self.cas_objects.clone(),
            outbox_entries,
        }
    }

    pub fn anchor_view(&self, as_of: ForestTime) -> AnchorView {
        let seq = self.seq.max(1);
        let cells = Anchor::new(vec![(CELL_EFFECT, seq, self.head_digest)]).expect("anchor");
        AnchorView {
            as_of,
            build: BuildDigest(Digest32([0x22; 32])),
            cells,
            data_hash: self.head_digest,
            freshness: "current".to_owned(),
            stale_parents: vec![],
        }
    }

    /// Supersede a cited claim so a subsequent `--confirm` detects stale citations (`214`/6).
    pub fn supersede_claim(&mut self, id: TypedId, new_digest: Digest32) {
        self.cited_claims.insert(id, new_digest);
        self.seq += 1;
        let mut buf = Vec::new();
        buf.extend_from_slice(&self.head_digest.0);
        buf.extend_from_slice(&new_digest.0);
        self.head_digest = Digest32(hash_bytes(&buf).0);
    }

    /// Record a real committed write (never called under `--dry-run`).
    pub fn append_commit(&mut self, payload: &[u8]) -> Digest32 {
        let root = Digest32(hash_bytes(payload).0);
        self.cas_objects.push(root);
        self.seq += 1;
        let mut buf = Vec::new();
        buf.extend_from_slice(&self.head_digest.0);
        buf.extend_from_slice(&root.0);
        self.head_digest = Digest32(hash_bytes(&buf).0);
        root
    }
}

/// Result of one [`dispatch_argv`] invocation.
#[derive(Clone, Debug, PartialEq)]
pub struct DispatchOutcome {
    pub envelope: Envelope,
    pub envelope_bytes: Vec<u8>,
    pub exit_code: u8,
    pub confirm_digest: Option<Digest32>,
    pub replan_suggestion: Option<ReplanSuggestion>,
}

/// Dry-run plan record pinned by digest for `--confirm <digest>`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PreparedPlan {
    pub prepare_verb: VerbId,
    pub plan_digest: PlanDigest,
    pub intent_digest: Digest32,
    pub expected_citations: BTreeMap<TypedId, Digest32>,
}

impl PreparedPlan {
    /// Compute canonical plan digest from prepare verb, intent digest, and sorted citations.
    pub fn build(
        prepare_verb: VerbId,
        intent_digest: Digest32,
        citations: BTreeMap<TypedId, Digest32>,
    ) -> Self {
        let cites_val = Value::Array(
            citations
                .iter()
                .map(|(k, v)| Value::Array(vec![Value::str(k.as_str()), v.to_value()]))
                .collect(),
        );
        let pre = canonical::encode(&obj([
            ("citations", cites_val),
            ("intent", intent_digest.to_value()),
            ("verb", Value::str(prepare_verb.as_str())),
        ]))
        .expect("plan P-8");
        let plan_digest = PlanDigest(Digest32::derive("FMT-PLAN-1", &pre));
        Self {
            prepare_verb,
            plan_digest,
            intent_digest,
            expected_citations: citations,
        }
    }
}

/// Compute idempotency occurrence ID from `world` and `idempotency_key` (`FMT-EFFECT-1/occurrence`).
pub fn occurrence_id_for_key(world: &WorldKind, key: &str) -> OccurrenceId {
    derive_occurrence_id(&world.to_value(), key).expect("occurrence id derivation")
}

/// Compute canonical request digest over argv tokens.
pub fn request_digest_of_argv(argv: &[OsString]) -> Digest32 {
    let vals = Value::Array(
        argv.iter()
            .map(|a| Value::str(a.to_string_lossy().as_ref()))
            .collect(),
    );
    let bytes = canonical::encode(&vals).expect("argv P-8");
    Digest32(hash_bytes(&bytes).0)
}

fn flag_value(argv: &[String], name: &str) -> Option<String> {
    for (i, tok) in argv.iter().enumerate() {
        if tok == name {
            return argv.get(i + 1).cloned();
        }
        if let Some(rest) = tok.strip_prefix(&format!("{name}=")) {
            return Some(rest.to_owned());
        }
    }
    None
}

fn has_switch(argv: &[String], name: &str) -> bool {
    argv.iter().any(|t| t == name)
}

fn build_plan_invalidated_envelope(
    verb: VerbId,
    prepare_verb: VerbId,
    world: WorldView,
    anchor: AnchorView,
    mut changed: Vec<StaleRef>,
    fresh_plan: PlanDigest,
) -> (Envelope, ReplanSuggestion) {
    // Sort by (id, expected) per BD-306 Scope §3.
    changed.sort_by(|a, b| {
        a.id.as_str()
            .cmp(b.id.as_str())
            .then_with(|| a.expected.0.cmp(&b.expected.0))
    });
    let mut rb = Refusal::builder_at(REF_214, "plan.citations").expect("registered 214");
    for s in &changed {
        rb = rb.stale(s.clone()).expect("stale");
    }
    let refusal = rb.build().expect("build 214");
    let mut env = Envelope::refused(
        verb,
        world,
        anchor,
        refusal,
        Epistemic::empty_data(CeilingId::new("M1").expect("M1")),
    );
    env.data = Data::Plan(PlanInvalidated {
        changed,
        fresh_plan: Some(fresh_plan),
    });
    // One dry-run next_action pointing to the prepare verb on the fresh plan digest.
    env.next_actions.push(NextAction {
        cmd: CommandRef {
            verb: prepare_verb.clone(),
            argv: vec![
                Arg::new("--plan".to_owned()).expect("arg"),
                Arg::new(format!("PLAN-{}", fresh_plan.0.to_hex())).expect("arg"),
                Arg::new("--dry-run".to_owned()).expect("arg"),
            ],
        },
        why: "re-run dry-run review on the fresh plan digest before confirming".to_owned(),
        requires: Requires::None,
        destructive: false,
        requires_input: Vec::new(),
    });
    (
        env,
        ReplanSuggestion {
            prepare_verb,
            fresh_plan,
        },
    )
}

/// Process-argv-only dispatcher entrypoint (`BD-306`, `no_command_ref_is_dispatched`).
///
/// Accepts ONLY `&[OsString]` argv from the process (never a [`CommandRef`]). Handles:
/// - `--dry-run`: computes plan + confirm digest without mutating `ledger` or `occurrences`;
/// - `--confirm <digest>`: checks every cited claim against `ledger.cited_claims` (refusing
///   `214`/6 with `Data::Plan(PlanInvalidated)` + `stale_refs` + fresh plan on any superseded
///   citation, never silently re-planning);
/// - Exact retry (same `--key` + same `intent_digest` / `request_digest`): returns stored
///   occurrence state without incrementing `ledger.handler_calls`, exiting `9` ONLY while
///   `EffectState::Unknown`;
/// - Changed intent (same `--key` + different `--intent`): amends `Prepared` in place (exit 0)
///   or refuses `314`/6 from `Reserved` onward.
pub fn dispatch_argv<S: OccurrenceStore>(
    argv: &[OsString],
    world: &WorldKind,
    as_of: ForestTime,
    prior_plan: Option<&PreparedPlan>,
    ledger: &mut DispatchLedgerFixture,
    occurrences: &mut S,
) -> DispatchOutcome {
    let args: Vec<String> = argv
        .iter()
        .map(|s| s.to_string_lossy().into_owned())
        .collect();
    let world_view = WorldView::from_kind(world);
    let anchor = ledger.anchor_view(as_of);

    let verb_name = if args.len() >= 2 && !args[0].starts_with('-') && !args[1].starts_with('-') {
        format!("{} {}", args[0], args[1])
    } else if !args.is_empty() && !args[0].starts_with('-') {
        args[0].clone()
    } else {
        "effect prepare".to_owned()
    };
    let verb = VerbId(verb_name.clone());
    let is_dry_run = has_switch(&args, "--dry-run");
    let confirm_arg = flag_value(&args, "--confirm");
    let idem_key = flag_value(&args, "--key").unwrap_or_else(|| "default-key".to_owned());
    let intent_str = flag_value(&args, "--intent").unwrap_or_else(|| "intent-v1".to_owned());
    let intent_digest = Digest32(hash_bytes(intent_str.as_bytes()).0);
    let req_digest = request_digest_of_argv(argv);

    // 1. Dry-run path: ZERO side effects on ledger, CAS, or occurrence store!
    if is_dry_run {
        let plan = PreparedPlan::build(verb.clone(), intent_digest, ledger.cited_claims.clone());
        let hex = plan.plan_digest.0.to_hex();
        let env = Envelope::ok(
            verb,
            SchemaId("effect.prepare.dry_run.v1".to_owned()),
            world_view,
            anchor,
            Data::Decoded(DecodedId {
                id: TypedId::new(format!("PLAN-{hex}")).expect("id"),
                prefix: IdPrefix::new("PLAN").expect("prefix"),
                type_name: "PlanDigest".to_owned(),
                storage: "plan_confirm_digest".to_owned(),
                body: hex,
            }),
            Epistemic::empty_data(CeilingId::new("M1").expect("M1")),
        );
        let bytes = env.to_json_line().expect("dry-run json").into_bytes();
        return DispatchOutcome {
            envelope: env,
            envelope_bytes: bytes,
            exit_code: 0,
            confirm_digest: Some(plan.plan_digest.0),
            replan_suggestion: None,
        };
    }

    // 2. Confirm path: verify no cited claim was superseded since dry-run (B3D-WP-09-61).
    if let Some(confirm_hex) = confirm_arg
        && let Some(plan) = prior_plan
    {
        let mut changed = Vec::new();
        for (cid, &expected) in &plan.expected_citations {
            if let Some(&current) = ledger.cited_claims.get(cid)
                && current != expected
            {
                changed.push(StaleRef {
                    id: cid.clone(),
                    expected,
                    current,
                });
            }
        }
        if !changed.is_empty() {
            let fresh = PreparedPlan::build(
                plan.prepare_verb.clone(),
                plan.intent_digest,
                ledger.cited_claims.clone(),
            );
            let (env, sug) = build_plan_invalidated_envelope(
                verb,
                plan.prepare_verb.clone(),
                world_view,
                anchor,
                changed,
                fresh.plan_digest,
            );
            let bytes = env.to_json_line().expect("214 json").into_bytes();
            return DispatchOutcome {
                envelope: env,
                envelope_bytes: bytes,
                exit_code: 6,
                confirm_digest: Some(fresh.plan_digest.0),
                replan_suggestion: Some(sug),
            };
        }
        if confirm_hex != plan.plan_digest.0.to_hex() {
            let occ_id = occurrence_id_for_key(world, &idem_key);
            let refusal = crate::occurrence::refusal_314_changed_intent(
                &occ_id,
                plan.plan_digest.0,
                Digest32(hash_bytes(confirm_hex.as_bytes()).0),
            );
            let env = Envelope::refused(
                verb,
                world_view,
                anchor,
                refusal,
                Epistemic::empty_data(CeilingId::new("M1").expect("M1")),
            );
            let bytes = env.to_json_line().expect("314 json").into_bytes();
            return DispatchOutcome {
                envelope: env,
                envelope_bytes: bytes,
                exit_code: 6,
                confirm_digest: None,
                replan_suggestion: None,
            };
        }
    }

    // 3. Idempotent occurrence lookup: exact retry vs changed intent vs first execution.
    let occ_id = occurrence_id_for_key(world, &idem_key);
    if let Some(existing_state) = occurrences.state(&occ_id) {
        let existing_intent = occurrences
            .record(&occ_id)
            .map_or(intent_digest, |r| r.intent_digest);
        let existing_req = occurrences
            .record(&occ_id)
            .map_or(req_digest, |r| r.request_digest);

        if existing_intent == intent_digest || existing_req == req_digest {
            // Exact retry: read state, NEVER re-run handler; exit 9 ONLY while Unknown.
            let exit_code = match existing_state {
                EffectState::Unknown => 9,
                _ => occurrences.record(&occ_id).map_or(0, |r| r.stored_exit),
            };
            let mut env = Envelope::ok(
                verb,
                SchemaId("effect.occurrence.v1".to_owned()),
                world_view,
                anchor,
                Data::Empty,
                Epistemic::empty_data(CeilingId::new("M1").expect("M1")),
            );
            env.exit = fforest_core::refusal::ExitCode(exit_code);
            if exit_code == 9 {
                env.status = Status::Degraded;
            }
            env.effect_state = Some(EffectStateView {
                occurrence: occ_id,
                state: existing_state,
                attested_by: ServiceId::new("fforest-effects").expect("svc"),
            });
            let bytes = env.to_json_line().expect("retry json").into_bytes();
            return DispatchOutcome {
                envelope: env,
                envelope_bytes: bytes,
                exit_code,
                confirm_digest: Some(existing_intent),
                replan_suggestion: None,
            };
        }

        // Changed intent: amend Prepared in place (exit 0), or refuse 314 (exit 6) from Reserved on.
        match occurrences.amend_prepared(&occ_id, intent_digest) {
            Ok(()) => {
                let hex = intent_digest.to_hex();
                let mut env = Envelope::ok(
                    verb,
                    SchemaId("effect.prepare.amended.v1".to_owned()),
                    world_view,
                    anchor,
                    Data::Decoded(DecodedId {
                        id: TypedId::new(format!("EFF-{hex}")).expect("id"),
                        prefix: IdPrefix::new("EFF").expect("prefix"),
                        type_name: "EffectDigest".to_owned(),
                        storage: "amended_intent".to_owned(),
                        body: hex,
                    }),
                    Epistemic::empty_data(CeilingId::new("M1").expect("M1")),
                );
                env.effect_state = Some(EffectStateView {
                    occurrence: occ_id,
                    state: EffectState::Prepared,
                    attested_by: ServiceId::new("fforest-effects").expect("svc"),
                });
                let bytes = env.to_json_line().expect("amend json").into_bytes();
                return DispatchOutcome {
                    envelope: env,
                    envelope_bytes: bytes,
                    exit_code: 0,
                    confirm_digest: Some(intent_digest),
                    replan_suggestion: None,
                };
            }
            Err(refusal) => {
                let exit = refusal.exit().0;
                let mut env = Envelope::refused(
                    verb,
                    world_view,
                    anchor,
                    refusal,
                    Epistemic::empty_data(CeilingId::new("M1").expect("M1")),
                );
                env.effect_state = Some(EffectStateView {
                    occurrence: occ_id,
                    state: existing_state,
                    attested_by: ServiceId::new("fforest-effects").expect("svc"),
                });
                let bytes = env.to_json_line().expect("314 json").into_bytes();
                return DispatchOutcome {
                    envelope: env,
                    envelope_bytes: bytes,
                    exit_code: exit,
                    confirm_digest: None,
                    replan_suggestion: None,
                };
            }
        }
    }

    // 4. First execution for this occurrence key: execute handler once and record state.
    ledger.handler_calls += 1;
    let commit_root = ledger.append_commit(intent_str.as_bytes());
    let initial_state = if verb_name.contains("execute") {
        EffectState::Acknowledged
    } else {
        EffectState::Prepared
    };
    let hex = commit_root.to_hex();
    let mut env = Envelope::ok(
        verb,
        SchemaId("effect.committed.v1".to_owned()),
        world_view,
        ledger.anchor_view(as_of),
        Data::Decoded(DecodedId {
            id: TypedId::new(format!("EFF-{hex}")).expect("id"),
            prefix: IdPrefix::new("EFF").expect("prefix"),
            type_name: "EffectDigest".to_owned(),
            storage: "committed_root".to_owned(),
            body: hex,
        }),
        Epistemic::empty_data(CeilingId::new("M1").expect("M1")),
    );
    env.effect_state = Some(EffectStateView {
        occurrence: occ_id,
        state: initial_state,
        attested_by: ServiceId::new("fforest-effects").expect("svc"),
    });
    let bytes = env.to_json_line().expect("commit json").into_bytes();
    occurrences.insert_new(OccurrenceRecord {
        id: occ_id,
        state: initial_state,
        intent_digest,
        intent_history: vec![intent_digest],
        request_digest: req_digest,
        stored_envelope_bytes: bytes.clone(),
        stored_exit: 0,
    });
    DispatchOutcome {
        envelope: env,
        envelope_bytes: bytes,
        exit_code: 0,
        confirm_digest: Some(commit_root),
        replan_suggestion: None,
    }
}

/// Structural check verifying `EffectState` exit-9 exclusivity across all states and retry kinds.
pub const fn exact_retry_exit_for_state(state: EffectState) -> u8 {
    match state {
        EffectState::Unknown => 9,
        EffectState::Prepared
        | EffectState::Reserved
        | EffectState::Released
        | EffectState::Committed
        | EffectState::DispatchClaimed
        | EffectState::Acknowledged
        | EffectState::Reconciled(SendOutcome::ConfirmedSent)
        | EffectState::Reconciled(SendOutcome::ConfirmedNotSent)
        | EffectState::Revoked => 0,
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use crate::occurrence::{FixtureOccurrenceStore, REF_314};
    use fforest_core::ids::{FamilyDigest, HostId, TruthCommitment, WorldId};

    fn os_argv(items: &[&str]) -> Vec<OsString> {
        items.iter().map(OsString::from).collect()
    }

    fn sim_world() -> WorldKind {
        WorldKind::Sim {
            world: WorldId(Digest32([0x51; 32])),
            truth: TruthCommitment::new(
                FamilyDigest(Digest32([0x52; 32])),
                Digest32([0x53; 32]),
                vec![],
                HostId("sealer-1".to_owned()),
            )
            .expect("truth"),
        }
    }

    fn fixed_time() -> ForestTime {
        ForestTime::from_micros(1_767_225_600_000_000)
    }

    fn sample_claim_id(byte: u8) -> TypedId {
        TypedId::new(format!("C-{}", Digest32([byte; 32]).to_hex())).expect("C id")
    }

    #[test]
    fn dry_run_writes_nothing() {
        let mut ledger = DispatchLedgerFixture::default();
        ledger
            .cited_claims
            .insert(sample_claim_id(1), Digest32([0xaa; 32]));
        let mut store = FixtureOccurrenceStore::new();
        let before = ledger.snapshot(store.snapshot_count());

        let out = dispatch_argv(
            &os_argv(&["effect", "prepare", "--key", "k1", "--intent", "plan-a", "--dry-run"]),
            &sim_world(),
            fixed_time(),
            None,
            &mut ledger,
            &mut store,
        );

        let after = ledger.snapshot(store.snapshot_count());
        assert_eq!(out.exit_code, 0);
        assert!(out.confirm_digest.is_some());
        assert_eq!(before, after, "dry-run must leave ledger, CAS and outbox byte-identical");
        assert_eq!(ledger.handler_calls, 0);
    }

    #[test]
    fn superseded_citation_plan_invalidated() {
        let claim = sample_claim_id(7);
        let old_dig = Digest32([0x11; 32]);
        let new_dig = Digest32([0x22; 32]);

        let mut ledger = DispatchLedgerFixture::default();
        ledger.cited_claims.insert(claim.clone(), old_dig);
        let mut store = FixtureOccurrenceStore::new();

        // Dry run pins plan against old_dig.
        let dry = dispatch_argv(
            &os_argv(&["effect", "prepare", "--key", "k1", "--intent", "plan-a", "--dry-run"]),
            &sim_world(),
            fixed_time(),
            None,
            &mut ledger,
            &mut store,
        );
        let plan_dig = dry.confirm_digest.expect("plan digest");
        let plan = PreparedPlan::build(
            VerbId("effect prepare".to_owned()),
            Digest32(hash_bytes(b"plan-a").0),
            ledger.cited_claims.clone(),
        );
        assert_eq!(plan.plan_digest.0, plan_dig);

        // Supersede the cited claim between dry-run and confirm!
        ledger.supersede_claim(claim.clone(), new_dig);
        let before_confirm = ledger.snapshot(store.snapshot_count());

        let out = dispatch_argv(
            &os_argv(&[
                "effect",
                "execute",
                "--key",
                "k1",
                "--confirm",
                &plan_dig.to_hex(),
            ]),
            &sim_world(),
            fixed_time(),
            Some(&plan),
            &mut ledger,
            &mut store,
        );

        assert_eq!(out.exit_code, 6);
        assert_eq!(ledger.handler_calls, 0, "must never execute on stale basis");
        assert_eq!(ledger.snapshot(store.snapshot_count()), before_confirm);

        let refusal = out.envelope.refusal.as_ref().expect("refusal 214");
        assert_eq!(refusal.code(), REF_214);
        assert_eq!(refusal.exit().0, 6);

        let Data::Plan(ref inv) = out.envelope.data else {
            panic!("expected Data::Plan(PlanInvalidated)");
        };
        assert_eq!(refusal.stale_refs(), inv.changed.as_slice());
        assert_eq!(
            inv.changed,
            vec![StaleRef {
                id: claim,
                expected: old_dig,
                current: new_dig,
            }]
        );
        let fresh = inv.fresh_plan.expect("fresh_plan populated");
        assert_ne!(fresh, plan.plan_digest);

        // Typed suggestion & one dry-run next_action referencing fresh_plan.
        let sug = out.replan_suggestion.expect("typed suggestion");
        assert_eq!(sug.fresh_plan, fresh);
        assert_eq!(out.envelope.next_actions.len(), 1);
        let na = &out.envelope.next_actions[0];
        assert_eq!(na.cmd.verb.as_str(), "effect prepare");
        assert!(na.cmd.argv.iter().any(|a| a.as_str() == "--dry-run"));
        assert!(na
            .cmd
            .argv
            .iter()
            .any(|a| a.as_str() == format!("PLAN-{}", fresh.0.to_hex())));
    }

    #[test]
    fn exact_retry_reads_state() {
        let all_states = [
            EffectState::Prepared,
            EffectState::Reserved,
            EffectState::Released,
            EffectState::Committed,
            EffectState::DispatchClaimed,
            EffectState::Acknowledged,
            EffectState::Unknown,
            EffectState::Reconciled(SendOutcome::ConfirmedSent),
            EffectState::Reconciled(SendOutcome::ConfirmedNotSent),
            EffectState::Revoked,
        ];

        for (i, &st) in all_states.iter().enumerate() {
            let key = format!("retry-key-{i}");
            let argv = os_argv(&["effect", "prepare", "--key", &key, "--intent", "same"]);
            let world = sim_world();
            let occ_id = occurrence_id_for_key(&world, &key);
            let intent_d = Digest32(hash_bytes(b"same").0);
            let req_d = request_digest_of_argv(&argv);

            let mut ledger = DispatchLedgerFixture {
                handler_calls: 1, // already executed once
                ..Default::default()
            };
            let mut store = FixtureOccurrenceStore::new();
            store.seed_state(occ_id, st, intent_d, req_d, b"{}".to_vec(), 0);

            let out = dispatch_argv(&argv, &world, fixed_time(), None, &mut ledger, &mut store);
            assert_eq!(ledger.handler_calls, 1, "exact retry must never re-run handler");
            let expected_exit = if st == EffectState::Unknown { 9 } else { 0 };
            assert_eq!(out.exit_code, expected_exit, "state {st:?}");
            assert_eq!(
                out.envelope.effect_state.as_ref().map(|v| v.state),
                Some(st)
            );
        }
    }

    #[test]
    fn changed_intent_prepared_amends() {
        let world = sim_world();
        let mut ledger = DispatchLedgerFixture::default();
        let mut store = FixtureOccurrenceStore::new();

        // First prepare creates Prepared occurrence with intent-v1.
        let r1 = dispatch_argv(
            &os_argv(&["effect", "prepare", "--key", "k-amend", "--intent", "intent-v1"]),
            &world,
            fixed_time(),
            None,
            &mut ledger,
            &mut store,
        );
        assert_eq!(r1.exit_code, 0);
        let occ_id = occurrence_id_for_key(&world, "k-amend");
        let orig_intent = Digest32(hash_bytes(b"intent-v1").0);

        // Changed intent while Prepared amends in place and keeps earlier intent in history!
        let r2 = dispatch_argv(
            &os_argv(&["effect", "prepare", "--key", "k-amend", "--intent", "intent-v2"]),
            &world,
            fixed_time(),
            None,
            &mut ledger,
            &mut store,
        );
        assert_eq!(r2.exit_code, 0);
        let rec = store.record(&occ_id).expect("occ");
        let new_intent = Digest32(hash_bytes(b"intent-v2").0);
        assert_eq!(rec.intent_digest, new_intent);
        assert_eq!(rec.intent_history, vec![orig_intent, new_intent]);
    }

    #[test]
    fn changed_intent_reserved_refuses_314() {
        let world = sim_world();
        for (idx, st) in [
            EffectState::Reserved,
            EffectState::Released,
            EffectState::Committed,
            EffectState::DispatchClaimed,
        ]
        .iter()
        .enumerate()
        {
            let key = format!("k-res-{idx}");
            let occ_id = occurrence_id_for_key(&world, &key);
            let orig_intent = Digest32(hash_bytes(b"intent-v1").0);
            let mut ledger = DispatchLedgerFixture::default();
            let mut store = FixtureOccurrenceStore::new();
            store.seed_state(occ_id, *st, orig_intent, Digest32([0x01; 32]), b"{}".to_vec(), 0);

            let out = dispatch_argv(
                &os_argv(&["effect", "prepare", "--key", &key, "--intent", "intent-v2"]),
                &world,
                fixed_time(),
                None,
                &mut ledger,
                &mut store,
            );
            assert_eq!(out.exit_code, 6, "state {st:?}");
            let ref_obj = out.envelope.refusal.as_ref().expect("314");
            assert_eq!(ref_obj.code(), REF_314);
            assert!(!ref_obj.stale_refs().is_empty());
            let fix = ref_obj.fix_cmd().expect("fix_cmd effect show <digest>");
            assert_eq!(fix.verb.as_str(), "effect show");
            assert_eq!(fix.argv[0].as_str(), orig_intent.to_hex());
        }
    }

    #[test]
    fn no_command_ref_is_dispatched() {
        // Structural check: the dispatcher entrypoint signature accepts `&[OsString]` only;
        // CommandRef carries no execute/dispatch method.
        type DispatchFn = fn(
            &[OsString],
            &WorldKind,
            ForestTime,
            Option<&PreparedPlan>,
            &mut DispatchLedgerFixture,
            &mut FixtureOccurrenceStore,
        ) -> DispatchOutcome;
        let fn_ptr: DispatchFn = dispatch_argv::<FixtureOccurrenceStore>;
        let _ = fn_ptr;

        let cmd = CommandRef {
            verb: VerbId("effect show".to_owned()),
            argv: vec![Arg::new(Digest32([1; 32]).to_hex()).expect("arg")],
        };
        assert_eq!(cmd.verb.as_str(), "effect show");
    }

    #[test]
    fn prop_idempotent_retries() {
        let world = sim_world();
        for n in 1..=20usize {
            let key = format!("idem-prop-{n}");
            let argv = os_argv(&["effect", "prepare", "--key", &key, "--intent", "fixed-intent"]);
            let mut ledger = DispatchLedgerFixture::default();
            let mut store = FixtureOccurrenceStore::new();

            let first = dispatch_argv(&argv, &world, fixed_time(), None, &mut ledger, &mut store);
            assert_eq!(ledger.handler_calls, 1);
            assert_eq!(first.exit_code, 0);

            let mut retry_bytes = None;
            for _ in 0..n {
                let r = dispatch_argv(&argv, &world, fixed_time(), None, &mut ledger, &mut store);
                assert_eq!(ledger.handler_calls, 1);
                assert_eq!(r.exit_code, 0);
                if let Some(ref prev) = retry_bytes {
                    assert_eq!(&r.envelope_bytes, prev);
                } else {
                    retry_bytes = Some(r.envelope_bytes);
                }
            }
        }
    }

    #[test]
    fn prop_dry_run_purity() {
        let world = sim_world();
        for verb in ["effect prepare", "data quarantine", "data corpus build", "substrate drift record"] {
            let parts: Vec<&str> = verb.split_whitespace().collect();
            let mut raw_args: Vec<&str> = parts;
            raw_args.push("--dry-run");
            let argv = os_argv(&raw_args);
            let mut ledger = DispatchLedgerFixture::default();
            let mut store = FixtureOccurrenceStore::new();
            let before = ledger.snapshot(store.snapshot_count());

            let out1 = dispatch_argv(&argv, &world, fixed_time(), None, &mut ledger, &mut store);
            let out2 = dispatch_argv(&argv, &world, fixed_time(), None, &mut ledger, &mut store);

            assert_eq!(out1.envelope_bytes, out2.envelope_bytes);
            assert_eq!(ledger.snapshot(store.snapshot_count()), before);
        }
    }

    #[test]
    fn prop_exit_9_exclusivity() {
        let all_states = [
            EffectState::Prepared,
            EffectState::Reserved,
            EffectState::Released,
            EffectState::Committed,
            EffectState::DispatchClaimed,
            EffectState::Acknowledged,
            EffectState::Unknown,
            EffectState::Reconciled(SendOutcome::ConfirmedSent),
            EffectState::Reconciled(SendOutcome::ConfirmedNotSent),
            EffectState::Revoked,
        ];
        let world = sim_world();
        for (i, &st) in all_states.iter().enumerate() {
            for is_exact in [true, false] {
                let key = format!("ex9-{i}-{is_exact}");
                let occ_id = occurrence_id_for_key(&world, &key);
                let orig = Digest32(hash_bytes(b"v1").0);
                let argv = if is_exact {
                    os_argv(&["effect", "prepare", "--key", &key, "--intent", "v1"])
                } else {
                    os_argv(&["effect", "prepare", "--key", &key, "--intent", "v2"])
                };
                let mut ledger = DispatchLedgerFixture::default();
                let mut store = FixtureOccurrenceStore::new();
                store.seed_state(occ_id, st, orig, request_digest_of_argv(&os_argv(&["effect", "prepare", "--key", &key, "--intent", "v1"])), b"{}".to_vec(), 0);

                let out = dispatch_argv(&argv, &world, fixed_time(), None, &mut ledger, &mut store);
                if is_exact && st == EffectState::Unknown {
                    assert_eq!(out.exit_code, 9);
                    assert_eq!(exact_retry_exit_for_state(st), 9);
                } else {
                    assert_ne!(out.exit_code, 9, "state={st:?} is_exact={is_exact}");
                }
            }
        }
    }
}

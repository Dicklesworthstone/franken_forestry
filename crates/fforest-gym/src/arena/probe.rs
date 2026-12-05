//! Sealer-separation probe library (`fforest-gym::arena::probe`, layer E; BD-083).
//!
//! Evaluates predicates P1–P5 (fail closed on every error), maps status into WP-01's
//! `SealerState` fold input, guards confirmation calls with `FFOREST-REF-618` (exit 7),
//! and labels gym scores `NonDecisionReason::Unsealed` whenever separation is absent.

use std::fs;

#[cfg(unix)]
use std::os::unix::fs::MetadataExt;

use fforest_claim::envelope_summary::{NonDecisionReason, SealerState};
use fforest_core::ids::CampaignId;
use fforest_core::refusal::Refusal;
use fforest_core::time::ForestTime;

use crate::arena::layout::{SealerLayout, refuse_618};
use crate::arena::protocol::{SealerClient, verify_server_peer_uid};
use crate::peer;
use crate::wire::{
    CallKind, CommitResult, ConfirmationRequest, SealerReply, SealerRequest, decode_reply_frame,
    encode_request_frame,
};

/// Observable sealer separation state (§27.7, §29.5 doctor component).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SealerStatus {
    Separated,
    Absent,
}

impl SealerStatus {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Separated => "separated",
            Self::Absent => "absent",
        }
    }
}

/// One named predicate check (P1–P5) inside [`SealerProbe::details`].
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ProbeCheck {
    pub predicate: &'static str,
    pub passed: bool,
    pub summary: String,
}

/// Complete sealer-separation probe result matching §29.5 doctor shape `{state, since, details}`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SealerProbe {
    pub status: SealerStatus,
    pub since: ForestTime,
    pub details: Vec<ProbeCheck>,
}

impl SealerProbe {
    /// Map the probe status into WP-01's S0/K0 `SealerState` fold input (B3D-WP-01b-12).
    #[must_use]
    pub const fn fold_input(&self) -> SealerState {
        match self.status {
            SealerStatus::Separated => SealerState::Separated,
            SealerStatus::Absent => SealerState::Absent,
        }
    }

    /// Return `Some(NonDecisionReason::Unsealed)` when separation is absent, else `None`.
    #[must_use]
    pub const fn unsealed_reason(&self) -> Option<NonDecisionReason> {
        match self.status {
            SealerStatus::Separated => None,
            SealerStatus::Absent => Some(NonDecisionReason::Unsealed),
        }
    }
}

/// Client-side confirmation guard (BD-083): refuses `FFOREST-REF-618` (exit 7) before any
/// frame is transmitted whenever the probe reports `Absent`.
pub fn require_separated(probe: &SealerProbe) -> Result<(), Refusal> {
    match probe.status {
        SealerStatus::Separated => Ok(()),
        SealerStatus::Absent => Err(refuse_618("sealer.probe.absent")),
    }
}

/// Guarded client confirmation path (`BD-083`): runs [`probe_sealer`] FIRST; when separation is
/// `Absent` refuses `FFOREST-REF-618` (exit 7) with ZERO frames sent over the socket. Only on
/// `Separated` connects via [`SealerClient`] (which also verifies server `peer_uid == service_uid`
/// before sending any byte, else `330/7`) and sends `commit`.
#[cfg(unix)]
pub fn confirm_guarded(
    layout: &SealerLayout,
    req: &ConfirmationRequest,
) -> Result<CommitResult, Refusal> {
    let probe = probe_sealer(layout);
    require_separated(&probe)?;
    let client = SealerClient::new(layout.clone());
    client.commit(req)
}

/// Pure predicate evaluator shared by live [`probe_sealer_with_campaign`] and deterministic
/// host-independent tests of all five predicates P1–P5 (fail closed).
#[must_use]
pub fn evaluate_predicates(
    since: ForestTime,
    p1_distinct_uid: bool,
    p2_store_scratch_0700: bool,
    p3_server_peer_uid_ok: bool,
    p4_store_read_denied: bool,
    p5_status_ok: bool,
) -> SealerProbe {
    let details = vec![
        ProbeCheck {
            predicate: "P1",
            passed: p1_distinct_uid,
            summary: if p1_distinct_uid {
                "service uid distinct from caller uid".to_owned()
            } else {
                "sealer runs under caller uid".to_owned()
            },
        },
        ProbeCheck {
            predicate: "P2",
            passed: p2_store_scratch_0700,
            summary: if p2_store_scratch_0700 {
                "store and scratch dirs are 0700 and owned by service uid".to_owned()
            } else {
                "store or scratch dir missing, wrong mode, or wrong owner".to_owned()
            },
        },
        ProbeCheck {
            predicate: "P3",
            passed: p3_server_peer_uid_ok,
            summary: if p3_server_peer_uid_ok {
                "socket peer_uid matches configured sealer_uid".to_owned()
            } else {
                "socket connect failed or server peer_uid mismatched (330)".to_owned()
            },
        },
        ProbeCheck {
            predicate: "P4",
            passed: p4_store_read_denied,
            summary: if p4_store_read_denied {
                "caller denied reading sealer store".to_owned()
            } else {
                "caller can read sealer store".to_owned()
            },
        },
        ProbeCheck {
            predicate: "P5",
            passed: p5_status_ok,
            summary: if p5_status_ok {
                "status frame succeeded with reply status 0".to_owned()
            } else {
                "status frame failed or returned refusal".to_owned()
            },
        },
    ];
    let all_ok = details.iter().all(|c| c.passed);
    SealerProbe {
        status: if all_ok {
            SealerStatus::Separated
        } else {
            SealerStatus::Absent
        },
        since,
        details,
    }
}

/// Attach `NonDecisionReason::Unsealed` to a score's non-decision reasons whenever separation
/// is absent (`KILL-GYM-SEAL`).
#[must_use]
pub fn label_score_reasons(
    probe: &SealerProbe,
    mut existing: Vec<NonDecisionReason>,
) -> Vec<NonDecisionReason> {
    if let Some(reason) = probe.unsealed_reason()
        && !existing.contains(&reason)
    {
        existing.push(reason);
    }
    existing
}

/// Probe predicates P1–P5 against `layout` (fail closed on any I/O, credential, or frame error).
///
/// - `P1`: sealer service UID differs from the calling agent's `own_uid()`.
/// - `P2`: `store_dir` and `scratch_dir` exist, are owned by `layout.service_uid`, and have mode `0700`.
/// - `P3`: connected Unix socket's `peer_uid` equals `layout.service_uid` (mismatch refuses `330`
///   with zero frames sent and marks P3 failed).
/// - `P4`: caller is denied reading `store_dir` (`PermissionDenied`).
/// - `P5`: `status(probe_campaign)` frame exchange returns a well-formed `SealerReply::Status`
///   (status byte `0`).
#[cfg(unix)]
#[must_use]
pub fn probe_sealer_with_campaign(layout: &SealerLayout, campaign: CampaignId) -> SealerProbe {
    let since = fforest_runtime::wall_clock();
    let caller_uid = peer::own_uid();

    // P1: distinct service UID
    let p1_ok = layout.service_uid != caller_uid;
    let p1 = ProbeCheck {
        predicate: "P1",
        passed: p1_ok,
        summary: if p1_ok {
            "service uid distinct from caller uid".to_owned()
        } else {
            "sealer service uid equals caller uid (no OS-user separation)".to_owned()
        },
    };

    // P2: store & scratch mode 0700 and owned by service_uid
    let p2_ok = check_dir_0700(&layout.store_dir, layout.service_uid)
        && check_dir_0700(&layout.scratch_dir, layout.service_uid);
    let p2 = ProbeCheck {
        predicate: "P2",
        passed: p2_ok,
        summary: if p2_ok {
            "store and scratch owned by service uid with mode 0700".to_owned()
        } else {
            "store or scratch missing, wrong owner, or mode != 0700".to_owned()
        },
    };

    // P4: caller cannot list/read the private store
    let p4_ok = matches!(
        fs::read_dir(&layout.store_dir),
        Err(e) if e.kind() == std::io::ErrorKind::PermissionDenied
    );
    let p4 = ProbeCheck {
        predicate: "P4",
        passed: p4_ok,
        summary: if p4_ok {
            "caller denied reading sealer store".to_owned()
        } else {
            "caller was not denied reading sealer store".to_owned()
        },
    };

    // P3 & P5: connect socket, verify server peer_uid == service_uid BEFORE sending any frame,
    // then exchange one BD-865 status frame.
    let (p3, p5) = match fforest_runtime::UnixStream::connect(&layout.sock_path) {
        Err(_) => (
            ProbeCheck {
                predicate: "P3",
                passed: false,
                summary: "could not connect to sealer socket".to_owned(),
            },
            ProbeCheck {
                predicate: "P5",
                passed: false,
                summary: "status call skipped (socket unavailable)".to_owned(),
            },
        ),
        Ok((mut stream, server_uid)) => {
            if verify_server_peer_uid(server_uid, layout.service_uid).is_err() {
                (
                    ProbeCheck {
                        predicate: "P3",
                        passed: false,
                        summary: "socket peer uid does not match sealer_uid (FFOREST-REF-330; zero frames sent)".to_owned(),
                    },
                    ProbeCheck {
                        predicate: "P5",
                        passed: false,
                        summary: "status call skipped (P3 peer uid mismatch)".to_owned(),
                    },
                )
            } else {
                let p3_pass = ProbeCheck {
                    predicate: "P3",
                    passed: true,
                    summary: "socket peer uid matches sealer_uid".to_owned(),
                };
                let p5_ok = send_status_probe(&mut stream, campaign).is_ok();
                let p5_check = ProbeCheck {
                    predicate: "P5",
                    passed: p5_ok,
                    summary: if p5_ok {
                        "status call returned reply status 0".to_owned()
                    } else {
                        "status call failed or returned non-zero reply status".to_owned()
                    },
                };
                (p3_pass, p5_check)
            }
        }
    };

    let details = vec![p1, p2, p3, p4, p5];
    let all_pass = details.iter().all(|c| c.passed);
    SealerProbe {
        status: if all_pass {
            SealerStatus::Separated
        } else {
            SealerStatus::Absent
        },
        since,
        details,
    }
}

/// Probe predicates P1–P5 using the zero probe campaign id.
#[cfg(unix)]
#[must_use]
pub fn probe_sealer(layout: &SealerLayout) -> SealerProbe {
    probe_sealer_with_campaign(layout, CampaignId(fforest_core::ids::Digest32([0u8; 32])))
}

#[cfg(unix)]
fn check_dir_0700(path: &std::path::Path, expected_uid: u32) -> bool {
    let Ok(meta) = fs::symlink_metadata(path) else {
        return false;
    };
    meta.is_dir()
        && !meta.file_type().is_symlink()
        && meta.uid() == expected_uid
        && (meta.mode() & 0o777) == 0o700
}

#[cfg(unix)]
fn send_status_probe(
    stream: &mut fforest_runtime::UnixStream,
    campaign: CampaignId,
) -> Result<(), Refusal> {
    use std::io::{Read, Write};
    let req = encode_request_frame(&SealerRequest::Status(crate::wire::CampaignId(campaign.0)))?;
    stream
        .write_all(&req)
        .and_then(|()| stream.flush())
        .map_err(|_| refuse_618("sealer.probe.write"))?;
    let mut len_buf = [0u8; 4];
    stream
        .read_exact(&mut len_buf)
        .map_err(|_| refuse_618("sealer.probe.read_len"))?;
    let len = u32::from_le_bytes(len_buf) as usize;
    if len == 0 || len > crate::wire::MAX_FRAME_LEN {
        return Err(refuse_618("sealer.probe.frame_len"));
    }
    let mut frame = Vec::with_capacity(4 + len);
    frame.extend_from_slice(&len_buf);
    let mut body = vec![0u8; len];
    stream
        .read_exact(&mut body)
        .map_err(|_| refuse_618("sealer.probe.read_body"))?;
    frame.extend_from_slice(&body);
    match decode_reply_frame(CallKind::Status, &frame)? {
        SealerReply::Status(_) => Ok(()),
        _ => Err(refuse_618("sealer.probe.status_reply")),
    }
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt;

    #[test]
    fn details_name_p1_to_p5() {
        let root = std::env::temp_dir().join(format!("fforest-probe-missing-{}", std::process::id()));
        let layout = SealerLayout::under_root(peer::own_uid().wrapping_add(1), &root);
        let probe = probe_sealer(&layout);
        assert_eq!(probe.status, SealerStatus::Absent);
        let names: Vec<&str> = probe.details.iter().map(|c| c.predicate).collect();
        assert_eq!(names, ["P1", "P2", "P3", "P4", "P5"]);
    }

    #[test]
    fn fold_input_maps() {
        let separated = SealerProbe {
            status: SealerStatus::Separated,
            since: ForestTime::EPOCH,
            details: Vec::new(),
        };
        let absent = SealerProbe {
            status: SealerStatus::Absent,
            since: ForestTime::EPOCH,
            details: Vec::new(),
        };
        assert_eq!(separated.fold_input(), SealerState::Separated);
        assert_eq!(absent.fold_input(), SealerState::Absent);
        assert_eq!(separated.unsealed_reason(), None);
        assert_eq!(absent.unsealed_reason(), Some(NonDecisionReason::Unsealed));
    }

    #[test]
    fn absent_on_error_and_same_uid_and_loose_mode() {
        let uid = peer::own_uid();
        let root = std::env::temp_dir().join(format!("fforest-probe-same-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let layout = SealerLayout::under_root(uid, &root);
        fs::create_dir_all(&layout.store_dir).unwrap();
        fs::create_dir_all(&layout.scratch_dir).unwrap();
        fs::set_permissions(&layout.store_dir, fs::Permissions::from_mode(0o755)).unwrap();
        fs::set_permissions(&layout.scratch_dir, fs::Permissions::from_mode(0o700)).unwrap();

        let probe = probe_sealer(&layout);
        assert_eq!(probe.status, SealerStatus::Absent);
        // P1 fails (same uid), P2 fails (store 0755), P3 fails (no socket), P4 fails (caller can read store)
        assert!(!probe.details[0].passed);
        assert!(!probe.details[1].passed);
        assert!(!probe.details[2].passed);
        assert!(!probe.details[3].passed);
        assert!(!probe.details[4].passed);

        let err = require_separated(&probe).unwrap_err();
        assert_eq!(err.code().0, 618);
        assert_eq!(err.exit().0, 7);

        let reasons = label_score_reasons(&probe, Vec::new());
        assert_eq!(reasons, vec![NonDecisionReason::Unsealed]);

        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn separated_on_provisioned_host_and_every_p1_to_p5_negative() {
        let now = ForestTime::from_micros(1_700_000_000_000_000);
        let sep = evaluate_predicates(now, true, true, true, true, true);
        assert_eq!(sep.status, SealerStatus::Separated);
        assert_eq!(sep.status.as_str(), "separated");
        assert!(sep.details.iter().all(|c| c.passed));
        assert!(require_separated(&sep).is_ok());
        assert!(label_score_reasons(&sep, Vec::new()).is_empty());

        // Negative for each of P1..P5 individually -> Absent.
        let negs = [
            ("P1", evaluate_predicates(now, false, true, true, true, true)),
            ("P2", evaluate_predicates(now, true, false, true, true, true)),
            ("P3", evaluate_predicates(now, true, true, false, true, true)),
            ("P4", evaluate_predicates(now, true, true, true, false, true)),
            ("P5", evaluate_predicates(now, true, true, true, true, false)),
        ];
        for (idx, (name, p)) in negs.iter().enumerate() {
            assert_eq!(p.status, SealerStatus::Absent, "{name} must make probe absent");
            assert_eq!(p.status.as_str(), "absent");
            assert!(!p.details[idx].passed);
            assert_eq!(p.details[idx].predicate, *name);
            assert_eq!(require_separated(p).unwrap_err().code().0, 618);
            assert_eq!(
                label_score_reasons(p, Vec::new()),
                vec![NonDecisionReason::Unsealed]
            );
        }
    }

    #[test]
    fn client_server_uid_mismatch_330_and_match_proceeds() {
        let own = peer::own_uid();
        let mismatch = verify_server_peer_uid(own, own.wrapping_add(1)).unwrap_err();
        assert_eq!((mismatch.code().0, mismatch.exit().0), (330, 7));
        assert!(verify_server_peer_uid(own, own).is_ok());
    }

    #[test]
    fn confirm_refuses_618_when_absent_with_no_frame_sent() {
        let root = std::env::temp_dir().join(format!(
            "fforest-probe-confirm-{}",
            std::process::id()
        ));
        let layout = SealerLayout::under_root(peer::own_uid().wrapping_add(77), &root);
        let req = ConfirmationRequest {
            campaign: crate::wire::CampaignId(fforest_core::ids::Digest32([1; 32])),
            index: 1,
            candidate: fforest_core::ids::PolicyDigest(fforest_core::ids::Digest32([2; 32])),
            budget: crate::wire::Budget {
                core_s: 60,
                clusters: 4,
                live_calls: 0,
                mem_mib: 128,
            },
            quote: crate::wire::QuoteId(fforest_core::ids::Digest32([3; 32])),
            contract: fforest_core::ids::TaskContractDigest(fforest_core::ids::Digest32([4; 32])),
            tighten: None,
        };
        let err = confirm_guarded(&layout, &req).unwrap_err();
        assert_eq!((err.code().0, err.exit().0), (618, 7));
    }

    #[test]
    fn absent_when_status_fails_over_socket_pair() {
        use std::io::Write;
        let (mut client_s, mut server_s) = fforest_runtime::UnixStream::pair().unwrap();
        // Server writes a refusal status=1 frame into the pair BEFORE client reads.
        let refusal = Refusal::at(fforest_core::refusal::REF_219, "sealer.replay.divergence")
            .expect("219");
        let reply = crate::wire::encode_reply_frame(&SealerReply::Refusal(refusal)).unwrap();
        server_s.write_all(&reply).unwrap();
        server_s.flush().unwrap();
        let res = send_status_probe(
            &mut client_s,
            CampaignId(fforest_core::ids::Digest32([0; 32])),
        );
        assert!(res.is_err());
    }
}

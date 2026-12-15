RESULT_STATUS: MATERIAL_INCREMENT

P10-1 · observation · E002 E005 E006

BD-751/502’s expected command set comes from another revision (plan 7724–7733). At b91345bc, crates/fa-cli/src/external_subledger.rs:155–161 dispatches detail, feed, verify-feed and reconcile-feed. The journal explicitly limits proof to the supplied batch (crates/fa-journal/src/external_subledger.rs:1–10). Control reconciliation compares posted gross activity on one leaf, including reversals (crates/fa/src/external_subledger/reconciliation.rs:425–490,594–614). Record the missing manifest verbs separately in the existing probe. Only isolated same-pin execution can qualify capabilities.

P10-2 · observation · E005 E006

At 6bfdc331, crates/fa-cli/src/external_subledger/manifest.rs:16,155–180,261–269 exposes manifest and verify-manifest. crates/fa/src/external_subledger/manifest.rs:104–140 selects every matching Original at one prefix across the inclusive effective window. crates/fa-journal/src/external_subledger/manifest.rs:1–8,65–78,287–293,416–426 compares keys, commitments, row count and gross cells. Reversals affect accounting separately. Plan 8038–8043 fixes feed fforest1, so another subject’s legitimate Original in the same book and window makes a single-slot declaration incomplete. Recheck if selection gains a subject filter. Neither revision was executed.

P10-3 · deductive · E002 E003 E006

Assume two independently witnessed accepted deliveries A and B each incur one policy-required hauling charge, 100¢ and 1¢, in distinct monthly parts. Enumerating all 16 declaration/journal subset pairs in Python, with matching canonical details and exact subset totals, yields four equal pairs. Three omit required work, including both-empty (manifest.rs:135–147). A alone on both sides can therefore agree while hiding B. Spending 1¢ from 101¢ after reserving only A overcommits by 1¢. An independently enumerated payable already covering B defeats that decision example.

P10-4 · recommendation · P10-1–3 · E001 E002 E003 E005 E006

Add the 16-case synthetic test before WP-16 .2/.3 reliance. Reuse crates/fforest-gym/src/score/episode.rs:826–846,1102–1108 for delivery identities. Freeze independent source dispositions before packing. Trace eligible effects through groups to all expected Original parts including superseded generations, preserve exclusions with evidence, and reconcile reversals separately (plan 8060–8065). BD-505 checks supplied parts. Require only one fully covered pair. Hold dependent forecasts or funding on unknown coverage, duplicates, denied scope or stale prefix. Preserve certified balances and Unknown slots. Never retry or infer approval. Drop duplicate work if existing checks already catch joint omission. Keep Sim unbooked and native probes isolated. No re-pin.

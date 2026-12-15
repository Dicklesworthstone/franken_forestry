RESULT_STATUS: MATERIAL_INCREMENT

## P11-1 · observation · E002 E003

One buyer can owe for several mills. The current example keys bids and physical capacity by outlet, then reconciles each accepted exit and payment by mill. Its capture comparison assumes zero counterparty cost. See `crates/fforest-cli/examples/episode_value/mills.rs` lines 34–40, 207–246 and `mills/{settlement.rs:174–230,capture.rs:306–313}`. I found no shared buyer ceiling in the reviewed tasks. WP-07.8–9 compare closures and freight, WP-16.2 tracks committed uses of funds, and BD-191 handles contract states (`.beads/issues.jsonl` lines 706–707, 748, 187). Merge if an existing task already constrains deliveries across outlets by debtor.

## P11-2 · observation · E005 E006

FA can preserve a supplied party on summary legs. At b91345bc and 6bfdc331 respectively see `crates/fa-cli/src/external_subledger.rs` lines 123–141 and 128–147, `crates/fa-journal/src/external_subledger.rs` lines 226–256 and 242–272. Both journal headers disclaim completeness. A feed alone cannot establish exposure. This is source evidence only.

## P11-3 · deductive · E003

Reuse `mills/tests.rs:25–54` and `mills/settlement.rs:26–31,93–126`. Each mill takes 1,600 tonnes at net 350/300/150¢ respectively, all paid day 61. A+B invoice 1,040,000¢ on day one. Suppose both owe through P, whose owner-supplied ceiling is 1,040,000¢ with 480,000¢ already open. C has separate sufficient capacity. New P exposure must stay within 560,000¢. C adds at most 240,000¢. A+C attains the 800,000¢ upper bound on the same 3,200 tonnes. The test expects harvest at A+B and hold at A+C under B closure. Here B stays open. Distinct debtors or verified prior collection can remove the constraint.

I enumerated integer tonnes a,b from 0 through 1,600 in Python. Maximizing 350a + 300b + 150 min(1,600, 3,200 − a − b) subject to 350a + 300b within each limit gave those two totals. The Rust decisions remain test expectations.

## P11-4 · design_option · E001 E002 E003 E005 E006 · supports P11-1–3

Test an optional fixed-price Sim comparison before allocation. Reconcile open principal plus held amounts once by evidenced debtor, including intervening activity, then add proposed invoices. Reuse custody and scoring. Require A+C then hold, switching to A+B then harvest if collection precedes delivery. Later payment cannot free earlier capacity. Withhold on unmatched identity or incomplete coverage. Retire on divergence from exhaustive whole-tonne replay. Keep Sim unbooked. Company use requires BD-505/506/508, certified party coverage and approved limits (§§17.7,25.1). No dispatch, default prediction or measured savings.

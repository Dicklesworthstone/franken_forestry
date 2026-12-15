RESULT_STATUS: MATERIAL_INCREMENT

P09-A1-contracts, baseline and exact examples. E001–E006.

P09-1. Observation. Forestry already exports the diagnostic structure of a constructor-checked CashReport through p8_bytes including input events, invoice details, actual receipts, recognition and totals (crates/fforest-market/src/contracts/record.rs). The contract_cash_probe main instead prints a few totals. Its supplied $150,000 gross and recognition coexist with $55,000 cash, $85,000 open principal, $10,000 still held and no unapplied advances. This fixture cannot authenticate a delivery.

P09-2. Observation. At b91345bc, fa-reference/src/external_subledger.rs exposes summarize for gross per-side columns from sorted positive rows and independent limb arithmetic. It rejects duplicate source digests and invalid cardinalities. It does not prove balance, provenance, population completeness or native book admission.

P09-3. Deduction. Swapping equal payments between invoices or changing a receipt date within one summary period can leave every gross column unchanged. A payment shifted past a funding checkpoint can invalidate a plan. An independent event-by-event comparison including the instant, identity and allocation distinguishes the cases.

P09-4. Recommendation. Expose the Sim example's existing diagnostic result and use an isolated native FA reference fold to test a money-only reconciliation with the original event fixture, including omitted, substituted, mistimed and duplicated rows. Track billed, cash, principal, held and offset advances separately. A fully applied advance has nonzero activity on both sides. Recognition never injects cash. Stop on mismatches. This tests an interface without a new runtime link or account and leaves admission, policy and summary compilation with existing owners.

P09-5. Observation. At b91345bc, crates/fa-cli/src/subledger.rs and external_subledger.rs dispatch four external operations, whereas 6bfdc331 routes additional manifest operations. BD-751 and BD-502 cite the larger list. This source comparison motivates an explicit per-operation inspection before relying on a manifest. It is not a native capability test.

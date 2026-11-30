# Synthetic point-conversion fixtures

These cards test exact arithmetic and admission rules. They are synthetic,
carry `Assumed` evidence, and cite `urn:fixture:` sources. Their numerical values
must never be treated as empirical forestry conversion factors.

`card_interior.json` has an interior maximum at `(10, 130)` and a falling second
segment. `card_thirds.json` produces exactly `1/3`, requiring an explicit rule to
export at a finite decimal scale. `card_bounded.json` has a narrower declared
input validity range than its knot span. `card_log_label_only.json` names the
unpinned rule in `log_rule_label_only.toml` and must refuse recovery with 109.

`bash e2e/apply_card.sh` builds the stdin-only `conversion_apply_probe`, submits
these card bytes in an explicit in-memory book, and checks numeric results,
rounding records, binding metadata and catalogue refusals. It does not exercise
Claim support or interval images, which remain separate claim-layer work.

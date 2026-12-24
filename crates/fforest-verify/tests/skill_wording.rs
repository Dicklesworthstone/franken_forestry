//! §10.7 / `BD-286` / `B3D-WP-08-57` skill-wording lint integration target (`t-layer`).
//!
//! Lints registered output text (`registries/verbs.toml` examples and report templates) to
//! reject ungrounded `"beats"`, `"outperforms"`, `"skill"`, and `"better than baseline"` outside
//! `SkillSentence`, and verifies `render_skill` refuses `FFOREST-REF-226` (exit 3) when a
//! crossing does not support the sentence.
//!
//! Zero `std::fs`/`std::env` imports (`INV-CX-1` clean): embeds `registries/verbs.toml` via
//! `include_str!`.

use fforest_core::ids::{BaselineId, LaneId};
use fforest_core::refusal::REF_226;
use fforest_verify::forecast::honesty::{
    CrossingView, ScoreDelta, lint_skill_wording_text, render_descriptive_difference, render_skill,
};
use fforest_verify::scores::RaceEstimand;

const VERBS_TOML: &str = include_str!("../../../registries/verbs.toml");

#[test]
fn verbs_toml_examples_have_no_ungrounded_skill_wording() {
    for (idx, line) in VERBS_TOML.lines().enumerate() {
        let trimmed = line.trim();
        if trimmed.starts_with("examples") {
            lint_skill_wording_text(&format!("verbs_toml_line_{}", idx + 1), trimmed)
                .unwrap_or_else(|e| {
                    panic!(
                        "ungrounded skill wording in registries/verbs.toml line {}: {} ({})",
                        idx + 1,
                        trimmed,
                        e.code()
                    )
                });
        }
    }
}

#[test]
fn other_skill_wording_226() {
    // 1. Planted verbs.toml example or report template with each banned phrase outside SkillSentence
    //    fails the lint with FFOREST-REF-226 (exit 3).
    let banned_templates = [
        ("template_beats", "Model A beats baseline by 12%"),
        ("template_outperforms", "Procedure outperforms persistence"),
        ("template_skill", "Demonstrates strong skill on price lane"),
        ("template_better", "Forecast is better than baseline"),
    ];
    for (surface, sample) in banned_templates {
        let err = lint_skill_wording_text(surface, sample).unwrap_err();
        assert_eq!(err.code(), REF_226);
        assert_eq!(err.exit().0, 3);
    }

    // 2. Descriptive label and registered CLI verb token pass cleanly.
    let desc = render_descriptive_difference("raw_score_diff", ScoreDelta(-4.005));
    assert!(lint_skill_wording_text("descriptive_row", &desc).is_ok());
    assert!(
        lint_skill_wording_text(
            "cli_example",
            "fforest forest growth skill test --axis a --panel s"
        )
        .is_ok()
    );

    // 3. Unsupported SkillSentence refuses 226 at render.
    let uncrossed = CrossingView {
        procedure: "proc-v1".into(),
        lane: LaneId::new("tx-ttpt").unwrap(),
        baseline: BaselineId::new("bl-persist").unwrap(),
        e_value: 12.0,
        threshold: 100.0,
        registered_null: "FMT-NULL-1:H0".into(),
        bound_estimand: RaceEstimand::WeightedSlotNormalized,
        update_units: 12,
        resolutions: 60,
        observed_delta: 0.495495,
        crossed: false,
    };
    let err = render_skill(&uncrossed, RaceEstimand::WeightedSlotNormalized).unwrap_err();
    assert_eq!(err.code(), REF_226);
    assert_eq!(err.exit().0, 3);
}

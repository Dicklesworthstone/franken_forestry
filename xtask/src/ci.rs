//! The `xtask ci` check table (§31.10; B3D-WP-00-22, -23, -26). One row per registered check: its subcommand, the
//! bead that registers it (the column that orders `xtask ci`), its argv, and the artifacts it produces and consumes
//! in the B3D-WP-00-26 forms (an FMT id, `reg:<stem>` or `bin:<name>`). `xtask check-artifacts` (BD-626) counts a
//! check's declarations as its registering bead's. BD-021 builds the `xtask ci` runner, its receipt and the order
//! (the three §31.10 gate checks first, then the rest by registering bead) on this table; each later check adds its
//! row in the bead that registers it.

/// One registered check.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CiStep {
    /// The `xtask` subcommand.
    pub name: &'static str,
    /// The plan id of the registering bead (`BD-005`).
    pub bead: &'static str,
    pub argv: &'static [&'static str],
    pub produces: &'static [&'static str],
    pub consumes: &'static [&'static str],
}

/// The registered checks, in ascending order of registering bead.
pub const CHECKS: &[CiStep] = &[
    CiStep {
        name: "check-names",
        bead: "BD-002",
        argv: &["check-names"],
        produces: &[],
        consumes: &["FMT-ALLOW-1"],
    },
    CiStep {
        name: "check-contracts",
        bead: "BD-003",
        argv: &["check-contracts"],
        produces: &[],
        consumes: &["FMT-ALLOW-1", "reg:refusals"],
    },
    CiStep {
        name: "check-allowlist",
        bead: "BD-004",
        argv: &["check-allowlist"],
        produces: &[],
        consumes: &["FMT-ALLOW-1"],
    },
    CiStep {
        name: "check-layers",
        bead: "BD-005",
        argv: &["check-layers"],
        produces: &["FMT-LAYERGRAPH-1"],
        consumes: &["FMT-LAYER-1"],
    },
    CiStep {
        name: "check-refusals",
        bead: "BD-006",
        argv: &["check-refusals"],
        produces: &[],
        consumes: &["reg:refusals"],
    },
    CiStep {
        name: "check-registries",
        bead: "BD-008",
        argv: &["check-registries"],
        produces: &[],
        consumes: &["FMT-ALLOW-1", "FMT-GATE-1", "reg:refusals"],
    },
    CiStep {
        name: "check-close-reasons",
        bead: "BD-009",
        argv: &["check-close-reasons"],
        produces: &[],
        consumes: &["FMT-GATE-1", "FMT-GATEREC-1"],
    },
    CiStep {
        name: "check-stack",
        bead: "BD-010",
        argv: &["check-stack"],
        produces: &[],
        consumes: &["FMT-STACK-1"],
    },
    CiStep {
        name: "check-runtime-ids",
        bead: "BD-011",
        argv: &["check-runtime-ids"],
        produces: &[],
        consumes: &["FMT-STACK-1"],
    },
    CiStep {
        name: "check-pins",
        bead: "BD-012",
        argv: &["check-pins"],
        produces: &[],
        consumes: &["FMT-STACK-1"],
    },
    CiStep {
        name: "check-features",
        bead: "BD-012",
        argv: &["check-features"],
        produces: &[],
        consumes: &[],
    },
    CiStep {
        name: "check-caps",
        bead: "BD-013",
        argv: &["check-caps"],
        produces: &[],
        consumes: &["FMT-LAYER-1", "FMT-STACK-1"],
    },
    CiStep {
        name: "check-deny",
        bead: "BD-014",
        argv: &["check-deny"],
        produces: &[],
        consumes: &["FMT-STACK-1"],
    },
    CiStep {
        name: "check-licences",
        bead: "BD-015",
        argv: &["check-licences"],
        produces: &[],
        consumes: &["FMT-STACK-1"],
    },
    CiStep {
        name: "check-crossings",
        bead: "BD-016",
        argv: &["check-crossings"],
        produces: &[],
        consumes: &["FMT-CROSS-1", "FMT-STACK-1"],
    },
    CiStep {
        name: "check-formats",
        bead: "BD-016",
        argv: &["check-formats"],
        produces: &[],
        consumes: &[],
    },
    CiStep {
        name: "check-lifts",
        bead: "BD-017",
        argv: &["check-lifts"],
        produces: &[],
        consumes: &["FMT-LIFT-1", "FMT-STACK-1"],
    },
    CiStep {
        name: "check-verbs",
        bead: "BD-018",
        argv: &["check-verbs", "--static"],
        produces: &[],
        consumes: &["FMT-VERBS-1", "FMT-ALLOW-1", "reg:refusals"],
    },
    CiStep {
        name: "check-artifacts",
        bead: "BD-626",
        argv: &["check-artifacts"],
        produces: &[],
        consumes: &[],
    },
];

/// The three §31.10 gate checks, which `xtask ci` runs first (B3D-WP-00-22).
pub const GATE_CHECKS: [&str; 3] = ["check-allowlist", "check-layers", "check-contracts"];

/// `xtask ci` steps 1–2 in run order: the gate checks, then every other registered check by registering bead
/// (B3D-WP-00-22). `xtask planted` (BD-020) runs this order; BD-021's runner is to reuse it.
pub fn order() -> Vec<&'static CiStep> {
    let mut out: Vec<&'static CiStep> = GATE_CHECKS
        .iter()
        .filter_map(|g| CHECKS.iter().find(|c| c.name == *g))
        .collect();
    let mut rest: Vec<&'static CiStep> = CHECKS
        .iter()
        .filter(|c| !GATE_CHECKS.contains(&c.name))
        .collect();
    rest.sort_by_key(|c| bead_number(c.bead).unwrap_or(u32::MAX));
    out.extend(rest);
    out
}

/// The numeric part of a `BD-NNN` plan id (the table's sort key); None for any other id.
pub fn bead_number(plan_id: &str) -> Option<u32> {
    plan_id.strip_prefix("BD-")?.parse().ok()
}

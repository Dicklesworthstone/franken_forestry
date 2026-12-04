//! Claim-level epistemic guards (§7.5).
//!
//! Houses:
//! - `guards::uu` (BD-048): G-UU (`FFOREST-REF-490`).
//! - `guards::read` (BD-051): G-EXEC, G-AOA (`212`), G-WORLD (`114`),
//!   ADR-CLAIM-05 independence (`236`), and ADR-CLAIM-09 joint difference (`215`).

pub mod read;
#[cfg(test)]
pub mod read_props;
pub mod uu;
#[cfg(test)]
pub mod uu_props;

pub use read::{
    AncestorRoots, AoaSource, AoaVerdict, ClaimUse, ConflictVerdict, DocDigest, JointErrorLaw,
    NORMAL_Z_95, Rendered, SourceSelection, WorldRoster, check_aoa, check_independence,
    check_world, collect_value_selection_roots, gaussian_false_conflict_rate,
    is_absolute_probability, joint_difference, normal_two_sided_p, parse_world_id, render_value,
    require_number,
};
pub use uu::{DecisionUse, check_uu, check_uu_with_verbs};

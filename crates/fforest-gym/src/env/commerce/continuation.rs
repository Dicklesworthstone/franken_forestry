//! Append-only future commercial terms, frozen before the original decision.
use super::*;

/// Additional prices, carry and capacity for the reference continuation.
/// This type cannot specify a new cash endowment or replace any commitment.
/// All evidence must already be available at the original episode opening.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct CommercialContinuationTerms {
    pub action_costs: Vec<CommercialActionCost>,
    /// Extends an Included carry schedule from the original horizon to the
    /// continuation horizon. An Excluded schedule must leave this empty.
    pub carry: Vec<CommercialCarryCost>,
    pub capacities: Vec<CapacityWindow>,
}

#[derive(Clone, Debug)]
pub(in crate::env) struct FrozenContinuationBook {
    original: Digest32,
    frozen: Arc<FrozenBook>,
}
impl FrozenContinuationBook {
    pub(in crate::env) fn freeze<S: Clone>(
        env: &AnnualEnvironment<S>,
        extension: &CommercialContinuationTerms,
        horizon: GrowthBoundary,
        meter: &mut WorkMeter<'_>,
    ) -> Result<Self, CommerceError> {
        let original = env.commerce().ok_or_else(|| {
            invalid(
                607,
                "continuation.commerce",
                "future terms require an existing original commercial account",
            )
        })?;
        let old = &original.frozen.spec;
        let costs = old
            .action_costs
            .len()
            .checked_add(extension.action_costs.len());
        let capacities = old.capacities.len().checked_add(extension.capacities.len());
        let old_carry = match &old.carry {
            CommercialCarry::Included(rows) => rows.len(),
            CommercialCarry::Excluded { .. } => 0,
        };
        let carry = old_carry.checked_add(extension.carry.len());
        if costs.is_none_or(|n| n > MAX_COMMERCIAL_COSTS)
            || capacities.is_none_or(|n| n > MAX_COMMERCIAL_CAPACITIES)
            || carry.is_none_or(|n| n > env.spec.limits.max_epochs as usize)
        {
            return Err(invalid(
                624,
                "continuation.commerce",
                "extended commercial declaration exceeds its row ceiling",
            ));
        }
        let rows = costs.unwrap()
            + carry.unwrap()
            + capacities.unwrap() * capacities.unwrap()
            + old.opening_reservations.len()
            + env.stands().len();
        meter.step_solver_iters(rows as u64)?;
        // Existing quotes and windows remain immutable, even if they extend
        // across H. A future extension cannot rewrite a prefix decision.
        if extension
            .action_costs
            .iter()
            .any(|c| c.window.start() < env.spec.horizon.at)
            || extension
                .capacities
                .iter()
                .any(|c| c.window.start() < env.spec.horizon.at)
            || extension.carry.iter().any(|c| c.from < env.spec.horizon.at)
        {
            return Err(invalid(
                108,
                "continuation.commerce",
                "additional commercial terms must start at or after the original horizon",
            ));
        }
        let mut spec = old.clone();
        spec.action_costs.extend_from_slice(&extension.action_costs);
        spec.capacities.extend_from_slice(&extension.capacities);
        match &mut spec.carry {
            CommercialCarry::Included(rows) => rows.extend_from_slice(&extension.carry),
            CommercialCarry::Excluded { .. } if extension.carry.is_empty() => {}
            CommercialCarry::Excluded { .. } => {
                return Err(invalid(
                    218,
                    "continuation.carry",
                    "future terms cannot change the original carry treatment",
                ));
            }
        }
        // Re-admission uses the original world, opening, money and quantity
        // definitions. It rechecks complete carry coverage, ambiguity, practical
        // capacity and the exact unit/basis across every old and new window.
        let expanded = CommerceState::freeze_for_horizon(
            env,
            spec,
            &original.frozen.bases,
            &original.frozen.scales,
            &original.frozen.quantities,
            horizon,
        )?;
        meter.checkpoint()?;
        Ok(Self {
            original: original.binding(),
            frozen: expanded.frozen,
        })
    }

    pub(in crate::env) fn binding(&self) -> Digest32 {
        self.frozen.digest
    }

    pub(in crate::env) fn inherit(
        &self,
        original: &CommerceState,
        meter: &mut WorkMeter<'_>,
    ) -> Result<CommerceState, CommerceError> {
        if original.binding() != self.original {
            return Err(invalid(
                218,
                "continuation.commerce",
                "the actual account differs from the original frozen account",
            ));
        }
        meter.step_solver_iters(original.retained_work())?;
        let mut inherited = original.clone();
        // Keep every balance, reservation (including its original creation
        // time), credited occurrence and replay watermark. Only the immutable
        // predeclared future terms expand. Historical receipts retain their
        // original settlement lower bound and cannot be credited twice.
        inherited.frozen = Arc::clone(&self.frozen);
        inherited.digest = record::state(&inherited)?;
        meter.checkpoint()?;
        Ok(inherited)
    }
}

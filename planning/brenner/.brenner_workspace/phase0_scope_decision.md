# Phase 0 Scope Decision — RS-20261127-how-should-frankenforestry-be

**Created at:** 2026-11-27T23:51:28Z
**Workspace:** ~/projects/franken_forestry/planning/brenner
**Question or target:** How should FrankenForestry be architected as a bottom-up timberland simulation and agent gym on asupersync, the franken suite and FrankenSim
**Mode:** fresh-question
**Roster:** squad
**Model mix:** cc:3,cod:1,agy:1
**Robot mode:** on
**Coordination:** ntm-inbox
**Resume from:** (fresh start)

## Roster

(Filled in during Phase 2 by dispatch_onboarding step. Updated here as roster_changes occur.)

## Skill inventory

See `phase0_skill_inventory.json` for installed/missing helper skills + active fallbacks.

## Phase plan

Standard 10-phase loop per references/PHASES.md, adjusted for mode:
- All 10 phases

## Roster changes log

(Append entries here when panes are killed, restarted, or re-roled mid-session.)

## Fallbacks active

(Auto-populated from phase0_skill_inventory.json fallbacks_active.)

## Roster (actual, 2026-11-28T00:25Z)

tmux session `franken_forestry--brenner` (`ntm spawn franken_forestry --label brenner --cc=3 --cod=1 --agy=1 --no-user`):
pane 0 cc_1 B1 substrate/consumption/FrankenSim; pane 1 cc_2 B2 forest state & growth; pane 2 cc_3 B3 gym;
pane 3 cod_1 B4 decisions/markets/value; pane 4 agy_1 B5 wedge/data/pre-mortem. Subagent panes (fresh-context
general-purpose agents of the lead session): sub_6 B6 risk/carbon/obligations; sub_7 B7 agency/assurance/surface.
Operator: lead Claude Code session (not a pane).

## Roster changes log

- 2026-11-28T00:45Z: the Claude account behind panes 0–2 and the lead hit its weekly limit. B1 and B3 had finished
  their files; B2 had filed beads but not its file. The owner switched accounts. Panes 0–2 were respawned
  (`ntm respawn --force`; readiness check timed out under load, agents confirmed running). cc_2 re-dispatched B2
  reusing its predecessor's beads. Restarted cc_1 and cc_3 have fresh context (no memory of B1/B3 authorship), which
  suits their cross-exam roles.

## Fallbacks active

- Coordination: ntm-inbox + bead assignees. `ntm spawn` reported Agent Mail identity timeouts for panes 0–1; panes
  were told not to use mail. Agent Mail was not touched (per ~/projects/AGENTS.md).
- Pipeline: phases driven by manual marching-order dispatch (`ntm send`), as in the franken_chemistry precedent; no
  pipeline run id. Causality is reconstructed from pane captures, artifacts and this log. Phases 3+4 merged per pass.
- Phase 1 falsifier (a) and (b) pre-checked: neither fires (intake/question_of_record.md).

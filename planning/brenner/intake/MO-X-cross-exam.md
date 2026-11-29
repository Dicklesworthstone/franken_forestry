# Marching order: Phase 5 cross-examination (X1–X7)

Session `RS-20261127-how-should-frankenforestry-be`. Workspace
`~/projects/franken_forestry/planning/brenner`. Coordination: ntm-inbox (no Agent Mail; never repair
it). Operators: † Theory-Kill, ✂ Exclusion-Test, ⊘ Level-Split, ⊞ Scale-Check. You are the **attacker** of another
family's pass. The adjudicator is the lead operator, who re-checks decisive premises.

| Pane | Wave | Attacks (author family) | Output |
|---|---|---|---|
| cod_1 | 1 | `analyses/B3_gym.md` (Claude) | `analyses/X1_cod1_on_B3.md` |
| agy_1 | 1 | `analyses/B1_substrate_consumption_and_frankensim.md` (Claude) | `analyses/X2_agy1_on_B1.md` |
| cc_1 | 1 | `analyses/B4_decisions_markets_value.md` (Codex) | `analyses/X3_cc1_on_B4.md` |
| cc_3 | 1 | `analyses/B5_wedge_data_premortem.md` (Gemini) | `analyses/X4_cc3_on_B5.md` |
| cod_1 | 2 | `analyses/B7_agency_assurance_surface.md` (Claude) | `analyses/X5_cod1_on_B7.md` |
| agy_1 | 2 | `analyses/B6_risk_carbon_obligations.md` (Claude) | `analyses/X6_agy1_on_B6.md` |
| (assigned later) | 2 | `analyses/B2_forest_state_and_growth.md` (Claude) | `analyses/X7_<pane>_on_B2.md` |

## Procedure

1. Read the target pass end to end, plus `intake/question_of_record.md` and
   `~/projects/franken_forestry/MOR_CASE.md`. Read the other B passes (`analyses/B*.md`) enough to check
   consistency, but attack only your target.
2. **Locator audit.** Sample at least 12 of the target's FACT claims, favouring load-bearing ones. Open each cited
   `path:line`, command, probe script or URL and record VERIFIED / WRONG (with what the source says) / UNVERIFIABLE.
   Re-run any cheap command or probe script the target reports (probe scripts live in `deliverables/scripts/` or the
   paths the target names; run Python with `python3 -I`). Never accept a number you have not reproduced or traced.
3. **Attack every SURVIVE verdict and every recommended design element.** Fire its falsifier with evidence, find a
   counter-example in code, data or a sibling plan, or show a hidden assumption that, if false, reverses it. A
   failed attack is a valid result: say so plainly.
4. **Check the KILL verdicts.** Was anything killed on weak grounds that deserves resurrection?
5. **Check integration against the other passes.** Known seams to test (add others you find):
   - crate prefix: B1 says `fforest-` (and that `ffor` is taken on crates.io); B3 writes `ffor-env`;
   - B1's coordinate-free sealed **Landbase** vs B4's haul routing and spatial blocks, B6's spatial disturbance and
     fire, B2's pixel/tree-list state;
   - B3's hashed **policy artifacts** vs B7's ratified **plan-of-record** and mandates — the same object or two?
   - B3's misspecification family vs B6's sealed historical event-set backbone and B2's model-family uncertainty;
   - B4's FrankenSciPy LP/MILP vs B1's main-closure pins (fsci `=0.5.1`);
   - B5's wedge (10–25k ac East TX / W. LA + tabular PNW/BC bench) vs what B3's gym and B4's market model need at M6.
6. **Disposition table**, one row per target hypothesis or design element: ID | target verdict | your disposition
   (UPHOLD / DOWNGRADE / KILL / AMEND / RESURRECT) | decisive evidence | what the plan should do. Then list
   **decisive premises the adjudicator must check**, at most 8, each phrased as one cheap check.
7. Update the beads you dispositioned (from this workspace directory): append to the description with
   `br update <id> --description="<old description>\ncross_exam: X<n> <disposition> <one line>"`. On lock errors wait
   20 s and retry twice; if still failing, record dispositions only in your file.

## Rules

- All sibling repos and FrankenSim are read-only. Write only your X file and bead updates. Never delete any file.
  Do not run cargo builds (the build host is heavily loaded).
- No filler or praise. Target 15–35 KB. Invented citations are a hard failure; mark anything unverified **[U]**.
- When done, print exactly: `PASS X<n> DONE analyses/<file>`.

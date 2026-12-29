import { describe, expect, test } from "bun:test";
import { branchOnlyOffset, resolveMortalityVisuals, speciesMeta, terrainHeight } from "../nature/biophysical_forest";
import {
  DATASET,
  DEFAULT_SCENARIO,
  SCENARIOS,
  cohortBreakdown,
  dominantDisturbance,
  inspectTreeText,
  milestoneYears,
  scenarioById,
  shell,
  speciesCounts,
  summaryOf,
  WORDS,
} from "./biophysical";
import { escape as escapeHtml } from "../html";

describe("biophysical forest showcase (core Rust output + 3D terrain physics)", () => {
  test("names each region in plain words on the page, and keeps the tool's own words in the data", () => {
    const shown = shell();
    for (const [i, s] of SCENARIOS.entries()) {
      const tool = DATASET.scenarios[i]!;
      expect(s.id).toBe(tool.id);
      expect(s.frames).toBe(tool.frames);
      expect(WORDS[s.id]).toBeDefined();
      expect([s.title, s.subtitle]).toEqual([WORDS[s.id]!.title, WORDS[s.id]!.subtitle]);
      // The region before the dot is the tool's.
      expect(s.title.split(" · ")[0]).toBe(tool.title.split(" · ")[0]!);
      for (const words of [s.title, s.subtitle]) expect(words).not.toMatch(/\b(SPB|MPB|HWA|NAO|anoxia|serotinous|phototropic|advection|riverine|windthrow)\b/i);
    }
    expect(shown).toContain(escapeHtml(DEFAULT_SCENARIO.subtitle));
    expect(shown).not.toContain("SPB");
    // The data itself is what the tool wrote.
    expect(DATASET.scenarios[0]!.title).toBe("US South Coastal · Gulf Stream, SPB & Hurricane");
  });

  test("contains all 8 US timberland scenarios with real BLAKE3 digests, 10 years, and 36-44 trees per frame", () => {
    expect(DATASET.version).toBe(2);
    expect(DATASET.evidence).toBe("Assumed");
    expect(SCENARIOS.length).toBe(8);

    const ids = new Set(SCENARIOS.map((s) => s.id));
    for (const expected of [
      "south-spb-hurricane",
      "south-polar-vortex",
      "gulf-bottomland-flood",
      "appalachian-cove-hwa",
      "pnw-coast-range",
      "humboldt-redwood-fog",
      "inland-west-wildfire",
      "northeast-budworm-ice",
    ]) {
      expect(ids.has(expected)).toBe(true);
    }

    for (const sc of SCENARIOS) {
      expect(sc.frames.length).toBe(10);
      for (const frame of sc.frames) {
        expect(frame.digest).toMatch(/^[0-9a-f]{64}$/);
        expect(frame.trees.length).toBeGreaterThanOrEqual(36);
        expect(frame.trees.length).toBeLessThanOrEqual(44);
        expect(frame.ba_ft2_ac).toBeGreaterThan(0);
        expect(frame.lai).toBeGreaterThan(0);
        expect(frame.mean_nsc).toBeGreaterThan(0);
        expect(frame.mean_nsc).toBeLessThanOrEqual(1);
        expect(frame.mean_plc).toBeGreaterThanOrEqual(0);
        expect(frame.mean_plc).toBeLessThanOrEqual(1);
      }
    }
  });

  test("exhibits realistic 3D phototropism (curved lean, asymmetric crown foraging & reaction wood)", () => {
    const pnw = scenarioById("pnw-coast-range");
    const last = pnw.frames[pnw.frames.length - 1]!;
    expect(last.lean_deg).toBeGreaterThan(0.5);
    const maxAsym = Math.max(
      ...last.trees.map((t) => {
        const s = [t[16], t[17], t[18], t[19]];
        return Math.max(...s) - Math.min(...s);
      }),
    );
    expect(maxAsym).toBeGreaterThan(0.05);
    const maxCompWood = Math.max(...last.trees.map((t) => t[23]));
    expect(maxCompWood).toBeGreaterThan(0.01);
  });

  test("Polar Vortex cold snap crashes SPB winter survival compared to warm Gulf Stream outbreak", () => {
    const warm = scenarioById("south-spb-hurricane").frames[4]!;
    const cold = scenarioById("south-polar-vortex").frames[4]!;
    expect(warm.spb_winter_surv).toBeGreaterThan(0.8);
    expect(cold.spb_winter_surv).toBeLessThan(0.25);
    expect(warm.spb_hazard).toBeGreaterThan(cold.spb_hazard * 2);
  });

  test("captures snowpack SWE, coastal redwood fog drip, HWA winter gate, fuel cascades & post-fire regeneration", () => {
    const hurricane = scenarioById("south-spb-hurricane").frames[6]!;
    expect(hurricane.gust_m_s).toBeGreaterThan(35);

    const flood = scenarioById("gulf-bottomland-flood").frames[4]!;
    expect(flood.flood_days).toBeGreaterThan(40);

    const hwaWarm = scenarioById("appalachian-cove-hwa").frames[4]!;
    const hwaCold = scenarioById("appalachian-cove-hwa").frames[6]!;
    expect(hwaWarm.hwa_winter_surv).toBeGreaterThan(0.8);
    expect(hwaCold.hwa_winter_surv).toBeLessThan(0.1);

    const redwood = scenarioById("humboldt-redwood-fog").frames[2]!;
    expect(redwood.fog_drip_mm).toBeGreaterThan(100);

    const wildfire = scenarioById("inland-west-wildfire").frames[5]!;
    const postFire = scenarioById("inland-west-wildfire").frames[8]!;
    expect(wildfire.snow_swe_mm).toBeGreaterThan(80);
    expect(wildfire.fire_kw_m).toBeGreaterThan(500);
    expect(wildfire.scorch_m).toBeGreaterThan(4);
    expect(postFire.trees.length).toBeGreaterThan(36);

    const ice = scenarioById("northeast-budworm-ice").frames[5]!;
    expect(ice.snow_swe_mm).toBeGreaterThan(80);
    expect(ice.ice_mm).toBeGreaterThan(15);
  });

  test("terrainHeight respects USGS aspect slope direction and TWI cove concavity", () => {
    // Aspect = 180° (South-facing): downhill is +z (South), uphill is -z (North).
    const northUp = terrainHeight(0, -15, 0.35, 180, 8.5);
    const southDown = terrainHeight(0, 15, 0.35, 180, 8.5);
    expect(northUp).toBeGreaterThan(southDown + 8);

    // Concave high-TWI cove sits lower at plot center than convex low-TWI ridge.
    const coveCenter = terrainHeight(0, 0, 0, 180, 13.8);
    const ridgeCenter = terrainHeight(0, 0, 0, 180, 5.4);
    expect(coveCenter).toBeLessThan(ridgeCenter - 2);
  });

  test("SSR shell and helpers render valid markup and 30-species metadata", () => {
    const html = shell();
    expect(html).toContain('data-bio-scenario="south-spb-hurricane"');
    expect(html).toContain('data-bio-scenario="humboldt-redwood-fog"');
    expect(html).toContain("data-bio-vectors");
    expect(html).toContain("data-bio-telemetry");
    expect(html).toContain("data-bio-digest");
    expect(speciesMeta(131).broadleaf).toBe(false);
    expect(speciesMeta(211).name).toBe("Coast redwood");
    expect(speciesMeta(261).name).toBe("Eastern hemlock");
    expect(speciesMeta(802).broadleaf).toBe(true);
    expect(speciesCounts(DEFAULT_SCENARIO.frames[0]!).length).toBeGreaterThanOrEqual(3);
    expect(dominantDisturbance(scenarioById("inland-west-wildfire").frames[5]!)).toContain("Wildfire");
    expect(summaryOf(DEFAULT_SCENARIO, DEFAULT_SCENARIO.frames[5]!)).toContain("ft² of trunk an acre");

    // Verify healthy baseline growth, realistic closed-canopy LAI, and mild baseline Montana hydraulics.
    const south = scenarioById("south-spb-hurricane");
    expect(south.frames[0]!.lai).toBeGreaterThanOrEqual(2.5);
    expect(south.frames[0]!.lai).toBeLessThanOrEqual(5.5);
    expect(south.frames[3]!.ba_ft2_ac).toBeGreaterThan(south.frames[0]!.ba_ft2_ac + 5);

    const montana = scenarioById("inland-west-wildfire");
    expect(montana.frames[0]!.mean_plc).toBeLessThan(0.35);
    expect(dominantDisturbance(montana.frames[3]!)).toContain("Mountain pine beetle");

    const maine = scenarioById("northeast-budworm-ice");
    expect(dominantDisturbance(maine.frames[3]!)).toContain("Spruce budworm");
  });

  test("branchOnlyOffset strips stem-lean shift so leaning crowns never detach from trunks", () => {
    const ht = 24;
    const crFrac = 0.45;
    const crownR = 3.2;
    const leanRad = 0.22;
    const leanAz = Math.PI * 0.75; // SE
    const zMid = ht * (1 - 0.5 * crFrac);
    const stemX = zMid * Math.sin(leanRad) * Math.sin(leanAz);
    const stemY = zMid * Math.sin(leanRad) * Math.cos(leanAz);
    // Pure stem lean (zero extra branch asymmetry) must produce exact zero branch-only offset!
    const [bx, by] = branchOnlyOffset(ht, crFrac, crownR, leanRad, leanAz, stemX, stemY);
    expect(Math.abs(bx)).toBeLessThan(1e-9);
    expect(Math.abs(by)).toBeLessThan(1e-9);
    // Adding +0.45 m East branch reach preserves exactly +0.45 m branch shift without doubling stem lean.
    const [bx2, by2] = branchOnlyOffset(ht, crFrac, crownR, leanRad, leanAz, stemX + 0.45, stemY - 0.30);
    expect(bx2).toBeCloseTo(0.45, 6);
    expect(by2).toBeCloseTo(-0.30, 6);
  });

  test("resolveMortalityVisuals keeps killed cohorts as persistent snags/blowdown instead of resurrecting green", () => {
    // Synthetic two-frame scenario proving hurricane blowdown + wildfire snags persist across years!
    const makeTree = (recId: number, hazard: number, sev: number, surv: number) =>
      [recId, 131, 0, 0, 0.25, 20, 0.45, 2.5, 0.05, 3.14, 0.2, -0.2, 0.9, hazard, sev, 0.8, 1, 1, 1, 1, 0, 0.8, 0.05, 0.1, surv] as const;
    const baseFrame = { ...DEFAULT_SCENARIO.frames[0]!, year: 2030, wind_az_deg: 180 };
    const synthetic = {
      ...DEFAULT_SCENARIO,
      slope_ratio: 0.35,
      aspect_deg: 180,
      frames: [
        { ...baseFrame, year: 2030, trees: [makeTree(1, 10, 220, 0.10), makeTree(2, 20, 210, 0.12), makeTree(3, 31, 200, 0.15), makeTree(4, 0, 0, 0.95)] },
        // Year 2031: hazards clear back to 0 and foliage_health is 0.9, yet survival_frac stays low!
        { ...baseFrame, year: 2031, trees: [makeTree(1, 0, 0, 0.10), makeTree(2, 0, 0, 0.12), makeTree(3, 0, 0, 0.15), makeTree(4, 0, 0, 0.95)] },
      ],
    };
    const vis = resolveMortalityVisuals(synthetic, synthetic.frames[1]!);
    expect(vis.get(1)!.snagMode).toBe(2); // Fallen blowdown log!
    expect(vis.get(1)!.fallAngle).toBeGreaterThan(1.0);
    expect(vis.get(2)!.snagMode).toBe(3); // Charred wildfire snag!
    expect(vis.get(3)!.snagMode).toBe(1); // Weathered SPB dead snag!
    expect(vis.get(4)!.snagMode).toBe(0); // Live healthy survivor!

    const breakdown = cohortBreakdown(synthetic, synthetic.frames[1]!);
    expect(breakdown.blowdown).toBe(1);
    expect(breakdown.snags).toBe(2);
    expect(breakdown.live).toBe(1);
    expect(inspectTreeText(synthetic, synthetic.frames[1]!, 1)).toContain("Fallen blowdown log");
    expect(inspectTreeText(synthetic, synthetic.frames[1]!, 2)).toContain("Charred wildfire snag");
    expect(inspectTreeText(synthetic, synthetic.frames[1]!, 4)).toContain("95% live");
  });

  test("milestoneYears extracts key disturbance and post-disturbance jump years across all 8 scenarios", () => {
    for (const sc of SCENARIOS) {
      const jumps = milestoneYears(sc);
      expect(jumps.length).toBeGreaterThanOrEqual(3);
      expect(jumps.length).toBeLessThanOrEqual(5);
      // Strictly ascending years.
      for (let i = 1; i < jumps.length; i++) {
        expect(jumps[i]!.year).toBeGreaterThan(jumps[i - 1]!.year);
      }
    }
    const montana = milestoneYears(scenarioById("inland-west-wildfire"));
    expect(montana.some((m) => m.label.includes("Mountain pine beetle"))).toBe(true);
    expect(montana.some((m) => m.label.includes("Wildfire"))).toBe(true);
    expect(montana.some((m) => m.label.includes("Snags"))).toBe(true);
    const south = milestoneYears(scenarioById("south-spb-hurricane"));
    expect(south.some((m) => m.label.includes("Southern pine beetle"))).toBe(true);
    expect(south.some((m) => m.label.includes("Windstorm"))).toBe(true);
    expect(south.some((m) => m.label.includes("Blowdown"))).toBe(true);
  });

  test("emits real 25-element Rust survival_frac trajectories and gives snowpack priority over polar-vortex on Montana winter frames", () => {
    for (const sc of SCENARIOS) {
      for (const frame of sc.frames) {
        for (const t of frame.trees) {
          expect(t.length).toBe(25);
          expect(t[24]).toBeGreaterThanOrEqual(0);
          expect(t[24]).toBeLessThanOrEqual(1);
        }
      }
    }
    // Real Rust core cohort mortality must drop survival_frac cleanly after hurricane & wildfire.
    const postHurrMin = Math.min(...scenarioById("south-spb-hurricane").frames[7]!.trees.map((t) => t[24]!));
    expect(postHurrMin).toBeLessThan(0.15);
    const postFireMin = Math.min(...scenarioById("inland-west-wildfire").frames[6]!.trees.map((t) => t[24]!));
    expect(postFireMin).toBeLessThan(0.15);

    // Montana 2032 (post-fire snowy winter) must surface Mountain snowpack rather than Polar vortex.
    const mt2032 = scenarioById("inland-west-wildfire").frames.find((f) => f.year === 2032)!;
    expect(dominantDisturbance(mt2032)).toContain("Mountain snowpack");
  });
});

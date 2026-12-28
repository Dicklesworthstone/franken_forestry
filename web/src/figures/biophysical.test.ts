import { describe, expect, test } from "bun:test";
import { speciesMeta, terrainHeight } from "../nature/biophysical_forest";
import { DATASET, DEFAULT_SCENARIO, SCENARIOS, dominantDisturbance, scenarioById, shell, speciesCounts, summaryOf } from "./biophysical";

describe("biophysical forest showcase (core Rust output + 3D terrain physics)", () => {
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
    expect(summaryOf(DEFAULT_SCENARIO, DEFAULT_SCENARIO.frames[5]!)).toContain("Stand BA");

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
});

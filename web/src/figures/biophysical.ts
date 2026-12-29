/**
 * Interactive photorealistic 3D biophysical forest lab.
 *
 * Consumes canonical `BiophysicalRenderFrame` output exported directly from the core Rust
 * `fforest-growth::biophysical` engine (`web/src/model/biophysical.json`) and renders it live
 * with `BiophysicalForestScene` (Three.js + GLSL3), with a deterministic 2D canvas projection
 * fallback when WebGL2 is unavailable.
 */
import rawData from "../model/biophysical.json";
import { escape } from "../html";
import { icon, range as rangeMarkup, seg as segMarkup } from "../parts";
import {
  BiophysicalForestScene,
  branchOnlyOffset,
  resolveMortalityVisuals,
  speciesMeta,
  terrainHeight,
  type BioDataset,
  type BioFrame,
  type BioScenario,
} from "../nature/biophysical_forest";
import { $, $$, breathe, clamp, fit, loop, pixels, range, reduced, seg } from "./lib";
import { rendererFor } from "./renderer";

export const DATASET = rawData as unknown as BioDataset;
/** Each region's title and story in plain words, from the tool's own (SPB, anoxia, serotinous regrowth), which the
 *  data keeps as the tool wrote it. Every fact in them is the tool's. */
export const WORDS: Record<string, { title: string; subtitle: string }> = {
  "south-spb-hurricane": {
    title: "US South Coastal · Gulf Stream, Pine Beetle & Hurricane",
    subtitle:
      "A warm Gulf Stream and a La Niña drought set off southern pine beetle, which spares longleaf and oak. Then a hurricane on wet soil blows trees down, and saplings fill the gaps.",
  },
  "south-polar-vortex": {
    title: "US South Coastal · Polar Vortex Freeze & Ice",
    subtitle: "The same pine stand in an Arctic outbreak at -19°C: fewer than 1% of the pine beetles survive the cold, but ice glazes the crowns.",
  },
  "gulf-bottomland-flood": {
    title: "Gulf Bottomland · Growing-Season Flood",
    subtitle: "El Niño keeps the Atchafalaya over its banks for 170 days of the growing season and more: yellow-poplar and loblolly drown while baldcypress thrives.",
  },
  "appalachian-cove-hwa": {
    title: "Appalachian Cove · Hemlock Woolly Adelgid & Freeze",
    subtitle: "A steep Blue Ridge cove whose walls rise 26° above the horizon: warm Gulf Stream winters feed the hemlock woolly adelgid, until an Arctic plunge below -22°C stops it.",
  },
  "pnw-coast-range": {
    title: "Pacific Northwest · Steep Slopes, Shade & Gale",
    subtitle: "A 38% slope in Oregon's Coast Range: the crowns lean toward the light of the valley to the south, and shade-tolerant western hemlock thrives beneath towering Douglas-fir.",
  },
  "humboldt-redwood-fog": {
    title: "Coastal Redwood · Fog Drip & Thick Bark",
    subtitle: "Humboldt's coastal fog belt: towering coast redwoods comb more than 150 mm of water out of the summer fog with no rain, and their thick bark shrugs off ground fires.",
  },
  "inland-west-wildfire": {
    title: "Inland West · Snowpack, Beetle-Killed Fuel & Wildfire",
    subtitle:
      "A 42% slope in the Montana Rockies: winter snowpack, then snags killed by mountain pine beetle feed a wildfire running uphill. Thick-barked ponderosa and larch survive, and seedlings come up from cones the fire opened.",
  },
  "northeast-budworm-ice": {
    title: "Northeast Acadian · Snowpack, Budworm & Ice",
    subtitle: "Penobscot, Maine: snowpack and a warm Gulf Stream, then eastern spruce budworm strips the balsam fir and a freezing-rain storm glazes the canopy.",
  },
};
export const SCENARIOS: readonly BioScenario[] = DATASET.scenarios.map((s) => ({ ...s, ...WORDS[s.id] }));
export const DEFAULT_SCENARIO = SCENARIOS[0]!;
export const DEFAULT_YEAR_INDEX = Math.min(5, Math.max(0, DEFAULT_SCENARIO.frames.length - 1));

export type ViewPreset = "orbit" | "phototropism" | "floor";

const HAZARD_LABELS: Record<number, string> = {
  0: "Healthy",
  10: "Wind uprooted",
  11: "Wind snapped",
  12: "Ice crown break",
  20: "Wildfire scorch",
  31: "Southern pine beetle",
  32: "Mountain pine beetle",
  33: "Spruce budworm",
  34: "Spongy moth",
  35: "Hemlock woolly adelgid",
  40: "Drought, sap cut off",
  41: "Roots drowned",
  42: "Freeze kill",
  43: "Heat scorch",
};

export function hazardName(code: number): string {
  return HAZARD_LABELS[code] ?? `Hazard ${code}`;
}

export function scenarioById(id: string): BioScenario {
  return SCENARIOS.find((s) => s.id === id) ?? DEFAULT_SCENARIO;
}

export function speciesCounts(frame: BioFrame): Array<{ spcd: number; name: string; count: number; color: string }> {
  const counts = new Map<number, number>();
  for (const t of frame.trees) counts.set(t[1], (counts.get(t[1]) ?? 0) + 1);
  return [...counts.entries()]
    .sort((a, b) => b[1] - a[1])
    .map(([spcd, count]) => {
      const meta = speciesMeta(spcd);
      const r = Math.round(clamp(meta.tint[0] * 108, 36, 220));
      const g = Math.round(clamp(meta.tint[1] * 145, 52, 235));
      const b = Math.round(clamp(meta.tint[2] * 92, 32, 210));
      return { spcd, name: meta.name, count, color: `rgb(${r} ${g} ${b})` };
    });
}

export function dominantDisturbance(frame: BioFrame): string {
  const hwaCount = frame.trees.filter((t) => t[13] === 35 && t[14] > 20).length;
  const mpbCount = frame.trees.filter((t) => t[13] === 32 && t[14] > 20).length;
  const sbwCount = frame.trees.filter((t) => t[13] === 33 && t[14] > 20).length;
  if (frame.fire_kw_m >= 100) return `Wildfire · ${Math.round(frame.fire_kw_m)} kW/m · scorches ${frame.scorch_m.toFixed(1)} m up`;
  if (frame.gust_m_s >= 28) return `Windstorm · ${frame.gust_m_s.toFixed(0)} m/s gusts (${Math.round(frame.wind_az_deg)}°)`;
  if (frame.ice_mm >= 5) return `Ice storm · ${frame.ice_mm.toFixed(0)} mm of ice on the branches`;
  if (frame.flood_days >= 18) return `Bottomland flood · ${Math.round(frame.flood_days)} days in the growing season`;
  if (hwaCount >= 3) return `Hemlock woolly adelgid · ${hwaCount} hemlocks infested`;
  if (frame.spb_hazard >= 0.08) return `Southern pine beetle · ${(frame.spb_hazard * 100).toFixed(1)}% yearly risk to pines`;
  if (mpbCount >= 3) return `Mountain pine beetle · ${mpbCount} pines infested`;
  if (sbwCount >= 3) return `Spruce budworm · ${sbwCount} firs and spruces stripped`;
  if ((frame.snow_swe_mm ?? 0) >= 80) return `Mountain snowpack · ${Math.round(frame.snow_swe_mm)} mm of water at its peak`;
  if (frame.tmin_c <= -15) return `Polar vortex · ${frame.tmin_c.toFixed(1)}°C · ${(frame.spb_winter_surv * 100).toFixed(0)}% of pine beetles survive`;
  if ((frame.fog_drip_mm ?? 0) >= 40) return `Coastal fog · ${Math.round(frame.fog_drip_mm)} mm of summer fog drip`;
  if (frame.drought >= 0.45) return `Drought · ${(frame.drought * 100).toFixed(0)}% short of water`;
  return "A quiet year · the trees compete for light";
}

export interface CohortBreakdown {
  live: number;
  snags: number;
  blowdown: number;
  saplings: number;
  meanReactionPct: number;
}

export function cohortBreakdown(scenario: BioScenario, frame: BioFrame): CohortBreakdown {
  const mortality = resolveMortalityVisuals(scenario, frame);
  let live = 0;
  let snags = 0;
  let blowdown = 0;
  let saplings = 0;
  let reactionSum = 0;
  for (const t of frame.trees) {
    const recId = t[0];
    if (recId > 36) saplings++;
    const mort = mortality.get(recId);
    if (!mort || mort.snagMode === 0) {
      live++;
      reactionSum += (t[23] ?? 0) * 100;
    } else if (mort.snagMode === 2) {
      blowdown++;
    } else {
      snags++;
    }
  }
  return {
    live,
    snags,
    blowdown,
    saplings,
    meanReactionPct: live > 0 ? reactionSum / live : 0,
  };
}

export function inspectTreeText(scenario: BioScenario, frame: BioFrame, recId: number | null): string {
  if (recId === null) return "Pick a tree to read it";
  const t = frame.trees.find((row) => row[0] === recId);
  if (!t) return "Pick a tree to read it";
  const mortality = resolveMortalityVisuals(scenario, frame);
  const mort = mortality.get(recId);
  const meta = speciesMeta(t[1]);
  const dbhCm = Math.round(t[4] * 100);
  const htM = t[5].toFixed(1);
  const survPct = Math.round((mort?.survivalFrac ?? t[24] ?? 1) * 100);
  if (mort && mort.snagMode === 2) {
    return `${meta.name} #${recId} · Fallen blowdown log · ${dbhCm} cm across · ${htM} m tall · ${survPct}% of its cohort alive`;
  }
  if (mort && mort.snagMode === 3) {
    return `${meta.name} #${recId} · Charred wildfire snag · ${dbhCm} cm across · ${htM} m tall · ${survPct}% of its cohort alive`;
  }
  if (mort && mort.snagMode === 1) {
    return `${meta.name} #${recId} · Standing dead snag · ${dbhCm} cm across · ${htM} m tall · ${survPct}% of its cohort alive`;
  }
  const leanDeg = ((t[8] * 180) / Math.PI).toFixed(1);
  const nscPct = Math.round((t[21] ?? 0.8) * 100);
  const plcPct = Math.round((t[22] ?? 0) * 100);
  const tag = t[13] !== 0 && t[14] > 15 ? ` · ${hazardName(t[13])}` : "";
  return `${meta.name} #${recId} · ${dbhCm} cm across · ${htM} m tall · leans ${leanDeg}° · sugar reserves ${nscPct}% · sap flow lost ${plcPct}% · ${survPct}% live${tag}`;
}

export function summaryOf(scenario: BioScenario, frame: BioFrame): string {
  const damaged = frame.trees.filter((t) => t[13] !== 0 && t[14] > 0).length;
  const maxLeanDeg = Math.max(0, ...frame.trees.map((t) => (t[8] * 180) / Math.PI));
  const avgAsym =
    frame.trees.reduce((acc, t) => {
      const sectors = [t[16], t[17], t[18], t[19]];
      return acc + (Math.max(...sectors) - Math.min(...sectors));
    }, 0) / Math.max(frame.trees.length, 1);
  const cohort = cohortBreakdown(scenario, frame);
  const deadParts: string[] = [];
  if (cohort.snags > 0) deadParts.push(`${cohort.snags} standing ${cohort.snags === 1 ? "snag" : "snags"}`);
  if (cohort.blowdown > 0) deadParts.push(`${cohort.blowdown} blown down`);
  if (cohort.saplings > 0) deadParts.push(`${cohort.saplings} new ${cohort.saplings === 1 ? "sapling" : "saplings"}`);
  const cohortTail = deadParts.length > 0 ? ` (${deadParts.join(", ")})` : "";
  return (
    `${scenario.title} (${frame.year}): ${dominantDisturbance(frame)}. ` +
    `${frame.ba_ft2_ac.toFixed(1)} ft² of trunk an acre, leaf area index ${frame.lai.toFixed(2)}. ` +
    `The trees lean ${frame.lean_deg.toFixed(1)}° toward the light on average, ${maxLeanDeg.toFixed(1)}° at most, their crowns lopsided ±${(avgAsym * 50).toFixed(0)}%. ` +
    `${damaged} of ${frame.trees.length} trees carry damage${cohortTail}.`
  );
}

function compassLabel(deg: number): string {
  const dirs = ["N", "NE", "E", "SE", "S", "SW", "W", "NW"];
  const idx = Math.round((((deg % 360) + 360) % 360) / 45) % 8;
  return `${dirs[idx]} (${Math.round(deg)}°)`;
}

function telemetryHtml(scenario: BioScenario, frame: BioFrame): string {
  const slopePct = Math.round(scenario.slope_ratio * 100);
  const stormAlert = frame.gust_m_s >= 28 || frame.fire_kw_m >= 100 || frame.flood_days >= 18 || frame.spb_hazard >= 0.08;
  const coldAlert = frame.tmin_c <= -14 || frame.ice_mm >= 5;
  const snowSwe = frame.snow_swe_mm ?? 0;
  const fogDrip = frame.fog_drip_mm ?? 0;
  const deadFuel = frame.dead_fuel_t_ha ?? 0;
  const meanNsc = frame.mean_nsc ?? 0.8;
  const meanPlc = frame.mean_plc ?? 0;
  const underPar = frame.understory_par ?? 0.25;
  const cohort = cohortBreakdown(scenario, frame);
  const hwaCount = frame.trees.filter((t) => t[13] === 35 && t[14] > 20).length;
  const mpbCount = frame.trees.filter((t) => t[13] === 32 && t[14] > 20).length;
  const sbwCount = frame.trees.filter((t) => t[13] === 33 && t[14] > 20).length;
  const pestValue =
    hwaCount >= 3
      ? `Adelgid · ${hwaCount} hemlocks`
      : mpbCount >= 3
      ? `Beetles · ${mpbCount} pines`
      : sbwCount >= 3
      ? `Budworm · ${sbwCount} firs`
      : `Pine beetle ${(frame.spb_hazard * 100).toFixed(1)}%/yr`;
  const pestActive = frame.spb_hazard >= 0.08 || hwaCount >= 3 || mpbCount >= 3 || sbwCount >= 3;
  const cohortBits = [`${frame.ba_ft2_ac.toFixed(1)} ft² of trunk`, `${cohort.live} live`];
  if (cohort.snags > 0) cohortBits.push(`${cohort.snags} ${cohort.snags === 1 ? "snag" : "snags"}`);
  if (cohort.blowdown > 0) cohortBits.push(`${cohort.blowdown} blowdown`);
  if (cohort.saplings > 0) cohortBits.push(`+${cohort.saplings} ${cohort.saplings === 1 ? "sapling" : "saplings"}`);
  if (cohort.meanReactionPct >= 1) cohortBits.push(`${cohort.meanReactionPct.toFixed(0)}% reaction wood`);
  const cards: Array<{ label: string; value: string; note: string; cls?: string }> = [
    {
      label: "Ground (USGS)",
      value: `${slopePct}% · ${compassLabel(scenario.aspect_deg)}`,
      note: `${Math.round(scenario.elevation_m)} m up · wetness index ${scenario.twi.toFixed(1)} · ${scenario.latitude_deg.toFixed(1)}°N`,
    },
    {
      label: "Light and canopy",
      value: `${frame.lean_deg.toFixed(1)}° lean · leaf area index ${frame.lai.toFixed(1)}`,
      note: cohortBits.join(" · "),
    },
    {
      label: "Ocean cycles",
      value: `Gulf Stream ${frame.gs_sst_c >= 0 ? "+" : ""}${frame.gs_sst_c.toFixed(1)}°C`,
      note: `North Atlantic ${frame.nao >= 0 ? "+" : ""}${frame.nao.toFixed(1)} · ${frame.enso_oni_c <= -0.5 ? "La Niña" : frame.enso_oni_c >= 0.5 ? "El Niño" : "Pacific"} ${frame.enso_oni_c >= 0 ? "+" : ""}${frame.enso_oni_c.toFixed(1)}°C`,
    },
    {
      label: fogDrip >= 20 ? "Coastal fog and soil water" : snowSwe >= 20 ? "Snowpack and soil water" : "Water and floods",
      value: fogDrip >= 20
        ? `${Math.round(fogDrip)} mm fog · ${Math.round(frame.soil_water * 100)}%`
        : snowSwe >= 20
        ? `${Math.round(snowSwe)} mm snow water · ${Math.round(frame.soil_water * 100)}%`
        : `${Math.round(frame.soil_water * 100)}% soil · ${Math.round(frame.flood_days)}d flood`,
      note: `Drought ${(frame.drought * 100).toFixed(0)}% · low ${frame.tmin_c.toFixed(1)}°C · high ${frame.tmax_c.toFixed(1)}°C`,
      cls: coldAlert || (snowSwe >= 100 && frame.fire_kw_m < 100) ? "cold" : frame.flood_days >= 18 ? "alert" : undefined,
    },
    {
      label: "Sugar and sap",
      value: `${Math.round(meanNsc * 100)}% stored · ${Math.round(meanPlc * 100)}% lost`,
      note: `${meanPlc > 0.25 ? "Drought is emptying the sapwood" : "Sapwood healthy"} · ${Math.round(underPar * 100)}% of the light reaches the floor`,
      cls: meanPlc > 0.35 || meanNsc < 0.45 ? "alert" : undefined,
    },
    {
      label: "Pests and winter kill",
      value: pestValue,
      note: `Winter spares ${Math.round(frame.spb_winter_surv * 100)}% of pine beetles, ${Math.round((frame.hwa_winter_surv ?? 1) * 100)}% of adelgids`,
      cls: pestActive ? "alert" : frame.spb_winter_surv < 0.25 || (frame.hwa_winter_surv ?? 1) < 0.25 ? "cold" : undefined,
    },
    {
      label: "Wind, ice and dead wood",
      value: `${frame.gust_m_s.toFixed(0)} m/s · ${deadFuel.toFixed(0)} t/ha`,
      note: `Wind ${compassLabel(frame.wind_az_deg)} · Ice ${frame.ice_mm.toFixed(0)} mm`,
      cls: frame.gust_m_s >= 28 || deadFuel >= 45 ? "alert" : frame.ice_mm >= 5 ? "cold" : undefined,
    },
    {
      label: "Fire",
      value: frame.fire_kw_m > 0 ? `${Math.round(frame.fire_kw_m)} kW/m` : "None",
      note: frame.fire_kw_m > 0 ? `Scorches ${frame.scorch_m.toFixed(1)} m up · dead wood feeds it` : dominantDisturbance(frame),
      cls: frame.fire_kw_m >= 100 ? "alert" : stormAlert ? "alert" : coldAlert ? "cold" : undefined,
    },
  ];
  return cards
    .map(
      (c) =>
        `<div class="bio-card${c.cls ? ` ${c.cls}` : ""}"><small>${escape(c.label)}</small><b>${escape(c.value)}</b><span>${escape(c.note)}</span></div>`,
    )
    .join("");
}

export interface BioMilestone {
  year: number;
  label: string;
}

/** Extract 3–5 notable simulation years (baseline, outbreaks, storms/fires/floods, post-disturbance snags/regrowth)
 *  directly from the scenario's core Rust frames so readers can jump straight to key biophysical events. */
export function milestoneYears(scenario: BioScenario): BioMilestone[] {
  const frames = scenario.frames;
  if (frames.length === 0) return [];
  const picked = new Map<number, string>();
  const first = frames[0]!;
  picked.set(first.year, (first.fog_drip_mm ?? 0) >= 40 ? "Fog belt" : (first.snow_swe_mm ?? 0) >= 80 ? "Snowpack" : "Baseline");

  const firstMatch = (pred: (f: BioFrame) => boolean, label: (f: BioFrame) => string) => {
    const found = frames.find((f) => !picked.has(f.year) && pred(f));
    if (found) picked.set(found.year, label(found));
  };

  firstMatch((f) => f.fire_kw_m >= 100, (f) => `Wildfire · ${Math.round(f.fire_kw_m)} kW/m`);
  firstMatch((f) => f.gust_m_s >= 28, (f) => `Windstorm · ${Math.round(f.gust_m_s)} m/s`);
  firstMatch((f) => f.ice_mm >= 5, (f) => `Ice · ${Math.round(f.ice_mm)} mm`);
  firstMatch((f) => f.flood_days >= 18, (f) => `Flood · ${Math.round(f.flood_days)}d`);
  firstMatch((f) => f.spb_hazard >= 0.08, () => "Southern pine beetle");
  firstMatch((f) => f.trees.filter((t) => t[13] === 32 && t[14] > 20).length >= 3, () => "Mountain pine beetle");
  firstMatch((f) => f.trees.filter((t) => t[13] === 35 && t[14] > 20).length >= 3, () => "Hemlock adelgid");
  firstMatch((f) => f.trees.filter((t) => t[13] === 33 && t[14] > 20).length >= 3, () => "Budworm");
  // Only flag cold-snap freeze events when winter drops materially colder than the site's baseline climate.
  firstMatch(
    (f) => (f.hwa_winter_surv ?? 1) < 0.15 && f.tmin_c <= -20 && (f.tmin_c <= first.tmin_c - 4 || (first.hwa_winter_surv ?? 1) >= 0.4),
    () => "Freeze kill",
  );
  firstMatch(
    (f) => f.spb_winter_surv < 0.20 && f.tmin_c <= -14 && (f.tmin_c <= first.tmin_c - 4 || first.spb_winter_surv >= 0.4),
    () => "Polar vortex",
  );

  // Highlight the first post-disturbance recovery year showing persistent snags/blowdown + new saplings (preferring a year with saplings!).
  const isPostDisturbance = (f: BioFrame) => !picked.has(f.year) && f.fire_kw_m < 100 && f.gust_m_s < 28 && f.flood_days < 18;
  const regen =
    frames.find((f) => isPostDisturbance(f) && cohortBreakdown(scenario, f).saplings > 0) ??
    frames.find((f) => {
      if (!isPostDisturbance(f)) return false;
      const c = cohortBreakdown(scenario, f);
      return c.blowdown >= 3 || c.snags >= 5;
    });
  if (regen) {
    const c = cohortBreakdown(scenario, regen);
    picked.set(
      regen.year,
      c.blowdown >= 3 && c.saplings > 0
        ? "Blowdown + saplings"
        : c.snags >= 5 && c.saplings > 0
        ? "Snags + saplings"
        : c.blowdown >= 3
        ? "Fallen blowdown"
        : c.snags >= 5
        ? "Dead snags"
        : `+${c.saplings} saplings`,
    );
  }

  const last = frames[frames.length - 1]!;
  if (picked.size < 4 && !picked.has(last.year)) {
    const c = cohortBreakdown(scenario, last);
    picked.set(last.year, c.saplings > 0 ? "Regrowth" : last.lean_deg >= 1.5 ? "Leaning to the light" : "Year 10");
  }

  return [...picked.entries()]
    .sort((a, b) => a[0] - b[0])
    .slice(0, 5)
    .map(([year, label]) => ({ year, label }));
}

function milestonesHtml(scenario: BioScenario, activeYear: number): string {
  return milestoneYears(scenario)
    .map(
      (m) =>
        `<button type="button" data-bio-jump="${m.year}" aria-pressed="${m.year === activeYear}">${m.year}<span>${escape(m.label)}</span></button>`,
    )
    .join("");
}

function speciesLegendHtml(frame: BioFrame): string {
  return speciesCounts(frame)
    .map(
      (s) =>
        `<span class="bio-badge" style="--k:${s.color}"><i></i>${escape(s.name)} (${s.count})</span>`,
    )
    .join("");
}

/** Server-rendered HTML shell so the figure paints cleanly before JS / WebGL2 boots. */
export function shell(): string {
  const scenario = DEFAULT_SCENARIO;
  const frame = scenario.frames[DEFAULT_YEAR_INDEX] ?? scenario.frames[0]!;
  const firstYear = scenario.frames[0]!.year;
  const lastYear = scenario.frames[scenario.frames.length - 1]!.year;

  const scenarioBtns = SCENARIOS.map(
    (s) =>
      `<button type="button" data-bio-scenario="${escape(s.id)}" aria-pressed="${s.id === scenario.id}"><strong>${escape(s.title)}</strong><span>${Math.round(s.slope_ratio * 100)}% slope · ${Math.round(s.elevation_m)} m up</span></button>`,
  ).join("");

  return `<div class="bio-shell">
<div class="bio-scenarios" role="group" aria-label="US timberland biophysical scenario">${scenarioBtns}</div>
<div class="bio-stage">
  <canvas tabindex="0" role="img" aria-label="The stand in 3D, drawn from the engine's yearly output: trees of several species on sloped ground, leaning toward the light, through weather, fire, floods and beetles."></canvas>
  <div class="bio-hud-tl"><strong data-bio-title>${escape(scenario.title)}</strong><p data-bio-sub>${escape(scenario.subtitle)}</p></div>
  <div class="bio-hud-tr" data-bio-status>${escape(dominantDisturbance(frame))}</div>
  <div class="bio-hud-bl" data-bio-species>${speciesLegendHtml(frame)}</div>
  <div class="bio-hud-br" data-bio-inspect>Pick a tree to read it</div>
</div>
<p class="bio-story" data-bio-story>${escape(scenario.subtitle)}</p>
<div class="bio-bar">
  <button type="button" class="playbtn" data-bio-play aria-pressed="false" aria-label="Play simulation years"><span class="on">${icon("play")}</span><span class="off">${icon("pause")}</span></button>
  ${rangeMarkup("bioyear", "Year", firstYear, lastYear, 1, frame.year, String(frame.year))}
  ${segMarkup(
    "bioview",
    "Camera angle",
    [
      ["orbit", "Overview"],
      ["phototropism", "Side view"],
      ["floor", "Forest floor"],
    ],
    "orbit",
  )}
  <button type="button" class="bio-vecbtn" data-bio-vectors aria-pressed="false">Light arrows</button>
</div>
<div class="bio-jumps" data-bio-jumps role="group" aria-label="Jump to a key disturbance or recovery year">${milestonesHtml(scenario, frame.year)}</div>
<div class="bio-telemetry" data-bio-telemetry>${telemetryHtml(scenario, frame)}</div>
<p class="answer" data-bio-said>${escape(summaryOf(scenario, frame))}</p>
<div class="bio-meta">
  <span data-bio-anchor>Modeled on ${escape(scenario.survey_anchor)}</span>
  <span>This year's fingerprint <code data-bio-digest>${escape(frame.digest.slice(0, 16))}…</code></span>
</div>
</div>`;
}

/** Deterministic 2D isometric fallback if WebGL2 is unavailable (e.g., software/headless browser). */
function softwareFallback(canvas: HTMLCanvasElement) {
  const ctx = canvas.getContext("2d");
  if (!ctx) throw Error("No 2D or WebGL2 drawing context for biophysical forest");
  let lastHits: Array<{ recId: number; sx: number; sy: number; r: number }> = [];
  const draw = (scenario: BioScenario, frame: BioFrame, yaw: number, showVectors: boolean, selectedId: number | null) => {
    const { width: w, height: h } = canvas;
    ctx.clearRect(0, 0, w, h);
    lastHits = [];
    const sky = ctx.createLinearGradient(0, 0, 0, h);
    const isSnow = frame.fire_kw_m < 100 && (frame.snow_swe_mm ?? 0) >= 80;
    if (frame.fire_kw_m >= 100) {
      sky.addColorStop(0, "#3a1e16");
      sky.addColorStop(1, "#120c0a");
    } else if (frame.tmin_c <= -14 || frame.ice_mm >= 5 || isSnow) {
      sky.addColorStop(0, "#1c2c3d");
      sky.addColorStop(1, "#0d141c");
    } else {
      sky.addColorStop(0, "#192d22");
      sky.addColorStop(1, "#0b110d");
    }
    ctx.fillStyle = sky;
    ctx.fillRect(0, 0, w, h);

    const cosY = Math.cos(yaw);
    const sinY = Math.sin(yaw);
    const scale = Math.min(w, h) / 62;
    const project = (x: number, y: number, z: number) => {
      const rx = x * cosY - z * sinY;
      const rz = x * sinY + z * cosY;
      return {
        sx: w * 0.5 + rx * scale,
        sy: h * 0.68 - y * scale * 0.92 + rz * scale * 0.42,
        depth: rz,
      };
    };

    // Draw sloped terrain grid lines.
    ctx.strokeStyle =
      frame.flood_days >= 18
        ? "rgba(86,158,196,0.38)"
        : isSnow
        ? "rgba(182,210,235,0.34)"
        : "rgba(111,214,160,0.20)";
    ctx.lineWidth = Math.max(1, w / 900);
    for (let g = -22; g <= 22; g += 4.4) {
      ctx.beginPath();
      for (let t = -22; t <= 22; t += 4.4) {
        const p = project(g, terrainHeight(g, t, scenario.slope_ratio, scenario.aspect_deg, scenario.twi), t);
        if (t === -22) ctx.moveTo(p.sx, p.sy);
        else ctx.lineTo(p.sx, p.sy);
      }
      ctx.stroke();
    }

    // Painter's-algorithm sorted stems with curved phototropic lean, persistent snags/blowdown & hazard coloring.
    const mortality = resolveMortalityVisuals(scenario, frame);
    const sorted = frame.trees
      .map((tree) => {
        const x = tree[2];
        const z = -tree[3];
        const gy = terrainHeight(x, z, scenario.slope_ratio, scenario.aspect_deg, scenario.twi);
        return { tree, x, z, gy, depth: x * sinY + z * cosY };
      })
      .sort((a, b) => a.depth - b.depth);

    for (const item of sorted) {
      const [recId, spcd, , , dbh, ht, crFrac, crownR, leanRad, leanAz, offX, offY, health, hazard] = item.tree;
      const mort = mortality.get(recId);
      const snagMode = mort?.snagMode ?? 0;
      const fallAngle = mort?.fallAngle ?? 0;
      const fallDir = mort?.fallDirRad ?? ((frame.wind_az_deg * Math.PI) / 180 + Math.PI);
      const [branchOffX, branchOffY] = branchOnlyOffset(ht, crFrac, crownR, leanRad, leanAz, offX, offY);
      const leanDx = Math.sin(leanAz) * ht * Math.sin(leanRad);
      const leanDz = -Math.cos(leanAz) * ht * Math.sin(leanRad);
      const base = project(item.x, item.gy, item.z);

      if (fallAngle > 0.25) {
        const fx = Math.sin(fallDir) * Math.sin(fallAngle) * ht;
        const fz = -Math.cos(fallDir) * Math.sin(fallAngle) * ht;
        const fy = Math.cos(fallAngle) * ht;
        const tip = project(item.x + fx, item.gy + fy, item.z + fz);
        ctx.strokeStyle = snagMode === 3 ? "#1e1a18" : "#8b867d";
        ctx.lineWidth = Math.max(1.5, dbh * scale * 1.4);
        ctx.beginPath();
        ctx.moveTo(base.sx, base.sy);
        ctx.lineTo(tip.sx, tip.sy);
        ctx.stroke();
        lastHits.push({ recId, sx: (base.sx + tip.sx) * 0.5, sy: (base.sy + tip.sy) * 0.5, r: Math.max(16, Math.hypot(tip.sx - base.sx, tip.sy - base.sy) * 0.4) });
        continue;
      }

      const mid = project(item.x + leanDx * 0.35, item.gy + ht * 0.5, item.z + leanDz * 0.35);
      const top = project(item.x + leanDx, item.gy + ht * Math.cos(leanRad * 0.5), item.z + leanDz);

      ctx.strokeStyle = snagMode === 3 || frame.fire_kw_m >= 100 ? "#241914" : snagMode === 1 ? "#8b8882" : "#6b4e37";
      ctx.lineWidth = Math.max(1.5, dbh * scale * 1.4);
      ctx.beginPath();
      ctx.moveTo(base.sx, base.sy);
      ctx.quadraticCurveTo(mid.sx, mid.sy, top.sx, top.sy);
      ctx.stroke();

      if (snagMode !== 0) {
        lastHits.push({ recId, sx: mid.sx, sy: mid.sy, r: Math.max(14, scale * 2.5) });
        continue;
      }

      const meta = speciesMeta(spcd);
      const crownCenter = project(
        item.x + leanDx * 0.72 + branchOffX,
        item.gy + ht * (1 - crFrac * 0.48),
        item.z + leanDz * 0.72 - branchOffY,
      );
      const rPx = Math.max(4, crownR * scale * 0.95);
      lastHits.push({ recId, sx: crownCenter.sx, sy: crownCenter.sy, r: Math.max(14, rPx * 1.35) });
      if (hazard === 31 || hazard === 32) ctx.fillStyle = "rgba(182, 68, 36, 0.82)";
      else if (hazard === 35) ctx.fillStyle = "rgba(148, 162, 158, 0.80)";
      else if (hazard === 33 || hazard === 34) ctx.fillStyle = "rgba(148, 126, 62, 0.78)";
      else if (hazard === 20) ctx.fillStyle = "rgba(166, 86, 32, 0.80)";
      else if (hazard === 41) ctx.fillStyle = "rgba(164, 148, 52, 0.78)";
      else {
        const g = Math.round(clamp(meta.tint[1] * 140 * (0.45 + 0.55 * health), 42, 220));
        ctx.fillStyle = `rgba(${Math.round(meta.tint[0] * 78)}, ${g}, ${Math.round(meta.tint[2] * 72)}, 0.84)`;
      }
      ctx.beginPath();
      ctx.ellipse(crownCenter.sx, crownCenter.sy, rPx, rPx * 1.25, 0, 0, Math.PI * 2);
      ctx.fill();

      const curveTop = Math.pow(0.9, 1.55);
      const tipX = item.x + leanDx * curveTop + branchOffX;
      const tipZ = item.z + leanDz * curveTop - branchOffY;
      if (showVectors && Math.hypot(tipX - item.x, tipZ - item.z) > 0.14) {
        const v0 = project(item.x, item.gy + ht * 0.86, item.z);
        const v1 = project(tipX, item.gy + ht * 0.92, tipZ);
        ctx.strokeStyle = "#ffd166";
        ctx.lineWidth = Math.max(1.5, w / 640);
        ctx.beginPath();
        ctx.moveTo(v0.sx, v0.sy);
        ctx.lineTo(v1.sx, v1.sy);
        ctx.stroke();
      }
      if (selectedId !== null && recId === selectedId) {
        ctx.save();
        ctx.strokeStyle = "#6fd6a0";
        ctx.lineWidth = Math.max(2, w / 420);
        ctx.setLineDash([4, 3]);
        ctx.beginPath();
        ctx.arc(crownCenter.sx, crownCenter.sy, Math.max(10, rPx * 1.45), 0, Math.PI * 2);
        ctx.stroke();
        ctx.restore();
      }
    }
    if (selectedId !== null) {
      const selHit = lastHits.find((hit) => hit.recId === selectedId);
      const selTree = frame.trees.find((row) => row[0] === selectedId);
      const selMort = selTree ? mortality.get(selectedId) : undefined;
      if (selHit && selMort && (selMort.snagMode !== 0 || selMort.fallAngle > 0.25)) {
        ctx.save();
        ctx.strokeStyle = "#6fd6a0";
        ctx.lineWidth = Math.max(2, w / 420);
        ctx.setLineDash([4, 3]);
        ctx.beginPath();
        ctx.arc(selHit.sx, selHit.sy, Math.max(12, selHit.r * 0.7), 0, Math.PI * 2);
        ctx.stroke();
        ctx.restore();
      }
    }
  };
  const pick = (relX: number, relY: number, cssW: number, cssH: number): number | null => {
    if (cssW <= 0 || cssH <= 0) return null;
    const px = (relX / cssW) * canvas.width;
    const py = (relY / cssH) * canvas.height;
    let bestId: number | null = null;
    let bestD = Infinity;
    for (let i = lastHits.length - 1; i >= 0; i--) {
      const hit = lastHits[i]!;
      const d = Math.hypot(hit.sx - px, hit.sy - py);
      if (d <= hit.r && d < bestD) {
        bestD = d;
        bestId = hit.recId;
      }
    }
    return bestId;
  };
  return { draw, pick };
}

export default async function mountBiophysical(root: HTMLElement) {
  const canvas = $<HTMLCanvasElement>(root, ".bio-stage canvas");
  const stage = $(root, ".bio-stage");
  const titleEl = $(root, "[data-bio-title]");
  const subEl = $(root, "[data-bio-sub]");
  const storyEl = $(root, "[data-bio-story]");
  const statusEl = $(root, "[data-bio-status]");
  const speciesEl = $(root, "[data-bio-species]");
  const inspectEl = $(root, "[data-bio-inspect]");
  const jumpsEl = $(root, "[data-bio-jumps]");
  const telemetryEl = $(root, "[data-bio-telemetry]");
  const saidEl = $(root, "[data-bio-said]");
  const anchorEl = $(root, "[data-bio-anchor]");
  const digestEl = $(root, "[data-bio-digest]");
  const playBtn = $<HTMLButtonElement>(root, "[data-bio-play]");
  const vecBtn = $<HTMLButtonElement>(root, "[data-bio-vectors]");
  const scenarioButtons = $$<HTMLButtonElement>(root, "[data-bio-scenario]");

  const renderer = await rendererFor(canvas, false, true);
  let forest: BiophysicalForestScene | null = null;
  if (renderer) {
    await breathe();
    forest = await BiophysicalForestScene.create(renderer);
  }
  const fallback = forest ? null : softwareFallback(canvas);

  let currentScenario = DEFAULT_SCENARIO;
  let yearIndex = DEFAULT_YEAR_INDEX;
  let preset: ViewPreset = "orbit";
  let yaw = 0.42;
  let playing = false;
  let showVectors = false;
  let playAccum = 0;
  let dragging = false;
  let dragStartX = 0;
  let dragStartY = 0;
  let dragStartYaw = 0;
  let selectedTreeId: number | null = null;

  const currentFrame = () => currentScenario.frames[clamp(yearIndex, 0, currentScenario.frames.length - 1)]!;

  /* Fewer pixels, never fewer parts, on a machine that cannot keep up, as in the other scenes. It drew every device
     pixel always: 1.8 times the others' at 1440 px on a 2x screen, each with shadows, mist and the film pass. */
  let [wide, high, full, share] = [0, 0, 1, 1];
  const size = () => {
    if (!renderer || !forest || !wide) return;
    // Size and pixel ratio in one step: setting the ratio first made a buffer at the old size, thrown away at once.
    renderer.setDrawingBufferSize(wide, high, full * share);
    forest.resize(canvas.width, canvas.height);
  };
  const keepUp = pixels(
    (less) => {
      if (less === share || full * less < 0.6) return;
      share = less;
      size();
    },
    { window: 40, step: 0.8, floor: 0.4 },
  );

  const syncDom = () => {
    const frame = currentFrame();
    titleEl.textContent = currentScenario.title;
    subEl.textContent = storyEl.textContent = currentScenario.subtitle;
    statusEl.textContent = dominantDisturbance(frame);
    speciesEl.innerHTML = speciesLegendHtml(frame);
    jumpsEl.innerHTML = milestonesHtml(currentScenario, frame.year);
    inspectEl.textContent = inspectTreeText(currentScenario, frame, selectedTreeId);
    inspectEl.classList.toggle("active", selectedTreeId !== null);
    telemetryEl.innerHTML = telemetryHtml(currentScenario, frame);
    saidEl.textContent = summaryOf(currentScenario, frame);
    anchorEl.textContent = `Modeled on ${currentScenario.survey_anchor}`;
    digestEl.textContent = `${frame.digest.slice(0, 16)}…`;
    for (const b of scenarioButtons) {
      b.setAttribute("aria-pressed", String(b.dataset.bioScenario === currentScenario.id));
    }
    forest?.applyFrame(currentScenario, frame);
    forest?.setSelectedTree(selectedTreeId);
  };

  const ticker = loop(
    stage,
    (dt) => {
      if (playing && !reduced) {
        playAccum += dt;
        if (playAccum >= 1.35) {
          playAccum = 0;
          yearIndex = (yearIndex + 1) % currentScenario.frames.length;
          yearSlider.set(currentFrame().year);
          syncDom();
        }
      }
      if (!dragging && !reduced && preset === "orbit") {
        yaw += dt * 0.14;
      }
      if (forest) {
        keepUp(dt);
        forest.render(dt, preset, yaw);
      } else if (fallback) {
        fallback.draw(currentScenario, currentFrame(), yaw, showVectors, selectedTreeId);
      }
    },
    !!forest && !reduced,
  );

  const yearSlider = range(
    root,
    "bioyear",
    (v) => String(Math.round(v)),
    (v) => {
      const idx = currentScenario.frames.findIndex((f) => f.year === Math.round(v));
      if (idx >= 0) {
        yearIndex = idx;
        syncDom();
        ticker.poke();
      }
    },
  );

  seg(root, "bioview", (v) => {
    preset = v === "phototropism" || v === "floor" ? v : "orbit";
    ticker.poke();
  });

  for (const btn of scenarioButtons) {
    btn.addEventListener("click", () => {
      currentScenario = scenarioById(btn.dataset.bioScenario ?? "");
      selectedTreeId = null;
      yearIndex = Math.min(yearIndex, currentScenario.frames.length - 1);
      yearSlider.set(currentFrame().year);
      syncDom();
      ticker.poke();
    });
  }

  playBtn.addEventListener("click", () => {
    playing = !playing;
    playAccum = 0;
    playBtn.setAttribute("aria-pressed", String(playing));
    ticker.running = (!!forest && !reduced) || playing;
    ticker.poke();
  });

  jumpsEl.addEventListener("click", (e) => {
    const btn = (e.target as Element).closest<HTMLButtonElement>("[data-bio-jump]");
    if (!btn) return;
    const yr = Number(btn.dataset.bioJump);
    const idx = currentScenario.frames.findIndex((f) => f.year === yr);
    if (idx >= 0) {
      yearIndex = idx;
      yearSlider.set(yr);
      syncDom();
      ticker.poke();
    }
  });

  vecBtn.addEventListener("click", () => {
    showVectors = !showVectors;
    vecBtn.setAttribute("aria-pressed", String(showVectors));
    forest?.setShowVectors(showVectors);
    ticker.poke();
  });

  canvas.addEventListener("pointerdown", (e) => {
    dragging = true;
    dragStartX = e.clientX;
    dragStartY = e.clientY;
    dragStartYaw = yaw;
    canvas.setPointerCapture(e.pointerId);
  });
  canvas.addEventListener("pointermove", (e) => {
    if (!dragging) return;
    yaw = dragStartYaw + (e.clientX - dragStartX) * 0.008;
    ticker.poke();
  });
  const endDrag = (e?: PointerEvent) => {
    const moved = e ? Math.hypot(e.clientX - dragStartX, e.clientY - dragStartY) : Infinity;
    dragging = false;
    if (e && moved < 6) {
      const rect = canvas.getBoundingClientRect();
      if (rect.width > 0 && rect.height > 0) {
        if (forest) {
          const ndcX = ((e.clientX - rect.left) / rect.width) * 2 - 1;
          const ndcY = -(((e.clientY - rect.top) / rect.height) * 2 - 1);
          selectedTreeId = forest.pickTree(ndcX, ndcY);
        } else if (fallback) {
          selectedTreeId = fallback.pick(e.clientX - rect.left, e.clientY - rect.top, rect.width, rect.height);
        }
        inspectEl.textContent = inspectTreeText(currentScenario, currentFrame(), selectedTreeId);
        inspectEl.classList.toggle("active", selectedTreeId !== null);
        forest?.setSelectedTree(selectedTreeId);
        ticker.poke();
      }
    }
  };
  canvas.addEventListener("pointerup", endDrag);
  canvas.addEventListener("pointercancel", () => endDrag());
  canvas.addEventListener("keydown", (e) => {
    if (e.key === "ArrowLeft") {
      e.preventDefault();
      yaw -= 0.16;
      ticker.poke();
    } else if (e.key === "ArrowRight") {
      e.preventDefault();
      yaw += 0.16;
      ticker.poke();
    } else if (e.key === "[" || e.key === "]") {
      e.preventDefault();
      const trees = currentFrame().trees;
      if (trees.length > 0) {
        const curIdx = selectedTreeId === null ? -1 : trees.findIndex((t) => t[0] === selectedTreeId);
        const nextIdx =
          e.key === "]"
            ? (curIdx + 1) % trees.length
            : (curIdx <= 0 ? trees.length - 1 : curIdx - 1);
        selectedTreeId = trees[nextIdx]![0];
        inspectEl.textContent = inspectTreeText(currentScenario, currentFrame(), selectedTreeId);
        inspectEl.classList.toggle("active", true);
        forest?.setSelectedTree(selectedTreeId);
        ticker.poke();
      }
    } else if (e.key === "Escape" && selectedTreeId !== null) {
      selectedTreeId = null;
      inspectEl.textContent = inspectTreeText(currentScenario, currentFrame(), null);
      inspectEl.classList.toggle("active", false);
      forest?.setSelectedTree(null);
      ticker.poke();
    }
  });

  fit(
    canvas,
    (w, h, ratio) => {
      [wide, high, full] = [w, h, ratio];
      size();
      if (forest) {
        forest.render(0, preset, yaw);
      } else if (fallback) {
        fallback.draw(currentScenario, currentFrame(), yaw, showVectors, selectedTreeId);
      }
      ticker.poke();
    },
    renderer ? 2 : 1.5,
    !!renderer,
  );

  syncDom();
  ticker.poke();
  if (!renderer) root.dataset.flat = "";
  root.dataset.live = "";
}

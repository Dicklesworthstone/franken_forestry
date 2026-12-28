/**
 * Photorealistic 3D biophysical forest renderer driven directly by core Rust `fforest-growth::biophysical`
 * simulation frames (`BiophysicalRenderFrame`).
 *
 * Renders:
 * - Real sloped USGS-3DEP-style terrain elevation, aspect, and TWI cove/ridge curvature
 * - Multi-species conifers (shoot-by-shoot `pine.ts`) and broadleaves (space-colonized `gum.ts`)
 * - Curved 3D phototropic stem lean (`stem_lean_rad`, `stem_lean_azimuth_rad`) and anisotropic
 *   4-sector crown foraging (`sector_n/e/s/w`, `crown_offset_x/y`)
 * - Live multi-hazard visual physics: Southern/Mountain Pine Beetle red-top crown fade,
 *   Van Wagner basal trunk char & scorch + embers/smoke, hurricane gust sway & uprooted/snapped stems,
 *   freezing-rain specular ice glaze, animated bottomland floodwater plane, and Gulf Stream / NAO
 *   atmospheric lighting via `Studio` (real shadow maps, volumetric mist shafts, ACES filmic curve).
 */
import {
  BufferAttribute,
  BufferGeometry,
  DataTexture,
  DoubleSide,
  FloatType,
  FrontSide,
  GLSL3,
  InstancedBufferAttribute,
  InstancedBufferGeometry,
  Mesh,
  NearestFilter,
  NoBlending,
  NormalBlending,
  PerspectiveCamera,
  PlaneGeometry,
  Points,
  RawShaderMaterial,
  RGBAFormat,
  Scene,
  Vector3,
  type WebGLRenderer,
} from "three";
import { breathe, clamp, pace, rng, soon } from "../figures/lib";
import { BARK, bakingBark } from "./bark";
import { TILE, strawReady, straws } from "./ground";
import { grow as growBroadleaf, leafPicture, oak, sweetgum } from "./gum";
import { LIGHT, Studio } from "./light";
import { bakingNeedles } from "./needles";
import { growPine, trunk } from "./pine";

/**
 * Compact 25-element per-tree tuple emitted by `crates/fforest-growth/examples/biophysical_showcase.rs`:
 * [rec_id, spcd, x_m, y_m, dbh_m, ht_m, cr_frac, crown_r_m, lean_rad, lean_az_rad, off_x, off_y,
 *  foliage_health, damage_hazard, damage_sev, crown_par, sector_n, sector_e, sector_s, sector_w,
 *  crown_form, nsc_reserve, hydraulic_plc, compression_wood_frac, survival_frac]
 */
export type BioTreeTuple = readonly [
  rec_id: number,
  spcd: number,
  x_m: number,
  y_m: number,
  dbh_m: number,
  ht_m: number,
  cr_frac: number,
  crown_r_m: number,
  lean_rad: number,
  lean_az_rad: number,
  off_x: number,
  off_y: number,
  foliage_health: number,
  damage_hazard: number,
  damage_sev: number,
  crown_par: number,
  sector_n: number,
  sector_e: number,
  sector_s: number,
  sector_w: number,
  crown_form: number,
  nsc_reserve: number,
  hydraulic_plc: number,
  compression_wood_frac: number,
  survival_frac?: number,
];

export interface BioFrame {
  year: number;
  ba_ft2_ac: number;
  lai: number;
  understory_par: number;
  lean_deg: number;
  mean_nsc: number;
  mean_plc: number;
  soil_water: number;
  drought: number;
  flood_days: number;
  snow_swe_mm: number;
  fog_drip_mm: number;
  dead_fuel_t_ha: number;
  gust_m_s: number;
  wind_az_deg: number;
  ice_mm: number;
  fire_kw_m: number;
  scorch_m: number;
  spb_hazard: number;
  spb_winter_surv: number;
  hwa_winter_surv: number;
  tmin_c: number;
  tmax_c: number;
  gs_sst_c: number;
  nao: number;
  enso_oni_c: number;
  digest: string;
  trees: BioTreeTuple[];
}

export interface BioScenario {
  id: string;
  title: string;
  subtitle: string;
  survey_anchor: string;
  region: string;
  latitude_deg: number;
  elevation_m: number;
  slope_ratio: number;
  aspect_deg: number;
  twi: number;
  frames: BioFrame[];
}

export interface BioDataset {
  version: number;
  evidence: string;
  generator: string;
  scenarios: BioScenario[];
}

/** USFS FIA SPCD metadata for photorealistic species pigments, conifer/broadleaf class, and HUD labels. */
export const SPECIES_META: Record<
  number,
  { name: string; broadleaf: boolean; tint: [number, number, number]; barkTint: [number, number, number] }
> = {
  131: { name: "Loblolly pine", broadleaf: false, tint: [0.92, 1.04, 0.86], barkTint: [0.95, 0.88, 0.80] },
  111: { name: "Slash pine", broadleaf: false, tint: [0.88, 1.02, 0.84], barkTint: [0.90, 0.82, 0.76] },
  121: { name: "Longleaf pine", broadleaf: false, tint: [0.80, 0.98, 0.76], barkTint: [0.98, 0.84, 0.72] },
  110: { name: "Shortleaf pine", broadleaf: false, tint: [0.90, 1.00, 0.85], barkTint: [0.92, 0.84, 0.76] },
  202: { name: "Douglas-fir", broadleaf: false, tint: [0.68, 0.92, 0.74], barkTint: [0.76, 0.62, 0.54] },
  263: { name: "Western hemlock", broadleaf: false, tint: [0.62, 0.88, 0.70], barkTint: [0.68, 0.60, 0.56] },
  98: { name: "Sitka spruce", broadleaf: false, tint: [0.66, 0.96, 0.88], barkTint: [0.72, 0.66, 0.64] },
  242: { name: "Western redcedar", broadleaf: false, tint: [0.74, 0.94, 0.68], barkTint: [0.84, 0.60, 0.48] },
  122: { name: "Ponderosa pine", broadleaf: false, tint: [0.86, 0.98, 0.72], barkTint: [1.14, 0.82, 0.56] },
  108: { name: "Lodgepole pine", broadleaf: false, tint: [0.78, 0.94, 0.74], barkTint: [0.74, 0.70, 0.68] },
  125: { name: "Red pine", broadleaf: false, tint: [0.76, 0.95, 0.78], barkTint: [1.06, 0.72, 0.58] },
  129: { name: "Eastern white pine", broadleaf: false, tint: [0.72, 0.98, 0.84], barkTint: [0.72, 0.72, 0.70] },
  97: { name: "Red spruce", broadleaf: false, tint: [0.64, 0.90, 0.76], barkTint: [0.78, 0.66, 0.60] },
  12: { name: "Balsam fir", broadleaf: false, tint: [0.58, 0.86, 0.76], barkTint: [0.70, 0.72, 0.74] },
  221: { name: "Baldcypress", broadleaf: false, tint: [0.98, 1.12, 0.72], barkTint: [0.76, 0.72, 0.68] },
  611: { name: "Sweetgum", broadleaf: true, tint: [0.86, 1.06, 0.66], barkTint: [0.78, 0.76, 0.74] },
  621: { name: "Yellow-poplar", broadleaf: true, tint: [0.96, 1.14, 0.64], barkTint: [0.76, 0.74, 0.70] },
  802: { name: "White oak", broadleaf: true, tint: [0.78, 0.96, 0.62], barkTint: [0.88, 0.86, 0.84] },
  833: { name: "Northern red oak", broadleaf: true, tint: [0.84, 0.94, 0.58], barkTint: [0.72, 0.70, 0.70] },
  318: { name: "Sugar maple", broadleaf: true, tint: [0.92, 1.04, 0.58], barkTint: [0.74, 0.72, 0.70] },
  746: { name: "Quaking aspen", broadleaf: true, tint: [1.10, 1.18, 0.62], barkTint: [1.38, 1.36, 1.30] },
  211: { name: "Coast redwood", broadleaf: false, tint: [0.58, 0.94, 0.68], barkTint: [1.22, 0.62, 0.44] },
  261: { name: "Eastern hemlock", broadleaf: false, tint: [0.56, 0.88, 0.72], barkTint: [0.72, 0.62, 0.58] },
  762: { name: "Black cherry", broadleaf: true, tint: [0.84, 1.02, 0.60], barkTint: [0.58, 0.54, 0.54] },
  832: { name: "Chestnut oak", broadleaf: true, tint: [0.82, 0.96, 0.56], barkTint: [0.76, 0.72, 0.68] },
  73: { name: "Western larch", broadleaf: false, tint: [1.06, 1.14, 0.60], barkTint: [1.08, 0.74, 0.52] },
  93: { name: "Engelmann spruce", broadleaf: false, tint: [0.62, 0.92, 0.84], barkTint: [0.78, 0.68, 0.62] },
  15: { name: "White fir", broadleaf: false, tint: [0.66, 0.94, 0.84], barkTint: [0.84, 0.82, 0.80] },
  81: { name: "Incense-cedar", broadleaf: false, tint: [0.80, 1.00, 0.66], barkTint: [1.16, 0.68, 0.46] },
  105: { name: "Jack pine", broadleaf: false, tint: [0.82, 0.96, 0.74], barkTint: [0.70, 0.64, 0.60] },
};

const BROADLEAF_DEFAULT = { name: "Hardwood", broadleaf: true, tint: [0.85, 1.0, 0.65] as [number, number, number], barkTint: [0.8, 0.78, 0.76] as [number, number, number] };
const CONIFER_DEFAULT = { name: "Conifer", broadleaf: false, tint: [0.84, 0.98, 0.80] as [number, number, number], barkTint: [0.88, 0.82, 0.76] as [number, number, number] };
export const speciesMeta = (spcd: number) => SPECIES_META[spcd] ?? (spcd >= 300 ? BROADLEAF_DEFAULT : CONIFER_DEFAULT);

/** Exact terrain elevation function (metres) shared by JS tree placement and GLSL3 terrain/flood shaders!
 *  World coordinates: +x = East, -z = North (standard Three.js right-handed), so aspect clockwise from North
 *  points downhill along (+sin(aspect), -cos(aspect)). */
export function terrainHeight(x: number, z: number, slopeRatio: number, aspectDeg: number, twi: number): number {
  const rad = (aspectDeg * Math.PI) / 180;
  // Downhill direction in (x, z): east = sin(aspect), north = cos(aspect) -> -z is north so z_down = -cos(aspect)?
  // Wait: +y_north maps to -z in Three.js. Downhill unit vector in (x, z) is (sin(rad), -cos(rad))?
  // Check: aspect = 180° (South-facing slope): downhill is South (+z)! -cos(180°) = +1 -> elevation DECREASES as +z increases!
  const downX = Math.sin(rad);
  const downZ = -Math.cos(rad);
  const plane = -slopeRatio * (x * downX + z * downZ);
  // Concave cove (twi > 9) forms a moist drainage hollow in the center; convex ridge (twi < 7) crowns up!
  const r2 = (x * x + z * z) / (30 * 30);
  const cove = (twi - 8.5) * 0.38 * Math.exp(-r2 * 1.4) * -1.0;
  const micro = 0.28 * Math.sin(x * 0.11 + 0.7) * Math.cos(z * 0.09 - 0.4) + 0.14 * Math.sin((x + z) * 0.19);
  return plane + cove + micro;
}

/** Strip the stem-lean midpoint shift from core Rust `crown_offset_x/y` (which already sums stem lean + branch
 *  asymmetry) so GPU shaders and 2D fallback never double-displace crowns off curved trunks. */
export function branchOnlyOffset(
  ht: number,
  crFrac: number,
  crownR: number,
  leanRad: number,
  leanAz: number,
  offX: number,
  offY: number,
): [branchOffX: number, branchOffY: number] {
  const zMid = ht * (1 - 0.5 * crFrac);
  const stemShiftX = zMid * Math.sin(leanRad) * Math.sin(leanAz);
  const stemShiftY = zMid * Math.sin(leanRad) * Math.cos(leanAz);
  const maxShift = Math.max(0.35, crownR * 0.55);
  return [
    clamp(offX - stemShiftX, -maxShift, maxShift),
    clamp(offY - stemShiftY, -maxShift, maxShift),
  ];
}

/** Visual snag / blowdown classification derived from cumulative cohort mortality history.
 *  0 = live tree, 1 = weathered silver-grey standing snag, 2 = fallen blowdown dead log, 3 = charred wildfire snag. */
export type SnagMode = 0 | 1 | 2 | 3;

export interface TreeMortalityVisual {
  snagMode: SnagMode;
  fallAngle: number;
  fallDirRad: number;
  survivalFrac: number;
}

/** Walk scenario frames `0..=frameIdx` so killed cohorts persist honestly as fallen blowdown logs or standing dead
 *  snags in subsequent years instead of resurrecting green when `damage_hazard` clears. */
export function resolveMortalityVisuals(scenario: BioScenario, frame: BioFrame): Map<number, TreeMortalityVisual> {
  const frameIdx = Math.max(0, scenario.frames.findIndex((f) => f === frame || f.year === frame.year));
  const history = new Map<number, { cause: number; peakFall: number; fallDir: number; cumSurv: number }>();

  const lethalWeight = (hazard: number) => {
    if (hazard === 33 || hazard === 34) return 0.25; // Defoliators pack defoliation severity, not direct 1:1 kill.
    if (hazard === 12 || hazard === 35) return 0.72; // Ice glaze & HWA blend crown loss with mortality.
    return 1.0;
  };

  for (let fi = 0; fi <= frameIdx; fi++) {
    const fr = scenario.frames[fi]!;
    const windTo = (fr.wind_az_deg * Math.PI) / 180 + Math.PI;
    for (const t of fr.trees) {
      const recId = t[0];
      const hazard = t[13];
      const sevF = t[14] / 255;
      const seed = ((recId * 2654435761) >>> 0) / 0xffffffff;
      const prev = history.get(recId) ?? { cause: 0, peakFall: 0, fallDir: windTo + (seed - 0.5) * 0.55, cumSurv: 1 };
      if (hazard !== 0 && sevF >= 0.12) {
        prev.cause = hazard;
        prev.cumSurv *= clamp(1 - sevF * lethalWeight(hazard), 0.01, 1);
      }
      if ((hazard === 10 || hazard === 11) && sevF > 0.42) {
        const ang = clamp((sevF - 0.35) * 2.1, 0.25, 1.38);
        if (ang > prev.peakFall) {
          prev.peakFall = ang;
          prev.fallDir = windTo + (seed - 0.5) * 0.55;
        }
      } else if (hazard === 12 && sevF > 0.55 && prev.peakFall < 0.45) {
        prev.peakFall = clamp(sevF * 0.85, 0.35, 0.82);
        prev.fallDir = windTo + (seed - 0.5) * 0.55;
      }
      history.set(recId, prev);
    }
  }

  const out = new Map<number, TreeMortalityVisual>();
  const curWindTo = (frame.wind_az_deg * Math.PI) / 180 + Math.PI;
  const aspectRad = (scenario.aspect_deg * Math.PI) / 180;
  const downX = Math.sin(aspectRad);
  const downZ = -Math.cos(aspectRad);
  const slopeFlushAngle = (dirRad: number) => {
    const fdx = Math.sin(dirRad);
    const fdz = -Math.cos(dirRad);
    // Elevation change (m/m) along the tree's fall direction; positive = uphill, negative = downhill.
    const slopeAlong = -scenario.slope_ratio * (fdx * downX + fdz * downZ);
    return clamp(Math.PI / 2 - Math.atan(slopeAlong) - 0.06, 0.92, 1.98);
  };
  for (const t of frame.trees) {
    const recId = t[0];
    const hazard = t[13];
    const sevF = t[14] / 255;
    const hist = history.get(recId);
    const survivalFrac = t[24] !== undefined ? clamp(t[24], 0, 1) : clamp(hist?.cumSurv ?? 1, 0, 1);
    const seed = ((recId * 2654435761) >>> 0) / 0xffffffff;
    const fallDirRad = hist?.fallDir ?? (curWindTo + (seed - 0.5) * 0.55);
    const flush = slopeFlushAngle(fallDirRad);
    const liveFall = (hazard === 10 || hazard === 11) && sevF > 0.42 ? clamp((sevF - 0.35) * 2.1, 0.25, flush) : 0;

    let snagMode: SnagMode = 0;
    let fallAngle = liveFall;
    if (survivalFrac < 0.28 && (hist?.cause === 10 || hist?.cause === 11 || hist?.cause === 12 || (hist?.peakFall ?? 0) > 0.25)) {
      snagMode = 2;
      fallAngle = Math.max(liveFall, Math.min(hist?.peakFall ?? 0, flush), flush);
    } else if (survivalFrac < 0.32 && (hazard === 20 || hist?.cause === 20)) {
      snagMode = 3;
      fallAngle = liveFall;
    } else if (survivalFrac < 0.30) {
      snagMode = 1;
      fallAngle = liveFall;
    }
    out.set(recId, { snagMode, fallAngle, fallDirRad, survivalFrac });
  }
  return out;
}

/** How far the camera stops down, and how much thinner the mist is than in the other scenes. This camera looks at an
 *  open, sunlit stand from outside, as the hero's does once its stand opens (there 0.36) and the lift's over its
 *  clearing (0.62). At a shaded understory's exposure, and with an understory's mist lit by the sun along the whole
 *  way, the crowns and the ground came out washed pale. */
const STOP = 0.55;
const THIN = 0.55;
const STATE_ROWS = 9;
const MAX_TREES = 56;
/** Metres across the ground and the floodwater. The stand fills the middle 60 or so; the rest fades into the haze. */
const LAND = 240;
/** How far a point of ground or water has faded into the haze: none out to just past the camera's orbit (42 m), all of
 *  it just short of the land's edge. */
const FADE = `smoothstep(52.0, ${(LAND / 2 - 8).toFixed(1)}, length(vw.xz))`;

const BIO_COMMON = `precision highp float;
uniform mat4 projectionMatrix, viewMatrix;
uniform highp sampler2D bioState;
uniform float uTime, uGust, uWindAz, uScorchH, uFireInt, uIceMm, uFrost, uSoilWet, uSnowSwe;
in float tree;
vec4 brow(int r) { return texelFetch(bioState, ivec2(int(tree), r), 0); }

float pineTaper(float z) {
  float a = max(0.7431 - z, 0.0), b = max(0.1125 - z, 0.0);
  return sqrt(max(-3.0257 * (z - 1.0) + 1.4586 * (z * z - 1.0) - 1.4464 * a * a + 39.1081 * b * b, 0.0));
}

/* Orthogonal rotation matching bioDeform() step 4, so normals & tangents on toppled trunks face the sky. */
vec3 bioRotateDir(vec3 d, float fallAngle, float fallDir) {
  if (fallAngle <= 0.005) return d;
  float c = cos(fallAngle), sn = sin(fallAngle);
  vec2 fd = vec2(sin(fallDir), -cos(fallDir));
  float along = dot(d.xz, fd);
  vec2 side = d.xz - fd * along;
  return vec3(side.x, 0.0, side.y)
    + vec3(fd.x, 0.0, fd.y) * (along * c + d.y * sn)
    + vec3(0.0, d.y * c - along * sn, 0.0);
}

/* Smooth curved phototropic stem sweep + dynamic hurricane wind sway along wind azimuth. */
vec3 bioDeform(vec3 p, float s, float tall, vec4 photo, float seed, float fallAngle, float fallDir) {
  // 1. Curved phototropic lean toward (sin(az) East, -cos(az) North->Three.js Z).
  float lean = photo.x;
  vec2 leanDir = vec2(sin(photo.y), -cos(photo.y));
  float curve = pow(clamp(s, 0.0, 1.0), 1.55);
  p.xz += leanDir * (tall * sin(lean) * curve);
  p.y *= cos(lean * 0.55 * curve);

  // 2. Natural subtle organic trunk crook.
  p.x += (sin(seed * 48.0 + s * 4.7) - sin(seed * 48.0)) * 0.008 * tall * s;
  p.z += (cos(seed * 37.0 + s * 4.1) - cos(seed * 37.0)) * 0.008 * tall * s;

  // 3. Dynamic gust wind sway along wind-to direction (suppressed on toppled fallen logs!).
  float windTo = uWindAz + 3.14159265;
  vec2 wDir = vec2(sin(windTo), -cos(windTo));
  vec2 wPerp = vec2(-wDir.y, wDir.x);
  float standingMask = step(fallAngle, 0.25);
  float gustForce = clamp((uGust - 6.0) / 36.0, 0.0, 1.45) * standingMask;
  float freq = 1.15 + 0.65 * gustForce;
  float osc = sin(uTime * freq + seed * 19.0) * 0.55 + sin(uTime * (freq * 1.9) + seed * 31.0) * 0.30;
  float meanPush = 0.65 * gustForce * gustForce;
  float swayAmt = (meanPush + 0.38 * gustForce * osc) * tall * 0.065 * (s * s);
  float crossAmt = 0.16 * gustForce * cos(uTime * (freq * 1.3) + seed * 23.0) * tall * 0.05 * (s * s);
  p.xz += wDir * swayAmt + wPerp * crossAmt;

  // 4. Windthrow uprooting / stem snap topple onto the terrain slope.
  return bioRotateDir(p, fallAngle, fallDir);
}

/* Anisotropic 4-sector phototropic crown extension multiplier around local compass direction. */
float sectorScale(vec2 xz, vec4 sec) {
  float r = length(xz);
  if (r < 1e-4) return 1.0;
  vec2 u = xz / r;
  // u.x = East (+x), -u.y = North (-z)
  float nW = max(-u.y, 0.0);
  float sW = max(u.y, 0.0);
  float eW = max(u.x, 0.0);
  float wW = max(-u.x, 0.0);
  float sum = nW + sW + eW + wW + 1e-5;
  return (nW * sec.x + eW * sec.y + sW * sec.z + wW * sec.w) / sum;
}
`;

const BIO_TRUNK_V = `${BIO_COMMON}
in vec3 position;
out vec3 vw, vn, vt, vBarkTint;
out vec2 vb;
out float vs, vHeightM, vHazard, vSev, vSnag;
void main() {
  vec4 place = brow(0), size = brow(1), photo = brow(2), health = brow(4), pigment = brow(5), phys = brow(6), bark = brow(7), extra = brow(8);
  float tall = place.w, s = position.y, seed = size.w;
  if (tall < 0.5) { gl_Position = vec4(2.0, 2.0, 2.0, 1.0); return; }
  float dbh = size.x;
  float r = 0.5 * dbh * pineTaper(s) / pineTaper(min(1.37 / max(tall, 1.5), 0.5));
  float foot = exp(-s * tall * 2.8);
  r *= 1.0 + foot * (0.34 + 0.22 * sin(position.x * 5.0 + seed * 36.0) + 0.24 * phys.w);
  r = max(r, 0.005);
  vec3 n = vec3(cos(position.x), 0.0, sin(position.x));
  vec3 t = vec3(-n.z, 0.0, n.x);
  vec3 local = vec3(0.0, s * tall * 0.985, 0.0) + n * r;
  vec3 moved = bioDeform(local, s, tall, photo, seed, health.w, extra.x);
  vw = place.xyz + moved;
  vn = normalize(bioRotateDir(n, health.w, extra.x));
  vt = normalize(bioRotateDir(t, health.w, extra.x));
  float plate = mix(0.58, 1.0, smoothstep(0.18, 0.55, dbh));
  float wraps = max(1.0, floor(3.14159 * dbh / (${BARK.around.toFixed(4)} * plate) + 0.5));
  vb = vec2((position.x / 6.283185) * wraps + seed * 7.0, (s * tall) / (${BARK.up.toFixed(4)} * plate) + seed * 3.0);
  vs = s;
  vHeightM = s * tall;
  vHazard = health.y;
  vSev = health.z;
  vSnag = pigment.w;
  vBarkTint = bark.rgb;
  gl_Position = projectionMatrix * viewMatrix * vec4(vw, 1.0);
}`;

const BIO_TRUNK_F = `precision highp float;
in vec3 vw, vn, vt, vBarkTint;
in vec2 vb;
in float vs, vHeightM, vHazard, vSev, vSnag;
layout(location = 0) out vec4 colour;
uniform sampler2D barkColour, barkFacing;
uniform float uScorchH, uFireInt, uIceMm, uSoilWet;
${LIGHT}
void main() {
  vec3 n0 = normalize(vn), t = normalize(vt), up = cross(t, n0);
  vec3 v = normalize(eye - vw);
  // Parallax occlusion furrow stepping close to the camera (matches forest.ts TRUNK_F).
  vec2 uv = vb;
  vec2 pSlope = vec2(dot(v, t) / ${BARK.around.toFixed(2)}, dot(v, up) / ${BARK.up.toFixed(2)}) * ${BARK.deep.toFixed(3)} / max(dot(v, n0), 0.25);
  float near = 1.0 - smoothstep(9.0, 24.0, distance(eye, vw));
  vec2 dx = dFdx(vb), dy = dFdy(vb);
  if (near > 0.0) {
    float high = 1.0;
    vec2 back = pSlope * near / 10.0;
    float hVal = textureGrad(barkColour, uv, dx, dy).a;
    for (int i = 0; i < 10 && hVal < high; i++) {
      high -= 0.1;
      uv -= back;
      hVal = textureGrad(barkColour, uv, dx, dy).a;
    }
  }
  vec4 rawC = textureGrad(barkColour, uv, dx, dy);
  vec4 rawF = textureGrad(barkFacing, uv, dx, dy);
  vec3 base = rawC.rgb * rawC.rgb * vBarkTint * mix(vec3(0.85, 0.88, 0.92), vec3(1.06, 0.92, 0.78), smoothstep(0.35, 0.75, vs));
  // Darken wet root collar during floods / heavy moisture.
  base *= mix(1.0, 0.52, clamp(uSoilWet, 0.0, 1.0) * (1.0 - smoothstep(0.0, 2.2, vHeightM)));
  // Persistent post-disturbance snag / fallen blowdown weathering!
  if (vSnag > 2.5) {
    base = mix(base, vec3(0.018, 0.016, 0.016), 0.90); // Charred wildfire standing snag
  } else if (vSnag > 0.5) {
    base = mix(base, vec3(0.24, 0.23, 0.21) * (0.65 + 0.55 * rawC.a), 0.72); // Weathered silver-grey dead wood
  }
  // Active wildfire basal char up to Van Wagner scorch height!
  float charMask = (uFireInt > 10.0) ? (1.0 - smoothstep(max(uScorchH * 0.30, 0.5), max(uScorchH * 0.82, 1.8), vHeightM)) : 0.0;
  float fireDirect = (abs(vHazard - 20.0) < 0.5) ? clamp(vSev * 1.15, 0.0, 1.0) : 0.65;
  float charred = clamp(charMask * fireDirect, 0.0, 0.96);
  base = mix(base, vec3(0.016, 0.014, 0.014), charred);

  vec3 f = rawF.xyz * 2.0 - 1.0;
  f.xy *= 1.0 - 0.5 * smoothstep(0.35, 0.75, vs);
  vec3 n = normalize(t * f.x + up * f.y + n0 * f.z);
  float on = lit(vw, 0.8);
  float front = max(dot(n, sun), 0.0);
  float open = rawF.a * (0.55 + 0.45 * smoothstep(0.0, 1.4, vHeightM));
  // Freezing-rain ice glaze specular glint on bark + subtle Fresnel graze!
  float ice = clamp((uIceMm - 2.0) / 20.0, 0.0, 1.0);
  vec3 h = normalize(v + sun);
  float spec = pow(max(dot(n, h), 0.0), 42.0) * ice * 0.45;
  float graze = pow(1.0 - max(dot(n, v), 0.0), 5.0) * 0.035;
  vec3 light = base * (sunlight * on * front * 0.34 + ambient(n, max(open, 0.35)))
    + graze * (sunlight * on * max(dot(-v, sun), 0.0) + skylight)
    + vec3(0.75, 0.88, 1.0) * spec * sunlight * on;
  // Warm ember glow near charred trunk base during active fire.
  if (uFireInt > 200.0 && vHeightM < 1.6) {
    float ember = (1.0 - vHeightM / 1.6) * clamp(uFireInt / 2500.0, 0.0, 1.0);
    light += vec3(1.8, 0.48, 0.08) * ember * 0.35;
  }
  colour = vec4(tame(light), 1.0);
}`;

const BIO_WOOD_V = `${BIO_COMMON}
in vec3 position, place, normal;
in vec4 about;
out vec3 vw, vn;
out float vo, vHeightM, vSnag;
void main() {
  vec4 tr = brow(0), size = brow(1), photo = brow(2), sec = brow(3), health = brow(4), pigment = brow(5), phys = brow(6), extra = brow(8);
  float tall = tr.w, seed = size.w;
  if (tall < 0.5) { gl_Position = vec4(2.0, 2.0, 2.0, 1.0); return; }
  float live = size.y, rad = size.z, base = tall * (1.0 - live);
  float h = base + about.x * tall * live;
  float s = clamp(h / max(tall, 1.0), 0.0, 1.0);
  float aniso = sectorScale(place.xz, sec);
  float reach = clamp(length(place.xz), 0.0, 1.0);
  // CrownForm 1 = ConicalSpire (spruce, fir, hemlock, Douglas-fir, redwood, cypress, larch):
  // strong conical apical taper + snow-shedding lower bough droop vs tufted flat-topped pines!
  float isSpire = (abs(phys.x - 1.0) < 0.5) ? 1.0 : 0.0;
  float spireScale = mix(1.0, mix(1.28, 0.14, pow(clamp(about.x, 0.0, 1.0), 0.85)), isSpire);
  float droop = mix(0.0, -0.16 * rad * (1.0 - about.x), isSpire);
  // Branch-only lateral shift scales smoothly from 0 at the trunk collar to full at outer tips!
  vec3 p = vec3(
    place.x * rad * aniso * spireScale + photo.z * reach + position.x,
    h + place.y * rad + droop + position.y,
    place.z * rad * aniso * spireScale - photo.w * reach + position.z
  );
  vw = tr.xyz + bioDeform(p, s, tall, photo, seed, health.w, extra.x);
  vn = normalize(bioRotateDir(normal, health.w, extra.x));
  vo = about.w;
  vHeightM = h;
  vSnag = pigment.w;
  gl_Position = projectionMatrix * viewMatrix * vec4(vw, 1.0);
}`;

const BIO_WOOD_F = `precision highp float;
in vec3 vw, vn;
in float vo, vHeightM, vSnag;
layout(location = 0) out vec4 colour;
uniform float uIceMm, uScorchH, uFireInt;
${LIGHT}
void main() {
  vec3 base = vec3(0.11, 0.072, 0.048);
  if (vSnag > 2.5) base = vec3(0.022, 0.020, 0.020);
  else if (vSnag > 0.5) base = vec3(0.22, 0.21, 0.19);
  if (uFireInt > 10.0 && vHeightM < uScorchH * 0.7) base = mix(base, vec3(0.02, 0.018, 0.018), 0.75);
  vec3 n = normalize(vn);
  float on = lit(vw, 1.0);
  float ice = clamp((uIceMm - 2.0) / 20.0, 0.0, 1.0);
  vec3 light = base * (sunlight * on * max(dot(n, sun), 0.0) * 0.34 + ambient(n, vo));
  light += vec3(0.65, 0.82, 1.0) * ice * 0.14 * ambient(n, 1.0);
  colour = vec4(tame(light), 1.0);
}`;

const BIO_LEAF_V = `${BIO_COMMON}
in vec3 position, place, normal;
in vec4 about;
in vec2 uv;
out vec3 vw, vn, vTint;
out vec2 vb;
out float vo, vseed, vlive, vDensity, vHazard, vSev, vHeightM, vPlc;
void main() {
  vec4 tr = brow(0), size = brow(1), photo = brow(2), sec = brow(3), health = brow(4), pigment = brow(5), phys = brow(6), bark = brow(7), extra = brow(8);
  float tall = tr.w, seed = size.w;
  // Dead snags & fallen blowdown logs carry zero live needles!
  if (tall < 0.5 || pigment.w >= 0.5) { gl_Position = vec4(2.0, 2.0, 2.0, 1.0); return; }
  float live = size.y, rad = size.z, base = tall * (1.0 - live);
  float h = base + about.x * tall * live;
  float s = clamp(h / max(tall, 1.0), 0.0, 1.0);
  float aniso = sectorScale(place.xz, sec);
  float reach = clamp(length(place.xz), 0.0, 1.0);
  float isSpire = (abs(phys.x - 1.0) < 0.5) ? 1.0 : 0.0;
  float spireScale = mix(1.0, mix(1.28, 0.14, pow(clamp(about.x, 0.0, 1.0), 0.85)), isSpire);
  float droop = mix(0.0, -0.16 * rad * (1.0 - about.x), isSpire);
  vec3 p = vec3(
    place.x * rad * aniso * spireScale + photo.z * reach + position.x,
    h + place.y * rad + droop + position.y,
    place.z * rad * aniso * spireScale - photo.w * reach + position.z
  );
  // Subtle shoot flutter in wind gusts.
  float flutter = clamp((uGust - 4.0) / 30.0, 0.0, 1.2) * about.y * 0.14 * step(health.w, 0.25);
  p.x += sin(uTime * 3.8 + seed * 31.0 + about.z) * flutter;
  p.y += cos(uTime * 3.1 + seed * 27.0 + about.z) * flutter * 0.5;
  vw = tr.xyz + bioDeform(p, s, tall, photo, seed, health.w, extra.x);
  vn = normalize(bioRotateDir(normal, health.w, extra.x));
  vb = uv;
  vo = about.w;
  vseed = fract(seed * 73.1 + about.z * 0.37);
  vlive = health.x;
  vDensity = health.x * mix(0.45, 1.0, smoothstep(0.25, 0.85, bark.w)) * mix(0.68, 1.0, smoothstep(0.18, 0.65, phys.y));
  vHazard = health.y;
  vSev = health.z;
  vHeightM = h;
  vPlc = phys.z;
  vTint = pigment.rgb;
  gl_Position = projectionMatrix * viewMatrix * vec4(vw, 1.0);
}`;

const BIO_LEAF_F = `precision highp float;
in vec3 vw, vn, vTint;
in vec2 vb;
in float vo, vseed, vlive, vDensity, vHazard, vSev, vHeightM, vPlc;
layout(location = 0) out vec4 colour;
uniform sampler2D needles, needleFacing;
uniform float uIceMm, uFrost, uScorchH, uFireInt, uSnowSwe;
${LIGHT}
float sieve(vec2 p, float card) { return fract(52.9829 * fract(dot(p + card * vec2(47.0, 17.0), vec2(0.06711, 0.00584)))); }
void main() {
  vec4 c = texture(needles, vb);
  float a = c.a;
  if (a < 0.03 || vseed > vDensity * 1.85 + 0.06) discard;
  vec3 base = c.rgb / max(c.a, 0.02);
  base = base * base * vTint;

  // Authentic biological foliage discoloration by exact core Rust damage agent + xylem PLC cavitation!
  // 31/32 = SPB/MPB red-top fade; 35 = Hemlock Woolly Adelgid silvery-grey fade; 20 = Fire scorch; 41 = Flood chlorosis.
  bool isBeetle = abs(vHazard - 31.0) < 0.5 || abs(vHazard - 32.0) < 0.5;
  bool isHwa = abs(vHazard - 35.0) < 0.5;
  bool isFire = abs(vHazard - 20.0) < 0.5;
  bool isFlood = abs(vHazard - 41.0) < 0.5;
  float fade = smoothstep(0.95, 0.32, vlive + 0.10 * vseed);
  vec3 stressCol = isBeetle
    ? vec3(0.28, 0.085, 0.032) // SPB/MPB red-top brick-rust crown!
    : isHwa
    ? vec3(0.26, 0.29, 0.28)   // HWA silvery-grey woolly hemlock crown!
    : isFire
    ? vec3(0.24, 0.11, 0.030)  // Fire-scorched amber-brown needles!
    : isFlood
    ? vec3(0.22, 0.19, 0.065)  // Anoxic root flood chlorosis yellowing!
    : vec3(0.18, 0.12, 0.048); // Drought / budworm fade
  base = mix(base, stressCol * (0.72 + 0.56 * vseed), clamp(fade + ((isBeetle || isHwa) ? vSev * 0.55 : 0.0), 0.0, 1.0));
  // Hydraulic xylem cavitation stress yellowing (hydraulic_plc > 0.22).
  base = mix(base, vec3(0.21, 0.16, 0.055), smoothstep(0.22, 0.75, vPlc) * 0.52);

  // Direct Van Wagner crown scorch height coloring on lower live branches!
  if (uFireInt > 50.0 && vHeightM < uScorchH) {
    float sc = clamp(1.0 - vHeightM / max(uScorchH, 1.0), 0.0, 1.0);
    base = mix(base, vec3(0.20, 0.085, 0.025), sc * 0.85);
  }
  // Sub-zero hoarfrost, freezing-rain ice glaze, & mountain snowpack dusting on upper boughs
  // (attenuated to zero during active summer wildfire so burning crowns never wear winter snow!).
  float fireMask = 1.0 - clamp(uFireInt / 200.0, 0.0, 1.0);
  float ice = clamp((uIceMm - 2.0) / 18.0, 0.0, 1.0) * fireMask;
  float snowCap = clamp(uSnowSwe / 220.0, 0.0, 0.55) * smoothstep(0.15, 0.75, normalize(vn).y) * fireMask;
  base = mix(base, vec3(0.64, 0.74, 0.84), clamp(uFrost * 0.30 * fireMask + ice * 0.36 + snowCap, 0.0, 0.62));

  vec4 f = texture(needleFacing, vb) / max(c.a, 0.02);
  vec3 n = normalize(vn + (clamp(f.xyz, 0.0, 1.0) * 2.0 - 1.0) * 0.45);
  vec3 v = normalize(eye - vw);
  float on = lit(vw, 1.4);
  float shade = clamp(f.a, 0.0, 1.0);
  float front = max(dot(n, sun), 0.0);
  float through = pow(max(dot(-v, sun), 0.0), 3.0) * 0.70 + 0.25 * max(dot(-n, sun), 0.0);
  vec3 h = normalize(v + sun);
  float shine = pow(max(dot(n, h), 0.0), 22.0) * (0.03 + 0.28 * ice);
  vec3 light = base * (sunlight * on * front * 0.34 + ambient(n, vo) * (0.38 + 0.62 * shade));
  light += base * vec3(1.32, 1.12, 0.48) * sunlight * on * through * 0.28 * shade;
  light += shine * mix(vec3(1.0), vec3(0.75, 0.90, 1.0), ice) * sunlight * on;
  colour = vec4(tame(light), a >= 0.985 ? 1.0 : a * 1.32 + (sieve(gl_FragCoord.xy, vseed * 64.0) - 0.5) * 0.28);
}`;

// The sun's target has a colour buffer, and a draw whose shader leaves it unwritten is refused outright (ANGLE: "active
// draw buffers with missing fragment shader outputs"), which left the stand casting no shadow at all.
const CAST_SOLID = `precision highp float; layout(location = 0) out vec4 colour; void main() { colour = vec4(1.0); }`;
const CAST_LEAF = `precision highp float;
in vec2 vb; in float vseed, vDensity;
layout(location = 0) out vec4 colour;
uniform sampler2D needles;
void main() { if (texture(needles, vb).a < 0.32 || vseed > vDensity * 1.85 + 0.06) discard; colour = vec4(1.0); }`;
const CAST_BROADLEAF = `precision highp float;
in vec2 vb; in float vIsLeaf, vSnag;
layout(location = 0) out vec4 colour;
uniform sampler2D leafTex;
void main() { if (vIsLeaf > 0.001 && (vSnag >= 0.5 || texture(leafTex, vb).a < 0.35)) discard; colour = vec4(1.0); }`;

// The ground's shape is worked out here, from the scenario's slope, aspect and wetness, so that a flat mesh goes to the
// graphics card once. Over 240 m it was 17,700 heights and normals on the main thread at each change of region.
const TERRAIN_V = `precision highp float;
uniform mat4 projectionMatrix, viewMatrix;
uniform vec3 uLand; // slope ratio, aspect in radians, topographic wetness index
in vec3 position;
out vec3 vw, vn;
/* terrainHeight() above, term for term: the trees stand where it says. */
float land(vec2 p) {
  float plane = -uLand.x * dot(p, vec2(sin(uLand.y), -cos(uLand.y)));
  float cove = -(uLand.z - 8.5) * 0.38 * exp(-dot(p, p) / 900.0 * 1.4);
  float micro = 0.28 * sin(p.x * 0.11 + 0.7) * cos(p.y * 0.09 - 0.4) + 0.14 * sin((p.x + p.y) * 0.19);
  return plane + cove + micro;
}
void main() {
  vec2 p = position.xz;
  vw = vec3(p.x, land(p), p.y);
  const float e = 0.5;
  vn = normalize(vec3(land(p - vec2(e, 0.0)) - land(p + vec2(e, 0.0)), 2.0 * e, land(p - vec2(0.0, e)) - land(p + vec2(0.0, e))));
  gl_Position = projectionMatrix * viewMatrix * vec4(vw, 1.0);
}`;

const TERRAIN_F = `precision highp float;
in vec3 vw, vn;
layout(location = 0) out vec4 colour;
uniform float uSoilWet, uDrought, uFireInt, uFrost, uIceMm, uSnowSwe;
uniform sampler2D straw, strawFacing;
${LIGHT}
float fbm(vec2 p) {
  float v = 0.0, a = 0.5;
  for (int i = 0; i < 4; i++) {
    vec2 fl = floor(p), fr = fract(p);
    fr = fr * fr * (3.0 - 2.0 * fr);
    float n00 = hash(fl), n10 = hash(fl + vec2(1.0, 0.0));
    float n01 = hash(fl + vec2(0.0, 1.0)), n11 = hash(fl + vec2(1.0, 1.0));
    v += a * mix(mix(n00, n10, fr.x), mix(n01, n11, fr.x), fr.y);
    p = p * 2.07 + vec2(13.1, 7.7);
    a *= 0.5;
  }
  return v;
}
void main() {
  float n1 = fbm(vw.xz * 0.22);
  float n2 = fbm(vw.xz * 1.15);
  // Blend lush mossy forest duff with dry pine straw according to soil moisture & drought!
  vec3 lush = mix(vec3(0.062, 0.095, 0.036), vec3(0.115, 0.082, 0.044), n1);
  vec3 dry = mix(vec3(0.155, 0.112, 0.062), vec3(0.195, 0.140, 0.075), n2);
  vec3 base = mix(lush, dry, clamp(uDrought * 1.15, 0.0, 1.0));
  // The litter itself is the hero's baked needle tile, laid twice at different angles so the eye finds no pattern and
  // coloured as this stand's duff. Darker soil shows where the drifts thin.
  vec2 p = vw.xz;
  vec2 ta = p / ${TILE.toFixed(2)}, tb = mat2(0.809, 0.588, -0.588, 0.809) * p / ${(TILE * 1.37).toFixed(3)} + 0.37;
  float blend = smoothstep(0.35, 0.65, n2);
  vec4 c = mix(texture(straw, ta), texture(straw, tb), blend), f = mix(texture(strawFacing, ta), texture(strawFacing, tb), blend);
  float cover = max(c.a, 0.02);
  vec3 needle = c.rgb / cover; needle *= needle;
  float thick = smoothstep(0.25, 0.6, n1 * 0.7 + n2 * 0.3 + 0.1);
  base = mix(base * 0.42, needle * base / vec3(0.175, 0.126, 0.068), c.a * mix(0.4, 1.0, thick));
  // Wet soil darkening & rain sheen.
  base *= mix(1.0, 0.56, clamp(uSoilWet, 0.0, 1.0));
  // Wildfire ash bed + glowing surface coal cracks!
  float burned = clamp(uFireInt / 900.0, 0.0, 1.0);
  base = mix(base, vec3(0.024, 0.022, 0.020) * (0.6 + 0.8 * n2), burned * 0.88);
  vec3 m = f.xyz / cover * 2.0 - 1.0;
  vec3 n = normalize(normalize(vn) + vec3(m.x, 0.0, -m.y) * 0.55 * c.a);
  float front = max(dot(n, sun), 0.0);
  // Aspect-modulated mountain snowpack SWE + Polar Vortex frost (melts first on sunlit south slopes; ash wins in fire year).
  float aspectRetain = clamp(1.18 - 0.55 * front, 0.55, 1.25);
  float sweCover = clamp((uSnowSwe / 150.0) * aspectRetain, 0.0, 0.92) * (1.0 - burned);
  float snow = clamp(max(sweCover, (uFrost * 0.68 + (uIceMm / 35.0) * 0.35) * (1.0 - burned)), 0.0, 0.92);
  base = mix(base, vec3(0.68, 0.75, 0.84), snow * smoothstep(0.24, 0.66, n1 + sweCover * 0.35));

  float on = lit(vw, 0.08);
  vec3 v = normalize(eye - vw);
  vec3 h = normalize(v + sun);
  float wetnessSpec = pow(max(dot(n, h), 0.0), 28.0) * clamp(uSoilWet * 0.25 + uIceMm * 0.02 + snow * 0.18, 0.0, 0.50);
  vec3 light = base * (sunlight * on * front * 0.34 + ambient(n, 0.88 * mix(0.6, 1.0, f.a / cover)));
  light += vec3(0.85, 0.92, 1.0) * wetnessSpec * sunlight * on;
  if (uFireInt > 180.0) {
    float coals = smoothstep(0.66, 0.86, n2) * clamp(uFireInt / 1600.0, 0.0, 1.0);
    light += vec3(2.2, 0.52, 0.06) * coals;
  }
  // Past the stand the ground runs on into the haze, as land does, so it shows no edge against the sky.
  colour = vec4(tame(mix(light, air(normalize(vw - eye)), ${FADE})), 1.0);
}`;

const FLOOD_V = `precision highp float;
uniform mat4 projectionMatrix, viewMatrix;
uniform float uWaterY, uTime, uGust;
in vec3 position;
out vec3 vw;
void main() {
  float wave = (0.015 + 0.025 * clamp(uGust / 35.0, 0.0, 1.0))
    * (sin(position.x * 0.65 + uTime * 2.2) + cos(position.z * 0.75 - uTime * 1.9));
  vw = vec3(position.x, uWaterY + wave, position.z);
  gl_Position = projectionMatrix * viewMatrix * vec4(vw, 1.0);
}`;

const FLOOD_F = `precision highp float;
in vec3 vw;
layout(location = 0) out vec4 colour;
uniform float uTime, uFloodAlpha;
${LIGHT}
void main() {
  if (uFloodAlpha < 0.01) discard;
  vec3 n = normalize(vec3(
    0.04 * cos(vw.x * 1.4 + uTime * 2.5),
    1.0,
    0.04 * sin(vw.z * 1.5 - uTime * 2.1)
  ));
  vec3 v = normalize(eye - vw);
  float fresnel = pow(1.0 - max(dot(n, v), 0.0), 3.2);
  vec3 refl = air(reflect(-v, n)) * 0.55;
  vec3 murky = vec3(0.042, 0.058, 0.048);
  vec3 h = normalize(v + sun);
  float glint = pow(max(dot(n, h), 0.0), 64.0) * lit(vw, 0.1) * 0.65;
  vec3 light = mix(murky * ambient(n, 1.0), refl, clamp(0.28 + 0.65 * fresnel, 0.0, 0.94)) + sunlight * glint;
  colour = vec4(tame(light), clamp(uFloodAlpha * (0.68 + 0.25 * fresnel), 0.0, 0.92) * (1.0 - ${FADE}));
}`;

const BROADLEAF_V = `${BIO_COMMON}
in vec3 position, normal;
in vec4 tint;
in vec2 uv;
out vec3 vw, vn, vCol;
out vec2 vb;
out float vo, vlive, vHazard, vSev, vIsLeaf, vIsPioneer, vHeightM, vSnag, vPlc;
void main() {
  vec4 tr = brow(0), size = brow(1), photo = brow(2), sec = brow(3), health = brow(4), pigment = brow(5), phys = brow(6), extra = brow(8);
  float tall = tr.w, seed = size.w;
  if (tall < 0.5) { gl_Position = vec4(2.0, 2.0, 2.0, 1.0); return; }
  // CrownForm 3 = SlenderPioneer (quaking aspen): narrow upright crown + white lenticel bark!
  float isPioneer = (abs(phys.x - 3.0) < 0.5) ? 1.0 : 0.0;
  float scaleY = (tall / 16.0) * mix(1.0, 1.06, isPioneer);
  float scaleXZ = (size.z / 3.4) * mix(1.0, 0.68, isPioneer) * sectorScale(position.xz, sec);
  float s = clamp(position.y / 16.0, 0.0, 1.0);
  float reach = clamp(length(position.xz) / 3.4, 0.0, 1.0);
  vec3 p = vec3(
    position.x * scaleXZ + photo.z * reach,
    position.y * scaleY,
    position.z * scaleXZ - photo.w * reach
  );
  vw = tr.xyz + bioDeform(p, s, tall, photo, seed, health.w, extra.x);
  vn = normalize(bioRotateDir(normal, health.w, extra.x));
  vb = uv;
  vCol = tint.rgb * pigment.rgb;
  vo = tint.a;
  vlive = health.x;
  vHazard = health.y;
  vSev = health.z;
  vIsLeaf = uv.x + uv.y;
  vIsPioneer = isPioneer;
  vHeightM = position.y * scaleY;
  vSnag = pigment.w;
  vPlc = phys.z;
  gl_Position = projectionMatrix * viewMatrix * vec4(vw, 1.0);
}`;

const BROADLEAF_F = `precision highp float;
in vec3 vw, vn, vCol;
in vec2 vb;
in float vo, vlive, vHazard, vSev, vIsLeaf, vIsPioneer, vHeightM, vSnag, vPlc;
layout(location = 0) out vec4 colour;
uniform sampler2D leafTex;
uniform float uIceMm, uFrost, uSnowSwe, uScorchH, uFireInt;
${LIGHT}
void main() {
  vec3 base = vCol;
  float a = 1.0;
  float fireMask = 1.0 - clamp(uFireInt / 200.0, 0.0, 1.0);
  if (vIsLeaf > 0.001) {
    if (vSnag >= 0.5) discard;
    vec4 tex = texture(leafTex, vb);
    if (tex.a < 0.35) discard;
    a = tex.a;
    bool isFlood = abs(vHazard - 41.0) < 0.5;
    bool isFire = abs(vHazard - 20.0) < 0.5;
    float fade = smoothstep(0.92, 0.28, vlive);
    vec3 stress = isFire
      ? vec3(0.24, 0.11, 0.032)
      : isFlood
      ? vec3(0.26, 0.22, 0.06)
      : vec3(0.24, 0.14, 0.045);
    base = mix(base, stress, fade);
    base = mix(base, vec3(0.24, 0.18, 0.055), smoothstep(0.22, 0.75, vPlc) * 0.50);
    if (uFireInt > 50.0 && vHeightM < uScorchH) {
      float sc = clamp(1.0 - vHeightM / max(uScorchH, 1.0), 0.0, 1.0);
      base = mix(base, vec3(0.20, 0.085, 0.025), sc * 0.85);
    }
    float ice = clamp((uIceMm - 2.0) / 18.0, 0.0, 1.0) * fireMask;
    float snowCap = clamp(uSnowSwe / 240.0, 0.0, 0.45) * smoothstep(0.2, 0.8, normalize(vn).y) * fireMask;
    base = mix(base, vec3(0.66, 0.75, 0.85), clamp(uFrost * 0.28 * fireMask + ice * 0.32 + snowCap, 0.0, 0.55));
  } else {
    if (vIsPioneer > 0.5) {
      // Authentic chalk-white quaking aspen bark!
      base = vec3(0.68, 0.67, 0.63);
    }
    if (vSnag > 2.5) {
      base = vec3(0.020, 0.018, 0.018);
    } else if (vSnag > 0.5) {
      base = vec3(0.24, 0.23, 0.21);
    }
    if (uFireInt > 10.0 && vHeightM < uScorchH * 0.75) {
      float charAmt = 1.0 - smoothstep(max(uScorchH * 0.25, 0.5), max(uScorchH * 0.75, 1.5), vHeightM);
      base = mix(base, vec3(0.018, 0.016, 0.016), clamp(charAmt * 0.85, 0.0, 0.92));
    }
  }
  vec3 n = normalize(vn);
  float on = lit(vw, 1.1);
  vec3 light = base * (sunlight * on * max(dot(n, sun), 0.0) * 0.34 + ambient(n, vo));
  colour = vec4(tame(light), a);
}`;

const VEC_V = `precision highp float;
uniform mat4 projectionMatrix, viewMatrix;
in vec3 position;
void main() { gl_Position = projectionMatrix * viewMatrix * vec4(position, 1.0); }`;

const VEC_F = `precision highp float;
layout(location = 0) out vec4 colour;
void main() {
  // Tame HDR golden-amber into Studio's finish() pipeline so vectors glow warm gold instead of clipping white.
  vec3 col = vec3(2.4, 1.55, 0.35);
  colour = vec4(col / (1.0 + max(col.r, max(col.g, col.b))), 0.92);
}`;

const HALO_F = `precision highp float;
layout(location = 0) out vec4 colour;
void main() {
  // Tame HDR emerald-gold selection beacon into Studio's finish() pipeline.
  vec3 col = vec3(0.55, 2.35, 1.45);
  colour = vec4(col / (1.0 + max(col.r, max(col.g, col.b))), 0.94);
}`;

const PARTICLES_V = `precision highp float;
uniform mat4 projectionMatrix, viewMatrix;
uniform float uTime, uMode, uWindAz, uGust;
uniform vec3 uPlane;
in vec3 position;
in float seed;
out float vAlpha;
void main() {
  if (uMode < 0.5) { gl_Position = vec4(2.0, 2.0, 2.0, 1.0); return; }
  vec3 p = position;
  float windTo = uWindAz + 3.14159;
  vec2 wd = vec2(sin(windTo), -cos(windTo));
  if (uMode < 1.5) {
    // Rising wildfire embers & ash sparks!
    float cycle = fract(seed + uTime * 0.16);
    p.y = cycle * 24.0;
    p.xz += wd * (cycle * (4.0 + uGust * 0.25)) + vec2(sin(uTime * 2.4 + seed * 31.0), cos(uTime * 2.1 + seed * 19.0)) * 1.4;
    vAlpha = sin(cycle * 3.14159);
  } else {
    // Falling rain streaks or snow flurries!
    float speed = (uMode < 2.5) ? 0.85 : 0.22;
    float cycle = fract(seed - uTime * speed);
    p.y = cycle * 34.0;
    p.xz += wd * ((1.0 - cycle) * clamp(uGust * 0.35, 0.5, 12.0));
    vAlpha = 0.75 * sin(cycle * 3.14159);
  }
  // Heights are above the stand's sloping ground, not the world's level.
  p.y += uPlane.z - dot(p.xz, uPlane.xy);
  gl_Position = projectionMatrix * viewMatrix * vec4(p, 1.0);
  gl_PointSize = (uMode < 1.5) ? 5.5 : (uMode < 2.5 ? 3.0 : 4.2);
}`;

const PARTICLES_F = `precision highp float;
uniform float uMode;
in float vAlpha;
layout(location = 0) out vec4 colour;
void main() {
  vec2 d = gl_PointCoord - 0.5;
  if (dot(d, d) > 0.25) discard;
  vec3 col = (uMode < 1.5)
    ? vec3(2.6, 0.95, 0.16)  // Glowing fire embers
    : (uMode < 2.5)
    ? vec3(0.34, 0.40, 0.46) // Rain drops
    : vec3(0.95, 1.0, 1.08); // Snow / ice pellets
  // The main picture holds light squeezed by tame(), which finish() undoes. Raw light near 1 came out as white.
  colour = vec4(col / (1.0 + max(col.r, max(col.g, col.b))), vAlpha * 0.85);
}`;

/** Build a merged broadleaf geometry (wood + leaf cards) from `gum.ts` space colonization. */
async function buildBroadleafGeometry(seed: number): Promise<BufferGeometry> {
  const grown = await pace(growBroadleaf(seed % 2 === 0 ? oak : sweetgum(false), seed));
  const p: number[] = [];
  const n: number[] = [];
  const c: number[] = [];
  const uv: number[] = [];
  const idx: number[] = [];
  const pushV = (v: Vector3, nor: Vector3, tint: [number, number, number], light: number, u0: number, v0: number) => {
    p.push(v.x, v.y, v.z);
    n.push(nor.x, nor.y, nor.z);
    c.push(tint[0], tint[1], tint[2], light);
    uv.push(u0, v0);
    return p.length / 3 - 1;
  };
  const barkCol: [number, number, number] = [0.16, 0.13, 0.10];
  for (const w of grown.wood) {
    const dir = w.b.clone().sub(w.a);
    const len = dir.length();
    if (len < 1e-4) continue;
    dir.divideScalar(len);
    const up = Math.abs(dir.y) < 0.9 ? new Vector3(0, 1, 0) : new Vector3(1, 0, 0);
    const ax = new Vector3().crossVectors(dir, up).normalize();
    const az = new Vector3().crossVectors(dir, ax).normalize();
    const sides = 5;
    const base = p.length / 3;
    for (let k = 0; k < sides; k++) {
      const ang = (k / sides) * Math.PI * 2;
      const nr = ax.clone().multiplyScalar(Math.cos(ang)).addScaledVector(az, Math.sin(ang));
      pushV(w.a.clone().addScaledVector(nr, w.ra), nr, barkCol, w.light, 0, 0);
      pushV(w.b.clone().addScaledVector(nr, w.rb), nr, barkCol, w.light, 0, 0);
    }
    for (let k = 0; k < sides; k++) {
      const k2 = (k + 1) % sides;
      const a0 = base + k * 2, b0 = base + k * 2 + 1;
      const a1 = base + k2 * 2, b1 = base + k2 * 2 + 1;
      idx.push(a0, b0, a1, a1, b0, b1);
    }
  }
  for (const tw of grown.twigs) {
    const dir = tw.dir.clone().normalize();
    const up = Math.abs(dir.y) < 0.9 ? new Vector3(0, 1, 0) : new Vector3(1, 0, 0);
    const x = new Vector3().crossVectors(dir, up).normalize();
    const face = new Vector3().crossVectors(x, dir).normalize();
    const half = tw.size * 0.55;
    // Sample cell 1 ("oak") of the 3-cell horizontal leaf sprite sheet emitted by `gum.ts:leafPicture()`.
    const u0 = 1 / 3 + 0.015;
    const u1 = 2 / 3 - 0.015;
    const i0 = pushV(tw.at.clone().addScaledVector(x, -half), face, tw.tint, tw.light, u0, 0.04);
    const i1 = pushV(tw.at.clone().addScaledVector(x, half), face, tw.tint, tw.light, u1, 0.04);
    const i2 = pushV(tw.at.clone().addScaledVector(x, half).addScaledVector(dir, tw.size), face, tw.tint, tw.light, u1, 0.96);
    const i3 = pushV(tw.at.clone().addScaledVector(x, -half).addScaledVector(dir, tw.size), face, tw.tint, tw.light, u0, 0.96);
    idx.push(i0, i1, i2, i0, i2, i3);
  }
  const g = new BufferGeometry();
  g.setAttribute("position", new BufferAttribute(new Float32Array(p), 3));
  g.setAttribute("normal", new BufferAttribute(new Float32Array(n), 3));
  g.setAttribute("tint", new BufferAttribute(new Float32Array(c), 4));
  g.setAttribute("uv", new BufferAttribute(new Float32Array(uv), 2));
  g.setIndex(idx);
  return g;
}

export class BiophysicalForestScene {
  readonly scene = new Scene();
  readonly casters = new Scene();
  readonly studio: Studio;
  readonly camera: PerspectiveCamera;
  private readonly stateData = new Float32Array(MAX_TREES * STATE_ROWS * 4);
  private readonly stateTex: DataTexture;
  private readonly sharedUniforms: Record<string, { value: unknown }>;
  private readonly terrainMesh: Mesh;
  private readonly floodMesh: Mesh;
  private readonly coniferIndices: InstancedBufferAttribute[] = [];
  private readonly coniferMeshes: Mesh[] = [];
  private readonly broadleafAttr: InstancedBufferAttribute;
  private readonly broadleafMeshes: Mesh[] = [];
  private readonly vectorPos: Float32Array;
  private readonly vectorGeo: BufferGeometry;
  private readonly vectorMesh: Mesh;
  private readonly haloPos: Float32Array;
  private readonly haloGeo: BufferGeometry;
  private readonly haloMesh: Mesh;
  private readonly gone: { dispose(): void }[] = [];
  private currentScenario: BioScenario | null = null;
  private currentFrame: BioFrame | null = null;
  private lastMortality = new Map<number, TreeMortalityVisual>();
  private selectedTreeId: number | null = null;
  private standTall = 20;

  static async create(renderer: WebGLRenderer): Promise<BiophysicalForestScene> {
    const studio = new Studio(
      renderer,
      {
        sun: new Vector3(0.35, 0.72, 0.6),
        sunlight: new Vector3(16.5, 13.0, 9.2),
        skylight: new Vector3(0.45, 0.56, 0.68),
        earthlight: new Vector3(0.24, 0.18, 0.11),
        mist: 0.0055 * THIN,
        mistHigh: 16,
        exposure: 1.05,
        hilly: 0,
      },
      { shade: 1024, steps: 20, share: 0.5 },
    );
    const needles = await pace(bakingNeedles(renderer, 192));
    const bark = await pace(bakingBark(renderer, 192));
    await breathe();
    const pineShape = await pace(growPine(17, 1));
    await breathe();
    const broadleafGeo = await buildBroadleafGeometry(23);
    const leafTex = leafPicture();
    await pace(strawReady(), 12, soon);
    const straw = straws(renderer, 512);
    await breathe();
    const forest = new BiophysicalForestScene(studio, needles, bark, pineShape, broadleafGeo, leafTex, straw);
    // As the other scenes do: the driver builds every program in the background and the shapes go to the graphics card
    // a few at a time. The first picture did all of it at once, a quarter of a second on a slowed phone.
    await studio.warm(forest.scene, forest.camera, forest.casters);
    return forest;
  }

  private constructor(
    studio: Studio,
    needles: { colour: unknown; facing: unknown; dispose(): void },
    bark: { colour: unknown; facing: unknown; dispose(): void },
    pineShape: { wood: BufferGeometry; leaf: BufferGeometry },
    broadleafGeo: BufferGeometry,
    leafTex: { dispose(): void },
    straw: ReturnType<typeof straws>,
  ) {
    this.studio = studio;
    this.camera = new PerspectiveCamera(46, 16 / 9, 0.3, 260);
    this.scene.add(studio.sky());

    this.stateTex = new DataTexture(this.stateData, MAX_TREES, STATE_ROWS, RGBAFormat, FloatType);
    this.stateTex.minFilter = this.stateTex.magFilter = NearestFilter;
    this.stateTex.needsUpdate = true;

    this.sharedUniforms = {
      ...studio.uniforms,
      bioState: { value: this.stateTex },
      needles: { value: needles.colour },
      needleFacing: { value: needles.facing },
      barkColour: { value: bark.colour },
      barkFacing: { value: bark.facing },
      leafTex: { value: leafTex },
      uTime: { value: 0 },
      uGust: { value: 12 },
      uWindAz: { value: 3.14 },
      uScorchH: { value: 0 },
      uFireInt: { value: 0 },
      uIceMm: { value: 0 },
      uFrost: { value: 0 },
      uSnowSwe: { value: 0 },
      uSoilWet: { value: 0.4 },
      uDrought: { value: 0.2 },
      uWaterY: { value: -20 },
      uFloodAlpha: { value: 0 },
      uMode: { value: 0 },
      uPlane: { value: new Vector3() },
      uLand: { value: new Vector3() },
      straw: { value: straw.textures[0] },
      strawFacing: { value: straw.textures[1] },
    };
    this.gone.push(studio, this.stateTex, needles, bark, pineShape.wood, pineShape.leaf, broadleafGeo, leafTex, straw);

    const makeMat = (vs: string, fs: string, side: typeof FrontSide | typeof DoubleSide = FrontSide, alpha = false) => {
      const m = new RawShaderMaterial({
        glslVersion: GLSL3,
        uniforms: this.sharedUniforms,
        vertexShader: vs,
        fragmentShader: fs,
        side,
        blending: alpha ? NormalBlending : NoBlending,
        transparent: alpha,
        depthWrite: !alpha,
      });
      this.gone.push(m);
      return m;
    };

    // 1. Sloped USGS-3DEP-style terrain mesh (LAND metres square, a vertex every 1.8 m).
    const terrainGeo = new PlaneGeometry(LAND, LAND, 132, 132).rotateX(-Math.PI / 2);
    this.gone.push(terrainGeo);
    this.terrainMesh = new Mesh(terrainGeo, makeMat(TERRAIN_V, TERRAIN_F, FrontSide));
    this.terrainMesh.frustumCulled = false;
    this.terrainMesh.renderOrder = 1;
    this.scene.add(this.terrainMesh);

    // 2. Animated reflective bottomland floodwater plane.
    const floodGeo = new PlaneGeometry(LAND, LAND, 48, 48).rotateX(-Math.PI / 2);
    this.gone.push(floodGeo);
    this.floodMesh = new Mesh(floodGeo, makeMat(FLOOD_V, FLOOD_F, DoubleSide, true));
    this.floodMesh.frustumCulled = false;
    this.floodMesh.renderOrder = 6;
    this.scene.add(this.floodMesh);

    // 3. Instanced photorealistic conifer trunks, branches, and needle shoots.
    const trunkGeo = trunk(10, 18);
    this.gone.push(trunkGeo);
    const trunkMat = makeMat(BIO_TRUNK_V, BIO_TRUNK_F);
    const trunkCast = makeMat(BIO_TRUNK_V, CAST_SOLID);
    const woodMat = makeMat(BIO_WOOD_V, BIO_WOOD_F);
    const woodCast = makeMat(BIO_WOOD_V, CAST_SOLID);
    const leafMat = makeMat(BIO_LEAF_V, BIO_LEAF_F, DoubleSide);
    leafMat.alphaToCoverage = true;
    const leafCast = makeMat(BIO_LEAF_V, CAST_LEAF, DoubleSide);

    for (const [src, vis, cast, order] of [
      [trunkGeo, trunkMat, trunkCast, 2],
      [pineShape.wood, woodMat, woodCast, 3],
      [pineShape.leaf, leafMat, leafCast, 4],
    ] as const) {
      const ig = new InstancedBufferGeometry();
      ig.index = src.index;
      for (const [k, attr] of Object.entries(src.attributes)) ig.setAttribute(k, attr);
      const treeAttr = new InstancedBufferAttribute(new Float32Array(MAX_TREES), 1);
      ig.setAttribute("tree", treeAttr);
      ig.instanceCount = 0;
      this.coniferIndices.push(treeAttr);
      this.gone.push(ig);
      for (const [target, mat] of [[this.scene, vis], [this.casters, cast]] as const) {
        const mesh = new Mesh(ig, mat);
        mesh.frustumCulled = false;
        mesh.renderOrder = order;
        target.add(mesh);
        this.coniferMeshes.push(mesh);
      }
    }

    // 4. Instanced space-colonized broadleaf crowns.
    const bg = new InstancedBufferGeometry();
    bg.index = broadleafGeo.index;
    for (const [k, attr] of Object.entries(broadleafGeo.attributes)) bg.setAttribute(k, attr);
    this.broadleafAttr = new InstancedBufferAttribute(new Float32Array(MAX_TREES), 1);
    bg.setAttribute("tree", this.broadleafAttr);
    bg.instanceCount = 0;
    this.gone.push(bg);
    const bVis = makeMat(BROADLEAF_V, BROADLEAF_F, DoubleSide);
    bVis.alphaToCoverage = true;
    const bCast = makeMat(BROADLEAF_V, CAST_BROADLEAF, DoubleSide);
    for (const [target, mat] of [[this.scene, bVis], [this.casters, bCast]] as const) {
      const mesh = new Mesh(bg, mat);
      mesh.frustumCulled = false;
      mesh.renderOrder = 3;
      target.add(mesh);
      this.broadleafMeshes.push(mesh);
    }

    // 5. Atmospheric hazard particles (wildfire embers, hurricane rain, or polar vortex snow).
    const pCount = 420;
    const u = rng(901);
    const pPos = new Float32Array(pCount * 3);
    const pSeed = new Float32Array(pCount);
    for (let i = 0; i < pCount; i++) {
      pPos[i * 3] = (u() - 0.5) * 56;
      pPos[i * 3 + 1] = u() * 28;
      pPos[i * 3 + 2] = (u() - 0.5) * 56;
      pSeed[i] = u();
    }
    const pGeo = new BufferGeometry();
    pGeo.setAttribute("position", new BufferAttribute(pPos, 3));
    pGeo.setAttribute("seed", new BufferAttribute(pSeed, 1));
    this.gone.push(pGeo);
    const pMat = new RawShaderMaterial({
      glslVersion: GLSL3,
      uniforms: this.sharedUniforms,
      vertexShader: PARTICLES_V,
      fragmentShader: PARTICLES_F,
      transparent: true,
      depthWrite: false,
      blending: NormalBlending,
    });
    this.gone.push(pMat);
    const pts = new Points(pGeo, pMat);
    pts.frustumCulled = false;
    pts.renderOrder = 7;
    this.scene.add(pts);

    // 6. Toggleable 3D phototropism light-foraging arrow overlay (crossed horizontal+vertical 3D arrows in HDR gold!).
    // 15 vertices (5 triangles: horizontal shaft+head + vertical fin shaft+head) per tree, floating cleanly above crowns.
    this.vectorPos = new Float32Array(MAX_TREES * 15 * 3);
    this.vectorGeo = new BufferGeometry();
    this.vectorGeo.setAttribute("position", new BufferAttribute(this.vectorPos, 3));
    this.vectorGeo.setDrawRange(0, 0);
    const vMat = new RawShaderMaterial({
      glslVersion: GLSL3,
      vertexShader: VEC_V,
      fragmentShader: VEC_F,
      side: DoubleSide,
      transparent: true,
      depthWrite: false,
      blending: NormalBlending,
    });
    this.vectorMesh = new Mesh(this.vectorGeo, vMat);
    this.vectorMesh.frustumCulled = false;
    this.vectorMesh.visible = false;
    this.vectorMesh.renderOrder = 8;
    this.scene.add(this.vectorMesh);
    this.gone.push(this.vectorGeo, vMat);

    // 7. 3D glowing selection beacon (24-segment slope-hugging ground ring + apex diamond = 52 triangles = 156 verts).
    this.haloPos = new Float32Array(156 * 3);
    this.haloGeo = new BufferGeometry();
    this.haloGeo.setAttribute("position", new BufferAttribute(this.haloPos, 3));
    this.haloGeo.setDrawRange(0, 0);
    const hMat = new RawShaderMaterial({
      glslVersion: GLSL3,
      vertexShader: VEC_V,
      fragmentShader: HALO_F,
      side: DoubleSide,
      transparent: true,
      depthWrite: false,
      blending: NormalBlending,
    });
    this.haloMesh = new Mesh(this.haloGeo, hMat);
    this.haloMesh.frustumCulled = false;
    this.haloMesh.visible = false;
    this.haloMesh.renderOrder = 9;
    this.scene.add(this.haloMesh);
    this.gone.push(this.haloGeo, hMat);
  }

  /** Show or hide the luminous 3D phototropism crown-foraging vector overlay. */
  setShowVectors(show: boolean) {
    this.vectorMesh.visible = show;
  }

  /** Highlight one inspected tree (standing, leaning, snag, or fallen log) with a 3D terrain ring + apex marker. */
  setSelectedTree(recId: number | null) {
    this.selectedTreeId = recId;
    this.updateHalo();
  }

  private updateHalo() {
    const sc = this.currentScenario;
    const fr = this.currentFrame;
    const id = this.selectedTreeId;
    if (!sc || !fr || id === null) {
      this.haloMesh.visible = false;
      this.haloGeo.setDrawRange(0, 0);
      return;
    }
    const t = fr.trees.find((row) => row[0] === id);
    if (!t) {
      this.haloMesh.visible = false;
      this.haloGeo.setDrawRange(0, 0);
      return;
    }
    const [, , x, yNorth, , ht, , crownR, leanRad, leanAz] = t;
    const z = -yNorth;
    const mort = this.lastMortality.get(id);
    const fallAngle = mort?.fallAngle ?? 0;
    const fallDir = mort?.fallDirRad ?? ((fr.wind_az_deg * Math.PI) / 180 + Math.PI);
    const rInner = clamp(crownR * 0.55, 1.1, 2.8);
    const rOuter = rInner + 0.34;
    let verts = 0;
    const pushTri = (ax: number, ay: number, az: number, bx: number, by: number, bz: number, cx: number, cy: number, cz: number) => {
      const at = verts * 3;
      this.haloPos[at] = ax;
      this.haloPos[at + 1] = ay;
      this.haloPos[at + 2] = az;
      this.haloPos[at + 3] = bx;
      this.haloPos[at + 4] = by;
      this.haloPos[at + 5] = bz;
      this.haloPos[at + 6] = cx;
      this.haloPos[at + 7] = cy;
      this.haloPos[at + 8] = cz;
      verts += 3;
    };
    // Slope-hugging ground ring centered on the tree's root collar.
    const segs = 24;
    for (let k = 0; k < segs; k++) {
      const a0 = (k / segs) * Math.PI * 2;
      const a1 = ((k + 1) / segs) * Math.PI * 2;
      const ix0 = x + Math.cos(a0) * rInner, iz0 = z + Math.sin(a0) * rInner;
      const ox0 = x + Math.cos(a0) * rOuter, oz0 = z + Math.sin(a0) * rOuter;
      const ix1 = x + Math.cos(a1) * rInner, iz1 = z + Math.sin(a1) * rInner;
      const ox1 = x + Math.cos(a1) * rOuter, oz1 = z + Math.sin(a1) * rOuter;
      const iy0 = terrainHeight(ix0, iz0, sc.slope_ratio, sc.aspect_deg, sc.twi) + 0.16;
      const oy0 = terrainHeight(ox0, oz0, sc.slope_ratio, sc.aspect_deg, sc.twi) + 0.16;
      const iy1 = terrainHeight(ix1, iz1, sc.slope_ratio, sc.aspect_deg, sc.twi) + 0.16;
      const oy1 = terrainHeight(ox1, oz1, sc.slope_ratio, sc.aspect_deg, sc.twi) + 0.16;
      pushTri(ix0, iy0, iz0, ox0, oy0, oz0, ox1, oy1, oz1);
      pushTri(ix0, iy0, iz0, ox1, oy1, oz1, ix1, iy1, iz1);
    }
    // Crossed floating diamond beacon above the crown apex (or midpoint of a fallen blowdown log).
    let bx = x;
    let by = terrainHeight(x, z, sc.slope_ratio, sc.aspect_deg, sc.twi) + ht + 1.5;
    let bz = z;
    if (fallAngle > 0.25) {
      bx = x + Math.sin(fallDir) * Math.sin(fallAngle) * ht * 0.5;
      bz = z - Math.cos(fallDir) * Math.sin(fallAngle) * ht * 0.5;
      by = terrainHeight(bx, bz, sc.slope_ratio, sc.aspect_deg, sc.twi) + 2.2;
    } else {
      bx = x + Math.sin(leanAz) * ht * Math.sin(leanRad);
      bz = z - Math.cos(leanAz) * ht * Math.sin(leanRad);
    }
    const w = 0.68;
    const h = 1.15;
    // Two crossed vertical diamond planes so the marker reads crisply from every azimuth.
    pushTri(bx - w, by, bz, bx + w, by, bz, bx, by + h, bz);
    pushTri(bx - w, by, bz, bx + w, by, bz, bx, by - h, bz);
    pushTri(bx, by, bz - w, bx, by, bz + w, bx, by + h, bz);
    pushTri(bx, by, bz - w, bx, by, bz + w, bx, by - h, bz);

    (this.haloGeo.getAttribute("position") as BufferAttribute).needsUpdate = true;
    this.haloGeo.setDrawRange(0, verts);
    this.haloMesh.visible = true;
  }

  /** Pick the nearest tree (standing, leaning, snag, or fallen blowdown log) to NDC coordinates `[-1, 1]`. */
  pickTree(ndcX: number, ndcY: number): number | null {
    const sc = this.currentScenario;
    const fr = this.currentFrame;
    if (!sc || !fr) return null;
    this.camera.updateMatrixWorld();
    const p = new Vector3();
    let bestId: number | null = null;
    let bestScore = Infinity;
    for (const t of fr.trees) {
      const [recId, , x, yNorth, , ht, , , leanRad, leanAz] = t;
      const z = -yNorth;
      const gy = terrainHeight(x, z, sc.slope_ratio, sc.aspect_deg, sc.twi);
      const mort = this.lastMortality.get(recId);
      const fallAngle = mort?.fallAngle ?? 0;
      const fallDir = mort?.fallDirRad ?? ((fr.wind_az_deg * Math.PI) / 180 + Math.PI);
      if (fallAngle > 0.25) {
        const fx = Math.sin(fallDir) * Math.sin(fallAngle) * ht;
        const fz = -Math.cos(fallDir) * Math.sin(fallAngle) * ht;
        const fy = Math.cos(fallAngle) * ht;
        for (const frac of [0.2, 0.5, 0.8]) {
          p.set(x + fx * frac, gy + fy * frac, z + fz * frac).project(this.camera);
          if (p.z < -1 || p.z > 1) continue;
          const d2 = (p.x - ndcX) ** 2 + (p.y - ndcY) ** 2;
          if (d2 < 0.015 && d2 + p.z * 0.0005 < bestScore) {
            bestScore = d2 + p.z * 0.0005;
            bestId = recId;
          }
        }
      } else {
        const leanDx = Math.sin(leanAz) * ht * Math.sin(leanRad) * 0.6;
        const leanDz = -Math.cos(leanAz) * ht * Math.sin(leanRad) * 0.6;
        for (const frac of [0.25, 0.55, 0.85]) {
          p.set(x + leanDx * frac, gy + ht * frac, z + leanDz * frac).project(this.camera);
          if (p.z < -1 || p.z > 1) continue;
          const d2 = (p.x - ndcX) ** 2 + (p.y - ndcY) ** 2;
          if (d2 < 0.015 && d2 + p.z * 0.0005 < bestScore) {
            bestScore = d2 + p.z * 0.0005;
            bestId = recId;
          }
        }
      }
    }
    return bestId;
  }

  /** Upload a core Rust scenario + frame into the terrain geometry, tree DataTexture, atmosphere, and shadow map. */
  applyFrame(scenario: BioScenario, frame: BioFrame) {
    const scenarioChanged = this.currentScenario?.id !== scenario.id;
    this.currentScenario = scenario;
    this.currentFrame = frame;

    // 1. The 3DEP-style ground takes the scenario's slope, aspect and wetness; TERRAIN_V shapes it.
    if (scenarioChanged) {
      (this.sharedUniforms.uLand!.value as Vector3).set(scenario.slope_ratio, (scenario.aspect_deg * Math.PI) / 180, scenario.twi);
    }

    // 2. Pack every tree's exact core Rust geometry, 3D phototropism, and hazard state into `bioState`.
    const conifers: number[] = [];
    const broadleaves: number[] = [];
    const write = (idx: number, row: number, x: number, y: number, z: number, w: number) => {
      const at = (row * MAX_TREES + idx) * 4;
      this.stateData[at] = x;
      this.stateData[at + 1] = y;
      this.stateData[at + 2] = z;
      this.stateData[at + 3] = w;
    };

    const count = Math.min(frame.trees.length, MAX_TREES);
    const mortality = resolveMortalityVisuals(scenario, frame);
    this.lastMortality = mortality;
    let minGround = Infinity;
    let maxHeight = 18;
    let vecVerts = 0;
    for (let i = 0; i < count; i++) {
      const t = frame.trees[i]!;
      const [
        recId, spcd, x, yNorth, dbh, ht, crFrac, crownR, leanRad, leanAz, offX, offY,
        health, hazard, sev, , sN, sE, sS, sW,
      ] = t;
      const crownForm = t[20] ?? (speciesMeta(spcd).broadleaf ? 2 : 0);
      const nscReserve = t[21] ?? 0.8;
      const hydraulicPlc = t[22] ?? 0;
      const compWood = t[23] ?? 0;
      const z = -yNorth; // +North -> -Z in Three.js
      const gy = terrainHeight(x, z, scenario.slope_ratio, scenario.aspect_deg, scenario.twi);
      if (gy < minGround) minGround = gy;
      if (ht > maxHeight) maxHeight = ht;
      const meta = speciesMeta(spcd);
      const seed = ((recId * 2654435761) >>> 0) / 0xffffffff;
      const sevF = sev / 255;
      const mort = mortality.get(recId) ?? {
        snagMode: 0 as SnagMode,
        fallAngle: 0,
        fallDirRad: (frame.wind_az_deg * Math.PI) / 180 + Math.PI,
        survivalFrac: 1,
      };
      const [branchOffX, branchOffY] = branchOnlyOffset(ht, crFrac, crownR, leanRad, leanAz, offX, offY);

      write(i, 0, x, gy - 0.12, z, ht);
      write(i, 1, dbh, crFrac, crownR, seed);
      write(i, 2, leanRad, leanAz, branchOffX, branchOffY);
      write(i, 3, sN, sE, sS, sW);
      write(i, 4, health, hazard, sevF, mort.fallAngle);
      write(i, 5, meta.tint[0], meta.tint[1], meta.tint[2], mort.snagMode);
      write(i, 6, crownForm, nscReserve, hydraulicPlc, compWood);
      write(i, 7, meta.barkTint[0], meta.barkTint[1], meta.barkTint[2], mort.survivalFrac);
      write(i, 8, mort.fallDirRad, 0, 0, 0);

      // Build 3D phototropism light-foraging arrow hovering cleanly above each sunlit crown apex.
      const curveTop = Math.pow(0.9, 1.55);
      const leanDx = Math.sin(leanAz) * ht * Math.sin(leanRad) * curveTop;
      const leanDz = -Math.cos(leanAz) * ht * Math.sin(leanRad) * curveTop;
      const dx = leanDx + branchOffX;
      const dz = leanDz - branchOffY;
      const disp = Math.hypot(dx, dz);
      if (disp > 0.14 && mort.fallAngle < 0.05 && mort.snagMode === 0) {
        // Exaggerate visual arrow reach gently for readability while preserving exact compass direction!
        const arrowLen = clamp(disp * 1.45, 0.9, 4.8);
        const ux = dx / disp;
        const uz = dz / disp;
        const px = -uz;
        const pz = ux;
        const y0 = gy + ht * 1.03;
        const y1 = gy + ht * 1.06;
        const shaftEnd = arrowLen * 0.68;
        const halfW = 0.16;
        const headW = 0.46;
        const pushTri = (ax: number, ay: number, az: number, bx: number, by: number, bz: number, cx: number, cy: number, cz: number) => {
          const at = vecVerts * 3;
          this.vectorPos[at] = ax;
          this.vectorPos[at + 1] = ay;
          this.vectorPos[at + 2] = az;
          this.vectorPos[at + 3] = bx;
          this.vectorPos[at + 4] = by;
          this.vectorPos[at + 5] = bz;
          this.vectorPos[at + 6] = cx;
          this.vectorPos[at + 7] = cy;
          this.vectorPos[at + 8] = cz;
          vecVerts += 3;
        };
        const sx0 = x + px * halfW, sz0 = z + pz * halfW;
        const sx1 = x - px * halfW, sz1 = z - pz * halfW;
        const mx = x + ux * shaftEnd, mz = z + uz * shaftEnd;
        const my = y0 + (y1 - y0) * 0.68;
        const ex0 = mx + px * halfW, ez0 = mz + pz * halfW;
        const ex1 = mx - px * halfW, ez1 = mz - pz * halfW;
        const hx0 = mx + px * headW, hz0 = mz + pz * headW;
        const hx1 = mx - px * headW, hz1 = mz - pz * headW;
        const tx = x + ux * arrowLen, tz = z + uz * arrowLen;
        // Horizontal ribbon + arrowhead (visible from top-down orbit & forest floor).
        pushTri(sx0, y0, sz0, sx1, y0, sz1, ex0, my, ez0);
        pushTri(sx1, y0, sz1, ex1, my, ez1, ex0, my, ez0);
        pushTri(hx0, my, hz0, hx1, my, hz1, tx, y1, tz);
        // Vertical fin + arrowhead (visible from side phototropism elevation!).
        pushTri(x, y0 - halfW, z, x, y0 + halfW, z, mx, my + halfW, mz);
        pushTri(mx, my - headW, mz, mx, my + headW, mz, tx, y1, tz);
      }

      if (meta.broadleaf) broadleaves.push(i);
      else conifers.push(i);
    }
    this.standTall = clamp(maxHeight, 18, 46);
    this.stateTex.needsUpdate = true;
    (this.vectorGeo.getAttribute("position") as BufferAttribute).needsUpdate = true;
    this.vectorGeo.setDrawRange(0, vecVerts);

    for (const attr of this.coniferIndices) {
      for (let i = 0; i < conifers.length; i++) attr.setX(i, conifers[i]!);
      attr.needsUpdate = true;
    }
    for (const m of this.coniferMeshes) (m.geometry as InstancedBufferGeometry).instanceCount = conifers.length;

    for (let i = 0; i < broadleaves.length; i++) this.broadleafAttr.setX(i, broadleaves[i]!);
    this.broadleafAttr.needsUpdate = true;
    for (const m of this.broadleafMeshes) (m.geometry as InstancedBufferGeometry).instanceCount = broadleaves.length;

    // 3. Drive atmospheric lighting, solar altitude (from real latitude!), floodwater, fire, ice, and particles!
    const latRad = (scenario.latitude_deg * Math.PI) / 180;
    const sunElev = clamp(Math.PI / 2 - latRad + 0.18, 0.32, 1.12);
    const sun = (this.studio.uniforms.sun!.value as Vector3).set(0.32 * Math.cos(sunElev), Math.sin(sunElev), 0.94 * Math.cos(sunElev)).normalize();
    const sunlight = this.studio.uniforms.sunlight!.value as Vector3;
    const skylight = this.studio.uniforms.skylight!.value as Vector3;

    const isFire = frame.fire_kw_m > 100;
    const isCold = frame.tmin_c <= -14;
    const isStorm = frame.gust_m_s >= 28;
    const isFlood = frame.flood_days >= 18;
    const isFog = (frame.fog_drip_mm ?? 0) >= 40;
    const snowSwe = frame.snow_swe_mm ?? 0;
    if (isFire) {
      sunlight.set(17.5, 9.2, 4.4);
      skylight.set(0.58, 0.36, 0.24);
      this.studio.expose(0.95 * STOP, 0.011 * THIN);
    } else if (isCold || frame.ice_mm > 5 || snowSwe > 100) {
      sunlight.set(14.0, 14.5, 16.0);
      skylight.set(0.50, 0.64, 0.84);
      this.studio.expose(1.06 * STOP, 0.005 * THIN);
    } else if (isFog) {
      // Coastal marine-layer redwood fog: soft cool shafts rolling through tall redwood boles!
      sunlight.set(13.2, 13.8, 13.4);
      skylight.set(0.54, 0.64, 0.68);
      this.studio.expose(1.02 * STOP, 0.0125 * THIN);
    } else if (isStorm || isFlood) {
      sunlight.set(10.5, 10.8, 11.2);
      skylight.set(0.42, 0.50, 0.58);
      this.studio.expose(0.98 * STOP, 0.0095 * THIN);
    } else {
      // Warm humid Gulf Stream vs crisp northern sky!
      const gsWarm = clamp(frame.gs_sst_c * 0.25, -0.2, 0.4);
      sunlight.set(16.8 + gsWarm * 2.5, 13.4 + gsWarm, 9.2 - gsWarm);
      skylight.set(0.44, 0.56, 0.68);
      this.studio.expose(1.04 * STOP, (0.0052 + Math.max(0, gsWarm) * 0.004) * THIN);
    }

    this.sharedUniforms.uGust!.value = frame.gust_m_s;
    this.sharedUniforms.uWindAz!.value = (frame.wind_az_deg * Math.PI) / 180;
    this.sharedUniforms.uScorchH!.value = frame.scorch_m;
    this.sharedUniforms.uFireInt!.value = frame.fire_kw_m;
    this.sharedUniforms.uIceMm!.value = isFire ? 0 : frame.ice_mm;
    this.sharedUniforms.uFrost!.value = isFire ? 0 : clamp((-10 - frame.tmin_c) / 12, 0, 1);
    this.sharedUniforms.uSnowSwe!.value = isFire ? 0 : snowSwe;
    this.sharedUniforms.uSoilWet!.value = clamp((frame.soil_water - 0.55) * 2.2 + (isFlood ? 0.55 : 0), 0, 1);
    this.sharedUniforms.uDrought!.value = frame.drought;
    this.sharedUniforms.uWaterY!.value = isFlood ? (Number.isFinite(minGround) ? minGround + 0.65 + clamp((frame.flood_days - 18) / 80, 0, 0.9) : -1) : -40;
    this.sharedUniforms.uFloodAlpha!.value = isFlood ? clamp((frame.flood_days - 14) / 35, 0, 1) : 0;
    this.sharedUniforms.uMode!.value = isFire ? 1 : isStorm || isFlood ? 2 : isCold || frame.ice_mm > 5 || snowSwe > 100 ? 3 : 0;

    // Aim shadow map & Studio sloped-ground heights over the actual USGS 3DEP terrain plane and canopy height!
    const rad = (scenario.aspect_deg * Math.PI) / 180;
    const ground = terrainHeight(0, 0, scenario.slope_ratio, scenario.aspect_deg, scenario.twi);
    (this.sharedUniforms.uPlane!.value as Vector3).set(scenario.slope_ratio * Math.sin(rad), -scenario.slope_ratio * Math.cos(rad), ground);
    this.studio.uniforms.slope!.value = -scenario.slope_ratio * Math.sin(rad);
    this.studio.uniforms.slopeZ!.value = scenario.slope_ratio * Math.cos(rad);
    this.studio.uniforms.groundBase!.value = -(scenario.twi - 8.5) * 0.24;
    const topSlice = Math.max(25, this.standTall * 1.04);
    this.studio.uniforms.HIGH!.value = [0.05, 0.09, 0.20, 0.32, 0.46, 0.62, 0.80, 1.0].map((f, i) =>
      i === 0 ? 0.05 : f * topSlice,
    );
    this.studio.uniforms.mistHigh!.value = isFog ? Math.max(26, this.standTall * 0.72) : isFire ? 24 : 16;
    const centerY = ground + this.standTall * 0.36;
    this.studio.aim(new Vector3(0, centerY, 0), Math.max(40, this.standTall * 1.05), Math.max(70, this.standTall * 1.85));
    void sun;
    this.studio.cast(this.casters);
    this.updateHalo();
  }

  resize(widthPx: number, heightPx: number) {
    this.camera.aspect = Math.max(widthPx, 1) / Math.max(heightPx, 1);
    this.camera.updateProjectionMatrix();
    this.studio.resize(widthPx, heightPx);
  }

  render(dtSeconds: number, viewPreset: "orbit" | "phototropism" | "floor", orbitYaw: number) {
    this.sharedUniforms.uTime!.value = (this.sharedUniforms.uTime!.value as number) + dtSeconds;
    const sc = this.currentScenario;
    const cy = sc ? terrainHeight(0, 0, sc.slope_ratio, sc.aspect_deg, sc.twi) : 0;
    const tall = this.standTall;

    if (viewPreset === "floor") {
      const gx = Math.sin(orbitYaw) * 14;
      const gz = Math.cos(orbitYaw) * 16 + 10;
      const gy = sc ? terrainHeight(gx, gz, sc.slope_ratio, sc.aspect_deg, sc.twi) : 0;
      this.camera.position.set(gx, gy + 2.6, gz);
      this.camera.lookAt(0, cy + Math.min(tall * 0.52, 18), -2);
    } else if (viewPreset === "phototropism") {
      // Side elevation angle showcasing curved phototropic lean toward the southern canopy gap & sloped terrain!
      const sideDist = 28 + tall * 0.26;
      const gx = sideDist * Math.cos(orbitYaw * 0.35);
      const gz = 14 + 12 * Math.sin(orbitYaw * 0.35);
      const gy = sc ? terrainHeight(gx, gz, sc.slope_ratio, sc.aspect_deg, sc.twi) : 0;
      this.camera.position.set(gx, Math.max(gy + 10, cy + tall * 0.56), gz);
      this.camera.lookAt(0, cy + tall * 0.46, 2);
    } else {
      const dist = 36 + tall * 0.62;
      const gx = Math.sin(orbitYaw) * dist;
      const gz = Math.cos(orbitYaw) * dist;
      const gy = sc ? terrainHeight(gx, gz, sc.slope_ratio, sc.aspect_deg, sc.twi) : 0;
      this.camera.position.set(gx, Math.max(gy + 12, cy + tall * 0.88), gz);
      this.camera.lookAt(0, cy + tall * 0.44, 0);
    }
    this.camera.updateMatrixWorld();
    this.studio.render(this.scene, this.camera);
  }

  dispose() {
    for (const g of this.gone) g.dispose();
  }
}

/**
 * One 160 m square of the Sabine National Forest from two airborne laser surveys bracketing the recorded thinning
 * completion date. Both clouds are equal random samples of the survey returns, in an order that makes any prefix a fair
 * sample too, so a phone draws the first 24,000 of each and a larger screen draws 60,000.
 */
import { BufferAttribute, BufferGeometry, Color, Group, Line, LineBasicMaterial, PerspectiveCamera, Points, Scene, ShaderMaterial, WebGLRenderer } from "three";
import { $, clamp, fit, loop, range, reduced } from "./lib";

const FIRST = 24_000;
const SIDE = 160;

/** Six bytes a return: x with the ground flag in its top bit, y, and height above ground plus 2 m, in mm. */
function unpack(raw: ArrayBuffer, count: number) {
  if (raw.byteLength !== 2 * count * 6) throw Error("Expected two complete laser survey samples");
  const v = new Uint16Array(raw);
  const read = (from: number) => {
    const out = new Float32Array(count * 4);
    for (let i = 0; i < count; i++) {
      const k = (from + i) * 3;
      out[i * 4] = ((v[k]! & 0x7fff) / 32768 - 0.5) * SIDE;
      out[i * 4 + 1] = v[k + 2]! / 1000 - 2;
      out[i * 4 + 2] = (v[k + 1]! / 65536 - 0.5) * SIDE;
      out[i * 4 + 3] = v[k]! >> 15;
    }
    return out;
  };
  return [read(0), read(count)] as const;
}
async function load(name: string, count: number) {
  const response = await fetch(`/data/${name}.bin`);
  if (!response.ok) throw Error(`${name}: ${response.status}`);
  return unpack(await response.arrayBuffer(), count);
}

const VERTEX = `
attribute vec4 spot;
uniform float wipe, side, size, dpr;
varying float vh; varying float vground; varying float vdim;
void main() {
  // The survey before stands left of the line and the survey after stands right of it.
  if ((spot.x - wipe) * side < 0.0) { gl_Position = vec4(2.0, 2.0, 2.0, 1.0); return; }
  vec4 p = modelViewMatrix * vec4(spot.xyz, 1.0);
  gl_Position = projectionMatrix * p;
  gl_PointSize = max(1.6, size * dpr * (spot.w > 0.5 ? 0.8 : 1.0) / -p.z);
  vh = spot.y; vground = spot.w;
  vdim = clamp(1.5 + p.z / 400.0, 0.5, 1.12);
}`;
const FRAGMENT = `
precision mediump float;
varying float vh; varying float vground; varying float vdim;
void main() {
  vec2 c = gl_PointCoord - 0.5;
  if (dot(c, c) > 0.25) discard;
  float t = clamp(vh / 30.0, 0.0, 1.0);
  vec3 low = mix(vec3(0.36, 0.28, 0.20), vec3(0.18, 0.46, 0.38), smoothstep(0.02, 0.22, t));
  vec3 mid = mix(low, vec3(0.42, 0.76, 0.40), smoothstep(0.25, 0.6, t));
  vec3 col = mix(mid, vec3(0.97, 0.97, 0.62), smoothstep(0.62, 0.95, t));
  col = mix(col, vec3(0.56, 0.42, 0.29), vground);
  gl_FragColor = vec4(col * vdim, 1.0);
}`;

export default async function (root: HTMLElement) {
  const canvas = $<HTMLCanvasElement>(root, "canvas");
  const view = $(root, ".scene-view");
  const near = await load("sabine-near", FIRST);

  const renderer = new WebGLRenderer({ canvas, antialias: true, alpha: true, powerPreference: "high-performance" });
  const scene = new Scene();
  const camera = new PerspectiveCamera(34, 1, 1, 900);
  const turn = new Group();
  scene.add(turn);
  const shared = { wipe: { value: 0 }, size: { value: 420 }, dpr: { value: 1 } };
  const clouds = near.map((data, i) => {
    const geometry = new BufferGeometry();
    geometry.setAttribute("spot", new BufferAttribute(data, 4));
    geometry.setDrawRange(0, FIRST);
    const material = new ShaderMaterial({ vertexShader: VERTEX, fragmentShader: FRAGMENT, uniforms: { ...shared, side: { value: i ? 1 : -1 } } });
    const points = new Points(geometry, material);
    points.frustumCulled = false;
    turn.add(points);
    return points;
  });
  const frame = [0, 0, -80, 0, 34, -80, 0, 34, 80, 0, 0, 80, 0, 0, -80];
  const wall = new Line(
    new BufferGeometry().setAttribute("position", new BufferAttribute(new Float32Array(frame), 3)),
    new LineBasicMaterial({ color: new Color("#9adcff"), transparent: true, opacity: 0.9, depthTest: false }),
  );
  turn.add(wall);

  let yaw = -0.55;
  let pitch = 0.34;
  let held = false;
  let idle = 0;
  const ticker = loop(view, (dt) => {
    idle += dt;
    if (!held && !reduced && idle > 2.5) yaw += dt * 0.07;
    const narrow = camera.aspect < 1;
    const far = narrow ? 310 : 236;
    turn.rotation.y = yaw;
    camera.position.set(0, Math.sin(pitch) * far + 8, Math.cos(pitch) * far);
    camera.lookAt(0, narrow ? 16 : 3, 0);
    renderer.render(scene, camera);
  });
  fit(
    canvas,
    (w, h, r) => {
      renderer.setPixelRatio(r);
      renderer.setSize(w, h, false);
      camera.aspect = w / h;
      camera.updateProjectionMatrix();
      shared.dpr.value = r;
      shared.size.value = h * (w < h ? 1.35 : 0.8);
      ticker.poke();
    },
    2,
  );
  const set = (v: number) => {
    shared.wipe.value = (v / 100 - 0.5) * SIDE;
    wall.position.x = shared.wipe.value;
    wall.visible = v > 0 && v < 100;
    ticker.poke();
  };
  const wipe = range(root, "wipe", (v) => (v <= 0 ? "All after" : v >= 100 ? "All before" : `${Math.round(v)}% before`), set);
  set(wipe.value);

  let from = { x: 0, y: 0, yaw, pitch };
  canvas.addEventListener("pointerdown", (event) => {
    held = true;
    from = { x: event.clientX, y: event.clientY, yaw, pitch };
    canvas.setPointerCapture(event.pointerId);
  });
  canvas.addEventListener("pointermove", (event) => {
    if (!held) return;
    yaw = from.yaw + (event.clientX - from.x) * 0.006;
    // A finger dragging up or down scrolls the page; only a mouse tilts the view.
    if (event.pointerType === "mouse") pitch = clamp(from.pitch + (event.clientY - from.y) * 0.004, 0.08, 1.35);
    ticker.poke();
  });
  const release = () => {
    held = false;
    idle = 0;
  };
  canvas.addEventListener("pointerup", release);
  canvas.addEventListener("pointercancel", release);
  canvas.addEventListener("keydown", (event) => {
    const step = { ArrowLeft: -0.12, ArrowRight: 0.12 }[event.key];
    if (!step) return;
    event.preventDefault();
    yaw += step;
    idle = 0;
    ticker.poke();
  });
  root.dataset.live = "";

  // The rest of the sample, where there is room to see it.
  if (innerWidth >= 900) {
    const rest = await load("sabine-rest", 36_000);
    clouds.forEach((points, i) => {
      const all = new Float32Array(near[i]!.length + rest[i]!.length);
      all.set(near[i]!);
      all.set(rest[i]!, near[i]!.length);
      points.geometry.setAttribute("spot", new BufferAttribute(all, 4));
      points.geometry.setDrawRange(0, all.length / 4);
    });
    ticker.poke();
  }
}

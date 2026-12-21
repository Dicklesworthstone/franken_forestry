// Shared symbols stay inside the one offline page closure. No server, map API or CDN.
const $ = id => document.getElementById(id);
const catalog = JSON.parse($("catalog").textContent);
const byID = new Map(catalog.rows.map(row => [row.id, row]));
const years = Array.from({length: 41}, (_, k) => 1985 + k);
const keyPattern = /^(?:AC)?[0-9]{1,24}$/;
const missing = value => value == null || value === "" || !Number.isFinite(Number(value));
const clamp = (v, a, b) => Math.min(b, Math.max(a, v));
const formatters = [0, 1, 2, 3, 4, 5].map(n => new Intl.NumberFormat("en-US", {
  minimumFractionDigits: n, maximumFractionDigits: n
}));
function fmt(value, decimals = 0, units = "") {
  return missing(value) ? "—" : formatters[decimals].format(Number(value)) + units;
}
const pct = (hits, total, decimals = 1) =>
  !total || missing(hits) ? "—" : fmt(100 * hits / total, decimals, "%");
const fraction = (hits, total) => !total || missing(hits) ? "No support" :
  fmt(hits) + " of " + fmt(total);
const text = (id, v) => { $(id).textContent = v; };
const on = (id, type, fn) => $(id).addEventListener(type, fn);
function node(tag, value, cls) {
  const n = document.createElement(tag);
  if (value != null) n.textContent = value;
  if (cls) n.className = cls;
  return n;
}
function option(id, label, value) {
  $(id).append(new Option(label, value));
}
function metrics(id, data) {
  $(id).replaceChildren(...data.map(([title, value, note]) => {
    const item = node("div");
    item.append(node("span", title), node("strong", value), node("small", note));
    return item;
  }));
}
function pairs(id, rows) {
  const list = node("dl");
  for (const [title, value] of rows) {
    const pair = node("div");
    pair.append(node("dt", title), node("dd", value));
    list.append(pair);
  }
  $(id).replaceChildren(list);
}
function table(id, headers, rows, mark = -1) {
  const t = node("table");
  const h = t.createTHead().insertRow();
  for (const header of headers) {
    const cell = node("th", header);
    cell.scope = "col";
    h.append(cell);
  }
  const body = t.createTBody();
  rows.forEach((r, index) => {
    const tr = body.insertRow();
    if (index === mark) tr.className = "mark";
    for (const value of r) tr.insertCell().textContent = value;
  });
  $(id).replaceChildren(t);
}
function legend(items) {
  const box = node("div", null, "key");
  for (const [label, color] of items) {
    const entry = node("span"), swatch = node("i");
    if (color === "dash") swatch.className = "dash";
    else swatch.style.background = color;
    entry.append(swatch, document.createTextNode(label));
    box.append(entry);
  }
  return box;
}
function frame(name, background) {
  const canvas = $(name), box = canvas.getBoundingClientRect();
  const w = Math.max(1, Math.round(box.width)), h = Math.max(1, Math.round(box.height));
  const scale = Math.min(2, window.devicePixelRatio || 1);
  canvas.width = Math.round(w * scale);
  canvas.height = Math.round(h * scale);
  const g = canvas.getContext("2d");
  g.scale(scale, scale);
  g.fillStyle = background;
  g.fillRect(0, 0, w, h);
  g.font = "11px system-ui";
  return {g, w, h, scale};
}
function xy(e) {
  const r = e.currentTarget.getBoundingClientRect();
  return [e.clientX - r.left, e.clientY - r.top];
}
function check(ok, why) {
  if (!ok) throw new Error(why);
}
async function envelope(encoded, pin, emptySample=false) {
  check(typeof encoded === "string" && encoded.length <= 116000000, "Invalid activity length");
  let packed;
  if (Uint8Array.fromBase64) packed=Uint8Array.fromBase64(encoded);
  else {
    const binary=atob(encoded);
    packed=new Uint8Array(binary.length);
    for (let i=0;i<binary.length;i++) packed[i]=binary.charCodeAt(i);
  }
  const digest = new Uint8Array(await crypto.subtle.digest("SHA-256", packed));
  const hash = Array.from(digest, n => n.toString(16).padStart(2, "0")).join("");
  check(hash === pin, "The activity checksum differs from the catalog");
  const stream = new Blob([packed]).stream().pipeThrough(new DecompressionStream("gzip"));
  const buffer = await new Response(stream).arrayBuffer();
  check(buffer.byteLength <= 80 * 1024 * 1024 && buffer.byteLength > 4, "Invalid package size");
  const length = new DataView(buffer).getUint32(0, true), start = 4 + length;
  // A pinned zero-return sample has nine zero-length arrays after its header.
  check(length>0 && length % 4 === 0 && (emptySample?start===buffer.byteLength:start<buffer.byteLength),
    "Invalid header size");
  const meta = JSON.parse(new TextDecoder("utf-8", {fatal: true}).decode(new Uint8Array(buffer, 4, length)));
  return {buffer, meta, start};
}
async function unpack(encoded, row) {
  const {buffer, meta, start}=await envelope(encoded,row.sha256);
  check(meta.version === 1 && meta.id === row.id && keyPattern.test(meta.id)
        && meta.change_sha256 === catalog.change_sha256, "Different activity or change series");
  const {summary: s, acquisition: survey, chronology: history, event, window: win, profile} = meta;
  check(s.activity_cn === row.id && history.activity_cn === row.id && event.activity_cn === row.id
    && survey.start === s.survey_start && survey.end === s.survey_end && s.survey === row.survey
    && s.survey === history.survey && history.survey_phase === s.phase && s.phase === row.phase
    && event.completed === row.completed && s.completed === row.completed && event.activity === row.activity
    && history.completed === row.completed && s.centers === row.centers && s.supported === row.supported
    && s.surfaces_sha256 === row.surface_sha256 && s.core_centers === row.interior
    && s.normalized_returns === profile.eligible && s.normalized_returns === row.returns
    && row.samples === profile.sampled && row.routed === Boolean(meta.geo.route),
    "Conflicting activity, survey, route or support");
  const m = row.centers, n = row.samples, a = meta.ninside, b = a + row.nearby;
  check(a === Number(history.footprint_cells) && n <= 120000 && win.width > 0 && win.height > 0
    && win.width * win.height <= 16000000, "Invalid grid window");
  const expected = {
    annual: ["|u1", b, 41], native: ["<i4", b, 2], interior: ["|u1", a],
    multiplicity: ["<u2", a], screen: ["|u1", a, 6], surface: ["<f4", m, 5], dem: ["<f4", m],
    p95: ["<f4", m], core: ["|u1", m], cell: ["<i4", m], first: ["<i4", m],
    over2: ["<i4", m], over5: ["<i4", m], x_cm: ["<i4", n], y_cm: ["<i4", n],
    z_cm: ["<i4", n], height_mm: ["<i4", n], cls: ["|u1", n], ret: ["|u1", n],
    nret: ["|u1", n], ordinal: ["<i4", n], strip: ["<u2", n]
  };
  const data=unpackArrays({meta,buffer,start},expected);
  validateContrast(meta, data, row);
  return indexedActivity(meta,data,row);
}
function unpackArrays({meta,buffer,start},expected) {
  const types = {"<i4": Int32Array, "<u2": Uint16Array, "|u1": Uint8Array, "<f4": Float32Array};
  check(new Uint8Array(new Uint16Array([1]).buffer)[0] === 1, "Requires a little-endian browser");
  const data = {}, spans = [];
  check(Object.keys(expected).length === Object.keys(meta.layout).length, "Unexpected field count");
  for (const [name, [kind, ...shape]] of Object.entries(expected)) {
    const [type, offset, dims] = meta.layout[name] || [];
    check(type === kind && Number.isInteger(offset) && offset >= 0 && offset % 4 === 0
      && Array.isArray(dims) && dims.length === shape.length && dims.every((v, i) => v === shape[i]),
      "Inconsistent array " + name);
    const field = new types[kind](buffer, start + offset, shape.reduce((x, y) => x * y, 1));
    data[name] = field;
    spans.push([offset, field.byteLength]);
  }
  let end = 0;
  for (const [off, bytes] of spans.sort((x, y) => x[0] - y[0] || x[1] - y[1])) {
    check(off === Math.ceil(end / 4) * 4, "Unaccounted array data");
    end = off + bytes;
  }
  check(start + end === buffer.byteLength, "Trailing bytes");
  return data;
}
function indexedActivity(meta,data,row) {
  const {summary:s, acquisition:survey, chronology:history, event, window:win, profile} = meta;
  const m=row.centers, b=meta.ninside+row.nearby;
  // Store local indices, never coerce a national grid ID to a 32-bit integer.
  const index = new Int32Array(win.width * win.height).fill(-1);
  let supported = 0, interior = 0;
  for (let i = 0; i < m; i++) {
    const k = data.cell[i];
    check(k >= 0 && k < index.length && (i === 0 || k > data.cell[i - 1])
      && data.core[i] <= 1 && data.over5[i] <= data.over2[i] && data.over2[i] <= data.first[i], "Invalid fine cell");
    index[k] = i;
    interior+=data.core[i];
    if (Number.isFinite(data.p95[i])) supported++;
  }
  check(supported === row.supported && interior === row.interior, "Changed structure coverage");
  const native = new Map();
  for (let i = 0; i < b; i++) {
    const x = data.native[2*i], y = data.native[2*i+1];
    const k = (win.row + y) * catalog.grid.width + win.col + x;
    check(!native.has(k) && Number.isSafeInteger(k), "Ambiguous satellite location");
    native.set(k, i);
  }
  return {meta, data, index, native, row, win, s, survey, event, history, profile};
}

// One request at a time can become visible. A stale response cannot replace a later choice.
let current = null, generation = 0;
function readScript(row,kind="fieldRecord",feed=null) {
  return new Promise((resolve, reject) => {
    check(keyPattern.test(row.id) && ["fieldRecord","flightIndex","aerialRecord","secondRecord","secondPoints"].includes(kind),
      "Invalid record request");
    const photo=kind==="aerialRecord";
    check(photo?typeof feed==="string" && /^(?:20[12]\d|current)$/.test(feed):feed===null,"Invalid campaign");
    const tag = document.createElement("script");
    const done = () => { tag.remove(); tag.onerror = tag.onload = tag.receive = null; };
    tag.receive = (type, key, source, payload) => {
      if (type!==kind || key!==row.id || source!==feed) reject(new Error("Different activity or campaign"));
      else resolve(payload);
      done();
    };
    const root=kind==="fieldRecord"?catalog.assets:
      kind==="secondPoints"?catalog.root+"structure/second-survey/samples/":
      kind==="secondRecord"?catalog.root+"structure/second-survey/views/":catalog.aerial.assets;
    const path=root+(photo?feed+"/":"")+row.id+".js";
    tag.onerror = () => { done(); reject(new Error("Missing local file " + path)); };
    tag.onload = () => { done(); reject(new Error("No data in " + path)); };
    tag.src = path;
    document.head.append(tag);
  });
}
window.fieldRecord=(key,data)=>document.currentScript?.receive?.("fieldRecord",key,null,data);
window.secondRecord=(key,data)=>document.currentScript?.receive?.("secondRecord",key,null,data);
window.secondPoints=(key,data)=>document.currentScript?.receive?.("secondPoints",key,null,data);
window.flightIndex=(key,data)=>document.currentScript?.receive?.("flightIndex",key,null,data);
window.aerialRecord=(key,feed,data)=>document.currentScript?.receive?.("aerialRecord",key,feed,data);

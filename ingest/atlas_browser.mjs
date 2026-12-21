// Run a private headless Chrome through an inherited pipe. No server or debugging port.
// node ingest/atlas_browser.mjs DATA [--sample DATA/tmp/NAME] [--screens] [--all]
import {spawn} from "node:child_process";
import {readFileSync, writeFileSync, realpathSync, mkdirSync, statSync} from "node:fs";
import {dirname, join} from "node:path";
import {pathToFileURL} from "node:url";
import {setTimeout as delay} from "node:timers/promises";
import {StringDecoder} from "node:string_decoder";
import assert from "node:assert/strict";

const args=process.argv.slice(2);
const base=realpathSync(args[0]), tmp=realpathSync(join(base,"tmp"));
const sample=args.includes("--sample");
const root=sample?realpathSync(args[args.indexOf("--sample")+1]):base;
if (sample) assert.equal(dirname(root),tmp);
const page=join(root,sample?"check-atlas.html":"index.html");
const guide=join(root,sample?"check-guide.html":"guide.html");
const scripts=sample?root:join(base,"structure/inspect");
const rows=JSON.parse(readFileSync(join(scripts,"catalog.json"),"utf8")).rows;
const browser=process.env.CHROME_BIN || "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome";
const profile=join(tmp,"jade-atlas-chrome");
mkdirSync(profile,{recursive:true});
assert.equal(realpathSync(profile),profile);
const chrome=spawn(browser,[
  "--headless","--remote-debugging-pipe","--disable-gpu","--disable-background-networking",
  "--disable-extensions","--disable-component-update","--disable-sync","--no-first-run",
  "--no-default-browser-check","--user-data-dir="+profile,"--disk-cache-dir="+join(profile,"cache"),
  "--host-resolver-rules=MAP * ~NOTFOUND","about:blank"
],{stdio:["ignore","ignore","pipe","pipe","pipe"]});
const waiting=new Map(), problems=[], network=[], decoder=new StringDecoder("utf8");
let seq=0, partial="", sessionId, stderr="", closed=false;
const shutdown=new Promise(resolve=>chrome.on("close",()=>{closed=true;resolve();}));
chrome.stderr.on("data",chunk=>{stderr=(stderr+chunk.toString()).slice(-1500);});
chrome.on("error",e=>{throw e;});
chrome.stdio[4].on("data",bytes=>{
  partial+=decoder.write(bytes);
  for (let k=partial.indexOf("\0");k>=0;k=partial.indexOf("\0")) {
    const msg=JSON.parse(partial.slice(0,k));
    partial=partial.slice(k+1);
    if (msg.id) {
      const reply=waiting.get(msg.id);
      waiting.delete(msg.id);
      if (reply) reply(msg);
    } else if (msg.method==="Runtime.exceptionThrown") {
      const details=msg.params.exceptionDetails;
      problems.push(details.exception?.description||details.text);
    } else if (msg.method==="Network.requestWillBeSent") {
      const url=msg.params.request.url;
      if (/^https?:/.test(url)) network.push(url);
    }
  }
});
function call(method,params={},sid=sessionId) {
  return new Promise((resolve,reject)=>{
    const id=++seq;
    const timer=setTimeout(()=>reject(new Error("Chrome timeout for "+method+" "+stderr)),60000);
    waiting.set(id,reply=>{
      clearTimeout(timer);
      if (reply.error) reject(new Error(reply.error.message));
      else resolve(reply.result);
    });
    chrome.stdio[3].write(JSON.stringify({id,method,params,sessionId:sid ?? undefined})+"\0");
  });
}
async function evaluate(expression) {
  const {result,exceptionDetails}=await call("Runtime.evaluate",{expression,awaitPromise:true,returnByValue:true});
  if (exceptionDetails) throw new Error(exceptionDetails.exception?.description||exceptionDetails.text);
  return result.value;
}
async function until(condition,reason) {
  const end=Date.now()+30000;
  do {
    if (problems.length) throw new Error(problems.join("\n"));
    if (await evaluate(condition)) return;
    await delay(60);
  } while(Date.now()<end);
  const why=await evaluate("document.getElementById('notice')?.textContent");
  throw new Error(reason+" "+why);
}
async function viewport(width,height,mobile=false) {
  await call("Emulation.setDeviceMetricsOverride",{width,height,deviceScaleFactor:1,mobile});
  await delay(180);
}
async function screen(name,selector) {
  if (!args.includes("--screens")) return;
  await evaluate(selector?"document.querySelector("+JSON.stringify(selector)+").scrollIntoView()":"scrollTo(0,0)");
  await delay(120);
  const {data}=await call("Page.captureScreenshot",{format:"png"});
  writeFileSync(join(tmp,"field-check-"+name+".png"),Buffer.from(data,"base64"));
}
let passed=0;
async function test(expression,label) {
  const ok=await evaluate("Boolean("+expression+")");
  assert.equal(ok,true,label+" ("+expression+")");
  passed++;
}
const el=id=>"document.getElementById("+JSON.stringify(id)+")";
const click=id=>evaluate(el(id)+".click()");
const change=(id,value,type="change")=>evaluate(
  "(() => {const x="+el(id)+";x.value="+JSON.stringify(String(value))+";x.dispatchEvent(new Event("+
  JSON.stringify(type)+",{bubbles:true}));})()");
async function key(id,k) {
  await evaluate(el(id)+".focus()");
  const code=k==="Enter"?13:{ArrowUp:38,ArrowDown:40,ArrowLeft:37,ArrowRight:39,Home:36,End:35}[k];
  for (const type of ["keyDown","keyUp"])
    await call("Input.dispatchKeyEvent",{type,key:k,code:k,windowsVirtualKeyCode:code});
}
async function ready(id) {
  await until(el("record")+".dataset.id==="+JSON.stringify(id),"Activity failed "+id);
}
async function open() {
  const {targetId}=await call("Target.createTarget",{url:"about:blank"});
  sessionId=(await call("Target.attachToTarget",{targetId,flatten:true})).sessionId;
  await call("Page.enable");await call("Runtime.enable");await call("Network.enable");
  await viewport(1480,1040);
  await call("Page.navigate",{url:pathToFileURL(page).href});
  await until(el("record")+"?.dataset.id || "+el("notice")+"?.role==='alert'","Opening page");
  console.log("Chrome",await evaluate("navigator.userAgent.match(/Chrome\\/[0-9.]+/)[0]"));
  const first=await evaluate(el("record")+".dataset.id");
  if (!first) throw new Error(await evaluate(el("notice")+".textContent"));
  await test(el("list")+".children.length==="+rows.length,"Activity inventory");
  await test("document.documentElement.scrollWidth<=innerWidth","Desktop width");
  await test(el("annual")+".querySelectorAll('tbody tr').length===41","Annual observations");
  await test(el("bins")+".querySelectorAll('tbody tr').length===11","Height bins");
  await test(el("series")+".children.length===41","Annual bars");
  await screen("desktop");
  await screen("profile","#cross");
  await screen("evidence","#checks");
  if (args.includes("--quick")) {
    await viewport(390,844,true);
    await test("document.documentElement.scrollWidth<=innerWidth","Mobile width");
    await screen("mobile");
    await screen("mobile-map","#views");
    await screen("mobile-points",".cloud");
  }
  return first;
}
try {
  const first=await open();
  if (!args.includes("--quick")) await regression(first);
  assert.deepEqual(problems,[]);
  assert.deepEqual(network,[]);
  console.log("File",page,"bytes",statSync(page).size);
  console.log("Assertions",passed,"uncaught exceptions",problems.length,"HTTP requests",network.length);
} finally {
  if (!closed) {
    try { await call("Browser.close",{},null); }
    finally { chrome.stdio[3].end(); }
  }
  await shutdown;
}

async function widthCheck() {
  const over=await evaluate("Math.max(document.documentElement.scrollWidth,document.body.scrollWidth)-innerWidth");
  assert.ok(over<=0,"Horizontal page overflow "+over+" px");
  passed++;
}
function rowButton(id) {
  return "document.querySelector('#list button[data-id=\""+id+"\"]')";
}
async function pick(id) {
  await evaluate(rowButton(id)+".click()");
  await ready(id);
}
async function keyboardAndCharts() {
  const visible=await evaluate(el("cloud")+".toDataURL()");
  await key("cloud","ArrowLeft");
  const rotated=await evaluate(el("cloud")+".toDataURL()");
  assert.notEqual(visible,rotated,"Arrow rotates the point cloud");passed++;
  await change("exaggeration","4");
  await change("ordinate","h");
  await change("color","class");
  await test(el("point-key")+".textContent.includes('Unclassified')","Class key");
  await change("filter","2");
  await test(el("point")+".textContent.includes('Ground')","Ground-only profile");
  await change("filter","all");
  for (const [color,term] of [["strip","Strip"],["pulse","Second"],["height","36 m"]]) {
    await change("color",color);
    await test(el("point-key")+".textContent.includes('"+term+"')","Color scale "+color);
  }
  await change("magnify","160","input");
  await test(el("zoom3")+".value==='1.6×'","Cloud zoom");
  await click("reset-view");
  await test(el("zoom3")+".value==='1.0×'","Reset camera");
  await change("axis","y");
  await change("width","60");
  await test(el("section-count")+".textContent.includes('north to south')","Transect direction");
  await key("map","ArrowDown");
  await key("map","Enter");
  await test(el("position")+".textContent.includes('east')","Transect position");
  await click("center-section");
  await click("cutaway");
  await test(el("cloud-count")+".textContent.includes('in strip')","Show only transect");
  const ordinal=await evaluate(el("point")+".textContent");
  await key("profile","ArrowRight");
  await test(el("point")+".textContent!=="+JSON.stringify(ordinal),"Inspect neighboring return");
  await change("offset",0,"input");
  await test(el("point")+".textContent.includes('No displayed')","Empty strip");
  await click("center-section");
  await screen("section","#views");
  await click("cutaway");
  await click("plus");await click("minus");await click("fit");
  await click("shade");await click("core");
  const views=new Set();
  for (const layer of ["terrain","slope","density","p95","over2","over5","difference","shared","change"]) {
    await change("layer",layer);
    const sample=await evaluate(el("map")+".toDataURL()");
    assert.ok(!views.has(sample),"Duplicate map for "+layer);
    views.add(sample);passed++;
  }
  await click("core");
  await change("map-slider",1985,"input");
  await test(el("earlier")+".disabled && "+el("year")+".value==='1985'","First observed year");
  await click("later");
  await test(el("map-date")+".textContent==='1986'","History updates map");
  await change("zone","interior");
  await change("signal",7);
  await test(el("annual-metrics")+".textContent.includes('Wildfire')","Wildfire");
  await change("zone","unshared");
  await change("signal",14);
  await test(el("annual-metrics")+".textContent.includes('Successional growth')","Growth");
  await change("signal",9);await change("zone","footprint");
  await evaluate(el("series")+".children[5].focus()");
  await call("Input.dispatchKeyEvent",{type:"keyDown",key:"End",code:"End",windowsVirtualKeyCode:35});
  await test(el("later")+".disabled && "+el("year")+".value==='2025'","Keyboard end year");
  await test(el("annual-metrics")+".textContent.includes('230 of 257')","Completion counts from native classes");
  await test(el("annual-metrics")+".textContent.includes('7 of 438')","Nearby counts");
  await test(el("annual-metrics")+".textContent.includes('87.9 pp')","Percentage point contrast");
  await click("map-year");
  await screen("native","#views");
  await test("location.hash.includes('year=2025')","Deep link history");
}
async function visit(row) {
  await pick(row.id);
  const values=await evaluate("["+[el("identity")+".textContent",el("location")+".textContent",
    el("stats")+".lastElementChild.textContent",el("name")+".textContent",el("scenario")+".hidden",
    el("annual")+".querySelectorAll('tbody tr').length",el("bins")+".querySelectorAll('tbody tr').length",
    el("cloud-count")+".textContent",el("provenance")+".textContent",el("year")+".value",
    el("record")+".textContent.includes('undefined')"].join(",")+"]");
  const [identity,region,removal,name,hidden,history,histogram,counts,hashes,year,bad]=values;
  const format=n=>n.toLocaleString("en-US");
  const expect=row.observed?format(row.removal)+" of "+format(row.observed):
    row.completed.startsWith("2026")?"Beyond 2025":"No support";
  const valid=identity.includes(row.id) && identity.includes(row.completed) &&
    region.includes(row.district) && removal.includes(expect) && name===row.activity &&
    hidden===!row.routed && history===41 && histogram===11 && counts.includes(format(row.samples)) &&
    counts.includes(format(row.returns)) && hashes.includes(row.sha256) &&
    year===String(Math.min(2025,+row.completed.slice(0,4))) && !bad;
  assert.ok(valid,"Activity "+row.id+" has mismatched fields "+JSON.stringify(values));passed++;
}
async function regression(first) {
  assert.ok(rows.length>=2 && rows.some(r=>r.id==="4524870010602"));
  const home="4524870010602";
  if (first!==home) await pick(home);
  await keyboardAndCharts();
  const row=rows.find(r=>r.id===home);
  const route=JSON.parse(readFileSync(join(base,"national/results/treatment-access.json"),"utf8"))[home];
  await change("rate",5,"input");await change("tons",25,"input");
  const expected=new Intl.NumberFormat("en-US",{style:"currency",currency:"USD"}).format(2*route.network_km/1.609344*5/25);
  await test(el("cost")+".textContent.includes("+JSON.stringify(expected)+")","Conditional transport cost");
  await change("tons",0,"input");
  await test("!"+el("cost")+".textContent.includes('$')","Zero payload refused");
  await change("tons",15,"input");await change("rate",-2,"input");
  await test("!"+el("cost")+".textContent.includes('$')","Negative rate refused");
  await change("district",row.district);
  await change("phase",row.phase);
  await change("completed",row.completed.slice(0,4));
  await change("activity",row.activity);
  const filtered=rows.filter(r=>r.phase===row.phase && r.activity===row.activity &&
    r.district===row.district && r.completed.slice(0,4)===row.completed.slice(0,4));
  await test(el("list")+".children.length==="+filtered.length,"Combined district, phase, year and activity");
  await change("query","___missing___","input");
  await until(el("list")+".children.length===0","Empty search");
  await test(el("record")+".hidden","Empty results hide old data");
  await click("reset");
  await until(el("record")+".dataset.id","List reset");
  const alpha=rows.find(r=>r.id.startsWith("AC"));
  assert.ok(alpha);
  await change("query",alpha.id.toLowerCase(),"input");
  await until(el("list")+".children.length===1","Alphanumeric key");
  await ready(alpha.id);
  await test(el("identity")+".textContent.includes("+JSON.stringify(alpha.id)+")","ID retained");
  await click("reset");
  await until(el("list")+".children.length==="+rows.length,"Reset all");
  await change("sort","oldest");
  await test(el("list")+".firstChild.textContent.includes("+
    JSON.stringify(rows.map(r=>r.completed).sort()[0])+")","Oldest first");
  await change("evidence","no-route");
  await test(el("list")+".children.length==="+rows.filter(r=>!r.routed).length,"Unsupported route count");
  if (rows.some(r=>!r.routed)) {
    await ready(rows.find(r=>!r.routed).id);
    await test(el("scenario")+".hidden && !"+el("cost")+".textContent","Unpriced road gaps");
  }
  await click("reset");
  await until(el("list")+".children.length==="+rows.length,"Restored list");
  await evaluate(rowButton(alpha.id)+".click();"+rowButton(home)+".click()");
  await ready(home);await delay(120);
  await test(el("record")+".dataset.id==="+JSON.stringify(home),"Latest rapid selection wins");
  for (const expr of ["[key, 'AA'+value.slice(2)]","['0',value]"]) {
    await evaluate("(() => {const old=window.fieldRecord;window.fieldRecord=(key,value)=>{window.fieldRecord=old;old(..."+
      expr+")};"+rowButton(alpha.id)+".click()})()");
    await until(el("notice")+".role==='alert'","Corrupt packet rejection");
    await test(el("record")+".hidden && !"+el("record")+".dataset.id","Reject changed data");
    await pick(home);
  }
  for (const suffix of ["id=invalid","id="+home+"&year=2026"]) {
    await evaluate("location.hash="+JSON.stringify(suffix));
    await until(el("notice")+".role==='alert'","Unknown link");
    await test(el("record")+".hidden","Bad link hides stale detail");
    await pick(home);
  }
  await evaluate("location.hash='id="+alpha.id+"&year=1992'");
  await ready(alpha.id);
  await test(el("year")+".value==='1992'","Alphanumeric ID and historical year");
  await pick(home);
  await click("resources");
  await test(el("downloads")+".open","Dialog opens");
  await test(el("data-links")+".querySelectorAll('a').length>=20","Supporting inputs");
  await click("close");
  await test("!"+el("downloads")+".open","Dialog closes");
  for (const width of [320,375,390,720,900,940,1100,1280,1600]) {
    await viewport(width,850,width<=900);
    await widthCheck();
    if (width===390) {
      await screen("mobile");
      await screen("mobile-map","#views");
      await screen("mobile-points",".cloud");
      await screen("mobile-series","#history");
      await click("browse");
      await test(el("finder")+".offsetHeight>0","Mobile search opens");
      await widthCheck();
      await screen("mobile-finder");
      await pick(alpha.id);
      await test(el("finder")+".offsetHeight===0","Mobile result opens detail");
      await pick(home);
    }
  }
  await viewport(1380,930);
  const selection=args.includes("--all")?rows:Array.from(new Set([
    rows[0],row,alpha,rows.at(-1),...["before","after","overlap"].map(v=>rows.find(r=>r.phase===v)),
    rows.find(r=>!r.routed),rows.find(r=>!r.nearby),rows.find(r=>!r.observed),
    rows.find(r=>r.shared),rows.find(r=>!r.full),rows.find(r=>!r.height),
    ...Array.from(new Set(rows.map(r=>r.activity)),v=>rows.find(r=>r.activity===v))
  ].filter(Boolean)));
  for (const [index,r] of selection.entries()) {
    await visit(r);
    if ((index+1)%100===0) console.log("Validated",index+1,"records through",r.id);
  }
  console.log("Validated records",selection.length,"of",rows.length);
  await call("Page.navigate",{url:pathToFileURL(guide).href});
  await until("document.querySelector('#references') && document.readyState==='complete'","Offline guide");
  await test("document.querySelectorAll('details').length>=25","Embedded evidence");
  await test("Array.from(document.links).every(l=>!l.hash || l.protocol!=='file:' || !!document.getElementById(l.hash.slice(1)))",
    "Guide anchor integrity");
  await viewport(375,820,true);
  await widthCheck();
  await screen("mobile-guide");
}

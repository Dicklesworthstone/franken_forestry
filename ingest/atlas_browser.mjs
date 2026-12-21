// Run a private headless Chrome through an inherited pipe. No server or debugging port.
// node ingest/atlas_browser.mjs DATA [--sample DATA/tmp/NAME | --review DATA/tmp/NAME] [--screens] [--all] [--frames]
// --maps checks just the opening view and the four supporting maps.
import {spawn} from "node:child_process";
import {createHash} from "node:crypto";
import {existsSync,readFileSync, writeFileSync, realpathSync, mkdirSync, mkdtempSync, statSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname, join} from "node:path";
import {pathToFileURL} from "node:url";
import {setTimeout as delay} from "node:timers/promises";
import {StringDecoder} from "node:string_decoder";
import assert from "node:assert/strict";

const args=process.argv.slice(2);
const base=realpathSync(args[0]), tmp=realpathSync(join(base,"tmp"));
const sample=args.includes("--sample"),review=args.includes("--review"),isolated=sample||review;
assert.ok(!(sample && review));
const root=isolated?realpathSync(args[args.indexOf(sample?"--sample":"--review")+1]):base;
if (isolated) assert.equal(dirname(root),tmp);
const page=join(root,isolated?"check-atlas.html":"index.html");
const guide=join(root,isolated?"check-guide.html":"guide.html");
const receipt=join(root,isolated?"check-replay.json":"atlas.json");
const manifest=JSON.parse(readFileSync(receipt,"utf8"));
assert.equal(manifest.test_selection,sample);
assert.equal(manifest.review,review);
const scripts=sample?root:join(base,"structure/inspect");
const rows=JSON.parse(readFileSync(join(scripts,"catalog.json"),"utf8")).rows;
const grids=JSON.parse(readFileSync(join(base,"structure/grid-membership.json"),"utf8")).activities;
const pairsFolder=join(base,"structure/second-survey");
const pairs=JSON.parse(readFileSync(join(pairsFolder,"manifest.json"),"utf8")).views;
const secondPoints=JSON.parse(readFileSync(join(pairsFolder,"samples.json"),"utf8")).views;
const photos=join(sample?root:join(base,"structure"),"aerial/views.json");
const flights=sample && !existsSync(photos)?{}:JSON.parse(readFileSync(photos,"utf8")).records;
const alignment=existsSync(join(dirname(photos),"alignment.json"));
const evidenceDir=mkdtempSync(join(tmp,"field-browser-"));
console.log("Browser evidence",evidenceDir);
const overlaps=sample?null:sharedLocations();
const browser=process.env.CHROME_BIN || "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome";
// Fresh local browser state, independent of any previous atlas or user profile.
// Browser artifacts and the actual downloaded evidence stay on the data disk.
const profile=mkdtempSync(join(realpathSync(tmpdir()),"ff-atlas-chrome-"));
const chrome=spawn(browser,[
  "--headless","--remote-debugging-pipe","--disable-gpu","--disable-background-networking",
  "--disable-extensions","--disable-component-update","--disable-sync","--no-first-run",
  "--no-default-browser-check","--user-data-dir="+profile,"--disk-cache-dir="+join(profile,"cache"),
  "--host-resolver-rules=MAP * ~NOTFOUND","about:blank"
],{stdio:["ignore","ignore","pipe","pipe","pipe"]});
const waiting=new Map(), problems=[], network=[], loaded=new Set(), decoder=new StringDecoder("utf8");
const downloads=new Map();
let seq=0, partial="", sessionId, atlasTarget, stderr="", closed=false;
// An exited headless browser can leave a sandbox helper holding stderr.
// Wait for the browser's exit status and release our copy of that pipe.
// Waiting for every inherited descriptor can hang an otherwise finished check.
const shutdown=new Promise(resolve=>chrome.once("exit",(code,signal)=>{
  closed=true;
  chrome.stderr.destroy();
  resolve({code,signal});
}));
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
      if(url.startsWith("file:") && url.endsWith(".js")) loaded.add(url);
    } else if(msg.method==="Browser.downloadWillBegin" || msg.method==="Browser.downloadProgress") {
      const {guid}=msg.params;
      downloads.set(guid,{...downloads.get(guid),...msg.params});
    }
  }
});
function call(method,params={},sid=sessionId) {
  return new Promise((resolve,reject)=>{
    const id=++seq;
    const timer=setTimeout(()=>reject(new Error("Chrome timeout for "+method+" "+stderr)),60000);
    waiting.set(id,reply=>{
      clearTimeout(timer);
      if (reply.error) reject(new Error(method+" "+reply.error.message));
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
async function until(condition,reason,timeout=30000) {
  const end=Date.now()+timeout;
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
  writeFileSync(join(evidenceDir,name+".png"),Buffer.from(data,"base64"),{flag:"wx"});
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
async function key(id,k,shift=false) {
  await evaluate(el(id)+".focus()");
  const code={Enter:13,Escape:27,ArrowUp:38,ArrowDown:40,ArrowLeft:37,ArrowRight:39,Home:36,End:35}[k];
  for (const type of ["keyDown","keyUp"]) {
    // Native buttons need the Enter character as well as the keydown event.
    const character=k==="Enter" && type==="keyDown"?{text:"\r",unmodifiedText:"\r"}:{};
    await call("Input.dispatchKeyEvent",{type,key:k,code:k,windowsVirtualKeyCode:code,modifiers:shift?8:0,...character});
  }
}
async function ready(id) {
  await until(el("record")+".dataset.id==="+JSON.stringify(id),"Activity failed "+id);
}
async function downloaded(button,name) {
  const folder=join(evidenceDir,"exports");
  mkdirSync(folder,{recursive:true});
  assert.equal(realpathSync(folder),folder);
  await call("Browser.setDownloadBehavior",{behavior:"allowAndName",downloadPath:folder,eventsEnabled:true},null);
  downloads.clear();
  await click(button);
  // The external disk can be busy replaying survey tiles. Wait for Chrome to
  // finish writing the download before checking the actual bytes on that disk.
  const end=Date.now()+90000;
  while(Date.now()<end) {
    if(problems.length) throw new Error(problems.join("\n"));
    const status=[...downloads.values()][0];
    if(status?.state==="canceled") throw new Error("Canceled download "+name);
    if(status?.state==="completed") {
      assert.equal(downloads.size,1);
      assert.equal(status.suggestedFilename,name);
      assert.match(status.guid,/^[0-9a-f-]+$/i);
      const data=readFileSync(join(folder,status.guid),"utf8");
      const result=JSON.parse(data);
      assert.equal(result.sha256.surveyCatalog,manifest.activity_catalog);
      assert.equal(result.sha256.overlappingPhotos,manifest.aerial?.repeated??null);
      assert.equal(result.edition,sample?"test selection":review?"isolated full check":"published");
      console.log("Export",name,"SHA-256",createHash("sha256").update(data).digest("hex"));
      passed+=6;
      return result;
    }
    await delay(60);
  }
  const states=[...downloads.values()].map(d=>[d.suggestedFilename,d.state,d.receivedBytes,d.totalBytes]);
  throw new Error("Missing download "+name+" after 90 s, download events "+JSON.stringify(states));
}
async function loadAtlas() {
  // Target creation and attachment belong to the browser. No commands
  // should use the previous renderer's session after it has been closed.
  const {targetId}=await call("Target.createTarget",{url:"about:blank"},null);
  atlasTarget=targetId;
  sessionId=(await call("Target.attachToTarget",{targetId,flatten:true},null)).sessionId;
  await call("Page.enable");await call("Runtime.enable");await call("Network.enable");
  await call("Network.setCacheDisabled",{cacheDisabled:true});
  await viewport(1480,1040);
  await call("Page.navigate",{url:pathToFileURL(page).href});
  await until(el("record")+"?.dataset.id || "+el("notice")+"?.role==='alert'","Opening page");
  const first=await evaluate(el("record")+".dataset.id");
  if (!first) throw new Error(await evaluate(el("notice")+".textContent"));
  return first;
}
async function open() {
  const first=await loadAtlas();
  console.log("Chrome",await evaluate("navigator.userAgent.match(/Chrome\\/[0-9.]+/)[0]"));
  await test(el("list")+".children.length==="+rows.length,"Activity inventory");
  await test(el("sample-note")+".hidden==="+!isolated,"Publication status");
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
const textHas=(id,v)=>el(id)+".textContent.includes("+JSON.stringify(v)+")";
async function photoReady(pair) {
  const good=el("photo-scene")+".dataset.feeds"+(pair?"==="+JSON.stringify(pair):"");
  await until(good+" || "+el("photo-message")+".role==='alert'","Loading photos "+(pair||""),120000);
  assert.ok(await evaluate(good),"Photo failure "+await evaluate(el("photo-message")+".textContent"));
}
async function openPhotos(pair) {
  await evaluate("document.querySelector('[data-target=aerial]').click()");
  await photoReady(pair);
}
async function siteReady() {
  await until("!"+el("site-result")+".hidden || "+el("site-message")+".role==='alert'","Eight flights",120000);
  await test("!"+el("site-result")+".hidden","Complete point history");
}
async function pointHistory(home) {
  await click("site-follow");await siteReady();
  const saved="#id="+home+"&year=2025&at=190,571";
  assert.equal(await evaluate("location.hash"),saved);passed++;
  await test(textHas("site-support","24.42 m")+" && "+textHas("site-support","11766181905")+
    " && "+textHas("site-runs","1985–2024 Stable · 2025 Tree removal"),"Measurements and native change history");
  await screen("site","#site");
  const file=await downloaded("site-save","site-"+home+"-190-571.json");
  assert.equal(file.projection.photo,"EPSG:5070");
  assert.ok(file.projection.surveyAndLCMS.includes("WGS 84"));passed+=2;
  assert.deepEqual(file.point,{column:190,row:571,eastingM:319975.5,northingM:888013.5});
  assert.deepEqual(file.annual.codes,[...Array(40).fill(15),9]);
  assert.equal(file.primary.values.screenedFirst,111);
  assert.equal(file.primary.values.above5M,96);
  assert.ok(Math.abs(file.primary.values.firstP95M-24.419792)<1e-6);passed+=5;
  // Rasterio reads of all eight original exports, at the point, in its
  // native LCMS square, and over the entire displayed 121 by 121 RGB crop.
  const source=[
    [[70,94,90,89],.15272240,"5cc9587be669506af2fea98474b1997acc5666f6ec3ad6160570cf772c9a4001"],
    [[63,71,68,94],.21974134,"64de221efcc8431c5011fd2f4ebeade9384d697ab60a28262f331a667f61cef9"],
    [[96,119,74,177],.33022569,"a40a3d30e968069fef0d4d3636272ac884d17951f278a90185d41f9374504a14"],
    [[120,160,96,194],.12437722,"e1903d49e887fcea14b6580d0004563821a31d1e9d87b349ba9acd7ad89f3165"],
    [[89,122,78,155],.16635502,"9ef57bbb2b6edb496faee597e6f02c7b757693b3d72ed3403d973095321efc96"],
    [[148,170,131,212],.24611954,"abcd3f5b18fa8613f04fb2199f55dcb17e75f4700b90503af02ae59c237b74bb"],
    [[41,54,51,87],.19826988,"9909a27383b27dc02a23b412b840ffca68ca3575ebd48f8a754f810b3bda80c2"],
    [[52,68,83,87],.04018418,"86326cfb56ea8057ce4d2c8a87f63eedd5fd7886c15406686d788b2914b78535"]
  ];
  await click("site-marks");
  const crops=await evaluate("Array.from(document.querySelectorAll('#site-grid canvas'),c=>"+
    "Array.from(c.getContext('2d').getImageData(0,0,c.width,c.height).data).filter((_,i)=>i%4!==3))");
  assert.equal(crops.length,8);assert.equal(file.readings.length,8);passed+=2;
  source.forEach(([bands,mean,digest],i)=>{
    const f=file.readings[i];
    assert.deepEqual(f.point.bands,bands);
    assert.deepEqual(f.center3m,f.point);
    assert.equal(f.timing,"Before");
    assert.equal(f.square30m.defined,900);
    assert.equal(Object.values(f.square30m.dates).reduce((a,b)=>a+b),900);
    assert.ok(Math.abs(f.square30m.meanRatio-mean)<5.1e-9);
    assert.equal(createHash("sha256").update(Buffer.from(crops[i])).digest("hex"),digest);
    passed+=7;
  });
  await change("site-band","cir");await change("site-size","61");
  await test("Array.from(document.querySelector('#site-grid canvas').getContext('2d').getImageData(30,30,1,1).data)"+
    ".join(',')==='89,70,94,255'","Color infrared uses NIR, R, G at the point");
  await change("site-band","ratio");await change("site-size","241");await click("site-marks");
  await test("document.querySelector('#site-grid canvas').width===241 && "+textHas("site-key","Brown"),"Index mode");
  await change("site-year",2003,"input");
  await test(textHas("site-class","2003 · Stable")+" && "+el("year")+".value==='2003' && "+
    "location.hash.endsWith('year=2003&at=190,571')","Native year and point persist");
  await change("site-band","rgb");await change("site-size","121");
  await evaluate(el("site-grid")+".children[2].click()");await photoReady("2013/2015");
  await test(textHas("photo-last","96 / 119 / 74 / 177"),"Place flight over the same point");
  await key("photo-map","ArrowRight");
  await test(textHas("photo-at","319,976.5")+" && "+textHas("site-coordinates","319,975.5"),"Point stays fixed");
  await click("site-close");
  await test(el("site")+".hidden && !location.hash.includes('&at=')","Clear point and bookmark");
  await evaluate("location.hash="+JSON.stringify(saved));await ready(home);await siteReady();
  await test(textHas("site-class","2025 · Tree removal")+" && "+textHas("site-coordinates","319,975.5"),
    "Reload all eight flights from a link");
  await evaluate("(() => {const old=window.aerialRecord;window.aerialRecord=(key,feed,data)=>{"+
    "window.aerialRecord=old;old(key,feed,'AA'+data.slice(2))}})()");
  await click("site-follow");await until(el("site-message")+".role==='alert'","Bad sequence");
  await test(el("site-result")+".hidden && "+el("site-save")+".disabled && !"+el("photo-scene")+
    ".hidden && !"+el("site-grid")+".children.length","Failed sheet cannot leak stale data or hide pair");
  await click("site-retry");await siteReady();
  await evaluate(el("site-follow")+".click();"+el("site-close")+".click()");
  await change("photo-a","2010");await photoReady("2010/current");
  await test(el("site")+".hidden && !"+el("site-grid")+".children.length","Closing cancels a pending sequence");
  await pick(home);await openPhotos("2023/current");
}
async function photoControls(home) {
  if(!flights[home]) return;
  await openPhotos("2023/current");
  await test(textHas("photo-when","Both before completion · 2025-08-13")+" && "+
    textHas("photo-period","2025-07-29"),"Calendar before late completion");
  await test(el("photo-estimate")+".hidden && "+textHas("photo-result","No completely dated campaign follows"),
    "No substitution for a missing endpoint");
  if(alignment) await test(textHas("shift-result","No completely dated campaign follows")+" && !"+
    el("shift-grid")+".textContent","Displacement needs the original campaign pair");
  await test(el("campaigns")+".querySelectorAll('tbody tr').length===8","Eight campaigns");
  // Direct rasterio reads of the original four-band TIFFs at row 571,
  // column 190, and its eastern neighbor, counting from zero.
  await test(textHas("photo-first","41 / 54 / 51 / 87")+" && "+textHas("photo-last","52 / 68 / 83 / 87")+
    " && "+textHas("photo-at","319,975.5")+" && "+textHas("photo-at","888,013.5"),"Co-registered image values");
  await test(textHas("photo-last","0.2518")+" && "+textHas("photo-change","At the 3 m sample center"),
    "Measured centre and ratio");
  await test(textHas("source-b","m_3109259_se_15_060_20250729")+" && "+
    textHas("source-b","5c9cfc49c906a9e34c61933f89d0ab9f9f7c79a6fe4123b92257630fd4061637"),"Tile identity");
  await screen("photo","#aerial");
  await pointHistory(home);
  await key("photo-map","ArrowRight");
  await test(textHas("photo-last","54 / 68 / 88 / 109")+" && "+textHas("photo-change","Nearest 3 m"),
    "Neighboring 1 m cell with different data");
  await click("photo-plus");
  await test(textHas("photo-scale","1.6×"),"Photo zoom");
  await click("photo-fit");await click("photo-section");
  await test(textHas("cell","P95 24.42 m")+" && "+el("offset")+".value==='572'","Profile at same map point");
  await click("map-photo");await photoReady("2023/current");
  await test(textHas("photo-last","54 / 68 / 88 / 109"),"Survey to photo at the same location");
  const layers=new Set();
  for (const band of ["rgb","cir","nir","ratio","dates"]) {
    await change("photo-band",band);
    const data=await evaluate(el("photo-map")+".toDataURL()");
    assert.ok(data.length>5000 && !layers.has(data),"Different photo layer "+band);
    layers.add(data);passed++;
    if(band==="cir") await screen("infrared","#aerial");
  }
  await change("photo-mode","change");
  await test(el("photo-band")+".disabled && "+textHas("photo-key","−0.5"),"Difference legend");
  await screen("change-photo","#aerial");
  await change("photo-band","rgb");
  await change("photo-mode","swipe");
  await change("photo-split",12,"input");await delay(140);
  const partial=await evaluate(el("photo-map")+".toDataURL()");
  await change("photo-split",85,"input");await delay(140);
  assert.notEqual(partial,await evaluate(el("photo-map")+".toDataURL()"),"Swipe moves comparison");passed++;
  await change("photo-method","prior");
  await test(textHas("photo-estimate","-0.1620")+" && "+textHas("photo-estimate","3,547"),
    "Supported change entirely before completion");
  await change("photo-a","2010");
  await photoReady("2010/current");
  await test(textHas("photo-first","73 / 98 / 92 / 111")+" && !"+el("photo-align")+".hidden && "+
    textHas("photo-test","Different from photos"),"Browsing leaves fixed comparison intact");
  await click("photo-align");await photoReady("2023/current");
  await test(el("photo-align")+".hidden","Return to the selected study pair");
  const older="4452055010602";
  if(flights[older]) {
    await pick(older);await openPhotos("2015/2017");
    await test(textHas("photo-first","65 / 92 / 69 / 136")+" && "+textHas("photo-last","77 / 119 / 89 / 131"),
      "Independent event pixel");
    await test(textHas("photo-when","Flights bracket completion")+" && "+textHas("photo-strata","2015-07-24")+
      " && "+textHas("photo-strata","2017-09-09"),"Study dates");
    await test(textHas("photo-membership","Included · date-pair weight 1,965"),"Selected 3 m center contributes");
    await click("photo-zones");
    await test(textHas("photo-key","Interior centers")+" && "+textHas("photo-key","Exterior centers"),"Zone overlay");
    await screen("zones","#aerial");
    await screen("matches",".pair-title");
    if(alignment) {
      await evaluate(el("displacement")+".open=true");
      await test(textHas("shift-result","1,965 of 1,965")+" && "+textHas("shift-result","0.00191")+
        " && "+textHas("shift-grid","+0.0115")+" && "+textHas("shift-grid","+0.0142"),
        "Same-day 3 m offsets in Kisatchie");
      await screen("offsets",".pair-title");
    }
    for (const [v,delta,count] of [["deep","+0.0159","1,784"],["far","+0.0103","1,018"],
      ["shared","+0.0134","1,965"],["season","+0.0134","1,965"],["prior","+0.0329","1,965"],
      ["primary","+0.0134","1,965"]]) {
      await change("photo-method",v);
      await photoReady(v==="prior"?"2013/2015":"2015/2017");
      await test(textHas("photo-estimate",delta)+" && "+textHas("photo-estimate",count),"Estimate "+v);
      if(alignment) await test(el("displacement")+".hidden==="+(v!=="primary"),"Displacement only on primary "+v);
    }
    await change("photo-a","2023");
    await change("photo-b","2015");
    await photoReady("2013/2015");
    await test(textHas("photo-first","93 / 109 / 90 / 119"),"Rapid pair changes keep only the latest");
    await change("photo-a","2010");await pick(home);
    await openPhotos("2023/current");
    await test(textHas("photo-last","52 / 68 / 83 / 87"),"Previous activity results stay hidden");
  }
  for(const expr of ["[key,'2011',data]","[key,feed,'AA'+data.slice(2)]"]) {
    await evaluate("(() => {const old=window.aerialRecord;window.aerialRecord=(key,feed,data)=>{"+
      "window.aerialRecord=old;old(..."+expr+")}})()");
    await change("photo-a","2010");
    await until(el("photo-message")+".role==='alert'","Bad photograph");
    await test(el("photo-scene")+".hidden && !"+el("photo-scene")+".dataset.feeds && !"+el("record")+
      ".hidden && !"+el("photo-last")+".textContent","Corrupt image hides old measurements and leaves survey available");
    await click("photo-retry");await photoReady("2010/current");
    await change("photo-a","2023");await photoReady("2023/current");
  }
  await viewport(390,844,true);await pick(home);await openPhotos("2023/current");
  await widthCheck();
  await test(el("photo-mode")+".value==='swipe'","Phone starts with swipe");
  await screen("mobile-photo","#aerial");
  await click("site-follow");await siteReady();await widthCheck();
  await screen("mobile-site","#site");
  await viewport(320,720,true);await widthCheck();await click("site-close");await viewport(390,844,true);
  await change("photo-method","prior");
  await screen("mobile-matches",".pair-title");
  await viewport(320,720,true);await widthCheck();
  await viewport(1480,1040);
  await pick(home);
  if(!sample) {
    const partial=new Set();
    const [header,...images]=readFileSync(join(dirname(photos),"photos.csv"),"utf8").trimEnd().split(/\r?\n/);
    // The nominal resolution field can contain a comma. Read both counts from the numeric suffix.
    const fields=header.split(","),index=name=>fields.indexOf(name)-fields.length;
    for(const row of images) {
      const values=row.split(",");
      if(Number(values.at(index("valid")))<Number(values.at(index("centers")))) partial.add(values[0]);
    }
    const overall=readAerialSummary("alignment-summary.csv").find(r=>r.label==="All records");
    for(const [filter,count] of [["noafter",127],["mixed",481],["incomplete",partial.size],
      ["reversal",249],
      ["spans",Number(overall.spans_zero)],["photopair",Number(overall.primary)],["photogap",rows.length-overall.primary]]) {
      await change("evidence",filter);
      await test(el("list")+".children.length==="+count,"Flight filter "+filter);
    }
    await click("reset");await pick(home);
  }
}

function unquotedTable(path,count) {
  const csv=readFileSync(path,"utf8");
  assert.ok(!csv.includes('"') && !csv.includes("\r"),"Unexpected quoting or newline in "+path);
  const [header,...lines]=csv.trimEnd().split("\n"), names=header.split(",");
  assert.equal(lines.length,count);
  assert.equal(new Set(names).size,names.length);
  return lines.map(line=>{
    const values=line.split(",");
    assert.equal(values.length,names.length);
    return Object.fromEntries(names.map((k,i)=>[k,values[i]]));
  });
}
// Derive both bookmarks from the projected position in the CSV, independently
// of the local offsets and image lists embedded by the page builder.
function sharedLocations() {
  const dir=dirname(photos);
  const plan=JSON.parse(readFileSync(join(dir,"windows.json"),"utf8")).activities;
  const out=new Map();
  for(const r of unquotedTable(join(dir,"repeated.csv"),6016)) {
    const {activity_a:a,activity_b:b,campaign,day}=r;
    function link(key,other) {
      const {left,top}=plan[key].window;
      const u=Number(r.east_m)-left-.5,v=top-Number(r.north_m)-.5;
      return "#id="+key+"&year="+day.slice(0,4)+"&at="+u+","+v+"&peer="+other+"&flight="+campaign;
    }
    for(const [id,peer] of [[a,b],[b,a]]) {
      if(!out.has(id)) out.set(id,new Map());
      const byPeer=out.get(id);
      if(!byPeer.has(peer)) byPeer.set(peer,[]);
      byPeer.get(peer).push({campaign,centers:Number(r.positions),
        links:Number(r.compared)?[link(id,peer),link(peer,id)]:[]});
    }
  }
  return out;
}
let sharedPairs=0,sharedRows=0,sharedLinks=0;
async function visitShared(id) {
  const expected=overlaps?.get(id);
  if(!expected) {
    await test(el("same-ground")+".hidden && !"+el("shared-peer")+".children.length && !"+
      el("shared-example")+".children.length","No stale shared image "+id);
    return;
  }
  const actual=await evaluate(`(()=>{
    const select=document.getElementById("shared-peer"), panel=document.getElementById("same-ground");
    if(panel.hidden) throw new Error("Missing shared photographs");
    return Array.from(select.options,option=>{
      select.value=option.value;
      select.dispatchEvent(new Event("change"));
      const buttons=document.querySelectorAll("#shared-years button");
      const links=Array.from(buttons,b=>{
        b.click();
        return [b.value,...Array.from(document.querySelectorAll("#shared-example a"),a=>a.hash)];
      });
      return [option.value,document.getElementById("shared-study").hidden,links];
    });
  })()`);
  assert.deepEqual(actual.map(r=>r[0]).sort(),[...expected.keys()].sort(),"Overlap roster "+id);passed++;
  for(const [peer,hidden,links] of actual) {
    const items=expected.get(peer);
    assert.equal(hidden,items[0].centers===0);
    assert.deepEqual(links,hidden?[]:items.map(r=>[r.campaign,...r.links]),"Same-location links "+id+" and "+peer);
    passed+=2;
    if(id<peer) {
      sharedPairs++;
      sharedRows+=items.length;
      sharedLinks+=links.reduce((n,l)=>n+l.length-1,0);
    }
  }
}
async function sharedControls(home) {
  if(sample) return;
  for(const [filter,n] of [["sharedPhoto",699],["sharedGap",2]]) {
    await change("evidence",filter);
    await test(el("list")+".children.length==="+n,"Shared image support "+filter);
  }
  const gap="6252674010602";
  await pick(gap);
  await openPhotos();
  await key("photo-overlap","Enter");
  await test(el("same-ground")+".open && document.activeElement==="+el("shared-peer")+" && "+
    textHas("shared-count","131,082 shared")+" && "+textHas("shared-example","0 of 131,075 differ")+
    " && "+textHas("shared-example","Missing image on either side 7"),"Seven excluded observations");
  await screen("shared-gap","#same-ground");
  await click("reset");await pick(home);
  await test(textHas("shared-count","no 1 m centers")+" && "+el("shared-study")+".hidden && !"+
    el("shared-example")+".children.length","Positive area without shared pixels");
  const a="2654207010602",b="4788849010602";
  await pick(a);await openPhotos();await click("photo-overlap");
  await change("shared-peer",b);
  await evaluate("document.querySelector('#shared-years button').click()");
  await test(textHas("shared-example","295,091.5")+" && "+textHas("shared-example","974,293.5")+
    " && "+textHas("shared-example","85 / 112 / 104 / 198")+" && "+textHas("shared-example","2010-07-15"),
    "Same day and bands at a shared position");
  await screen("shared-exports","#same-ground");
  await viewport(390,844,true);await widthCheck();await screen("mobile-shared","#same-ground");
  await viewport(320,720,true);await widthCheck();await viewport(1380,930);
  await evaluate("document.querySelector('#shared-example a:last-child').click()");
  for(const [id,at] of [[b,"806,241"],[a,"296,61"]]) {
    await ready(id);await siteReady();
    await test("location.hash.includes('&at="+at+"&peer=') && "+textHas("site-coordinates","295,091.5")+
      " && "+textHas("site-coordinates","974,293.5")+" && "+textHas("site-readings","85 / 112 / 104 / 198")+
      " && document.querySelector('#site-grid [aria-current] strong').textContent==='2010'",
      "Open the correct shared pixel in "+id);
    if(id===b) {
      await screen("site-shared","#site");
      await evaluate("document.querySelector('#site-shared a').click()");
    }
  }
  await click("site-close");
  await test("!location.hash.includes('&peer=') && !location.hash.includes('&flight=') && "+
    el("site-shared")+".hidden","Clear shared point");
  for(const bad of ["&at=296,62&peer="+b+"&flight=2010","&at=296,61&peer="+b,
    "&at=296,61&peer="+b+"&flight=2010&flight=2010","&peer="+b+"&flight=2010"]) {
    await evaluate("location.hash="+JSON.stringify("id="+a+bad));
    await until(el("notice")+".role==='alert'","Invalid pair bookmark");
    await test(el("record")+".hidden","Bad shared link rejected");
    await pick(home);
  }
}
async function visitFrames(id) {
  const record=flights[id];
  if(!record) {
    assert.ok(sample,"No flight record for "+id);
    await test(el("photo-load")+".hidden && "+el("photo-study")+".hidden","Sample has no photo selection");
    return 0;
  }
  await openPhotos();
  if(alignment) await test("!"+el("displacement")+".hidden && "+el("shift-result")+
    ".textContent.length>0 && !/undefined|NaN|Infinity/.test("+el("displacement")+".textContent)",
    "Check common support or explicit exclusions "+id);
  const feeds=Object.keys(record.campaigns).sort();
  assert.equal(feeds.length,8);
  for(let k=0;k<8;k+=2) {
    const pair=feeds.slice(k,k+2);
    await evaluate(el("photo-a")+".value="+JSON.stringify(pair[0]));
    await change("photo-b",pair[1]);
    await photoReady(pair.join("/"));
    const evidence=await evaluate("["+[el("photo-study")+".dataset.id", el("source-a")+".textContent",
      el("source-b")+".textContent", el("photo-probe")+".textContent",
      el("photo-map")+".width",el("photo-map")+".height",el("photo-scene")+".hidden"].join(",")+"]");
    const [key,left,right,values,width,height,hidden]=evidence;
    const year=f=>f==="current"?"":f;
    assert.ok(key===id && left.includes(year(pair[0])) && right.includes(year(pair[1])) &&
      left.includes("Packet SHA-256") && right.includes("Packet SHA-256") &&
      values.includes("EPSG 5070") && !/undefined|NaN|Infinity/.test(values) &&
      width>200 && height>200 && !hidden,"Photo pair "+id+" "+pair.join("/"));
    passed++;
  }
  return feeds.length;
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
  for (const layer of ["terrain","slope","density","p95","over2","over5","availability",
    "neighbors","radius","dem","difference","shared","change"]) {
    await change("layer",layer);
    const sample=await evaluate(el("map")+".toDataURL()");
    assert.ok(!views.has(sample),"Duplicate map for "+layer);
    views.add(sample);passed++;
    if(layer==="radius") {
      await test(el("shade")+".disabled && "+textHas("cell","bins within")+" && "+textHas("map-help","10 m"),
        "Read the local ground plane support");
      await screen("fit-radius","#views");
    }
    if(layer==="availability") await test(textHas("legend","Ground without first")+" && "+textHas("legend","Neither"),
      "Separate missing terrain and missing heights on inset");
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
async function areasAndComparisons(home) {
  const contains=(id,value)=>el(id)+".textContent.includes("+JSON.stringify(value)+")";
  const has=id=>rows.some(r=>r.id===id);
  await test(contains("comparison-tally","202 removal · 12 other · 43 excluded"),"Strict membership");
  await test(contains("contrast-plot","-2.31 m")+" && "+contains("contrast-plot","-15.83 pp"),
    "First-return mean P95 and cover differences");
  await screen("compare","#compare");
  await click("map-groups");
  await test(el("layer")+".value==='groups' && "+el("core")+".disabled","Eligibility layer");
  await test(contains("legend","Tree removal · 202")+" && "+contains("legend","Other observed classes · 12"),
    "Groups on the map");
  await test(contains("legend","Removal or fire in the gap · 10"),"Gap exclusion");
  await screen("groups","#views");
  for (const [i,n] of [202,211,208,202,202,0].entries()) {
    await change("variant",i);
    await test(contains("comparison-tally",n+" removal"),"Method "+i+" support");
    if (i===4) {
      await test(el("terrain-matches")+".querySelectorAll('tbody tr').length>0 && !"+
        el("terrain-matches")+".hidden","Elevation and slope bins");
    }
  }
  await test(contains("comparison-note","beyond 2025")+" && !"+el("contrast-plot")+".children.length",
    "Withhold the incomplete three-year period");
  await test(contains("legend","Outside the annual series · 257"),"Change method updates pixel eligibility");
  await change("variant",0);
  await change("layer","p95");
  await click("related");
  await test(el("query")+".value==='unit=5744129010602' && "+el("list")+".children.length==="+
    (sample?rows.filter(r=>[home,"4524979010602"].includes(r.id)).length:15),"Exact unit membership");
  await click("reset");
  if (!sample) {
    for (const [filter,count] of [["area10",164],["area25",65],["factor",24],["overlap",176],["fiscal",324],
        ["gridEdge",4],["insetEdge",414]]) {
      await change("evidence",filter);
      await test(el("list")+".children.length==="+count,"Area filter "+filter);
    }
    await click("reset");
  }
  for (const [filter,supported] of [["compared",true],["held",false]]) {
    await change("evidence",filter);
    await test(el("list")+".children.length==="+rows.filter(r=>(r.comparison==="ok")===supported).length,
      "Comparison filter "+filter);
  }
  await click("reset");
  if(has("4600676010602")) {
    await pick("4600676010602");
    await click("grid-title");
    await test(el("grid-differences")+".open && "+contains("grid-changes","266,758.5")+
      " && "+contains("grid-changes","885,808.5")+" && "+contains("grid-changes","ImagesProjection")+
      " && "+contains("area-grids","15,594 centers")+" && "+contains("area-grids","15,595 centers"),
      "Image-only center from the projection and the original survey denominator");
    await screen("boundaries","#acreage");
    await pick(home);
  }
  const winn="AC1861343010602", sanitation="4477535010602", neighbor="6371350010602";
  if (has(winn)) {
    await pick(winn);
    await test(contains("area-size","27.78 ac")+" && "+contains("area-bars","74.00 ac")+
      " && "+el("overlap-list")+".hidden && !"+el("area-warning")+".hidden","Reported and mapped Winn area");
    await test(contains("area-grids","12,488 centers")+" && "+contains("area-grids","127 centers"),
      "Acreage from the correct center counts");
    await click("area-warning");
    await test(el("acreage")+".getBoundingClientRect().top<innerHeight","Warning reaches source evidence");
  }
  if (has(sanitation)) {
    await change("sort","gap");
    await test(el("list")+".firstChild.dataset.id==="+JSON.stringify(sanitation),"Extreme discrepancy first");
    await pick(sanitation);
    await test(contains("area-bars","39.00 ac")+" && "+contains("area-bars","870.00 ac")+" && "+
      contains("area-bars","38.84 ac"),"All three acreage measures");
    await test("Array.from(document.querySelectorAll('#area-bars i')).every(b=>b.offsetHeight>0 && b.offsetWidth>0)"+
      " && document.querySelector('#area-bars .report').offsetWidth>20*document.querySelector('#area-bars .shape').offsetWidth",
      "Visible bars share an absolute scale");
    await evaluate(el("overlap-list")+".open=true");
    await screen("area","#acreage");
    if (has(neighbor)) {
      await evaluate("document.querySelector('#overlap-links a[href=\"#id="+neighbor+"\"]').click()");
      await ready(neighbor);
      await test(el("overlap-links")+".children.length===23","Follow a real positive-area overlap");
    }
  }
  await click("reset");await pick(home);
}
function readAerialSummary(name) {
  // Only the first field, the activity label, can contain a comma. Read
  // the numeric suffix independently of the inline JS selection logic.
  const [head,...lines]=readFileSync(join(dirname(photos),name),"utf8").trimEnd().split(/\r?\n/);
  const fields=head.split(",").slice(1);
  return lines.map(line=>{
    const parts=line.split(","),suffix=parts.splice(-fields.length);
    const label=parts.join(",").replace(/^"|"$/g,"").replace(/""/g,'"');
    return {label,...Object.fromEntries(fields.map((field,i)=>[field,suffix[i]]))};
  });
}
function compareSummaryValue(actual,reference) {
  if(reference==="") assert.equal(actual,null);
  else assert.ok(Number.isFinite(actual) && Math.abs(actual-Number(reference))<1e-10,actual+" vs "+reference);
  passed++;
}
async function compareFlightRules() {
  const expected=new Map();
  let comparison;
  for(const values of readAerialSummary("aerial-summary.csv")) {
    const {label}=values;
    if(!expected.has(label)) expected.set(label,new Map());
    expected.get(label).set(values.contrast,values);
  }
  const compare=compareSummaryValue;
  await evaluate("document.querySelector('#matched-rules summary').click()");
  for(const rule of ["deep","far","shared","season","prior"]) {
    await change("other-rule",rule);
    await test(el("matched-rules")+".open && !"+el("matched-rules")+".hidden && "+
      "!/undefined|NaN|Infinity/.test("+el("matched-table")+".textContent)","Compare rule "+rule);
    const file=await downloaded("save-comparison","activities-event-vs-"+rule+"-activity.json");
    comparison=file;
    const paired=file.sameActivities;
    assert.equal(paired.rule,rule);
    assert.equal(file.records.length,rows.length);
    assert.equal(file.records.filter(r=>r.value!=null && r.alternative.value!=null).length,paired.summary[0].both);
    assert.ok(file.records.every(r=>(r.alternative.value!=null)===(r.alternative.reason==="ok")));
    passed+=4;
    if(!sample) assert.equal(paired.summary.length,expected.size);
    for(const [label,methods] of expected) {
      const g=paired.summary.find(r=>r.label===(label==="All records"?"All selected":label));
      const base=methods.get("primary_alongside_"+rule),delta=methods.get("primary_minus_"+rule);
      compare(g.main,methods.get("primary").supported);
      compare(g.other,methods.get(rule).supported);
      compare(g.both,base.supported);
      compare(g.mainMean,base.mean);
      compare(g.difference,delta.mean);compare(g.medianDifference,delta.median);
      compare(g.omitDistrict?.[0]??null,delta.min_drop_district);
      compare(g.omitDistrict?.[1]??null,delta.max_drop_district);
      compare(g.otherMean,base.mean===""?"":Number(base.mean)-Number(delta.mean));
    }
    if(rule==="season") {
      await screen("matched-rules","#matched-rules");
      await viewport(320,720,true);await widthCheck();
      await test(el("matched-table")+".scrollWidth<="+el("matched-table")+".clientWidth && "+
        "getComputedStyle(document.querySelector('#matched-table tbody tr')).display==='grid'",
        "Mobile flight comparison keeps the difference beside both means");
      await screen("mobile-rules","#matched-rules");await viewport(1480,1040);
    }
  }
  await change("group-by","district");
  await test(el("matched-table")+".querySelectorAll('tbody tr').length==="+el("selection-plot")+".children.length",
    "Matching districts on the shared sample");
  await change("group-by","activity");
  await evaluate("document.querySelector('#matched-rules summary').click()");
  console.log("Checked five alternative rules across",expected.size,"groups against aerial-summary.csv");
  await inspectChanges(comparison);
}
async function inspectChanges(file) {
  // Use the table on disk for the coordinates and counts, including reported zeros.
  const [head,...lines]=readFileSync(join(dirname(photos),"aerial-contrasts.csv"),"utf8").trimEnd().split(/\r?\n/);
  const columns=head.split(","),source=new Map();
  for(const line of lines) {
    const fields=line.split(",");
    const field=k=>fields.at(columns.indexOf(k)-columns.length);
    const value=k=>field(k)===""?null:Number(field(k));
    if(field("variant")==="primary") source.set(fields[0],["change_in","change_out","contrast","matched","weight"].map(value));
  }
  for(const r of file.records) {
    assert.deepEqual([r.inside,r.outside,r.value,r.matched,r.weight],source.get(r.id)??Array(5).fill(null));
    passed++;
  }
  const rows=file.records.filter(r=>r.value!=null).sort((a,b)=>a.value-b.value||a.id.localeCompare(b.id));
  assert.equal(rows.length,file.components[0].n);
  assert.equal(rows.filter(r=>r.inside*r.value<0).length,file.components[0].opposite);
  passed+=2;
  if(!rows.length) {
    await test(el("change-points")+".hidden","No plot without matched records");return;
  }
  if(!sample) {
    assert.equal(file.components[0].n,1132);assert.equal(file.components[0].opposite,249);
    assert.equal(file.components.find(g=>g.label==="Stand Clearcut").opposite,7);
    assert.equal(file.components.find(g=>g.label==="Commercial Thin").opposite,189);
    passed+=4;
  }
  await evaluate("document.querySelector('#change-points summary').click()");
  await key("change-which","Home");await test(textHas("change-key",rows[0].id),"Smallest contrast");
  await key("change-which","End");await test(textHas("change-key",rows.at(-1).id),"Largest contrast");
  const row=rows.find(r=>r.id==="4452055010602")??rows[0];
  const unit=Math.max(.1,Math.ceil(10*Math.max(...rows.flatMap(r=>[Math.abs(r.inside),Math.abs(r.outside)])))/10);
  const x=(252+172*row.outside/unit)/450,y=(200-172*row.inside/unit)/450;
  await evaluate("(()=>{const el="+el("change-plot")+",b=el.getBoundingClientRect();"+
    "el.dispatchEvent(new MouseEvent('click',{clientX:b.left+b.width*"+x+",clientY:b.top+b.height*"+y+"}))})()");
  // The browser rounds mouse events to CSS pixels. Dense groups need the slider to disambiguate.
  const chosen=await evaluate(el("change-which")+".valueAsNumber");
  assert.ok(Math.hypot(rows[chosen].inside-row.inside,rows[chosen].outside-row.outside)<.02);passed++;
  await change("change-which",rows.indexOf(row),"input");
  await test(textHas("change-key",row.id),"Select exact activity by rank");
  await screen("aerial-components","#change-points");
  await viewport(320,720,true);await widthCheck();
  await test(el("change-points")+".scrollWidth<="+el("change-points")+".clientWidth","Mobile plot fits");
  await screen("mobile-components","#change-points");
  await viewport(1480,1040);
  await click("change-open");await ready(row.id);await photoReady();
  await test("!"+el("selection-panel")+".open && "+el("photo-method")+".value==='primary' && "+
    el("photo-align")+".hidden && document.activeElement==="+el("aerial-title"),"Open the measured pair");
  if(row.id==="4452055010602") await test(textHas("photo-estimate","-0.1448")+" && "+
    textHas("photo-estimate","-0.1583")+" && "+textHas("photo-estimate","+0.0134"),"Matched date reversal");
  await click("selection-open");
  await evaluate("document.querySelector('#change-points summary').click()");
  console.log("Compared",file.records.length,"interior and nearby measurements with CSV. Opposite signs",file.components[0].opposite);
}
async function compareOffsets() {
  const expected=readAerialSummary("alignment-summary.csv");
  await evaluate("document.querySelector('#offset-summary summary').click()");
  await test(el("offset-summary")+".open && !"+el("offset-summary")+".hidden && "+el("matched-rules")+".hidden",
    "Offset distribution visible instead of the date comparison");
  const file=await downloaded("save-comparison","activities-shift-activity.json");
  assert.equal(file.sha256.alignment,manifest.aerial.alignment);
  assert.deepEqual(file.offsets.positions,["center","north","east","south","west"]);
  assert.equal(file.records.filter(r=>r.shift?.spans).length,file.offsets.summary[0].spansZero);
  assert.equal(file.records.filter(r=>r.primary!=null).length,file.offsets.summary[0].main);
  passed+=4;
  if(!sample) assert.equal(file.offsets.summary.length,expected.length);
  for(const r of expected) {
    const g=file.offsets.summary.find(x=>x.label===(r.label==="All records"?"All selected":r.label));
    if(!sample) compareSummaryValue(g.total,r.activities);
    for(const [k,col] of [["main","primary"],["common","supported"],["spansZero","spans_zero"],
      ["median","median_change"],["p95","p95_change"],["max","max_change"]]) compareSummaryValue(g[k],r[col]);
  }
  await screen("offset-groups","#offset-summary");
  await change("group-by","year");
  await test(el("offset-table")+".querySelectorAll('tbody tr').length==="+el("selection-plot")+".children.length",
    "Offset distributions by completion year");
  await viewport(320,720,true);await widthCheck();
  await test(el("offset-table")+".scrollWidth<="+el("offset-table")+".clientWidth","Mobile offset distribution fits");
  await screen("mobile-offsets","#offset-summary");await viewport(1480,1040);
  await change("group-by","activity");
  await evaluate("document.querySelector('#offset-summary summary').click()");
  console.log("Checked five displacement readings across",expected.length,"groups against alignment-summary.csv");
}
async function filteredRecords(home) {
  // Independent sums from regions.csv.gz and history/activities.csv.
  // Use the published roster or the documented eleven-record check.
  const demo="2654207010602 4452055010602 4477535010602 4524870010602 4524979010602 5438416010602 "+
    "6371350010602 7100106010602 AC1729886010602 AC1861340010602 AC1861343010602";
  const known=!sample || rows.map(r=>r.id).join(" ")===demo;
  const panel=el("selection-panel");
  const checkLand=async expected=>{
    const read=await evaluate("Array.from("+el("land-summary")+".querySelectorAll('strong'),x=>x.textContent)");
    assert.deepEqual(read,expected);passed++;
  };
  await click("selection-open");
  await test(panel+".open","Open comparison of all filtered records");
  if(known) {
    await checkLand(sample?["2,869.00","1,917.86","1,908.33","9.53"]:["94,051.40","93,114.72","88,512.07","4,534.57"]);
    await test(textHas("supported-summary",sample?"11 of 11":"1,284 of 1,357")+" && "+
      textHas("selection-table",sample?"25.4%":"27.6%")+" && "+
      el("selection-plot")+".querySelector('strong').textContent==="+JSON.stringify(sample?"10.5%":"12.1%"),
      "Observed zero and unsupported annual observations stay distinct");
  }
  await screen("selection");
  await change("group-by","district");
  await test(el("selection-plot")+".children.length==="+(new Set(rows.map(r=>r.district)).size+1),"District groups");
  await change("group-by","year");
  await test(el("selection-plot")+".children.length==="+(new Set(rows.map(r=>r.completed.slice(0,4))).size+1),
    "Year groups");
  await change("group-by","activity");
  for(const k of await evaluate("Array.from("+el("outcome")+".options,o=>o.value)")) {
    await change("outcome",k);
    await test("!/undefined|NaN|Infinity/.test("+panel+".textContent) && "+
      el("selection-table")+".querySelectorAll('tbody tr').length==="+el("selection-plot")+".children.length",
      "Support and sensitivity table for "+k);
    if(k==="event") {
      await screen("selection-aerial");
      await compareFlightRules();
    }
    if(k==="shift") await compareOffsets();
    if(k==="extra" && rows.some(r=>r.id==="6976004010602")) {
      const trips=await downloaded("save-comparison","activities-extra-activity.json");
      assert.equal(trips.summary[0].n,rows.length-1);
      assert.equal(trips.measure.units,"km");
      assert.equal(trips.omitted.length,1);
      assert.equal(trips.omitted[0].n,1);
      assert.match(trips.omitted[0].reason,/same road vertex/);
      assert.equal(trips.records.find(r=>r.id==="6976004010602").value,null);
      assert.equal(trips.sha256.roads,manifest.inputs[(isolated?"../../":"")+"structure/access/manifest.json"].sha256);
      passed+=7;
      if(!sample) {
        assert.equal(trips.summary[0].median.toFixed(6),"4.873472");
        assert.equal(trips.records.filter(r=>r.value>=10).length,367);
        assert.equal(trips.records.filter(r=>r.value>=20).length,255);
        passed+=3;
      }
      await screen("selection-trips");
    }
    if(!sample && ["road","gapShare","extra"].includes(k)) {
      const median={road:"29.394 km",gapShare:"8.5%",extra:"4.873 km"}[k];
      await test(textHas("supported-summary","1,356 of 1,357")+" && "+textHas("selection-plot",median),
        "Common support and trip median for "+k);
    }
    await test("!"+el("omission-table")+".textContent.includes('undefined')","Known omissions for "+k);
    if(k==="priorHeight" && known && sample) await test(textHas("supported-summary","3 of 11")+
      " && "+textHas("selection-plot","-2.31 m"),"Strictly earlier surveys");
    if(k==="paired" && known && sample && Object.keys(flights).length===2)
      await test(textHas("supported-summary","1 of 11")+" && "+textHas("selection-plot","-0.0194"),
        "Aerial difference on jointly supported records");
  }
  await change("outcome","removal");await click("selection-close");
  await change("activity","Commercial Thin");
  await click("selection-open");
  if(known) {
    await checkLand(sample?["433.00","313.93","313.93","0.00"]:["62,272.40","62,286.59","62,234.65","51.94"]);
    await test(textHas("supported-summary",sample?"7 of 7":"883 of 930"),"Thinning comparison denominator");
    const comparison=await downloaded("save-comparison","activities-removal-activity.json");
    assert.equal(comparison.filters.activity,"Commercial Thin");
    assert.equal(comparison.records.length,sample?7:930);
    assert.equal(comparison.summary[0].n,sample?7:883);
    assert.equal(comparison.records.filter(r=>r.value===null && r.exclusion).length,sample?0:47);
    assert.equal(comparison.acres.distinct.toFixed(2),sample?"313.93":"62234.65");
    assert.equal(comparison.omitted.reduce((n,r)=>n+r.n,0),sample?0:47);
    passed+=6;
  }
  await viewport(320,720,true);await widthCheck();
  await test(panel+".scrollWidth<="+panel+".clientWidth","Selection at 320 px");
  await screen("mobile-selection");
  await click("selection-close");await viewport(1480,1040);
  await click("reset");await pick(home);
}
async function arbitraryLine(home) {
  await pick(home);
  await click("draw-line");
  await test("document.activeElement==="+el("map")+" && "+textHas("line-tip","Choose A"),"Start a line");
  await key("map","Enter");await key("map","Enter");
  await test(textHas("line-tip","at least one metre"),"Refuse coincident endpoints");
  for(let i=0;i<4;i++) await key("map","ArrowRight",true);
  for(let i=0;i<5;i++) await key("map","ArrowUp",true);
  await key("map","Enter");
  // Independent integer calculation on the section and surface arrays.
  // u,v are 1/200 m offsets from (190.5,571.5). Keep 0 <= 4u-5v <=
  // 41*30*200 and (5u+4v)^2 <= 41*3000^2, including all boundaries.
  const count=textHas("section-count","2,876 of 120,000");
  const area=textHas("strip-cells","648 of 648")+" && "+textHas("strip-cells","24.56 m")+
    " && "+textHas("strip-cells","36,539 of 57,046");
  await test(count+" && "+textHas("section-count","192.09 m")+" && "+textHas("line-coordinates","38.66°")+
    " && "+textHas("line-coordinates","319,975.50 N 888,013.50"),"Diagonal section coordinates and sample");
  await test(area,"Diagonal strip statistics from all cells");
  const strip=await downloaded("save-strip","survey-strip-"+home+".json");
  assert.equal(strip.activity.id,home);
  assert.equal(strip.activity.rasterSHA256,manifest.geotiffs["structure/geotiff/"+home+".tif"]);
  assert.equal(strip.cells.length,648);
  assert.equal(strip.cells.reduce((total,r)=>total+r[strip.columns.indexOf("above5M")],0),36539);
  assert.equal(strip.summary.supportedFirst,57046);
  assert.equal(strip.summary.meanCellP95M.toFixed(2),"24.56");
  assert.equal(strip.annual.displayYear,2025);
  assert.ok(strip.annual.pixels.every(r=>r.codes==null || r.codes.length===41));
  assert.equal(strip.annual.pixels.length,new Set(strip.cells.map(r=>r[4])).size);
  // Reference from the matching 16 rows of history/cell-years.csv.gz.
  const codes=strip.annual.pixels.map(r=>[r.id,r.codes]);
  assert.equal(codes.length,16);
  assert.equal(createHash("sha256").update(JSON.stringify(codes)).digest("hex"),
    "46a000c00798f5070923a11df18afd9bb3dbb7c21236af32c7ea3c80ef9a4b82");
  passed+=11;
  await click("cutaway");
  await test(textHas("cloud-count","2,876 in strip"),"Diagonal in the cloud");
  const angled=await evaluate(el("cloud")+".toDataURL()");
  await click("face-strip");
  assert.notEqual(angled,await evaluate(el("cloud")+".toDataURL()"),"Look along strip normal");passed++;
  await screen("transect","#views");
  await click("reverse-line");
  await test(count+" && "+area+" && "+textHas("line-coordinates","218.66°"),"Reversal preserves support");
  await change("filter","2");
  await test(area+" && "+textHas("point","Ground"),"Survey statistics independent of point filters");
  await change("filter","all");
  await change("offset",15,"input");
  await change("offset",15);
  await test("!"+count+" && "+textHas("position","15 m right"),"Shift both endpoints normal to the line");
  const saved=await evaluate("location.hash");
  assert.equal(saved,"#id="+home+"&year=2025&line=310.5,421.5,190.5,571.5,30,15");passed++;
  const shifted=await evaluate(el("strip-cells")+".textContent");
  await click("reverse-line");
  await test(textHas("position","15 m left")+" && "+textHas("strip-cells",shifted),"Keep the shifted strip on reversal");
  await pick(rows.find(r=>r.id!==home).id);
  await evaluate("location.hash="+JSON.stringify(saved));await ready(home);
  await test(textHas("strip-cells",shifted)+" && "+textHas("position","15 m right")+
    " && "+textHas("line-coordinates","218.66°"),"Restore the exact shifted strip");
  await click("center-section");await test(count+" && "+area,"Reset the shift");
  await click("trace-map");await key("map","Enter");await key("map","Escape");
  await test(el("line-tip")+".hidden && "+count,"Cancel replacement without losing the line");
  if(flights[home]) {
    await openPhotos("2023/current");
    const image=await evaluate(el("photo-map")+".toDataURL()");
    await click("photo-transect");
    assert.notEqual(image,await evaluate(el("photo-map")+".toDataURL()"),"Project strip to photos");passed++;
    await screen("transect-photo","#aerial");
  }
  await viewport(320,720,true);await widthCheck();await screen("mobile-transect","#cross");
  await viewport(1480,1040);
  await pick(home);
  await test(el("line-readout")+".hidden && "+el("custom-line")+".disabled && !"+
    el("photo-transect")+".checked","Do not carry line geometry between records");
}
async function twoSurveys(home) {
  const present=id=>rows.some(r=>r.id===id);
  if(!present("2999363010602")) return;
  if(Object.keys(pairs).every(present)) {
    for(const [filter,n] of [["twoSurveys",42],["sparse",2],["added",26],["common",16]]) {
      await change("evidence",filter);
      await test(el("list")+".children.length==="+n,"Two-survey eligibility "+filter);
    }
    await click("reset");
  }
  await pick("2999363010602");
  await test(textHas("stats","224 of 6,066")+" && "+textHas("pair-lead","5,829")+
    " && "+textHas("pair-labels","Neither · 13")+" && "+textHas("pair-labels","Both · 0"),
    "Keep the primary support visible when the second survey covers nearly all the gaps");
  await click("pair-map");
  await test(textHas("legend","Primary only · 224")+" && "+textHas("legend","Second only · 5,829")+
    " && "+el("shade")+".disabled && "+textHas("cell","Second · Ground"),"Independent map coverage");
  await screen("survey-pair","#pair-panel");
  await test(textHas("cloud-count","54,400 sampled returns")+" && "+textHas("cloud-period","2018-12-10"),
    "Original survey has only a narrow fringe");
  await test(el("series")+".querySelector('.survey.other-survey')?.dataset.year==='2018'",
    "Two collection periods can share a year");
  await key("cloud","ArrowRight");await change("magnify",120,"input");
  const beforeCloud=await evaluate(el("cloud")+".toDataURL()");
  const beforeOffset=await evaluate(el("offset")+".value");
  await change("point-source","second");
  await test(textHas("cloud-count","120,000 sampled returns")+" && "+textHas("profile-note","934,753")+
    " && "+textHas("cloud-period","2018-02-02")+" && "+el("section-source")+".value==='second'"+
    " && location.hash.includes('&points=second') && "+el("offset")+".value==="+JSON.stringify(beforeOffset),
    "The other point set keeps the same strip");
  assert.notEqual(beforeCloud,await evaluate(el("cloud")+".toDataURL()"));passed++;
  await screen("survey-secondary","#views");
  await change("section-source","primary");
  assert.equal(beforeCloud,await evaluate(el("cloud")+".toDataURL()"),"Same camera on return to primary");passed++;
  await test("!location.hash.includes('points=') && "+el("point-source")+".value==='primary'",
    "Restore primary cloud and link");
  await click("core");
  await test(textHas("legend","Second only · 4,493")+" && "+textHas("legend","Neither · 1"),"Inset coverage");
  await click("core");
  await evaluate(el("pair-more")+".open=true");
  await test("Array.from("+el("pair-results")+".querySelectorAll('tbody tr'),r=>r.cells[3].textContent)"+
    ".every(v=>v==='—')","No average with no common centers");
  await viewport(320,720,true);await widthCheck();await screen("mobile-pair","#pair-panel");
  await change("point-source","second");await widthCheck();await screen("mobile-secondary","#cross");
  await viewport(1480,1040);
  if(present("2793172010602")) {
    await pick("2793172010602");await change("section-source","second");await click("center-section");
    await test(textHas("cloud-period","No supported returns")+" && "+textHas("cloud-count","0 sampled returns")+
      " && "+textHas("point","no returns")+" && "+textHas("profile-note","No occupied cells"),
      "Empty survey must not keep the last point cloud");
  }
  if(present("4872222010602")) {
    const saved="#id=4872222010602&year=2018&points=second&line=420,660,660,660,30,0";
    await evaluate("location.hash="+JSON.stringify(saved));await ready("4872222010602");
    await test(textHas("section-count","1,787 of 120,000")+" && "+textHas("strip-cells","5,283 of 9,355")+
      " && "+textHas("other-strip","1,601 of 5,132")+" && "+textHas("section-period","2016-03-03"),
      "Reopen a saved line on the earlier survey");
    await test(textHas("history-legend","Second 2016–2017")+" && "+
      el("series")+".querySelectorAll('.other-survey').length===2 && "+
      el("series")+".querySelector('.complete.survey')?.title.includes('2018-02-03')",
      "Keep both survey windows and completion on the timeline");
    await click("cutaway");await change("section-source","primary");
    await test(textHas("cloud-count","1,287 in strip")+" && "+textHas("strip-cells","Primary · 237 of 237")+
      " && "+textHas("other-strip","21.53 m"),"Change survey with the cutaway active");
    await change("section-source","second");
    assert.equal(await evaluate("location.hash"),saved);passed++;
    await screen("survey-section","#cross");
    await click("cutaway");
    await evaluate(el("pair-more")+".open=true");
    await test(textHas("pair-support","Before completion")+" && "+textHas("pair-support","After completion")+
      " && "+textHas("pair-results","16,781")+" && "+textHas("pair-results","6.072")+
      " && "+textHas("pair-results","23.495"),"Second precedes the primary survey in Sabine");
    await screen("survey-differences","#pair-panel");
    const images=new Set();
    for(const layer of ["pairSupport","pairTerrain","secondHeight","deltaHeight","deltaGround","deltaCover"]) {
      await change("layer",layer);
      const data=await evaluate(el("map")+".toDataURL()");
      assert.ok(data.length>5000 && !images.has(data),"Different survey map "+layer);
      images.add(data);passed++;
      if(layer==="deltaHeight") await screen("survey-height","#views");
    }
    const strip=await downloaded("save-strip","survey-strip-4872222010602.json");
    assert.equal(strip.secondSurvey.second,1424);
    assert.equal(strip.secondSurvey.packetSHA256,pairs["4872222010602"].packet_sha256);
    assert.equal(strip.columns.length,19);
    assert.ok(strip.cells.length && strip.cells.every(r=>r.length===19 && (r[17]===null)===(r[18]===null)));
    assert.equal(strip.displayedPoints,"second");
    assert.equal(strip.secondSurvey.pointPacketSHA256,secondPoints["4872222010602"].packet_sha256);
    assert.equal(strip.secondSurvey.sectionSHA256,secondPoints["4872222010602"].section_sha256);
    assert.deepEqual(strip.summary,{centers:237,supported:237,meanCellP95M:15.000997964947048,
      supportedFirst:5132,above5M:1601});
    assert.deepEqual(strip.secondSummary,{centers:237,supported:237,meanCellP95M:21.53126612997256,
      supportedFirst:9355,above5M:5283});
    passed+=9;
  }
  await pick(home);
  await test(el("pair-panel")+".hidden && !"+el("pair-layers")+".children.length && !"+
    el("shade")+".disabled && !"+textHas("cell","Second · Ground")+" && "+el("other-strip")+".hidden && "+
    el("cloud-surveys")+".hidden && "+el("section-surveys")+".hidden","Clear the second survey on navigation");
}
async function visit(row) {
  await pick(row.id);
  const values=await evaluate("["+[el("identity")+".textContent",el("location")+".textContent",
    el("stats")+".lastElementChild.textContent",el("name")+".textContent",el("scenario")+".hidden",
    el("annual")+".querySelectorAll('tbody tr').length",el("bins")+".querySelectorAll('tbody tr').length",
    el("cloud-count")+".textContent",el("provenance")+".textContent",el("year")+".value",
    "/undefined|NaN|Infinity/.test("+el("record")+".textContent)",el("contrast-plot")+".children.length",
    el("area-bars")+".children.length",el("provenance")+".querySelector('a[download]').href",
    el("grid-differences")+".hidden",el("grid-changes")+".querySelectorAll('tbody tr').length",
    el("pair-panel")+".hidden",el("pair-results")+".querySelectorAll('tbody tr').length"].join(",")+"]");
  const [identity,region,removal,name,hidden,history,histogram,counts,hashes,year,bad,contrasts,areas,tif,
    same,edits,oneSurvey,twoRows]=values;
  const format=n=>n.toLocaleString("en-US");
  const expect=row.observed?format(row.removal)+" of "+format(row.observed):
    row.completed.startsWith("2026")?"Beyond 2025":"No support";
  const valid=identity.includes(row.id) && identity.includes(row.completed) &&
    region.includes(row.district) && removal.includes(expect) && name===row.activity &&
    hidden===!row.routed && history===41 && histogram===11 && counts.includes(format(row.samples)) &&
    counts.includes(format(row.returns)) && hashes.includes(row.sha256) &&
    year===String(Math.min(2025,+row.completed.slice(0,4))) && !bad &&
    contrasts===(row.comparison==="ok"?4:0) && areas===3 && same===(edits===0) &&
    edits===grids[row.id].edits.length && oneSurvey===!pairs[row.id] && twoRows===(oneSurvey?0:6) &&
    tif===pathToFileURL(join(base,"structure/geotiff",row.id+".tif")).href;
  assert.ok(valid,"Activity "+row.id+" has mismatched fields "+JSON.stringify(values));passed++;
  const results=await evaluate("Array.from("+el("trip")+".options,o=>{const el="+el("trip")+
    ";el.value=o.value;el.dispatchEvent(new Event('change'));return ["+el("scenario")+".hidden,"+
    el("route")+".hidden,"+el("trip-table")+".querySelectorAll('tbody tr').length,"+
    el("rate")+".value,"+el("cost")+".textContent.includes('$')];})");
  assert.deepEqual(results,[0,1,2,3].map(i=>[i<3 && !row.routed,i<3 && !row.routed,4,"",false]),
    "All trip screens, including unavailable and substitute choices "+row.id);passed++;
  await change("trip","state");
  if (!oneSurvey) {
    await change("point-source","second");
    const points=secondPoints[row.id];
    await test(textHas("cloud-count",format(points.sampled)+" sampled returns")+" && "+
      textHas("profile-note",format(points.eligible)+" eligible returns")+" && "+textHas("strip-cells","Second · ")+
      " && "+textHas("other-strip","Primary · ")+" && !/undefined|NaN|Infinity/.test("+el("record")+".textContent)",
      "Second point sample and profile "+row.id);
  }
}
async function downloadLinks() {
  const actual=await evaluate("Array.from(document.querySelectorAll('#data-links a'),a=>a.href)");
  const expected=Object.keys(manifest.inputs).map(k=>pathToFileURL(join(root,k)).href);
  const archive=join(root,isolated?"check-source.zip":"atlas-source.zip");
  assert.equal(createHash("sha256").update(readFileSync(archive)).digest("hex"),manifest.source_archive.sha256);
  expected.push(pathToFileURL(archive).href);passed++;
  expected.push(pathToFileURL(guide).href);
  if(!sample) expected.push(pathToFileURL(receipt).href);
  assert.deepEqual(actual.sort(),expected.sort());passed++;
  assert.equal(await evaluate(el("national")+".href"),pathToFileURL(join(base,"national/index.html")).href);
  passed++;
}
function allRequests() {
  const expected=new Set(rows.map(r=>pathToFileURL(join(scripts,r.id+".js")).href));
  for(const r of rows) if(pairs[r.id]) for(const folder of ["views","samples"])
    expected.add(pathToFileURL(join(pairsFolder,folder,r.id+".js")).href);
  const folder=join(dirname(photos),"views");
  for(const [id,record] of Object.entries(flights)) {
    expected.add(pathToFileURL(join(folder,id+".js")).href);
    for(const feed of Object.keys(record.campaigns))
      expected.add(pathToFileURL(join(folder,feed,id+".js")).href);
  }
  const absent=[...expected].filter(url=>!loaded.has(url));
  const extra=[...loaded].filter(url=>!expected.has(url));
  assert.deepEqual(absent.slice(0,5),[],"Missing file requests");
  assert.deepEqual(extra.slice(0,5),[],"Unexpected file requests");
  passed+=2;
  console.log("Distinct local script requests",loaded.size,"of",expected.size);
}
async function supportingPage(name,target) {
  const url=pathToFileURL(join(base,name)).href;
  await viewport(1360,880);
  await call("Page.navigate",{url});
  await until("location.href==="+JSON.stringify(url)+" && document.readyState==='complete' && "+
    "document.querySelector("+JSON.stringify(target)+")","Opening "+name);
  await widthCheck();
}

function mapValue(row,key) {
  if(key==="lidar") return Number(row.wesm_nodes)?100*Number(row.wesm_lidar_nodes)/Number(row.wesm_nodes):null;
  if(key==="managed") return row.modeled_corporate_pct && row.modeled_timo_reit_pct
    ?Number(row.modeled_corporate_pct)+Number(row.modeled_timo_reit_pct):null;
  assert.ok(Object.hasOwn(row,key),"Missing metric "+key);
  return row[key]===""?null:Number(row[key]);
}

async function nationalRanking(areas) {
  const metrics=await evaluate("Array.from(document.querySelectorAll('#metric option'),o=>o.value)");
  assert.equal(metrics.length,17);
  assert.equal(new Set(metrics).size,17);
  const whole=new Intl.NumberFormat("en-US",{maximumFractionDigits:0});
  const tenths=new Intl.NumberFormat("en-US",{maximumFractionDigits:1});
  for(const metric of metrics) {
    await change("metric",metric,"input");
    const expected=areas.map(r=>({r,value:mapValue(r,metric)}));
    expected.sort((a,b)=>(b.value??-Infinity)-(a.value??-Infinity)||a.r.fia_fips.localeCompare(b.r.fia_fips));
    const actual=await evaluate("Array.from(document.querySelectorAll('#ranking tr'),"+
      "tr=>[tr.dataset.k,...Array.from(tr.cells,c=>c.textContent)])");
    assert.equal(actual.length,expected.length);
    const format=["lidar","managed","in_state_network_km","treemap_mean_height_ft",
      "treemap_mean_live_ft3_ac"].includes(metric)?tenths:whole;
    const supported=expected.filter(v=>v.value!==null).length;
    await test(textHas("status","629 areas · "+supported+" measured or modeled"),"Map support "+metric);
    for(const [i,{r,value}] of expected.entries()) {
      const cell=value===null?"—":format.format(value);
      assert.deepEqual(actual[i],[r.fia_fips,r.county+", "+r.state,whole.format(Number(r.all_acres)),
        metric==="all_acres"?r.fia_fips:cell],"Map ranking "+metric+" at "+i);
      passed++;
    }
  }
  console.log("Verified national rankings",metrics.length,"measures",areas.length,"areas",metrics.length*areas.length,"rows");
}

async function coverageChecks(areas) {
  await viewport(1360,940);
  await key("us-open","Enter");
  await test(el("us-panel")+".open","National coverage opens from the keyboard");
  const measures=["all_acres","all_volume_ft3","all_growth_ft3_yr","all_removals_ft3_yr"];
  const states=["",...new Set(areas.map(r=>r.state))];
  const grids=Object.keys(areas[0]).filter(k=>k.endsWith("_pixels"));
  assert.equal(grids.length,7);
  assert.equal(states.length,41);
  const value=s=>s===""?null:Number(s);
  function classify(r,limit) {
    const covered=grids.filter(k=>Number(r[k])>0).length===7 &&
      Number(r.wesm_lidar_nodes)>0 && Number(r.in_state_network_km)>0;
    const errors=measures.map(k=>r[k] && r[k+"_se_pct"]?Number(r[k+"_se_pct"]):Infinity);
    const within=Math.max(...errors)<=limit && Math.min(...errors)>=0;
    return ["neither","precision","layers","both"][Number(covered)*2+Number(within)];
  }
  const scope=await evaluate("Array.from(document.querySelectorAll('#us-state option'),o=>o.value)");
  assert.deepEqual(scope,states.toSorted());
  const closeEnough=(a,b)=>assert.ok(Math.abs(a-b)<1.e-5,"Acreage "+a+" vs "+b);
  const cohort=limit=>areas.filter(r=>classify(r,limit)==="both");
  const results=[];
  for(const limit of [10,20,30,50]) {
    await change("us-limit",limit);
    results.push(cohort(limit).length);
    for(const state of states) {
      await change("us-state",state);
      const displayed=await evaluate(`Array.from(document.querySelectorAll("#us-groups button"),b=>
        [b.dataset.group,Number(b.querySelector("strong").textContent),
         Number(b.querySelector("small").textContent.replaceAll(",","").split(" ")[0])])`);
      const sample=areas.filter(r=>!state||r.state===state);
      assert.deepEqual(displayed.map(v=>v[0]),["all","both","layers","precision","neither"]);
      for(const [key,n,acres] of displayed) {
        const selected=sample.filter(r=>key==="all" || classify(r,limit)===key);
        assert.equal(n,selected.length,key+" / "+state+" / "+limit);
        assert.equal(acres,Math.round(selected.reduce((sum,r)=>sum+Number(r.all_acres),0)));
        passed+=2;
      }
    }
  }
  assert.deepEqual(results,[0,12,119,416]);
  await click("us-reset");
  await screen("us-coverage");
  const full=await downloaded("save-national","us-coverage-all-20.json");
  assert.deepEqual(full.filters,{state:"",limit:20,search:"",group:"all"});
  const hash=name=>createHash("sha256").update(readFileSync(join(base,name))).digest("hex");
  assert.deepEqual(full.nationalSources,{areas:hash("national/landscapes.csv"),
    states:hash("national/state-coverage.csv"),inventory:hash("us-timberland/atlas/counties.csv")});
  const ordered=areas.toSorted((a,b)=>Number(b.all_acres)-Number(a.all_acres)||a.fia_fips.localeCompare(b.fia_fips));
  assert.deepEqual(full.records.map(r=>r.fips),ordered.map(r=>r.fia_fips));
  assert.deepEqual(full.meeting,{all_acres:629,all_volume_ft3:609,all_growth_ft3_yr:374,all_removals_ft3_yr:14});
  for(const [i,r] of ordered.entries()) {
    const o=full.records[i];
    assert.deepEqual([o.county,o.state,o.evaluation,o.boundary2024,o.group],
      [r.county,r.state,r.evaluation,r.matches_2024_code==="True",classify(r,20)]);
    for(const k of measures) {
      const estimate=value(r[k]),sePct=value(r[k+"_se_pct"]);
      assert.deepEqual(o.measures[k],{estimate,sePct,plots:value(r[k+"_plots"]),
        meets:estimate!==null && sePct!==null && sePct>=0 && sePct<=20});
    }
    assert.deepEqual(o.pixels,Object.fromEntries(grids.map(k=>[k,value(r[k])])));
    assert.deepEqual(o.lidar,{nodes:value(r.wesm_nodes),hits:value(r.wesm_lidar_nodes),latestYear:value(r.wesm_latest_collection_year)});
    assert.deepEqual(o.road,{km:value(r.in_state_network_km),originGapKm:value(r.origin_gap_km),millGapKm:value(r.mill_gap_km)});
    passed+=8;
  }
  // Inspect the rendered cells independently of the JSON download. A swapped
  // unit or an old row left visible after selection would pass a data-only check.
  const displayed=await evaluate(`Array.from(document.querySelectorAll("#us-list button"),button=>{
    button.click();
    const by=id=>document.getElementById(id);
    return [button.dataset.fips,button.getAttribute("aria-current"),by("us-name").textContent,
      by("us-code").textContent,by("us-unmapped").hidden,
      Array.from(by("us-measures").querySelectorAll("tbody tr"),tr=>
        Array.from(tr.cells,td=>td.textContent))];
  })`);
  const groupNames={both:"Both tests",layers:"Layers only",precision:"Precision only",neither:"Neither"};
  const labels=["Timberland · ac","Stock · ft³","Net growth · ft³/yr","Removals · ft³/yr"];
  const whole=s=>s===""?"—":Number(s).toLocaleString("en-US",{maximumFractionDigits:0});
  assert.equal(displayed.length,ordered.length);
  for(const [i,r] of ordered.entries()) {
    const values=measures.map((k,j)=>{
      const error=r[k+"_se_pct"];
      const percent=error===""?"—Missing":Number(error).toLocaleString("en-US",
        {minimumFractionDigits:2,maximumFractionDigits:2})+"%"+(Number(error)>20?"Above":"");
      return [labels[j],whole(r[k]),percent,whole(r[k+"_plots"])];
    });
    assert.deepEqual(displayed[i],[r.fia_fips,"true",r.county+", "+r.state,
      r.fia_fips+" · FIA evaluation "+r.evaluation+" · "+groupNames[classify(r,20)],
      r.matches_2024_code==="True",values],"Rendered FIA table for "+r.fia_fips);
    passed++;
  }
  console.log("Verified rendered FIA tables",displayed.length,"measurement rows",displayed.length*measures.length);
  const selectGroup=k=>evaluate("document.querySelector('#us-groups [data-group="+k+"]').click()");
  await selectGroup("both");
  const subset=await downloaded("save-national","us-coverage-both-20.json");
  assert.deepEqual(subset.records,full.records.filter(r=>r.group==="both"));
  closeEnough(subset.groups.both.estimatedAcres,cohort(20).reduce((sum,r)=>sum+Number(r.all_acres),0));
  await change("us-limit",10);
  await test(el("us-list")+".children.length===0 && "+el("us-detail")+".hidden && "+
    el("save-national")+".disabled && !"+el("us-empty")+".hidden","No misleading empty cohort");
  await change("us-limit",20);await selectGroup("precision");
  await test(textHas("us-code","23021")+" && "+textHas("us-road","No positive"),"Piscataquis route exclusion");
  await click("us-reset");
  await change("us-search","02201","input");
  await test(textHas("us-code","02201")+" && !"+el("us-unmapped")+".hidden && "+
    textHas("us-grid","No pixels"),"Keep historical reporting codes");
  await change("us-search",areas.find(r=>r.all_removals_ft3_yr==="").fia_fips,"input");
  await test(textHas("us-measures","Missing"),"Unavailable estimate remains missing");
  await click("us-reset");
  await key("us-area-"+ordered[0].fia_fips,"ArrowDown");
  await test(textHas("us-code",ordered[1].fia_fips)+" && document.activeElement.dataset.fips==="+
    JSON.stringify(ordered[1].fia_fips),"Move to the next reporting area");
  await change("us-state","AL");
  await selectGroup("both");
  await test(el("us-list")+".children.length===2 && "+textHas("us-code","01025"),"State and precision intersect");
  for(const width of [390,320]) {
    await viewport(width,844,true);
    await widthCheck();
    await test("['us-panel','us-detail','us-measures','us-groups'].every(k=>{const e=document.getElementById(k);"+
      "return e.offsetWidth>0 && e.scrollWidth<=e.clientWidth})","National coverage fits "+width);
    if(width===390) {await screen("mobile-us-coverage");await screen("mobile-us-detail","#us-detail");}
  }
  await click("us-close");await viewport(1480,1040);
  await test("!"+el("us-panel")+".open","Close national coverage");
  console.log("Verified US coverage",states.length,"scopes by 4 limits, both tests",results.join("/"),
    "downloaded records",full.records.length,"subset",subset.records.length);
}

async function supportingMaps() {
  // The historical maps have separate viewers and CSVs. Exercise the rendered controls
  // so a broken viewer cannot pass on the strength of a working download link.
  const areas=unquotedTable(join(base,"national/landscapes.csv"),629);
  const exact=areas.filter(r=>r.matches_2024_code==="True").map(r=>r.fia_fips).sort();
  const ids=unquotedTable(join(base,"national/overlap-records.csv"),1357).map(r=>r.activity_cn).sort();
  if(!sample) assert.deepEqual(ids,rows.map(r=>r.id).sort());
  await supportingPage("national/index.html","#ranking tr");
  assert.deepEqual(await evaluate("Array.from(document.querySelectorAll('#map path[data-k]'),p=>p.dataset.k).sort()"),exact);
  assert.equal(exact.length,623);
  await screen("national");
  await nationalRanking(areas);
  await change("state","AL","input");
  await test(el("ranking")+".children.length===49","Alabama inventory");
  await change("state","","input");await change("query","02201","input");
  await test(textHas("detail","02201")+" && !document.querySelector('#map path[data-k]') && "+
    textHas("price","No supported route"),"Unmapped FIA code with a leading zero");
  await change("query","00000","input");
  await test(el("scenario")+".hidden && !"+el("ranking")+".children.length","No stale national results");
  await change("query","","input");await change("metric","all_acres","input");
  await viewport(390,844,true);await widthCheck();await screen("mobile-national");

  await supportingPage("us-timberland/atlas/index.html","#list button");
  await change("floor","250000","input");
  await test(textHas("caption","629 areas · 623 mapped · 6 without matching boundaries"),"FIA inventory screen");
  await change("search","02201","input");
  await test(textHas("scope","02201")+" && "+textHas("vintage","No boundary match"),"FIA unmatched code");

  await supportingPage("national/treatments.html","#list button");
  await test("document.querySelectorAll('#map .event').length===1357","Regional polygons");
  const mapped=await evaluate(`Array.from(document.querySelectorAll("#list button"),b=>{
    b.click();
    if(document.querySelectorAll("#map .event.hit").length!==1) throw new Error("Activity map selection");
    return document.querySelector("#detail small").textContent.split(" ")[2];
  }).sort()`);
  assert.deepEqual(mapped,ids,"Treatment map activity links");
  await supportingPage("national/overlap.html","#list button");
  await test(el("list")+".children.length===14","Original repeated classification cohort");
  await click("reset");
  assert.deepEqual(await evaluate("Array.from(document.querySelectorAll('#list button'),b=>b.dataset.id).sort()"),ids);
  await change("query","4524870010602","input");
  await test(textHas("key","4524870010602")+" && "+el("list")+".children.length===1","Selected annual record");
  console.log("Verified supporting maps",exact.length,"boundary matches",mapped.length,"treatment and overlap records");
}

async function tripControls(home) {
  const gap="5752816010602";
  const known=rows.some(r=>r.id===gap);
  if(known) {
    await pick(gap);
    await test(textHas("route-warning","6.301 km")+" && "+textHas("route-warning","0.123 km")+
      " && !"+el("route-warning")+".hidden","Both original gaps exceed the mapped portion");
    await click("route-warning");
  } else await pick(home);
  const key=known?gap:home;
  await test(el("trip-table")+".querySelectorAll('tbody tr').length===4 && !"+el("scenario")+".hidden",
    "Four trip screens and explicit inputs");
  await change("rate",5,"input");await change("tons",25,"input");
  const basis=JSON.parse(readFileSync(join(base,"national/results/treatment-access.json"),"utf8"))[key];
  const file=await downloaded("save-trips","trips-"+key+".json");
  assert.equal(file.sha256.roads,manifest.inputs[(isolated?"../../":"")+"structure/access/manifest.json"].sha256);
  assert.equal(file.selected,"state");
  assert.equal(file.choices[0].registry_id,basis.registry_id);
  assert.equal(file.choices[0].pricedNetworkKm,basis.network_km);
  assert.deepEqual(file.choices[0].line,basis.line);
  assert.deepEqual(file.choices.map(t=>t.method),["state","joined","gaps","substitute"]);passed+=6;
  await screen("trips","#hauls");
  for(const t of file.choices) {
    await change("trip",t.method);
    await test(el("trip-table")+".querySelector('tr.mark')!==null","Chosen route has a highlighted row");
    if(t.reason==="ok") {
      assert.equal(t.mappedUSDPerShortTon,2*t.pricedNetworkKm/1.609344*5/25);
      assert.ok(Math.abs(t.with_gaps_m-t.network_m-t.origin_gap_m-t.mill_gap_m)<1e-6);
      const val=new Intl.NumberFormat("en-US",{style:"currency",currency:"USD"}).format(t.mappedUSDPerShortTon);
      await test(textHas("trip-winner",t.registry_id)+" && "+textHas("cost",val)+" && !"+el("route")+".hidden",
        "Only the mapped length is priced for "+t.method);passed+=2;
    } else {
      assert.equal(t.mappedUSDPerShortTon,null);
      await test(el("scenario")+".hidden && !"+el("cost")+".textContent","Unknown route has no price");
    }
  }
  const [,,leader,sub]=file.choices;
  if(sub.reason==="ok") {
    assert.ok(sub.excluded>=1 && sub.registry_id!==leader.registry_id);
    assert.ok(sub.with_gaps_m>=leader.with_gaps_m-1e-6);passed+=2;
  }
  await viewport(390,844,true);await widthCheck();await screen("mobile-trips","#hauls");
  await viewport(320,720,true);await widthCheck();await viewport(1480,1040);
  const same="6976004010602";
  if(rows.some(r=>r.id===same)) {
    await pick(same);
    await test(el("scenario")+".hidden && "+el("route")+".hidden && "+
      textHas("trip-warning","same road vertex")+" && !"+el("cost")+".textContent",
      "A shared vertex gives neither a drawn route nor a price");
    await change("trip","substitute");
    await test("!"+el("scenario")+".hidden && !"+el("route")+".hidden && "+
      textHas("trip-winner","110071240331"),"There can still be a substitute after a shared vertex");
    await change("rate",5,"input");await change("tons",25,"input");
    const backup=await downloaded("save-trips","trips-"+same+".json");
    assert.equal(backup.selected,"substitute");
    for(const t of backup.choices.slice(0,3)) {
      assert.equal(t.reason,"coincident");
      assert.equal(t.mappedUSDPerShortTon,null);assert.equal(t.line,null);
    }
    assert.ok(backup.choices[3].mappedUSDPerShortTon>0);passed+=11;
  }
  await change("evidence","longgap");
  const n=await evaluate(el("list")+".children.length");
  if(!sample) {assert.equal(n,10);passed++;}
  if(known) await test(rowButton(gap)+"!==null","Find unresolved gaps");
  if(!sample) {
    for(const [filter,count] of [["otherstate",7],["gapchange",2],["detour",367]]) {
      await change("evidence",filter);
      await test(el("list")+".children.length==="+count,"Trip filter "+filter);
    }
  }
  await click("reset");await pick(home);
  await test(el("rate")+".value==='' && "+el("tons")+".value==='' && "+el("trip")+
    ".value==='state'","No stale cost assumptions");
}
async function regression(first) {
  assert.ok(rows.length>=2 && rows.some(r=>r.id==="4524870010602"));
  const home="4524870010602";
  if (first!==home) await pick(home);
  await keyboardAndCharts();
  await areasAndComparisons(home);
  await twoSurveys(home);
  await filteredRecords(home);
  await photoControls(home);
  await sharedControls(home);
  await tripControls(home);
  await arbitraryLine(home);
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
  await test(el("selection-open")+".disabled","No stale statistics on an empty filter");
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
  for (const suffix of ["id=invalid","id="+home+"&year=2026","line=1,1,2,2,3,0",
      "points=second","id="+home+"&points=second","id="+home+"&points=second&points=second",
      "id="+home+"&points=unavailable","at=0,0",
      ...["600,0","0,1110","0.1,0","-1,0","10,1&at=10,1"].map(s=>"id="+home+"&at="+s),
      ...["1,1,1,1,30,0","0,0,3,4,7,0","0,0,3,4,30,45","3,4,3,Infinity,3,0",
        "0,0,3,4,3,0&line=1,2,3,4,30,1"].map(s=>"id="+home+"&line="+s)]) {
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
  await downloadLinks();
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
      await screen("mobile-compare","#compare");
      await screen("mobile-area","#acreage");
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
  const batch=sample?5:25;
  let frames=0;
  for (const [index,r] of selection.entries()) {
    if(index && index%batch===0) {
      // File scripts include large string constants. Retire a whole renderer
      // between batches so Chrome can release its script and frame caches.
      const previous=atlasTarget;
      await call("Target.closeTarget",{targetId:previous},null);
      assert.equal(await loadAtlas(),first);
      assert.notEqual(atlasTarget,previous);
      passed+=2;
    }
    await visit(r);
    await visitShared(r.id);
    if(args.includes("--frames")) frames+=await visitFrames(r.id);
    if ((index+1)%batch===0) console.log("Validated",index+1,"records through",r.id,"frames",frames);
  }
  console.log("Validated records",selection.length,"of",rows.length);
  if(!sample && args.includes("--all")) {
    assert.deepEqual([sharedPairs,sharedRows,sharedLinks],[752,6016,11232]);passed++;
    console.log("Verified overlap pairs",sharedPairs,"campaign rows",sharedRows,"example links",sharedLinks);
  }
  if(args.includes("--frames")) {
    if(args.includes("--all")) assert.equal(frames,8*Object.keys(flights).length);
    console.log("Validated distinct aerial frames",frames,"of",8*Object.keys(flights).length);
    if(args.includes("--all")) allRequests();
  }
  await call("Page.navigate",{url:pathToFileURL(guide).href});
  await until("document.querySelector('#references') && document.readyState==='complete'","Offline guide");
  await test("document.querySelectorAll('details').length==="+manifest.guide_build.repository_links,
    "Embedded evidence");
  assert.equal(await evaluate("document.querySelector('nav a').href"),pathToFileURL(page).href);passed++;
  await test("Array.from(document.links).every(l=>!l.hash || l.protocol!=='file:' || l.matches('a.example') || "+
    "(l.pathname===location.pathname && !!document.getElementById(l.hash.slice(1))))",
    "Guide anchor integrity");
  await viewport(375,820,true);
  await widthCheck();
  await screen("mobile-guide");
  const examples=await evaluate("Array.from(document.querySelectorAll('a.example'),a=>a.href)");
  assert.equal(examples.length,sample?0:4);
  assert.deepEqual(examples,manifest.guide_build.examples.map(s=>new URL(s,pathToFileURL(guide)).href));
  passed+=2;
  for(const url of examples) {
    const hash=new URL(url).hash, params=new URLSearchParams(hash.slice(1));
    assert.equal(url,pathToFileURL(page).href+hash);passed++;
    await call("Page.navigate",{url});
    await until(el("record")+"?.dataset.id==="+JSON.stringify(params.get("id")),"Guide example "+hash);
    await test("location.hash==="+JSON.stringify(hash),"Restore guide bookmark");
    if(params.has("line")) {
      const second=params.has("points");
      await test(textHas("section-count",second?"1,787 of 120,000":"2,876 of 120,000")+" && "+
        textHas("strip-cells",second?"5,283 of 9,355":"36,539 of 57,046")+" && document.activeElement==="+el("cross-title"),
        "Guide opens the measured survey strip");
    } else {
      await siteReady();
      await test(textHas("site-coordinates",params.has("peer")?"295,091.5":"319,975.5")+
        " && document.activeElement==="+el("site-title")+" && "+el("site-shared")+".hidden==="+!params.has("peer"),
        "Guide opens the measured photo point");
    }
    await widthCheck();
  }
  console.log("Verified guide bookmarks",examples.length);
  await supportingMaps();
}

try {
  const first=await open();
  if(!args.includes("--quick")) await coverageChecks(unquotedTable(join(base,"national/landscapes.csv"),629));
  if (args.includes("--maps")) {
    assert.ok(!args.some(s=>["--quick","--all","--frames"].includes(s)),"Use --maps by itself");
    await supportingMaps();
  } else if (!args.includes("--quick")) await regression(first);
  assert.deepEqual(problems,[]);
  assert.deepEqual(network,[]);
  console.log("File",page,"bytes",statSync(page).size);
  console.log("Assertions",passed,"uncaught exceptions",problems.length,"HTTP requests",network.length);
  await call("Target.closeTarget",{targetId:atlasTarget},null);
} finally {
  if (!closed) {
    await call("Browser.close",{},null);
  }
  const exit=await shutdown;
  chrome.stdio[3].end();
  assert.equal(exit.code,0,"Headless Chrome failed "+(exit.signal||exit.code)+" "+stderr);
  console.log("Headless Chrome exit",exit.code);
}

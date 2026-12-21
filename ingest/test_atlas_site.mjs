// node --test ingest/test_atlas_site.mjs
import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import test from "node:test";
import {runInNewContext} from "node:vm";
const js=["map","flights","exports","site"].map(s=>
  readFileSync(new URL("./atlas_"+s+".js",import.meta.url),"utf8")).join("\n");
const {restoreSite,siteReading,sitePatch,siteContext}=runInNewContext(
  js+"\n({restoreSite,siteReading,sitePatch,siteContext})",{check:(ok,message)=>assert.ok(ok,message)});
const plain=value=>JSON.parse(JSON.stringify(value));

function frame() {
  const w=60,h=30,size=w*h;
  const valid=new Uint8Array(size/8).fill(255);
  const dates=new Uint8Array(size).fill(2);
  const bands=new Uint8Array(size*4);
  bands.fill(20);bands.fill(60,3*size);
  return {w,h,size,valid,dates,days:["2021-12-29","2022-01-01"],bands,
    info:{campaign:2021,nominal_m:[.6],feed:"2021",packet_sha256:"abc"},meta:{boxes:[null,{sha256:"def"}]}};
}
test("a point link binds the original image window and rejects a partial or absent coordinate",()=>{
  const r={row:{flight:{}},win:{width:20,height:10}};
  assert.deepEqual(plain(restoreSite("59,29",r)),[59,29]);
  assert.deepEqual(plain(restoreSite("0,0",r)),[0,0]);
  for(const at of ["",",0","1,","1,0,","0,-1","-0,0","1,01","0,30","60,0","1.2,1","1e1,1"]) {
    assert.throws(()=>restoreSite(at,r));
  }
  assert.throws(()=>restoreSite("1,1",{...r,row:{}}));
});
test("date coverage is independent of radiometry, campaign label and position in a 3 m cell",()=>{
  const f=frame();
  f.dates[29]=1;f.dates[30]=255;f.dates[31]=254;f.dates[32]=0;
  f.valid[3]&=~2;
  // The next pixel is observed but has a zero denominator.
  f.bands[31]=f.bands[31+3*f.size]=0;
  f.bands[32]=60;
  const a=siteReading(f,30,0,"2021-12-31");
  assert.equal(a.timing,"Uncertain");
  assert.equal(a.point.day,"Conflicting dates");
  assert.equal(a.point.bands,null);
  assert.equal(a.center3m.day,"2022-01-01");
  assert.equal(a.center3m.ratio,.5);
  const square=a.square30m;
  assert.deepEqual(plain(square.dates),{"Conflicting dates":1,Undated:1,"No date polygon":1,"2022-01-01":897});
  assert.equal(square.valid,899);
  assert.equal(square.defined,898);
  assert.equal(square.meanRatio,897*.5/898);
  const b=siteReading(f,31,0,"2021-12-31");
  assert.ok(b.point.ok && Number.isNaN(b.point.ratio));
  assert.equal(plain(b).point.ratio,null);
  assert.equal(siteReading(f,32,0,"2021-12-31").point.ratio,0);
  assert.equal(siteReading(f,33,0,"2021-12-31").timing,"After");
  assert.equal(siteReading(f,33,0,"2022-01-01").timing,"Same day");
  const last=siteReading(f,29,0,"2021-12-31");
  assert.equal(last.timing,"Before");
  assert.equal(last.square30m.meanRatio,.5);
  assert.deepEqual(plain(last.sourceSHA256),[null,"def"]);
});
test("no image support cannot yield a numeric mean or a neighboring row in a padded crop",()=>{
  const f=frame();f.valid.fill(0);
  const a=siteReading(f,59,29,"2021-12-22");
  assert.equal(a.square30m.meanRatio,null);
  assert.equal(a.square30m.valid,0);
  assert.equal(a.point.bands,null);
  assert.equal(a.timing,"After");
  f.valid[0]=128;
  const patch=sitePatch(f,0,0);
  const bytes=(x,y)=>Array.from(patch.slice(5*(y*241+x),5*(y*241+x+1)));
  for(const [x,y] of [[119,120],[120,119],[180,121],[120,150]]) assert.equal(bytes(x,y)[0],0);
  assert.deepEqual(bytes(120,120),[2,20,20,20,60]);
  assert.deepEqual(bytes(121,120),[1,0,0,0,0]);
  assert.equal(bytes(179,149)[0],1);
  assert.throws(()=>siteReading({...f,h:29},0,0,"2025-01-01"),/Incomplete/);
});
test("native history uses a wide identifier and retains different survey coverage and edge membership",()=>{
  const c={grid:{width:154180}},id=76295*c.grid.width+89379;
  const record={site:[2,0],row:{flight:{},area:{edits:[{cell:0,layer:"interior",only:"survey"},{cell:2}]},pair:{}},
    win:{row:76295,col:89379,left:100,top:200,width:20},s:{},index:[0],
    native:new Map([[id,0]]),meta:{ninside:1,structure:{flags:["miss"]}},
    data:{first:[1],surface:[0],p95:[NaN],over5:[0],screen:[0],multiplicity:[3],annual:new Uint8Array(41).fill(16)},
    second:{r:{},data:{first:[2],ground:[7],p95:[8],over5:[1]}}};
  const x=siteContext(c,record);
  assert.equal(x.annual.id,id);
  assert.ok(x.annual.id>2**32);
  assert.equal(x.annual.coveringActivities,3);
  assert.equal(x.annual.codes[0],16);
  assert.equal(x.primary.values.firstP95M,null);
  assert.equal(x.primary.values.groundM,0);
  assert.equal(x.primary.values.above5M,null);
  assert.equal(x.second.values.firstP95M,8);
  assert.equal(x.cell.membershipDifferences.length,1);
  assert.equal(x.point.northingM,199.5);
  assert.equal(x.cell.northingM,198.5);
  record.index[0]=-1;record.meta.ninside=0;
  const b=siteContext(c,record);
  assert.equal(b.primary.values,null);assert.equal(b.second.values,null);
  assert.equal(b.annual.zone,"nearby");assert.equal(b.annual.coveringActivities,null);
  record.native.clear();
  const absent=siteContext(c,record).annual;
  assert.equal(absent.codes,null);assert.equal(absent.zone,"outside stored history");
});

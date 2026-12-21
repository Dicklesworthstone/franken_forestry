// node --test ingest/test_atlas_overlap.mjs
import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import test from "node:test";
import {runInNewContext} from "node:vm";
const js=["flights","overlap"].map(s=>
  readFileSync(new URL("./atlas_"+s+".js",import.meta.url),"utf8")).join("\n");
const {overlapSide,restoreOverlap,checkOverlapPixels}=runInNewContext(
  js+"\n({overlapSide,restoreOverlap,checkOverlapPixels})",{check:(ok,why)=>assert.ok(ok,why)});
const item={campaign:2021,compared:1,day:"2022-02-01",left:"010011fe",right:"040011ff",
  a:[3,0],b:[0,0],east:13.5,north:29.5};
const c={repeated:{pairs:{"12-AC3":[item,{campaign:2019,compared:0}]}}};
const a={row:{id:"12",area:{links:[["AC3",1]]}},site:item.a,win:{left:10,top:30}};
const b={row:{id:"AC3",area:{links:[["12",1]]}},site:item.b,win:{left:13,top:30}};
function frame(x,r,n) {
  const bands=new Uint8Array(16);
  [r,0,17,n].forEach((v,i)=>bands[x+4*i]=v);
  return {info:{campaign:2021},w:4,h:1,size:4,valid:[240],days:[item.day],dates:[1,1,1,1],bands};
}
test("A shared coordinate has two distinct origins, dates come from the day rather than the feed",()=>{
  for(const [one,two] of [[a,b],[b,a]]) {
    const key=one.row.id,peer=two.row.id;
    const side=overlapSide(item,key,peer);
    assert.equal(side.href,"#id="+key+"&year=2022&at="+one.site+"&peer="+peer+"&flight=2021");
    assert.equal(restoreOverlap(c,one,peer,"2021").item,item);
  }
  assert.deepEqual([...overlapSide(item,"AC3","12").bands],[4,0,17,255]);
});
test("Unsupported pairs, stale coordinates and wrong campaigns cannot restore a shared point",()=>{
  for(const [peer,campaign] of [["12","2021"],["AC3","2019"],["AC3","02021"],["","2021"],["AC4","2021"]])
    assert.throws(()=>restoreOverlap(c,a,peer,campaign));
  for(const site of [null,[0,0],[3,1]]) assert.throws(()=>restoreOverlap(c,{...a,site},"AC3","2021"));
  assert.throws(()=>restoreOverlap({},a,"AC3","2021"));
});
test("Read both decoded frames at their own offsets and verify all four channels",()=>{
  const f=frame(3,1,254);
  checkOverlapPixels(c,a,f);
  checkOverlapPixels(c,b,frame(0,4,255));
  for(const edit of [{days:["2021-02-01"]},{valid:[224]},{dates:[1,1,1,255]},{info:{campaign:2010}},
    frame(3,1,255),frame(0,1,254)]) assert.throws(()=>checkOverlapPixels(c,a,{...f,...edit}));
  for(let i=0;i<4;i++) {
    const bands=f.bands.slice();
    bands[4*i+3]++;
    assert.throws(()=>checkOverlapPixels(c,a,{...f,bands}));
  }
  assert.throws(()=>checkOverlapPixels(c,{...a,win:b.win},f));
  checkOverlapPixels(c,a,{info:{campaign:2019}});
  checkOverlapPixels({},a,{});
});

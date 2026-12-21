import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import test from "node:test";
import {runInNewContext} from "node:vm";
const source=readFileSync(new URL("./atlas_trips.js",import.meta.url),"utf8");
const records={a:[
  {reason:"ok",registry_id:"001",path:"state",origin_gap_m:6000,mill_gap_m:2000,network_m:123.3},
  {reason:"ok",registry_id:"002",path:"both",origin_gap_m:6000,mill_gap_m:10,network_m:6800.6},
  {reason:"coincident",network_m:0,path:null},
  {reason:"unreachable",network_m:null,path:null}
]};
const original={registry_id:"001",network_km:.123};
const {roadCost,longGap,changesSite,selectedRoute}=runInNewContext(
  source+"\n({roadCost,longGap,changesSite,selectedRoute})",{
    current:{row:{id:"a"},meta:{geo:{route:original}}},
    catalog:{trips:{records,sites:{"002":[1,2]},lines:{both:[[1,2],[3,4]]}}}
  });
test("price applies solely to positive mapped kilometres in both directions",()=>{
  assert.ok(Math.abs(roadCost(16.09344,5,25)-4)<1e-13);
  for(const invalid of [0,-1,NaN,Infinity,null,undefined]) {
    assert.equal(roadCost(invalid,1,1),null);
    assert.equal(roadCost(10,invalid,1),null);
    assert.equal(roadCost(10,1,invalid),null);
  }
  assert.equal(roadCost(1e308,2,10),null);
});
test("state trip retains its original metre precision and omissions never create a free trip",()=>{
  assert.equal(selectedRoute(0),original);
  const joint=selectedRoute(1);
  assert.equal(joint.network_km,6.8006);
  assert.equal(joint.mill_gap_km,.01);
  assert.equal(joint.registry_id,"002");
  assert.equal(selectedRoute(2),null);
  assert.equal(selectedRoute(3),null);
});
test("long gaps include equality and candidate changes require common support",()=>{
  const [a,b,c,d]=records.a;
  assert.equal(longGap(a),true);
  assert.equal(longGap(b),false);
  assert.equal(longGap({...b,network_m:6010}),true);
  assert.equal(longGap(c),false);
  assert.equal(changesSite(a,b),true);
  assert.equal(changesSite(a,c),false);
  assert.equal(changesSite(c,d),false);
});

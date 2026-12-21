// node --test ingest/test_atlas_selection.mjs
import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import test from "node:test";
import {runInNewContext} from "node:vm";

const code=readFileSync(new URL("./atlas_selection.js",import.meta.url),"utf8");
const {selectedArea,activityStats,groupStats,outcomes,compareRules,offsetGroups}=runInNewContext(
  code+"\n({selectedArea,activityStats,groupStats,outcomes,compareRules,offsetGroups})",
  {check:(ok,message)=>assert.ok(ok,message)}
);
const a={id:"A",acres:7,area:{mapped_ac:6},district:"One",activity:"Stand Clearcut (a)",
  completed:"2019-02-01",height:0,survey_position:"before",contrast:[-1,-12],flight:{contrast:0,prior:-.2}};
const b={id:"B",acres:6,area:{mapped_ac:5},district:"One",activity:"Stand Clearcut (b)",
  completed:"2019-04-23",height:1,survey_position:"after",contrast:[0,0],flight:{contrast:.9,prior:null}};
const c={id:"C",acres:3,area:{mapped_ac:3},district:"Two",activity:"Commercial Thin",
  completed:"2021-12-01",height:8,survey_position:"before",contrast:[null,null],flight:{prior:0,contrast:null}};
const blocks=[[1,["A"]],[2,["A","B"]],[3,["A","B","C"]]];

const {changeGeometry,changeComponents,oppositeChange,closestChange}=runInNewContext(
  readFileSync(new URL("./atlas_change_plot.js",import.meta.url),"utf8")+
  "\n({changeGeometry,changeComponents,oppositeChange,closestChange})");
test("nearby change falls on the diagonal and signed vertical distance is the matched contrast",()=>{
  const point=(id,inside,outside)=>({id,flight:{inside,outside,contrast:inside-outside}});
  const rows=[point("2",-.25,-.5),point("1",.25,.5),point("3",-.1,-.1),point("4",0,0),c,{id:"5"}];
  const {size,points}=changeGeometry(rows);
  assert.equal(size,.5);
  assert.deepEqual(Array.from(points,p=>p.row.id),["1","3","4","2"]);
  for(const [i,p] of points.entries()) {
    assert.ok(Math.abs((200-(p.x-252)-p.y)*size/172-p.row.flight.contrast)<1e-14);
    assert.equal(closestChange(points,p.x+.1,p.y-.1),i);
  }
  assert.equal(oppositeChange(point("5",0,-.3)),false);
  assert.equal(oppositeChange(point("6",-.3,.3)),false);
  assert.equal(oppositeChange(c),false);
  assert.deepEqual({...changeComponents(rows)},{total:6,n:4,opposite:2,contrast:0,inside:-.025,outside:-.025});
  assert.equal(changeComponents([c]).inside,null);
  assert.equal(changeGeometry([point("1",0,0)]).size,.1);
  assert.equal(closestChange([],0,0),-1);
  const tied=changeGeometry([point("b",0,0),point("a",0,0)]).points;
  assert.equal(tied[closestChange(tied,252,200)].row.id,"a");
});

test("offsets use common support for sign changes, tail ranks and true zeros",()=>{
  const observed=(row,maximum,spans)=>({...row,flight:{...row.flight,shift:{maximum,spans}}});
  const rows=[observed(a,0,false),observed(b,.03,true),observed(c,null,null),
    {...b,id:"D",flight:{contrast:0,shift:{maximum:null,spans:null}}}];
  const [all,clearcut,thin]=offsetGroups(rows,"activity");
  assert.equal(all.total,4);assert.equal(all.main,3);assert.equal(all.common,2);
  assert.equal(all.spansZero,1);assert.equal(all.median,.015);
  assert.ok(Math.abs(all.p95-.0285)<1e-15);assert.equal(all.max,.03);
  assert.equal(clearcut.common,2);assert.equal(thin.common,0);
  assert.equal(thin.max,null);assert.equal(thin.median,null);assert.equal(thin.p95,null);
  assert.equal(offsetGroups([rows[0]],"year")[0].max,0);
  assert.equal(offsetGroups([rows[1]],"district")[0].p95,.03);
});

test("one vote per region including triple-use ground, recalculated after filtering",()=>{
  assert.deepEqual({...selectedArea([a,b,c],blocks)},{reported:16,mapped:14,distinct:6,repeated:5});
  assert.deepEqual({...selectedArea([a,c],blocks)},{reported:10,mapped:9,distinct:6,repeated:3});
  assert.deepEqual({...selectedArea([c],blocks)},{reported:3,mapped:3,distinct:3,repeated:0});
  assert.throws(()=>selectedArea([a,a],blocks),/ground/);
  assert.throws(()=>selectedArea([a,b],blocks.slice(1)),/ground/);
});

test("interpolate quartiles and leave out contributing districts, not records",()=>{
  const s=activityStats([c,a,b,{height:null,district:"Unavailable"}],r=>r.height);
  assert.equal(s.n,3);assert.equal(s.total,4);assert.equal(s.districts,2);
  assert.equal(s.low,.5);assert.equal(s.median,1);assert.equal(s.high,4.5);
  assert.equal(s.mean,3);assert.equal(s.zero,1);
  assert.deepEqual(Array.from(s.drop),[.5,8]);
  const two=activityStats([a,b],r=>r.height);
  assert.equal(two.drop,null);
  assert.equal(two.low,.25);assert.equal(two.high,.75);
  assert.equal(activityStats([{}],r=>r.height).n,0);
});

test("compare changes only for the same eligible activities in both periods",()=>{
  for(const [key,n,delta] of [["event",2,.45],["prior",2,-.1],["paired",1,.2],
      ["priorHeight",1,-1],["laterCover",1,0]]) {
    const item=activityStats([a,b,c],outcomes[key][4]);
    assert.equal(item.n,n);assert.equal(item.mean,delta);
  }
  assert.equal(outcomes.removal[4]({observed:0,removal:null}),null);
  assert.equal(outcomes.removal[4]({observed:10,removal:0}),0);
});

test("clearcut variants form a group and empty groups remain visible",()=>{
  const groups=groupStats([a,b,c],"activity",outcomes.priorCover[4]);
  assert.equal(groups.length,3);
  assert.equal(groups[1].label,"Stand Clearcut");assert.equal(groups[1].total,2);
  assert.equal(groups[1].n,1);assert.equal(groups[1].median,-12);
  assert.equal(groups[2].label,"Commercial Thin");assert.equal(groups[2].n,0);
  const byYear=groupStats([a,b,c],"year",outcomes.height[4]);
  assert.equal(byYear[1].label,"2021");assert.equal(byYear[1].median,8);
});

test("a large unpaired change cannot move the difference on common support",()=>{
  const rows=[a,b,c].map((row,i)=>({...row,flight:{...row.flight,
    alternatives:{deep:{value:[-.2,null,.7][i]}}}}));
  const [all,cuts,thin]=compareRules(rows,"activity","deep");
  assert.deepEqual([all.main,all.other,all.both,all.mainMean,all.otherMean,all.difference],[2,2,1,0,-.2,.2]);
  assert.equal(cuts.both,1);
  assert.equal(thin.other,1);
  assert.equal(thin.difference,null);
  assert.equal(thin.medianDifference,null);
  assert.equal(all.omitDistrict,null);
  assert.throws(()=>compareRules(rows,"activity","stale"));
});

test("paired arithmetic includes supported zeros and leaves out only contributing districts",()=>{
  const d={...b,district:"Four",flight:{contrast:.2,prior:.2}};
  const [all]=compareRules([a,b,c,d,{...c,flight:undefined}],"district","prior");
  assert.deepEqual([all.total,all.main,all.other,all.both,all.difference],[5,3,3,2,.1]);
  assert.deepEqual([...all.omitDistrict],[0,.2]);
});

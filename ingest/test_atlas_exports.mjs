// node --test ingest/test_atlas_exports.mjs
import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import test from "node:test";
import {runInNewContext} from "node:vm";
const source=["map","comparison","flights","transect","selection","change_plot","surveys","trips","exports"].map(k=>
  readFileSync(new URL("./atlas_"+k+".js",import.meta.url),"utf8")).join("\n");
const {segment,stripExport,comparisonExport,reconcileGrids,validatePointSet,supportStatus,fineValue}=runInNewContext(
  source+"\n({segment,stripExport,comparisonExport,reconcileGrids,validatePointSet,supportStatus,fineValue})",
  {check:(ok,label)=>assert.ok(ok,label)});
const c={grid:{width:150000,crs:"Native Albers"},catalog_sha256:"a",change_sha256:"b",area_sha256:"c",
  code_sha256:"d",blocks:[[2,["1","2"]],[3,["1"]]],aerial:{views:"e",alignment:"f"}};
const plain=value=>JSON.parse(JSON.stringify(value));

test("offset exports keep the unshifted main result separate from the five common readings",()=>{
  const shift={reason:"ok",weight:550,maximum:.2,values:[0,-.2,0,.1,.1],spans:true};
  const a={id:"1",acres:5,area:{mapped_ac:5},activity:"Thin",flight:{contrast:.31,shift}};
  const b={id:"2",acres:2,area:{mapped_ac:2},activity:"Thin"};
  const result=plain(comparisonExport(c,[a,b],{},"shift","activity"));
  assert.deepEqual(result.offsets.positions,["center","north","east","south","west"]);
  assert.equal(result.offsets.metres,3);
  assert.equal(result.records[0].primary,.31);assert.equal(result.records[0].value,.2);
  assert.deepEqual(result.records[0].shift,shift);
  assert.equal(result.records[1].shift,null);assert.equal(result.records[1].primary,null);
  assert.equal(result.offsets.summary[0].spansZero,1);
  assert.equal(result.offsets.summary[0].p95,.2);
});

test("trip comparisons use the same two-state basis, keep true ties and explain unmatched records",()=>{
  const state={reason:"ok",network_m:4000.25,origin_gap_m:900,mill_gap_m:99.75,with_gaps_m:5000};
  const gaps={...state,network_m:3610.25,with_gaps_m:4610};
  const absent={reason:"coincident",network_m:0,with_gaps_m:700};
  const a={id:"1",acres:5,area:{mapped_ac:5},activity:"Thin",trips:[state,state,gaps,state]};
  const b={...a,id:"2",acres:2,area:{mapped_ac:2},trips:[absent,absent,absent,state]};
  const summary=(metric,row=a)=>comparisonExport({...c,trips:{sha256:"p"}},[row,b],{},metric,"activity");
  assert.equal(summary("road").records[0].value,4.00025);
  assert.equal(summary("gapShare").records[0].value,19.995);
  assert.equal(summary("extra").records[0].value,.39);
  assert.equal(summary("extra",{...a,trips:[state,state,gaps,gaps]}).summary[0].zero,1);
  for(const metric of ["road","gapShare","extra"]) {
    const result=plain(summary(metric));
    assert.equal(result.sha256.roads,"p");
    assert.equal(result.summary[0].n,1);
    assert.equal(result.records[1].value,null);
    assert.match(result.records[1].exclusion,/same road vertex/);
    assert.deepEqual(result.omitted,[{reason:result.records[1].exclusion,n:1}]);
  }
});

test("terrain can exist without a first return and the coarser DEM never fills in the plane",()=>{
  const hole=Array(5).fill(NaN);
  const d={dem:[0,11,13,14],first:[0,2,0,3],
    surface:[...hole,...hole,0,0,0,6,9.3,15,0,0,48,4.6]};
  assert.deepEqual([0,1,2,3].map(i=>supportStatus(d,i)),[0,1,2,3]);
  assert.equal(fineValue("dem",d,0),0);
  assert.equal(fineValue("difference",d,3),1);
  for(const layer of ["terrain","difference","neighbors","radius"])
    assert.ok(Number.isNaN(fineValue(layer,d,1)));
  assert.equal(fineValue("neighbors",d,2),6);
  assert.equal(fineValue("radius",d,2),9.3);
  assert.equal(fineValue("terrain",d,2),0);
});

test("canceling grid membership differences must match each recorded location and direction",()=>{
  const edits=[
    {cell:0,e:61.5,n:28.5,layer:"footprint",only:"survey"},{cell:1,e:64.5,n:28.5,layer:"footprint",only:"aerial"},
    {cell:2,e:61.5,n:25.5,layer:"interior",only:"aerial"},{cell:3,e:64.5,n:25.5,layer:"interior",only:"survey"}
  ];
  const run=(list=edits,mask=[0,1,7,1],aerial_interior=1)=>reconcileGrids(mask,{
    row:{area:{edits:list,centers_3m:3,aerial_interior}},win:{width:2,height:2,left:60,top:30},
    index:[0,-1,1,2],data:{core:[0,0,1]}});
  assert.deepEqual(plain(run()),{core:0,inclusive:1,deep:0,near:0,far:0});
  for(const bad of [[],edits.slice(0,2),edits.slice(2),[...edits,edits[0]],
    [{...edits[0],only:"aerial"},...edits.slice(1)],[{...edits[0],n:25.5},...edits.slice(1)]])
    assert.throws(()=>run(bad),/difference/);
  assert.throws(()=>run(edits,[0,1,7,1],2),/denominator/);
  assert.throws(()=>run(edits,[0,1,1,7]),/difference/);
});

test("strip exports use all 3 m centers, report gaps and do not duplicate annual history",()=>{
  const id=70000*c.grid.width+40000;
  const record={row:{id:"1"},win:{left:123,top:500,width:40,col:40000,row:70000},
    native:new Map([[id,0],[id+1,1]]),s:{},meta:{ninside:1,structure:{flags:["other"]}},
    data:{cell:[0,1,10,20],core:[1,0,1,0],p95:[0,4,NaN,NaN],first:[10,20,3,0],
      over2:[0,15,0,0],over5:[0,2,0,0],dem:[4,7,0,NaN],
      surface:[4,0,0,48,4,7,0,0,31,7,NaN,NaN,NaN,NaN,NaN,9,0,0,6,10],screen:[0],
      annual:new Uint8Array(82).fill(9),multiplicity:[2]}};
  const line=segment([1.5,1.5],[61.5,1.5],3);
  const data=plain(stripExport(c,record,line,2024));
  assert.deepEqual(data.summary,{centers:4,supported:2,meanCellP95M:2,supportedFirst:30,above5M:2});
  assert.deepEqual(data.annual.pixels.map(p=>p.id),[id,id+1,id+2]);
  assert.deepEqual(data.annual.pixels.map(p=>p.zone),["footprint","nearby","outside stored history"]);
  assert.equal(data.annual.pixels[0].codes.length,41);
  assert.equal(data.annual.pixels[0].coveringActivities,2);
  assert.equal(data.annual.pixels[1].primaryComparison,null);
  assert.equal(data.annual.pixels[2].codes,null);
  assert.equal(data.cells[0][data.columns.indexOf("above5M")],0);
  assert.equal(data.cells[2][data.columns.indexOf("above5M")],null);
  assert.equal(data.cells[2][data.columns.indexOf("screenedFirst")],3);
  assert.deepEqual(data.cells.map(r=>r[data.columns.indexOf("groundBins")]),[48,31,null,6]);
  assert.deepEqual(data.cells.map(r=>r[data.columns.indexOf("fitRadiusM")]),[4,7,null,10]);
  const reverse=plain(stripExport(c,record,segment(line.b,line.a,3),2024));
  assert.deepEqual(data.summary,reverse.summary);
  assert.equal(reverse.cells[0][2],184.5);
  const empty=stripExport(c,record,segment([0,10],[5,10],3),2024);
  assert.equal(empty.cells.length,0);assert.equal(empty.summary.meanCellP95M,null);
  assert.equal(data.displayedPoints,"primary");assert.equal(data.secondSummary,null);
  record.row.pair={sha256:"x",point_sha256:"y",section_sha256:"z"};
  record.second={r:{second:1424},data:{p95:[NaN,0,8,NaN],first:[5,10,20,4],
    ground:[NaN,6,7,NaN],over5:[0,0,15,0]}};
  record.useSecond=true;
  const paired=plain(stripExport(c,record,line,2024));
  assert.deepEqual(paired.summary,data.summary);
  assert.deepEqual(paired.secondSummary,{centers:4,supported:2,meanCellP95M:4,supportedFirst:30,above5M:15});
  assert.equal(paired.displayedPoints,"second");assert.equal(paired.secondSurvey.sectionSHA256,"z");
  assert.equal(paired.secondSurvey.pointPacketSHA256,"y");
  assert.deepEqual(paired.cells.map(r=>r.slice(-4)),[[null,5,null,null],[6,10,0,0],[7,20,8,15],[null,4,null,null]]);
});

test("second samples need unique observed returns and second-survey ground at their own locations",()=>{
  const hist=n=>[n,...Array(10).fill(0)];
  const run=(patch={},n=2,first=n)=>validatePointSet({
    x_cm:[299,0],y_cm:[299,0],ordinal:[2,0],cls:[1,2],ret:[1,1],nret:[2,1],...patch
  },{method:"ordered-3m-midpoints-1",eligible:n,sampled:n,by_class:[hist(n),...Array(4).fill(hist(0))],
    first:hist(n)}, {row:{pair:{samples:n,eligible:n}},win:{width:3,height:1},index:[0,-1,1],
    second:{r:{first_normalized:first,buffered_points:3},data:{ground:[0,NaN]}}});
  run();run({},0);
  assert.throws(()=>run({},2,1),/distribution/);
  for(const bad of [{x_cm:[300,0]},{x_cm:[600,0]},{x_cm:[900,0]},{ordinal:[0,0]},
    {ordinal:[3,0]},{ret:[3,1]},{cls:[0,2]}]) assert.throws(()=>run(bad),/Unmatched/);
});

test("download separates all eligible observations from the paired rule comparison",()=>{
  const a={id:"1",activity:"Thin",district:"One",area:{mapped_ac:5},acres:5,
    flight:{contrast:0,inside:.25,outside:.25,matched:2,weight:951,alternatives:{season:{value:.3,reason:"ok"}}}};
  const b={...a,id:"2",area:{mapped_ac:2},flight:{contrast:1,inside:-.25,outside:-1.25,
    matched:1,weight:513,alternatives:{season:{value:null,reason:"empty_zone"}}}};
  const x=plain(comparisonExport(c,[a,b],{},"event","activity","season"));
  assert.equal(x.summary[0].mean,.5);
  assert.equal(x.components[0].inside,0);
  assert.equal(x.components[0].outside,-.5);
  assert.equal(x.components[0].opposite,1);
  assert.equal(x.records[1].outside,-1.25);
  assert.equal(x.records[1].weight,513);
  assert.equal(x.records[0].matched,2);
  assert.equal(x.sameActivities.rule,"season");
  assert.equal(x.sameActivities.summary[0].difference,-.3);
  assert.equal(x.records[1].alternative.reason,"empty_zone");
  assert.equal(x.records[1].value,1);
  assert.equal(x.records[1].alternative.value,null);
});

test("comparison download includes every selected ID and accounts for omissions exactly once",()=>{
  const a={id:"1",activity:"Commercial Thin",completed:"2019-04-20",district:"One",
    area:{mapped_ac:5},acres:5,observed:10,removal:0,flight:{contrast:0,prior:0,inside:0,outside:0}};
  const b={...a,id:"2",completed:"2026-03-16",area:{mapped_ac:2},acres:2,observed:0,removal:null,
    flight:{contrast:null,prior:null,reason:"no_after",prior_reason:"no_prior"}};
  for(const metric of ["removal","event","prior","paired"]) {
    const x=plain(comparisonExport(c,[a,b],{query:"thin"},metric,"year"));
    assert.equal(x.records.length,2);
    assert.equal(x.summary[0].n,1);assert.equal(x.summary[0].mean,0);
    assert.deepEqual(x.acres,{reported:7,mapped:7,distinct:5,repeated:2});
    assert.equal(x.records[0].value,0);assert.equal(x.records[0].exclusion,null);
    assert.equal(x.records[1].value,null);assert.ok(x.records[1].exclusion);
    assert.deepEqual(x.omitted,[{reason:x.records[1].exclusion,n:1}]);
    assert.doesNotMatch(x.omitted[0].reason,/undefined/);
  }
});

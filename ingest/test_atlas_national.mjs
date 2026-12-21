import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import test from "node:test";
import {runInNewContext} from "node:vm";

const code=["exports","national"].map(k=>
  readFileSync(new URL("./atlas_"+k+".js",import.meta.url),"utf8")).join("\n");
const {nationalArea,nationalSelection,nationalReport,usGrids,usMeasures}=runInNewContext(
  code+"\n({nationalArea,nationalSelection,nationalReport,usGrids,usMeasures})");
const all={state:"",limit:20,search:"",group:"all"};
function area(fips,extra={}) {
  const r={fia_fips:fips,state:"AL",county:"A",evaluation:"012025",matches_2024_code:"True",
    in_state_network_km:"2.1",origin_gap_km:"0",mill_gap_km:"0.5",wesm_nodes:"4",
    wesm_lidar_nodes:"1",wesm_latest_collection_year:"2019"};
  for(const k of Object.keys(usMeasures)) Object.assign(r,{[k]:"250000.125",[k+"_se_pct"]:"20",[k+"_plots"]:"30"});
  for(const k of Object.keys(usGrids)) r[k]="1";
  return Object.assign(r,extra);
}

test("all four estimates must be present and meet the exact error limit",()=>{
  const base=area("01001",{all_growth_ft3_yr:"-10",all_growth_ft3_yr_se_pct:"0"});
  assert.equal(nationalArea(base,20).group,"both");
  assert.equal(nationalArea(base,10).group,"layers");
  for(const k of Object.keys(usMeasures)) {
    for(const se of ["","20.00001","-1"]) {
      const r=nationalArea({...base,[k+"_se_pct"]:se},20);
      assert.equal(r.precision,false);
      assert.equal(r.measures[k].sePct,se===""?null:Number(se));
    }
    assert.equal(nationalArea({...base,[k]:""},50).precision,false);
  }
});

test("zero pixels, a missing sample, or no road prevent joint coverage",()=>{
  for(const key of [...Object.keys(usGrids),"wesm_lidar_nodes","in_state_network_km"]) {
    for(const gap of ["","0"]) {
      const item=nationalArea(area("02201",{[key]:gap,matches_2024_code:"False"}),20);
      assert.equal(item.group,"precision");
      assert.equal(item.fips,"02201");
      assert.equal(item.boundary2024,false);
      assert.equal(item.road.originGapKm,0);
    }
  }
});

test("the four disjoint groups partition state and search before a group is chosen",()=>{
  const rows=[area("01003",{county:"Same"}),area("01001",{county:"Same",all_acres_se_pct:"21"}),
    area("01005",{state:"MA",county:"Another",wesm_lidar_nodes:"0"}),
    area("01007",{state:"MA",county:"Another",wesm_lidar_nodes:"0",all_growth_ft3_yr_se_pct:""})];
  const report=nationalSelection(rows,all);
  assert.equal(report.groups.all.areas,4);
  assert.equal(report.groups.all.estimatedAcres,1000000.5);
  assert.equal(report.meeting.all_growth_ft3_yr,3);
  for(const group of ["both","layers","precision","neither"]) {
    const subset=nationalSelection(rows,{...all,group});
    assert.equal(subset.groups[group].areas,1);
    assert.equal(subset.groups.all.areas,4);
    assert.equal(subset.records.length,1);
    assert.equal(subset.records[0].group,group);
  }
  const al=nationalSelection(rows,{...all,state:"AL",search:"saME "});
  assert.deepEqual(Array.from(al.records,r=>r.fips),["01001","01003"]);
  assert.equal(nationalSelection(rows,{...all,state:"AL",search:"01007"}).records.length,0);
  assert.equal(nationalSelection(rows,{...all,limit:30}).groups.both.areas,2);
  assert.equal(rows[0].all_acres,"250000.125");
});

test("the export retains the evaluation, selected IDs, precision, missing support and input digests",()=>{
  const source={sample:true,code_sha256:"version",national:{pins:{areas:"original",inventory:"inventory",states:"state"}}};
  const rows=[area("01001"),area("01003",{all_volume_ft3:"",all_volume_ft3_plots:"",all_volume_ft3_se_pct:""})];
  const filters={...all,group:"layers"};
  const report=JSON.parse(JSON.stringify(nationalReport(source,filters,nationalSelection(rows,filters))));
  assert.equal(report.edition,"test selection");
  assert.equal(report.sha256.code,source.code_sha256);
  assert.deepEqual(report.filters,filters);
  assert.deepEqual(report.nationalSources,source.national.pins);
  assert.equal(report.groups.all.areas,2);
  assert.equal(report.records.length,1);
  const [r]=report.records;
  assert.equal(r.evaluation,"012025");
  assert.deepEqual(r.measures.all_volume_ft3,{estimate:null,sePct:null,plots:null,meets:false});
  assert.equal(r.measures.all_acres.estimate,250000.125);
});

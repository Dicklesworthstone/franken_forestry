// Both surveys use the primary grid. Keep the stored heights, dates and counts separate.
const pairLabels=["Neither","Second only","Primary only","Both"];
const pairColors=["#b3b6b2","#d67023","#117667","#544895"];
const pairFields=["neither","second_only","primary_only","both"];
const pairedLayers={
  pairSupport:"Survey coverage",pairTerrain:"Ground coverage",secondHeight:"Second P95",
  deltaHeight:"P95 difference",deltaGround:"Ground difference",deltaCover:"Cover difference"
};
const pairStatus=(p,q)=>2*Number(Number.isFinite(p))+Number(Number.isFinite(q));
const pairCover=(a,i)=>Number.isFinite(a.p95[i])?100*a.over5[i]/a.first[i]:NaN;

// The primary profile never changes. Both point sets use their own clip order
// and ground planes, the same horizontal grid and a common display range.
function activePoints(record) {
  return record.useSecond?record.second.points:record;
}
function validatePointSet(d,p,record) {
  const {row,second,win,index}=record;
  const sum=a=>a.reduce((s,v)=>s+v,0);
  const ids=new Set();
  check(p.method==="ordered-3m-midpoints-1" && p.eligible===row.pair.eligible &&
    p.sampled===Math.min(p.eligible,120000) && p.sampled===row.pair.samples &&
    p.first.length===11 && sum(p.first)===second.r.first_normalized &&
    p.by_class.length===5 && p.by_class.every(c=>c.length===11) && sum(p.by_class.map(sum))===p.eligible,
    "Wrong return sample or height distribution");
  for(let i=0;i<p.sampled;i++) {
    const x=Math.floor(d.x_cm[i]/300),y=Math.floor(d.y_cm[i]/300);
    const j=index[y*win.width+x];
    check(x>=0 && x<win.width && y>=0 && y<win.height && j>=0 &&
      Number.isFinite(second.data.ground[j]) && d.cls[i]>=1 && d.cls[i]<=5 &&
      d.ret[i]>0 && d.ret[i]<=d.nret[i] && d.ordinal[i]>=0 && d.ordinal[i]<second.r.buffered_points &&
      !ids.has(d.ordinal[i]),"Unmatched second survey return");
    ids.add(d.ordinal[i]);
  }
}
async function secondPoints(encoded,record) {
  const {row,second:{r}}=record;
  const obj=await envelope(encoded,row.pair.point_sha256,row.pair.samples===0);
  const m=obj.meta,n=m.profile.sampled;
  check(m.version===1 && m.id===row.id && m.surface===r.second_sha256 && m.clip===r.clip_sha256 &&
    m.work_unit===r.second && m.survey===r.second_name && m.start===r.second_start && m.end===r.second_end &&
    m.section===row.pair.section_sha256,"Different point origin or dates");
  const data=unpackArrays(obj,{ordinal:["<i4",n],x_cm:["<i4",n],y_cm:["<i4",n],z_cm:["<i4",n],
    height_mm:["<i4",n],cls:["|u1",n],ret:["|u1",n],nret:["|u1",n],strip:["<u2",n]});
  validatePointSet(data,m.profile,record);
  return {data,profile:m.profile};
}
function pointSources() {
  const pair=current.second;
  for(const [picker,panel,period] of [["point-source","cloud-surveys","cloud-period"],
                                      ["section-source","section-surveys","section-period"]]) {
    $(panel).hidden=!pair;
    $(picker).replaceChildren();
    text(period,"");
    if(!pair) continue;
    const {r}=pair,k=current.useSecond?"second":"primary";
    option(picker,"Primary · "+r.primary,"primary");
    option(picker,"Second · "+r.second,"second");
    $(picker).value=k;
    $(panel).classList.toggle("second",!!current.useSecond);
    text(period,r[k+"_start"]+" to "+r[k+"_end"]+
      (activePoints(current).profile.eligible?"":" · No supported returns"));
  }
}

function checkPairGrid(record,extra,tests) {
  const {data:d,row}=record;
  check(tests.length===2 && tests[0].zone==="footprint" && tests[1].zone==="interior" &&
    tests[0].centers===row.centers && tests[1].centers===row.interior,"Wrong two-survey masks");
  const support=tests.map(()=>({ground:[0,0,0,0],structure:[0,0,0,0]}));
  for(let i=0;i<row.centers;i++) {
    const h=extra.p95[i], g=extra.ground[i];
    check(d.cell[i]===extra.cell[i] && d.core[i]===extra.core[i] &&
      (Number.isFinite(h) || Number.isNaN(h)) && (Number.isFinite(g) || Number.isNaN(g)) &&
      Number.isFinite(h)===(Number.isFinite(g) && extra.first[i]>0) &&
      extra.first[i]>=extra.over5[i] && extra.over5[i]>=0 && (Number.isFinite(h) || !extra.over5[i]),
      "Wrong second survey location or support");
    const ground=pairStatus(d.surface[5*i],g),structure=pairStatus(d.p95[i],h);
    support[0].ground[ground]++;
    support[0].structure[structure]++;
    if(d.core[i]) {
      support[1].ground[ground]++;
      support[1].structure[structure]++;
    }
  }
  for(const [j,r] of tests.entries()) {
    for(const name of ["ground","structure"])
      check(pairFields.every((k,i)=>r[name+"_"+k]===support[j][name][i]),"Different common support");
    for(const name of ["ground_m","p95_m","cover5_pp"]) {
      const count=name==="ground_m"?r.ground_both:r.structure_both;
      const values=["mean","mae","median_abs","p95_abs"].map(s=>r[name+"_"+s]);
      check(count>=100?values.every(Number.isFinite):values.every(v=>v===null),"Unsupported survey comparison");
    }
  }
  check(support[0].structure[2]+support[0].structure[3]===row.supported &&
    tests[0].structure_second_only===row.pair.extra && tests[0].structure_both===row.pair.both,
    "Survey support differs from the finder");
}
async function secondSurvey(encoded,record) {
  const {row,win,s}=record, n=row.centers;
  const obj=await envelope(encoded,row.pair.sha256);
  const {id,minimum,record:r,comparisons,window:w,version}=obj.meta;
  check(version===1 && minimum===100 && id===row.id && id===r.activity_cn && r.completed===row.completed &&
    r.primary!==r.second && r.primary_name===row.survey && r.second_name!==r.primary_name &&
    r.primary_sha256===row.surface_sha256 && isPin(r.second_sha256) && isPin(r.clip_sha256) &&
    r.primary_start===s.survey_start && r.primary_end===s.survey_end && r.primary_phase===row.phase &&
    isoDay(r.second_start) && isoDay(r.second_end) && r.second_start<=r.second_end &&
    r.second_phase===(r.second_end<r.completed?"before":r.second_start>r.completed?"after":"overlap") &&
    comparisons.every(t=>t.activity_cn===id) && r.centers===n &&
    ["width","height","left","top","col","row"].every(k=>win[k]===w[k]),"Different second survey or date");
  const data=unpackArrays(obj,{cell:["<i4",n],core:["|u1",n],ground:["<f4",n],first:["<i4",n],
    p95:["<f4",n],over5:["<i4",n]});
  checkPairGrid(record,data,comparisons);
  const t=comparisons[0];
  check(r.terrain===t.ground_both+t.ground_second_only && r.supported===t.structure_both+t.structure_second_only,
    "Different second survey totals");
  return {r,comparisons,data};
}

function coverageKey(r,measure) {
  return [2,1,3,0].map(i=>[pairLabels[i]+" · "+fmt(r[measure+"_"+pairFields[i]]),pairColors[i]]);
}
function coverageRaster(g,box,core,ground) {
  const {data:d,second:{comparisons,data:b},win}=current;
  const counts=comparisons[Number(core)],img=g.createImageData(win.width,win.height);
  const colors=pairColors.map(v=>[1,3,5].map(i=>parseInt(v.slice(i,i+2),16)).concat(255));
  for(let i=0;i<d.cell.length;i++) {
    if(core && !d.core[i]) continue;
    const group=ground?pairStatus(d.surface[5*i],b.ground[i]):pairStatus(d.p95[i],b.p95[i]);
    img.data.set(colors[group],d.cell[i]*4);
  }
  g.putImageData(img,0,0);
  box.append(legend(coverageKey(counts,ground?"ground":"structure")));
  text("map-help",(ground?"Ground planes":"Ground and a first return")+
    " · Inspect a center to read both surveys. Choose a point set alongside the 3D view.");
}
function pairedValue(layer,d,i,b) {
  if(layer==="secondHeight") return b.p95[i];
  if(layer==="deltaHeight") return b.p95[i]-d.p95[i];
  if(layer==="deltaGround") return b.ground[i]-d.surface[5*i];
  if(layer==="deltaCover") return pairCover(b,i)-pairCover(d,i);
  return NaN;
}
function showPair() {
  const pair=current.second;
  $("pair-panel").hidden=!pair;
  $("pair-layers").replaceChildren();
  if(!pair) {
    for(const id of ["pair-counts","pair-labels","pair-support","pair-results","pair-source","pair-detail"])
      $(id).replaceChildren();
    return;
  }
  for(const [value,label] of Object.entries(pairedLayers)) $("pair-layers").append(new Option(label,value));
  const {r,comparisons}=pair;
  const f=comparisons[0];
  text("pair-lead",f.structure_second_only?
    "The second survey adds "+fmt(f.structure_second_only)+" centers outside the primary measurements.":
    "The second survey adds no new centers with height support.");
  const bar=$("pair-counts");
  bar.replaceChildren();
  for(const i of [2,1,3,0]) {
    const part=node("i");
    part.style.background=pairColors[i];
    part.style.width=100*f["structure_"+pairFields[i]]/f.centers+"%";
    bar.append(part);
  }
  $("pair-labels").replaceChildren(legend(coverageKey(f,"structure")));
  const timing={before:"Before completion",after:"After completion",overlap:"Overlaps completion"};
  table("pair-support",["Work unit","Acquisition","Timing","Mapped share","Measured centers","Share measured"],
    ["primary","second"].map(k=>{
      const measured=f["structure_"+k+"_only"]+f.structure_both;
      return [(k==="primary"?"Primary":"Second")+" · "+r[k],r[k+"_start"]+" to "+r[k+"_end"],
        timing[r[k+"_phase"]],pct(r[k+"_fraction"],1,2),fraction(measured,f.centers),pct(measured,f.centers,2)];
    }));
  table("pair-detail",["Region","Layer","Primary only","Second only","Both","Neither","All"],
    comparisons.flatMap((t,j)=>["structure","ground"].map(k=>[j?"15 m inset":"Footprint",
      k==="structure"?"Height":"Ground",...[2,1,3,0].map(i=>fmt(t[k+"_"+pairFields[i]])),fmt(t.centers)])));
  table("pair-results",["Region","Second − primary","Common","Mean","Mean |gap|","Median |gap|","95th |gap|"],
    comparisons.flatMap((t,j)=>[["ground_m","Ground · m"],["p95_m","P95 · m"],["cover5_pp","Above 5 m · pp"]]
      .map(([k,name])=>[j?"15 m inset":"Footprint",name,fmt(k==="ground_m"?t.ground_both:t.structure_both),
        ...["mean","mae","median_abs","p95_abs"].map(v=>fmt(t[k+"_"+v],3))])));
  pairs("pair-source",[["Primary",r.primary_name],["Second",r.second_name],
    ["Second unit quality",r.second_quality],["Second unit predicted ground bins",fraction(r.predicted_bins,r.validation_bins)],
    ["Second unit mean absolute holdout error",fmt(r.mae_m,3," m")],
    ["Second clip list SHA-256",r.clip_sha256],["Second surface SHA-256",r.second_sha256],
    ["Second section SHA-256",current.row.pair.section_sha256]]);
}

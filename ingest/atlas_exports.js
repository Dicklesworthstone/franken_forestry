// Export only on explicit request. These files contain observations, not a saved session.
function sourcePins(c) {
  return {edition:c.sample?"test selection":c.review?"isolated full check":"published",
    sha256:{surveyCatalog:c.catalog_sha256,annual:c.change_sha256,mappedArea:c.area_sha256,grids:c.grid_sha256,
      surveyPairs:c.pairs_sha256??null,secondPoints:c.samples_sha256??null,roads:c.trips?.sha256??null,
      aerial:c.aerial?.views??null,alignment:c.aerial?.alignment??null,
      overlappingPhotos:c.repeated?.sha256??null,code:c.code_sha256}};
}
function excludedBy(r,metric) {
  if(Number.isFinite(outcomes[metric][4](r))) return null;
  if(metric==="removal") return r.completed.slice(0,4)>"2025"?
    "Completion beyond 2025":"No observed footprint centers that year";
  if(metric==="height") return "No supported first-return heights";
  if(["road","gapShare","extra"].includes(metric)) {
    const candidates=metric==="extra"?r.trips.slice(2):[r.trips[0]];
    return tripReasons[candidates.find(t=>t.reason!=="ok")?.reason] || "No supported trip comparison";
  }
  if(["priorHeight","priorCover","laterHeight","laterCover"].includes(metric)) {
    if(r.survey_position==="overlap") return contrastReasons.same_year;
    const before=metric.startsWith("prior");
    if((r.survey_position==="before")!==before)
      return before?"Survey after the completion year":"Survey before the completion year";
    return contrastReasons[r.comparison] || "No primary structure comparison";
  }
  const f=r.flight;
  if(!f) return "No aerial data in this selection";
  if(metric==="shift") return photoReasons[f.shift?.reason] || "No common displacement comparison";
  if(metric==="prior" || (metric==="paired" && f.contrast!=null))
    return "Earlier period · "+photoReasons[f.prior_reason];
  return "Across completion · "+photoReasons[f.reason];
}
function omissions(rows,metric) {
  const n=new Map();
  for(const r of rows) {
    const reason=excludedBy(r,metric);
    if(reason) n.set(reason,(n.get(reason)||0)+1);
  }
  return [...n].sort((a,b)=>b[1]-a[1] || a[0].localeCompare(b[0]));
}
function comparisonExport(c,rows,filters,metric,group,rule=null) {
  const [label,units,,definition,measure]=outcomes[metric];
  const paired=metric==="event" && rule!=null;
  return {format:"Timberland field atlas comparison",version:1,...sourcePins(c),filters,
    measure:{key:metric,label,units:units.trim()||"index difference",definition},
    acres:selectedArea(rows,c.blocks),groupBy:group,
    weighting:"One vote per supported activity. Each mapped region counts once for distinct or repeated land.",
    summary:groupStats(rows,group,measure),omitted:omissions(rows,metric).map(([reason,n])=>({reason,n})),
    ...(metric==="event"?{components:bySelectionGroup(rows,group,changeComponents)}:{}),
    ...(paired?{sameActivities:{rule,alternative:flightRules[rule],
      difference:"Main minus alternative on records supported under both rules. Each activity has equal weight.",
      summary:compareRules(rows,group,rule)}}:{}),
    ...(metric==="shift"?{offsets:{positions:["center","north","east","south","west"],metres:3,
      spans:"At least one strictly positive and one strictly negative contrast on common support.",
      summary:offsetGroups(rows,group)}}:{}),
    records:rows.map(r=>({id:r.id,activity:r.activity,state:r.state,district:r.district,completed:r.completed,
      survey:r.survey,surveyPosition:r.survey_position,reportedAcres:r.acres,mappedAcres:r.area.mapped_ac,
      value:measure(r)??null,exclusion:excludedBy(r,metric),surveyPacketSHA256:r.sha256,
      ...(paired?{alternative:ruleReading(r,rule)}:{}),
      ...(metric==="event"?{inside:r.flight?.inside??null,outside:r.flight?.outside??null,
        matched:r.flight?.matched??null,weight:r.flight?.weight??null}:{}),
      ...(metric==="shift"?{primary:r.flight?.contrast??null,shift:r.flight?.shift??null}:{}),
      photoIndexSHA256:r.flight?.sha256??null}))};
}
function pixelHistory(record,id,r,col) {
  const {meta,data:d,native}=record, j=native.get(id);
  const inside=j!=null && j<meta.ninside;
  const zone=inside?"footprint":j==null?"outside stored history":"nearby";
  const codes=j==null?null:Array.from(d.annual.subarray(41*j,41*(j+1)));
  return {id,row:r,column:col,zone,coveringActivities:inside?d.multiplicity[j]:null,
    primaryComparison:inside?meta.structure.flags[d.screen[j*6]]:null,codes};
}
function stripExport(c,record,line,year) {
  const {data:d,win,row,s}=record;
  const second=record.second?.data;
  const cells=[],pixels=new Map();
  let count=0,first=0,above=0,sum=0;
  let countB=0,firstB=0,aboveB=0,sumB=0;
  const point=([x,y])=>[win.left+x,win.top-y];
  for(let i=0;i<d.cell.length;i++) {
    const x=d.cell[i]%win.width*3+1.5, y=Math.floor(d.cell[i]/win.width)*3+1.5;
    if(!onStrip(line,x,y)) continue;
    const along=alongLine(line,x,y),across=(x-line.a[0])*line.nx+(y-line.a[1])*line.ny;
    const col=win.col+Math.floor(x/30),r=win.row+Math.floor(y/30);
    const id=r*c.grid.width+col;
    if(!pixels.has(id)) pixels.set(id,pixelHistory(record,id,r,col));
    const good=Number.isFinite(d.p95[i]);
    if(good) {count++;first+=d.first[i];above+=d.over5[i];sum+=d.p95[i];}
    if(second && Number.isFinite(second.p95[i])) {
      countB++;firstB+=second.first[i];aboveB+=second.over5[i];sumB+=second.p95[i];
    }
    cells.push([along,across,win.left+x,win.top-y,id,Boolean(d.core[i]),
      d.surface[5*i],fineValue("slope",d,i),d.dem[i],d.first[i],d.p95[i],
      good?d.over2[i]:null,good?d.over5[i]:null,d.surface[5*i+3],d.surface[5*i+4],
      ...(second?[second.ground[i],second.first[i],second.p95[i],
        Number.isFinite(second.p95[i])?second.over5[i]:null]:[])]);
  }
  cells.sort((a,b)=>a[0]-b[0] || a[1]-b[1]);
  return {format:"Timberland field atlas survey strip",version:1,...sourcePins(c),
    activity:{id:row.id,type:row.activity,completed:row.completed,survey:row.survey,
      start:s.survey_start,end:s.survey_end,clipSHA256:s.clip_sha256,packetSHA256:row.sha256,
      rasterSHA256:s.geotiff_sha256},
    displayedPoints:record.useSecond?"second":"primary",
    secondSurvey:record.second?{...record.second.r,packetSHA256:row.pair.sha256,
      pointPacketSHA256:row.pair.point_sha256,sectionSHA256:row.pair.section_sha256,
      note:"These totals cover the footprint. Strip summaries for the two surveys are separate."}:null,
    projection:c.grid.crs,geometry:{a:point(line.a),b:point(line.b),widthM:line.width,
      lengthM:line.length,bearingDegreesFromGridNorth:line.bearing},
    membership:"All footprint grid centers in the closed rectangle. Right is positive facing B.",
    summary:{centers:cells.length,supported:count,meanCellP95M:count?sum/count:null,
      supportedFirst:first,above5M:above},
    secondSummary:second?{centers:cells.length,supported:countB,meanCellP95M:countB?sumB/countB:null,
      supportedFirst:firstB,above5M:aboveB}:null,
    columns:["alongM","rightM","eastingM","northingM","pixel30m","interior15m",
      "groundM","slopePct","demM","screenedFirst","firstP95M","above2M","above5M","groundBins","fitRadiusM",
      ...(second?["secondGroundM","secondScreenedFirst","secondP95M","secondAbove5M"]:[])],
    cells,annual:{displayYear:year,firstYear:1985,lastYear:2025,
      missingCodes:[0,16,255],labels:classLabels,
      note:"One row per 30 m pixel. Only footprint centers count toward activity-year statistics.",
      pixels:[...pixels.values()].sort((a,b)=>a.id-b.id)}};
}
function saveJSON(file,report) {
  // JSON encodes the raster's NaN mask as null. Unsupported counts stay null.
  const url=URL.createObjectURL(new Blob([JSON.stringify(report)+"\n"],{type:"application/json"}));
  const link=node("a");
  link.href=url;link.download=file;
  try {link.click();}
  finally {setTimeout(()=>URL.revokeObjectURL(url),30000);}
}
function configureExports() {
  on("save-comparison","click",()=>{
    if(!matches.length) return;
    const filters=Object.fromEntries(["query",...choiceIDs,"sort"].map(id=>[id,$(id).value]));
    const metric=$("outcome").value,group=$("group-by").value;
    const rule=metric==="event"?$("other-rule").value:null;
    const name="activities-"+metric+(rule?"-vs-"+rule:"")+"-"+group+".json";
    saveJSON(name,comparisonExport(catalog,matches,filters,metric,group,rule));
  });
  on("save-strip","click",()=>{
    if(!current) return;
    saveJSON("survey-strip-"+current.row.id+".json",stripExport(catalog,current,sectionLine(),Number($("year").value)));
  });
}

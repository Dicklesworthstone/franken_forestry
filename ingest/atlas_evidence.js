function showIdentity() {
  const {s, row, history:h, survey} = current;
  text("name",row.activity);
  document.title = row.activity+" · "+row.id+" | Timberland field atlas";
  text("location",row.district+" · "+row.state);
  text("identity","Completed "+row.completed+" · "+fmt(row.area.mapped_ac,2," mapped ac")+" · "+
    fmt(row.acres,1," reported ac")+" · ID "+row.id);
  const timing = {before:"Survey before completion",after:"Survey after completion",
    overlap:"Completion within survey window"};
  text("phase-text",timing[row.phase]);
  const gap=s.full_gap_years;
  text("interval",survey.start+" to "+survey.end+" · "+(gap ?
    fmt(gap)+" full year"+(gap===1?"":"s")+" between · "+fraction(h.gap_removal,Number(h.gap_observed))+
      " locations with intervening removal" : "No full intervening year")+
    (row.full?"":" · Partial survey footprint"));
  metrics("stats",[
    ["Median cell P95",fmt(s.median_cell_p95_m,1," m"),"First returns · 3 m cells"],
    ["Cover above 2 m",pct(s.mean_cover_2m,1),"Average cell share"],
    ["Structure support",pct(s.supported,s.centers),fraction(s.supported,s.centers)+" cells"],
    ["Completion-year removal",pct(row.removal,row.observed),row.observed ?
      fraction(row.removal,row.observed)+" pixels" : (h.completion_in_series==="True"?"No support":"Beyond 2025")]
  ]);
}
function showChecks() {
  const {s,event:e,row} = current;
  pairs("quality",[
    ["Survey footprint",row.full?"Entire polygon":pct(s.survey_fraction,1,2)],
    ["First returns per m²",fmt(s.screened_first_m2,2)],
    ["First returns without ground",fraction(s.first_without_ground,s.first_screened)],
    ["Interior support",fraction(s.core_supported,s.core_centers)+" centers"],
    ["Interior median P95",fmt(s.core_median_cell_p95_m,2," m")],
    ["Median slope",fmt(s.median_slope_pct,2,"%")],
    ["Withheld ground bins predicted",fraction(s.predicted_bins,s.validation_bins)],
    ["Mean absolute holdout error",fmt(s.mae_m,3," m")],
    ["95th percentile absolute error",fmt(s.p95_absolute_m,3," m")],
    ["Ground minus DEM · mean",fmt(s.dem_mean_m,3," m")],
    ["Mean absolute gap to DEM",fmt(s.dem_mae_m,3," m")],
    ["Absolute gap above 1 m",fraction(s.dem_beyond_1m,s.dem_count)],
    ["DEM paired centers",fraction(s.dem_count,s.centers)],
    ["TreeMap 2023 type",e.forest_type||"Missing"],
    ["TreeMap dominant height",fmt(e.height_ft,1," ft")],
    ["TreeMap live volume",fmt(e.live_ft3_ac,1," ft³/acre")]
  ]);
  $("quality").append(node("p","The ground test measures local interpolation. The coarser DEM can share source surveys. "+
    "TreeMap uses imputed pixels with separate support. None of these measures establishes merchantable volume.","hint"));
  pairs("provenance",[
    ["3DEP work unit "+s.work_unit,s.survey],["Published",s.publication+" · "+s.quality],
    ["NAVD88 attribution","Work-unit metadata · EPSG 5703"],
    ["TreeMap pixels · type / height / volume",
      [e.FORTYPCD_pixels,e.STANDHT_pixels,e.VOLCFNET_L_pixels].map(v=>fmt(v)).join(" / ")],
    ["3 m centers outside native membership",fmt(s.fine_outside_native)],
    ["Clip list SHA-256",s.clip_sha256],["Surface SHA-256",s.surfaces_sha256],
    ["Elevation check SHA-256",s.terrain_sha256],["Section SHA-256",s.sections_sha256],
    ["Annual classes SHA-256",catalog.change_sha256],["Package SHA-256",row.sha256],
    ["GeoTIFF SHA-256",s.geotiff_sha256]
  ]);
  const download = node("a","Open 11-band GeoTIFF");
  download.href=catalog.root+"structure/geotiff/"+row.id+".tif";
  download.download=row.id+".tif";
  $("provenance").append(download);
}
function drawRoute() {
  if (!current) return;
  const {origin,route:r}=current.meta.geo;
  $("route").hidden=!r;
  if (!r) return;
  const {g,w,h}=frame("route","#edf1e8");
  const lonScale=Math.cos(origin[1]*Math.PI/180);
  const relative=([lon,lat])=>[(lon-origin[0])*lonScale,origin[1]-lat];
  const points=[origin,...r.line,r.candidate].map(relative);
  const x=points.map(p=>p[0]), y=points.map(p=>p[1]);
  const minX=Math.min(...x), maxX=Math.max(...x), minY=Math.min(...y), maxY=Math.max(...y);
  const scale=Math.min((w-48)/Math.max(maxX-minX,1e-6),(h-68)/Math.max(maxY-minY,1e-6));
  const path=points.map(([a,b])=>[w/2+scale*(a-(minX+maxX)/2),h/2+scale*(b-(minY+maxY)/2)]);
  g.lineJoin="round";g.lineCap="round";
  for (const [part,dashed] of [[path.slice(1,-1),false],[path.slice(0,2),true],[path.slice(-2),true]]) {
    g.strokeStyle=dashed?"#a84a26":"#106453";g.lineWidth=dashed?2:3.5;
    g.setLineDash(dashed?[3,4]:[]);g.beginPath();
    part.forEach(([u,v],i)=>g[i?"lineTo":"moveTo"](u,v));g.stroke();
  }
  g.setLineDash([]);
  for (const [i,label] of [[0,"A"],[path.length-1,"M"]]) {
    const [u,v]=path[i];g.beginPath();g.arc(u,v,9,0,2*Math.PI);
    g.fillStyle=i?"#9d4424":"#0e443a";g.fill();
    g.fillStyle="white";g.textAlign="center";g.fillText(label,u,v+4);
  }
  g.fillStyle="#34594b";g.textAlign="left";g.fillText("A   Activity    ·    M   Candidate mill",10,h-10);
  g.fillText("N ↑",10,18);
  g.textAlign="right";g.fillText("Gaps dashed",w-10,18);
}
function cost() {
  const rate=$("rate").valueAsNumber, payload=$("tons").valueAsNumber;
  const route=current?.meta.geo.route;
  const value=route && (2*route.network_km/1.609344)*rate/payload;
  text("cost",!route ? "" : rate>0 && payload>0 && Number.isFinite(value) && value>0 ?
    new Intl.NumberFormat("en-US",{style:"currency",currency:"USD"}).format(value)+
      " per short ton · mapped round trip only" : "Enter a positive rate and payload for a scenario.");
}
function showAccess() {
  const r=current.meta.geo.route;
  $("scenario").hidden=!r;
  $("rate").value="";$("tons").value="";
  drawRoute();cost();
  if (!r) {
    text("access","No supported route to a candidate mill on this state network. Cost remains unknown.");
    return;
  }
  pairs("access",[
    ["EPA registry candidate",r.registry_id],
    ["Mapped segment",fmt(r.network_km,2," km")],
    ["Unresolved origin gap",fmt(r.origin_gap_km,3," km")],
    ["Unresolved mill gap",fmt(r.mill_gap_km,3," km")]
  ]);
  $("access").append(node("p","Simplified line on 2025 primary and secondary roads. The rate applies to twice the mapped length. "+
    "Both gaps remain unpriced. Check the actual roads, ownership, restrictions, mill status and product acceptance.","hint"));
}

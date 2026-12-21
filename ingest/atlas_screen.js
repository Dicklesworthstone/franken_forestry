let matches=[], selection="", sites=[], selectedButton=null;
const choiceIDs=["district","completed","activity","phase","evidence"];
const labelDistrict=s=>s.replace(/ Ranger District$/,"");
function drawRegion() {
  if (!$("region").getBoundingClientRect().width) return;
  const {g,w,h}=frame("region","#eaf1eb"), {extent,states,counties}=catalog.locator;
  const [x0,y0,x1,y1]=extent, k=Math.min(w/(x1-x0),h/(y1-y0));
  const pt=(x,y)=>[w/2+k*(x-(x1+x0)/2),h/2-k*(y-(y1+y0)/2)];
  function outline(rings) {
    g.beginPath();
    for (const ring of rings) {
      ring.forEach(([x,y],i)=>g[i?"lineTo":"moveTo"](...pt(x,y)));
      g.closePath();
    }
  }
  for (const [st,rings] of Object.entries(states)) {
    outline(rings);g.fillStyle=st==="LA"?"#e1ecdc":"#efeadb";g.fill("evenodd");
  }
  g.lineWidth=.65;g.strokeStyle="#b9c8ba";
  for(const part of Object.values(counties)) {outline(part.rings);g.stroke();}
  g.lineWidth=1.2;g.strokeStyle="#93a690";
  for(const rings of Object.values(states)) {outline(rings);g.stroke();}
  g.fillStyle="#627460";g.font="bold 11px system-ui";
  g.fillText("TX",10,17);g.fillText("LA",w-25,17);
  sites=matches.map(r=>[...pt(r.x,r.y),r.id]);
  for (const [x,y,id] of sites) {
    if (id===selection) continue;
    g.fillStyle="#1465578c";g.beginPath();g.arc(x,y,sites.length<50?2.8:1.6,0,2*Math.PI);g.fill();
  }
  const active=byID.get(selection);
  if (active) {
    const [u,v]=pt(active.x,active.y);
    g.lineWidth=2;g.strokeStyle="white";g.fillStyle="#bf4e22";g.beginPath();g.arc(u,v,5,0,Math.PI*2);g.fill();g.stroke();
  }
  text("region-label",active?labelDistrict(active.district)+" · "+active.state:"2024 Census outlines");
}
function renderOptions() {
  for (const [id,label] of [["district","All districts"],["completed","All years"],["activity","All types"]]) {
    option(id,label,"");
    const values=Array.from(new Set(catalog.rows.map(r=>id==="completed"?r.completed.slice(0,4):r[id]))).sort();
    if (id==="completed") values.reverse();
    for (const v of values) option(id,id==="district"?labelDistrict(v):v,v);
  }
  for (const [v,label] of [["","All surveys"],["before","Before completion"],["after","After completion"],["overlap","Overlapping"]])
    option("phase",label,v);
  for (const [v,label] of [["","All records"],["partial","Partial survey footprint"],["gaps","Gaps in structure support"],
    ["sparse","Less than half measured"],["twoSurveys","Two survey work units"],
    ["added","Second survey adds coverage"],["common","100+ common height centers"],
    ["recent","Completion outside LCMS years"],["repeat","Shares one or more pixels"],
    ["isolated","No eligible nearby pixels"],["no-route","Without a supported route"],
    ["area10","Acreage differs by over 10%"],["area25","Acreage differs by over 25%"],
    ["factor","Acreage differs over twofold"],["overlap","Shares at least one acre"],
    ["fiscal","Different fiscal and completion years"],["gridEdge","3 m footprint differs by grid"],
    ["insetEdge","15 m inset differs by method"],
    ["compared","Structure comparison supported"],["held","Structure comparison withheld"],
    ["photopair","Aerial comparison supported"],["photogap","Aerial comparison withheld"],
    ["reversal","Interior change and contrast have opposite signs"],
    ["noafter","No later dated flight"],["mixed","Multiple flight days in a campaign"],
    ["incomplete","Gaps in photo coverage"]]) option("evidence",label,v);
  if(catalog.aerial?.alignment) option("evidence","Image offsets span zero","spans");
  if(catalog.repeated) {
    option("evidence","Photo centers shared with another record","sharedPhoto");
    option("evidence","Missing image on shared ground","sharedGap");
  }
  option("evidence","In-state gaps at least as long as road","longgap");
  option("evidence","Substitute in the other state","otherstate");
  option("evidence","Destination changes when counting gaps","gapchange");
  option("evidence","Substitute adds at least 10 km","detour");
}
function filterRows() {
  const {activity,completed,phase,district,evidence}=Object.fromEntries(choiceIDs.map(id=>[id,$(id).value]));
  const words=$("query").value.toLowerCase().trim().split(/\s+/);
  const sort=$("sort").value;
  const rows=catalog.rows.filter(r=>{
    const a=r.area, ratio=a.mapped_over_reported, trips=r.trips;
    if ((activity && activity!==r.activity) || (completed && !r.completed.startsWith(completed))
        || (phase && phase!==r.phase) || (district && district!==r.district)) return false;
    if (evidence && !({partial:!r.full,gaps:r.supported<r.centers,recent:r.completed.slice(0,4)>"2025",
      sparse:2*r.supported<r.centers,twoSurveys:!!r.pair,added:r.pair?.extra>0,common:r.pair?.both>=100,
      repeat:r.shared>0,isolated:!r.nearby,"no-route":!r.routed,area10:Math.abs(1-ratio)>.1,
      area25:Math.abs(1-ratio)>.25,factor:ratio<.5||ratio>2,overlap:a.shared_ac>=1,
      fiscal:a.fy_completed!==r.completed.slice(0,4),compared:r.comparison==="ok",held:r.comparison!=="ok",
      gridEdge:a.edits.some(e=>e.layer==="footprint"),insetEdge:a.edits.some(e=>e.layer==="interior"),
      photopair:r.flight?.reason==="ok",photogap:r.flight && r.flight.reason!=="ok",
      noafter:r.flight?.reason==="no_after",mixed:r.flight?.mixed,incomplete:r.flight?.partial,
      reversal:oppositeChange(r),
      sharedPhoto:a.links.some(([peer])=>overlapSeries(catalog,r.id,peer)?.some(x=>x.compared)),
      sharedGap:a.links.some(([peer])=>overlapSeries(catalog,r.id,peer)?.some(x=>x.missing_either)),
      spans:r.flight?.shift?.spans,longgap:longGap(trips[0]),
      otherstate:trips[3].reason==="ok" && trips[3].destination_state!==r.state,
      gapchange:changesSite(trips[1],trips[2]),detour:outcomes.extra[4](r)>=10
    })[evidence]) return false;
    const fields=[r.district,r.state,r.activity,r.id,r.completed,r.survey,a.activity_unit_cn,a.facts_id,
      a.activity_code,...trips.map(t=>t.registry_id)].join(" ").toLowerCase();
    return words.every(word=>word.startsWith("unit=")?
      word.slice(5)===a.activity_unit_cn.toLowerCase():fields.includes(word));
  });
  const score=r=>({height:r.height??-Infinity,acres:r.acres,mapped:r.area.mapped_ac,
    gap:Math.abs(Math.log(r.area.mapped_over_reported)),
    removal:r.observed?r.removal/r.observed:-Infinity,support:r.coverage==null?Infinity:-r.coverage})[sort];
  rows.sort((a,b)=>{
    const time=b.completed.localeCompare(a.completed);
    return (sort==="latest"?time:sort==="oldest"?-time:score(b)-score(a)) || time || a.id.localeCompare(b.id);
  });
  return rows;
}
function listRows() {
  const frag=document.createDocumentFragment();
  for(const row of matches) {
    const btn=node("button");
    btn.dataset.id=row.id;
    const title=node("strong",row.activity);
    const details=node("small",labelDistrict(row.district)+" · "+row.completed);
    const data=node("small",fmt(row.area.mapped_ac,1," mapped ac")+" · P95 "+fmt(row.height,1," m"));
    btn.append(title,details,data);
    if (row.pair) btn.append(node("small","Two surveys · "+fmt(row.pair.extra)+" additional centers"));
    if (2*row.supported<row.centers)
      btn.append(node("small","Primary survey covers "+pct(row.supported,row.centers),"review"));
    if (Math.abs(row.area.mapped_over_reported-1)>.1)
      btn.append(node("small",fmt(row.acres,1," reported ac")+" · Check area","review"));
    btn.title=row.id;
    frag.append(btn);
  }
  $("list").replaceChildren(frag);
  text("count",fmt(matches.length)+" of "+fmt(catalog.rows.length));
  $("selection-open").disabled=!matches.length;
  if($("selection-panel").open) {
    if(matches.length) drawSelection();
    else $("selection-panel").close();
  }
}
function linkRecord() {
  const hash=current ? "#id="+current.row.id+"&year="+$("year").value+
    (current.useSecond?"&points=second":"")+lineFragment()+(current.site?"&at="+current.site.join(","):"")+
    (current.overlap?"&peer="+current.overlap.peer+"&flight="+current.overlap.item.campaign:"") : "";
  if (location.hash!==hash) window.history.replaceState(null,"",location.pathname+hash);
}
function setNotice(message,error=false) {
  $("notice").setAttribute("role",error?"alert":"status");
  text("notice",message);
  $("notice").hidden=!message;
  $("record").hidden=Boolean(message);
}
function updateSelected(id) {
  selection=id;
  const position=matches.findIndex(r=>r.id===id);
  selectedButton?.removeAttribute("aria-current");
  selectedButton=$("list").children[position] || null;
  if (selectedButton) {
    selectedButton.setAttribute("aria-current","true");
    const list=$("list"),r=selectedButton.getBoundingClientRect(),p=list.getBoundingClientRect();
    if (r.bottom>p.bottom || r.top<p.top) list.scrollTop+=r.top-p.top-p.height*.3;
  }
  $("prev").disabled=position<=0;
  $("next").disabled=position<0 || position===matches.length-1;
  drawRegion();
}
function resetVisuals(year,strip) {
  const {s,data:d,meta}=current;
  $("year").value=String(year);
  for(const [id,value] of Object.entries({layer:"p95",filter:"all",color:"height",ordinate:"z",
    zone:"footprint",signal:"9",axis:"x",width:"30"})) $(id).value=value;
  $("slice-show").checked=true;$("shade").checked=true;$("core").checked=false;
  $("cutaway").checked=false;$("face-strip").hidden=true;
  for (const detail of $("record").querySelectorAll("details")) detail.open=false;
  showIdentity();
  showPair();
  pointSources();
  showArea();
  showOverlap();
  $("variant").value="0";showContrast();
  showChecks();
  showAccess();
  pointPalette();updateOffset(true);returnSummary();
  if(strip) {
    current.line=strip.line;
    $("custom-line").disabled=false;$("axis").value="line";
    $("width").value=String(strip.line.width);
    updateOffset(false);$("offset").value=String(strip.offset);
  }
  current.timeline=timeSeries();drawHistory();chooseYear(year);
  stateMap.pointer=null;stateMap.selected=null;
  const middle=d.cell[Math.floor(s.centers/2)];
  if (middle!=null) {
    const w=meta.window.width;
    inspect((middle%w+.5)*3,(Math.floor(middle/w)+.5)*3);
    stateMap.selected=stateMap.pointer;
  } else text("cell","No 3 m centers in this polygon");
  updateMap(true);resetCamera();drawSection();
  resetPhotos();
  $("record").dataset.id=s.activity_cn;
}
async function select(id,year,requested=false,rawLine=null,useSecond=false,rawSite=null,peer=null,flight=null) {
  const ticket=++generation;
  const row=byID.get(id);
  current=null;
  delete $("record").dataset.id;
  document.title="Timberland field atlas";
  updateSelected(row?id:"");
  if (!row) {
    if (requested) setNotice("This link names an unknown activity. Search for an exact ID or reset the filters.",true);
    else {linkRecord();setNotice("No activities match these filters. Remove a filter or reset to see all records.");}
    return;
  }
  if (year==null) year=Math.min(2025,Number(row.completed.slice(0,4)));
  if (!years.includes(year)) {setNotice("This link names an unsupported year. Choose a year from 1985 through 2025.",true);return;}
  setNotice("Reading activity "+id+"…");
  try {
    const packet=await readScript(row);
    if (ticket!==generation) return;
    const record=await unpack(packet,row);
    if (ticket!==generation) return;
    check(!useSecond || row.pair,"No second survey for this activity");
    if(row.pair) {
      record.second=await secondSurvey(await readScript(row,"secondRecord"),record);
      if (ticket!==generation) return;
      record.second.points=await secondPoints(await readScript(row,"secondPoints"),record);
      if (ticket!==generation) return;
      record.useSecond=useSecond;
    }
    const strip=rawLine==null?null:restoreLine(rawLine,record.win);
    if(rawSite!=null) record.site=restoreSite(rawSite,record);
    if(peer!=null || flight!=null) record.overlap=restoreOverlap(catalog,record,peer,flight);
    current=record;
    setNotice("");
    resetVisuals(year,strip);
    if(strip && !record.site) {
      $("cross-title").focus({preventScroll:true});
      $("cross").scrollIntoView();
    }
  } catch (error) {
    if (ticket!==generation) return;
    current=null;
    setNotice("Activity "+id+" unavailable. "+error.message+". Keep the atlas directory together and use a current browser.",true);
  }
}
function filterList(preserve=true) {
  matches=filterRows();
  listRows();
  if (preserve && current && matches.some(row=>row.id===selection)) updateSelected(selection);
  else select(matches[0]?.id);
}
function closeFinder() {
  $("finder").classList.remove("open");
  $("browse").setAttribute("aria-expanded","false");
}
function navigate(id) {
  if (!id) return;
  closeFinder();
  select(id);
  $("main").scrollIntoView({block:"start"});
}
function resizeViews() {
  drawRegion();
  if (current) {drawMap();drawCloud();drawSection();drawRoute();drawPhotos();}
}
function configureScreen() {
  const initial=new URLSearchParams(location.hash.slice(1));
  for(const r of catalog.rows) r.trips=catalog.trips.records[r.id];
  $("sample-note").hidden=!catalog.sample && !catalog.review;
  if(catalog.review) text("sample-note","Isolated full check · Excluded from publication");
  text("scope",fmt(catalog.rows.length)+" recorded activities · LCMS 1985–2025 · "+fmt(catalog.rows.filter(r=>r.routed).length)+
    " mapped road segments · "+fmt(catalog.aerial?.frames||0)+" aerial frames. The supporting national maps use their own inventory dates.");
  pairs("snapshot",[["Catalog SHA-256",catalog.catalog_sha256],["Annual classes SHA-256",catalog.change_sha256],
    ["Locator SHA-256",catalog.locator_sha256],["Area inventory SHA-256",catalog.area_sha256],
    ["Survey and image grid membership SHA-256",catalog.grid_sha256],
    ["Two-survey comparison SHA-256",catalog.pairs_sha256],
    ["Second survey points SHA-256",catalog.samples_sha256],
    ["Trip comparisons SHA-256",catalog.trips.sha256],
    ["National areas SHA-256",catalog.national.pins.areas],
    ["FIA inventory SHA-256",catalog.national.pins.inventory],
    ["State coverage SHA-256",catalog.national.pins.states],
    ...(catalog.aerial?[["Aerial views SHA-256",catalog.aerial.views],["Flight calendar SHA-256",catalog.aerial.calendar],
      ["Comparison zones SHA-256",catalog.aerial.zones],["Export receipts SHA-256",catalog.aerial.images||"Sample"]]:[]),
    ...(catalog.aerial?.alignment?[["Displacement test SHA-256",catalog.aerial.alignment]]:[]),
    ...(catalog.repeated?[["Shared photo measurements SHA-256",catalog.repeated.sha256]]:[]),
    ["Atlas source SHA-256",catalog.code_sha256]]);
  renderOptions();
  configureMap();configureSection();configureTransect();configureHistory();configureComparison();configurePhotos();
  configureOverlap();
  configureNational();
  configureSelection();
  configureExports();
  on("skip","click",e=>{e.preventDefault();$("main").focus();});
  on("browse","click",()=>{
    const open=$("finder").classList.toggle("open");
    $("browse").setAttribute("aria-expanded",String(open));
    if (open) {drawRegion();$("query").focus({preventScroll:true});}
  });
  on("list","click",e=>navigate(e.target.closest("button")?.dataset.id));
  on("region","click",e=>{
    const [x,y]=xy(e);
    const near=sites.map(([u,v,id])=>[Math.hypot(x-u,y-v),id]).sort((a,b)=>a[0]-b[0])[0];
    if (near && near[0]<=13) navigate(near[1]);
  });
  for (const id of [...choiceIDs,"sort"]) on(id,"change",()=>filterList());
  let inputTimer;
  on("query","input",()=>{clearTimeout(inputTimer);inputTimer=setTimeout(()=>filterList(),150);});
  on("reset","click",()=>{
    for (const id of choiceIDs) $(id).value="";
    $("query").value="";$("sort").value="latest";filterList(false);
  });
  for(const [id,step] of [["prev",-1],["next",1]]) on(id,"click",()=>{
    navigate(matches[matches.findIndex(r=>r.id===selection)+step]?.id);
  });
  for(const btn of document.querySelectorAll("[data-target]")) btn.addEventListener("click",()=>{
    if(btn.dataset.target==="aerial") openPhotos();
    $(btn.dataset.target).scrollIntoView({block:"start"});
  });
  for(const id of ["files","resources"]) on(id,"click",()=>$("downloads").showModal());
  on("close","click",()=>$("downloads").close());
  for(const id of ["rate","tons"]) on(id,"input",cost);
  on("trip","change",displayTrip);
  on("save-trips","click",saveTrips);
  let pending;
  window.addEventListener("resize",()=>{clearTimeout(pending);pending=setTimeout(resizeViews,80);});
  function followLink(params) {
    const requested=["id","year","line","points","at","peer","flight"].some(k=>params.has(k));
    const id=params.has("id")?params.get("id"):catalog.home;
    const year=params.has("year")?Number(params.get("year")):null;
    if (requested) {
      for (const id of choiceIDs) $(id).value="";
      $("query").value="";
    }
    matches=filterRows();listRows();
    const malformed=["line","points","at","peer","flight"].some(k=>params.has(k) &&
      (params.getAll(k).length!==1 || params.getAll("id").length!==1)) ||
      params.has("peer")!==params.has("flight") || (params.has("peer") && !params.has("at")) ||
      params.has("points") && params.get("points")!=="second";
    select(malformed?"":id,year,requested,params.get("line"),params.has("points"),params.get("at"),
      params.get("peer"),params.get("flight"));
  }
  window.addEventListener("hashchange",()=>followLink(new URLSearchParams(location.hash.slice(1))));
  followLink(initial);
}
configureScreen();

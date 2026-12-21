// Local files are queued per viewer. A new activity or campaign choice
// invalidates older reads, including a decompression already in progress.
let flightTicket=0, queue=Promise.resolve(), photoObserver;
const selectedPair=()=>[$("photo-a").selectedIndex,$("photo-b").selectedIndex];
const chosenTest=study=>study.contrasts[photoMethods.indexOf($("photo-method").value)];
const flightPair=(study,test)=>[test.before,test.after].map(f=>study.series.findIndex(s=>s.feed===f));
const signedIndex=n=>missing(n)?"—":(n>0?"+":"")+fmt(n,4);
function campaignDays(row,i) {
  const all=Object.keys(row.flight.days[i]).sort(), days=all.filter(isoDay);
  const first=days[0],last=days.at(-1);
  const when=days.length!==all.length || !days.length?"uncertain":
    last<row.completed?"before":first>row.completed?"after":"overlap";
  const label=days.length?(first===last?first:first+" – "+last):"No date";
  return {label,when,days};
}
function campaignTable(record) {
  const {row,flights}=record;
  for(const field of ["photo-a","photo-b"]) $(field).replaceChildren();
  const data=flights.series.map((s,i)=>{
    const {when,days}=campaignDays(row,i);
    const label=s.campaign+" · "+when;
    for(const field of ["photo-a","photo-b"]) option(field,label,s.feed);
    const groups=Object.entries(row.flight.days[i]).map(([date,n])=>date+" × "+fmt(n)).join(" · ");
    return [s.campaign,when,days.length,fraction(s.valid,s.centers),fmt(s.dated),fmt(s.unmapped),
      fmt(s.undated),fmt(s.conflicting),s.nominal_m.join(", "),fmt(s.ratio_points),fmt(s.mean_ratio,4),groups];
  });
  $("photo-a").lastElementChild.disabled=true;
  $("photo-b").firstElementChild.disabled=true;
  table("campaigns",["Campaign","Completion","Days","Valid / 1 m centers","Dated","No date polygon","Undated",
    "Conflict","Source m","Index n","Mean index","Flight day × footprint centers"],data);
}
function showSources(id,f) {
  const {meta,info}=f;
  const files=Object.values(meta.objects);
  const group=info.feed==="current"?"USDA FPAC":"GeoPlatform IIPP";
  const entries=[
    [info.campaign+" · "+group,"Source spacing "+info.nominal_m.join(" / ")+" m"],
    ["Valid footprint",fraction(info.valid,info.centers)+" centers"],
    ["Acquisition polygons",meta.feature_ids.join(", ")||"None"],
    ...files.map(r=>["Image "+r.oid,r.name+" · "+(r.date||"No date")]),
    ["Packet SHA-256",info.packet_sha256],
    ...meta.boxes.map((b,j)=>["Export "+(j+1)+" SHA-256",b?.sha256||"No source"])
  ];
  pairs(id,entries);
}
function showDisplacement(t) {
  const d=current.row.flight.shift, box=$("displacement");
  box.hidden=!d || t.variant!=="primary";
  $("shift-grid").replaceChildren();text("shift-result","");
  if(box.hidden) return;
  const weight=d.weight===null?"":"Common weight "+fmt(d.weight)+" of "+fmt(t.weight)+". ";
  if(d.reason!=="ok") {
    text("shift-result",weight+photoReasons[d.reason]);
    return;
  }
  text("shift-result",weight+"Largest absolute change from the common baseline "+fmt(d.maximum,5)+". "+
    (d.spans?"The contrast changes sign across these positions.":"The range does not extend across zero."));
  table("shift-grid",["Later lookup","Baseline","North","East","South","West"],[
    ["Interior − exterior",...d.values.map(signedIndex)],
    ["Change from baseline",...d.values.map(n=>signedIndex(n-d.values[0]))]
  ]);
}
function photoComparison() {
  const study=current.flights, t=chosenTest(study), prior=t.variant==="prior";
  const [a,b]=flightPair(study,t);
  const [first,last]=selectedPair();
  const aligned=a===first && b===last;
  showDisplacement(t);
  const labels=[a,b].map(k=>k<0?"unavailable":study.series[k].campaign);
  text("photo-test",(prior?"Earlier comparison":"Completion comparison")+" · "+labels.join(" → ")+
    (a>=0 && b>=0?(aligned?" · Shown above":" · Different from photos above"):""));
  $("photo-align").hidden=aligned || a<0 || b<0;
  $("photo-estimate").hidden=t.reason!=="ok";
  $("photo-estimate").replaceChildren();
  if(t.reason==="ok") {
    const report=(place,value)=>place+(value===0?" remained unchanged":value>0?" rose by ":" fell by ")+
      (value===0?"":fmt(Math.abs(value),4));
    text("photo-result",report("The interior index",t.change_in)+" and "+
      report("the exterior index",t.change_out)+"."+(prior?" Both flights predate completion.":""));
    metrics("photo-estimate",[
      ["Interior change",signedIndex(t.change_in),fmt(t.first_in,4)+" → "+fmt(t.last_in,4)],
      ["Exterior change",signedIndex(t.change_out),fmt(t.first_out,4)+" → "+fmt(t.last_out,4)],
      ["Interior − exterior",signedIndex(t.contrast),"Difference of changes"],
      ["Total weight",fmt(t.weight),fraction(t.matched,t.strata)+(t.strata===1?" date pair":" date pairs")]
    ]);
  } else text("photo-result","No estimate. "+photoReasons[t.reason]);
  const margin=t.variant==="deep"?24:15, band=t.variant==="far"?24:12;
  text("photo-rule","Use the same 3 m centers on both dates. The "+margin+" m interior "+
    (t.variant==="shared"?"includes":"excludes")+" shared ground. The "+band+
    "–36 m band excludes the 12 m buffers of all recorded activities. Match both flight dates."+
    (t.variant==="season"?" Dates must also be within 60 days of the same season.":"")+
    (prior?" The earlier interval can span up to 1,461 days.":" Each endpoint must be within 1,096 days of completion."));
  const support=[["Interior",t.interior,t.measured_in,t.dated_in],["Exterior",t.exterior,t.measured_out,t.dated_out]];
  table("photo-support",["Zone","Centers","Index at both","Dated at both"],
    support.map(([k,...ns])=>[k,...ns.map(n=>fmt(n))]));
  const entries=study.matches.filter(s=>s.variant===t.variant);
  if(entries.length) table("photo-strata",["Earlier","Later","Gap days","Season days","Interior","Exterior",
    "Earlier in","Later in","Earlier out","Later out","Weight","Status"],entries.map(s=>[
      s.first,s.last,fmt(s.elapsed_days),fmt(s.season_days),fmt(s.interior),fmt(s.exterior),fmt(s.first_in,4),
      fmt(s.last_in,4),fmt(s.first_out,4),fmt(s.last_out,4),fmt(s.weight),pairReasons[s.reason]
    ]));
  else text("photo-strata","No usable flight dates to match.");
}
function showPeriod(record) {
  const [a,b]=selectedPair(), {row}=record;
  const first=campaignDays(row,a), last=campaignDays(row,b);
  text("photo-period",first.label+" → "+last.label);
  const phrase=first.when==="before" && last.when==="after"?"Flights bracket completion":
    last.when==="before"?"Both before completion":first.when==="after"?"Both after completion":
    "Check dates against completion";
  text("photo-when",phrase+" · "+row.completed);
  photoComparison();
}
function photoStatus(message,failed=false) {
  $("photo-message").setAttribute("role",failed?"alert":"status");
  text("photo-message",message);
  $("photo-message").hidden=!message;
  $("photo-retry").hidden=!failed;
}
function blankPhotos() {
  $("photo-scene").hidden=true;
  delete $("photo-scene").dataset.feeds;
  $("photo-map").width=1;
  photoMap.raster=null;photoMap.display=null;
  for(const id of ["photo-first","photo-last","photo-change","photo-membership","source-a","source-b","photo-at","photo-key"])
    $(id).replaceChildren();
}
function photoJob(message,load) {
  const id=++flightTicket,record=current;
  const active=()=>current===record && flightTicket===id;
  photoStatus(message);
  queue=queue.then(async()=>{
    if(active()) await load(active);
  }).catch(error=>{
    if(!active()) return;
    blankPhotos();
    if(record.flights) record.flights.frames=null;
    photoStatus("Photographs unavailable. "+error.message+". Check the local files.",true);
  });
}
function loadPair() {
  const record=current, study=record?.flights;
  if(!study) return;
  const [a,b]=selectedPair();
  showPeriod(record);
  const needed=[study.series[a],study.series[b]];
  const kept=(study.frames||[]).filter(f=>needed.includes(f.info));
  if(kept.length===2) {
    drawPhotos();
    if(photoMap.point) photoProbe(...photoMap.point);
    return;
  }
  study.frames=null;
  blankPhotos();
  photoJob("Reading local photos for "+needed.map(s=>s.campaign).join(" and ")+"…",async active=>{
    const result=[];
    for(const info of needed) {
      let frame=kept.find(f=>f.info===info);
      if(!frame) {
        const encoded=await readScript(record.row,"aerialRecord",info.feed);
        if(!active()) return;
        frame=await flightFrame(encoded,record,info);
        if(!active()) return;
      }
      result.push(frame);
    }
    study.frames=result;
    photoStatus("");
    $("photo-scene").hidden=false;
    showSources("source-a",result[0]);showSources("source-b",result[1]);
    drawPhotos();
    const middle=record.data.cell[Math.floor(record.row.centers/2)];
    const fallback=middle==null?[photoMap.x,photoMap.y]:
      [3*(middle%record.win.width)+1.5,3*Math.floor(middle/record.win.width)+1.5];
    photoProbe(...(photoMap.point||fallback));
    $("photo-scene").dataset.feeds=needed.map(s=>s.feed).join("/");
    if(record.site && $("site").hidden) readSite(record);
  });
}
function alignPair(initial=false) {
  const study=current?.flights;
  if(!study) return;
  const [a,b]=flightPair(study,chosenTest(study));
  if(a>=0 && b>=0) {
    $("photo-a").selectedIndex=a;
    $("photo-b").selectedIndex=b;
  } else if(initial) {
    // A browsing fallback is never used for a study estimate.
    const last=a>0?a:7;
    $("photo-a").selectedIndex=last-1;
    $("photo-b").selectedIndex=last;
  }
  loadPair();
}
function openPhotos() {
  const record=current;
  if(!record?.row.flight || $("photo-load").hidden) return;
  photoObserver?.disconnect();
  $("photo-load").hidden=true;
  photoJob("Reading the acquisition calendar…",async active=>{
    const encoded=await readScript(record.row,"flightIndex");
    if(!active()) return;
    const study=await flightIndex(encoded,record);
    if(!active()) return;
    record.flights=study;
    campaignTable(record);
    $("photo-study").hidden=false;
    alignPair(true);
  });
}
function resetPhotos() {
  ++flightTicket;
  resetSite();
  photoObserver?.disconnect();
  blankPhotos();
  $("photo-study").hidden=true;
  delete $("photo-study").dataset.id;
  $("map-photo").hidden=!current.row.flight;
  $("photo-load").hidden=!current.row.flight;
  photoStatus(current.row.flight?"Eight local campaigns · Select a pair or inspect all dates.":
    "Aerial files are outside this isolated test selection.");
  if(!current.row.flight) return;
  photoReset(current);
  if(current.site) photoMap.point=current.site.map(k=>k+.5);
  $("photo-study").dataset.id=current.row.id;
  $("photo-method").value="primary";
  $("photo-a").replaceChildren();$("photo-b").replaceChildren();
  $("photo-mode").value=matchMedia("(max-width: 740px)").matches?"swipe":"pair";
  $("photo-band").value="rgb";$("photo-band").disabled=false;
  $("photo-swipe").hidden=$("photo-mode").value!=="swipe";
  $("photo-outline").checked=true;$("photo-zones").checked=false;$("photo-split").value=50;
  $("photo-transect").checked=false;
  photoObserver?.observe($("aerial"));
  if(current.site) openPhotos();
}
function configurePhotos() {
  configureSite();
  if("IntersectionObserver" in window) photoObserver=new IntersectionObserver(entries=>{
    if(entries.some(e=>e.isIntersecting)) openPhotos();
  },{rootMargin:"120px 0px"});
  on("photo-load","click",openPhotos);
  on("map-photo","click",()=>{
    if(!current?.row.flight) return;
    const [x,y]=stateMap.selected||stateMap.pointer||[photoMap.x,photoMap.y];
    const {width,height}=current.win;
    if(x<0 || y<0 || x>=3*width || y>=3*height) {
      text("map-help","This location is outside the photo window. Choose a point in or closer to the polygon.");
      return;
    }
    photoMap.point=[Math.floor(x)+.5,Math.floor(y)+.5];
    if(photoMap.scale>1) [photoMap.x,photoMap.y]=photoMap.point;
    openPhotos();
    if(current.flights?.frames) {drawPhotos();photoProbe(...photoMap.point);}
    $("aerial").scrollIntoView();
  });
  on("photo-retry","click",()=>{
    if(!current) return;
    if(current.flights) loadPair();
    else {$("photo-load").hidden=false;openPhotos();}
  });
  for(const id of ["photo-a","photo-b"]) on(id,"change",()=>{
    const [a,b]=selectedPair();
    if(a>=b) {
      if(id==="photo-a") $("photo-b").selectedIndex=a+1;
      else $("photo-a").selectedIndex=b-1;
    }
    loadPair();
  });
  on("photo-method","change",()=>alignPair());
  on("photo-align","click",()=>{alignPair();$("aerial").scrollIntoView();});
  on("photo-mode","change",()=>{
    $("photo-band").disabled=$("photo-mode").value==="change";
    $("photo-swipe").hidden=$("photo-mode").value!=="swipe";
    drawPhotos();
  });
  on("photo-band","change",drawPhotos);
  configurePhotoMap();
}

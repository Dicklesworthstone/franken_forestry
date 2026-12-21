// A contact sheet shares the pair reader and retains only the small central
// patches. Positions in the bookmark are zero-based 1 m column, row.
let siteTicket=0;
function restoreSite(raw,{win,row}) {
  check(row.flight && /^(?:0|[1-9]\d{0,5}),(?:0|[1-9]\d{0,5})$/.test(raw),"Invalid aerial position");
  const [u,v]=raw.split(",").map(Number);
  check(u<win.width*3 && v<win.height*3,"Point outside the saved photo window");
  return [u,v];
}
function siteContext(c,record) {
  const {site:[u,v],row,s,win,second,index,data:d}=record;
  const col=win.col+Math.floor(u/30),r=win.row+Math.floor(v/30);
  const x=Math.floor(u/3),y=Math.floor(v/3),cell=y*win.width+x,i=index[cell];
  const at=(a,b)=>({eastingM:win.left+a+.5,northingM:win.top-b-.5});
  function survey(values,ground) {
    if(i<0) return null;
    const supported=Number.isFinite(values.p95[i]);
    return {groundM:Number.isFinite(ground)?ground:null,screenedFirst:values.first[i],
      firstP95M:supported?values.p95[i]:null,above5M:supported?values.over5[i]:null};
  }
  return {activity:{id:row.id,type:row.activity,completed:row.completed,packetSHA256:row.sha256,
      photoIndexSHA256:row.flight.sha256},
    point:{column:u,row:v,...at(u,v)},cell:{...at(3*x+1,3*y+1),index:cell,footprint:i>=0,
      membershipDifferences:row.area.edits.filter(e=>e.cell===cell)},
    primary:{survey:row.survey,start:s.survey_start,end:s.survey_end,
      values:survey(d,d.surface[5*i]),rasterSHA256:s.geotiff_sha256},
    second:second?{survey:second.r.second_name,start:second.r.second_start,end:second.r.second_end,
      values:survey(second.data,second.data.ground[i]),packetSHA256:row.pair.sha256}:null,
    annual:{...pixelHistory(record,r*c.grid.width+col,r,col),firstYear:1985,lastYear:2025,
      missingCodes:[0,16,255],labels:classLabels}};
}
function siteReading(frame,u,v,completed) {
  const {info,meta}=frame;
  const x0=u-u%30,y0=v-v%30;
  check(x0+30<=frame.w && y0+30<=frame.h,"Incomplete LCMS window");
  const dates=new Map();
  let valid=0,n=0,sum=0;
  for(let y=y0;y<y0+30;y++) for(let x=x0;x<x0+30;x++) {
    const p=photoPixel(frame,x,y);
    dates.set(p.day,(dates.get(p.day)||0)+1);
    if(p.ok) valid++;
    if(Number.isFinite(p.ratio)) {sum+=p.ratio;n++;}
  }
  const point=photoPixel(frame,u,v);
  const center3m=photoPixel(frame,u-u%3+1,v-v%3+1);
  const timing=!isoDay(point.day)?"Uncertain":point.day<completed?"Before":
    point.day>completed?"After":"Same day";
  return {campaign:info.campaign,feed:info.feed,nominalM:info.nominal_m,timing,point,center3m,
    square30m:{positions:900,valid,defined:n,meanRatio:n?sum/n:null,dates:Object.fromEntries([...dates].sort())},
    packetSHA256:info.packet_sha256,sourceSHA256:meta.boxes.map(b=>b?.sha256??null)};
}
const siteSide=241,siteRadius=120;
function sitePatch({w,h,size,valid,bands},u,v) {
  const raw=new Uint8Array(siteSide*siteSide*5);
  // First byte distinguishes outside the saved rectangle, masked, and valid.
  for(let y=Math.max(0,v-siteRadius);y<=Math.min(v+siteRadius,h-1);y++) {
    for(let x=Math.max(0,u-siteRadius);x<=Math.min(u+siteRadius,w-1);x++) {
      const k=y*w+x,j=5*((y-v+siteRadius)*siteSide+x-u+siteRadius);
      if(!isObserved(valid,k)) {raw[j]=1;continue;}
      raw[j]=2;
      for(let b=0;b<4;b++) raw[j+b+1]=bands[k+b*size];
    }
  }
  return raw;
}
function siteImage(canvas,patch,[u,v],width,band,marks) {
  canvas.width=canvas.height=width;
  const ctx=canvas.getContext("2d"),pic=ctx.createImageData(width,width);
  const mid=(width-1)/2,start=siteRadius-mid;
  let t=0;
  for(let y=0;y<width;y++) for(let x=0;x<width;x++) {
    const j=5*((start+y)*siteSide+start+x);
    const red=patch[j+1],green=patch[j+2],blue=patch[j+3],nir=patch[j+4];
    let r,g,b;
    if(!patch[j]) [r,g,b]=[19,40,37];
    else if(patch[j]===1 || band==="ratio" && !(red+nir)) r=g=b=((x>>2)+(y>>2))%2?149:114;
    else if(band==="cir") [r,g,b]=[nir,red,green];
    else if(band==="ratio") [r,g,b]=photoRamp[Math.round((intensity(red,nir)+1)*127.5)];
    else [r,g,b]=[red,green,blue];
    pic.data[t++]=r;pic.data[t++]=g;pic.data[t++]=b;pic.data[t++]=255;
  }
  ctx.putImageData(pic,0,0);
  if(!marks) return;
  ctx.lineWidth=width>121?2:1;
  ctx.strokeStyle="#ffffff";ctx.shadowColor="#132825";ctx.shadowBlur=2;
  const edge=ctx.lineWidth/2, offset=ctx.lineWidth===1 ? .5 : 0;
  ctx.strokeRect(mid-u%30-edge,mid-v%30-edge,30+2*edge,30+2*edge);
  ctx.strokeStyle="#ffe283";ctx.beginPath();
  for(const [x,y] of [[1,0],[0,1],[-1,0],[0,-1]]) {
    ctx.moveTo(mid+offset+3*x,mid+offset+3*y);
    ctx.lineTo(mid+offset+8*x,mid+offset+8*y);
  }
  ctx.stroke();
}
function paintSite() {
  const sheet=current?.sheet;
  if(!sheet) return;
  const band=$("site-band").value,width=Number($("site-size").value),marks=$("site-marks").checked;
  const key={rgb:"Red, green and blue",cir:"Near infrared, red and green mapped to red, green and blue",
    ratio:"Infrared / red index · Brown −1 · Cream 0 · Green +1"};
  text("site-key",key[band]+" · North up · "+width+" m across"+(marks?" · Gold crosshair · White LCMS square":""));
  $("site-grid").querySelectorAll("canvas").forEach((canvas,i)=>{
    siteImage(canvas,sheet.patches[i],current.site,width,band,marks);
  });
}
function siteYear(year) {
  const codes=current?.sheet?.context.annual.codes;
  if(!codes) return;
  const k=year-1985,code=codes[k],name=classLabels[code]||"Masked";
  text("site-class",year+" · "+name+" ("+code+")");
  $("site-year").value=String(year);
  $("site-year").setAttribute("aria-valuetext",year+" "+name);
  Array.from($("site-years").children).forEach((n,i)=>n.classList.toggle("focus",i===k));
}
function siteSupport({cell,primary,second,annual}) {
  const box=$("site-support");
  box.replaceChildren(node("strong","3 m center · E "+fmt(cell.eastingM,1)+" · N "+fmt(cell.northingM,1)+" m"));
  if(!cell.footprint) box.append(node("div","The survey footprint excludes this center."));
  else for(const s of [primary,second]) {
    if(!s) continue;
    const m=s.values;
    box.append(node("div",(s===primary?"Primary":"Second")+" · "+s.start+" to "+s.end+
      " · Ground "+fmt(m.groundM,2," m")+" · P95 "+fmt(m.firstP95M,2," m")+
      " · "+fmt(m.screenedFirst)+" first returns · Above 5 m "+pct(m.above5M,m.screenedFirst)));
  }
  for(const e of cell.membershipDifferences)
    box.append(node("div",(e.layer==="footprint"?"Footprint":"15 m inset")+" · "+e.only+" only"));
  box.append(node("div","LCMS pixel "+annual.id+" · "+annual.zone+
    (annual.coveringActivities>1?" · "+annual.coveringActivities+" activities":"")));
  $("site-history").hidden=!annual.codes;
  if(!annual.codes) return;
  const runs=[];
  $("site-years").replaceChildren(...annual.codes.map((code,k)=>{
    const item=node("span"),year=1985+k;
    item.style.background=classColor(code);
    if(k===0 || code!==annual.codes[k-1]) runs.push({start:year,code});
    runs.at(-1).end=year;
    return item;
  }));
  text("site-runs",runs.map(({start,end,code})=>
    (start===end?start:start+"–"+end)+" "+(classLabels[code]||"Masked")).join(" · "));
  text("site-year-count",fraction(annual.codes.filter(supported).length,41)+" years observed");
  siteYear(Number($("year").value));
}
function sitePair(i) {
  if(!current?.sheet) return;
  $("photo-a").selectedIndex=Math.max(0,i-1);
  $("photo-b").selectedIndex=Math.max(1,i);
  $("photo-mode").value=matchMedia("(max-width: 740px)").matches?"swipe":"pair";
  $("photo-swipe").hidden=$("photo-mode").value!=="swipe";
  $("photo-band").disabled=false;$("photo-band").value=$("site-band").value;
  photoMap.point=current.site.map(k=>k+.5);
  [photoMap.x,photoMap.y]=photoMap.point;
  loadPair();
  $("aerial").scrollIntoView();
}
function showSite(record) {
  const {context,readings}=record.sheet;
  $("site-grid").replaceChildren(...readings.map(({point,campaign,timing},i)=>{
    const button=node("button"),canvas=node("canvas");
    const title=node("div",null,"row"),footer=node("div",null,"row");
    title.append(node("strong",campaign),node("small",timing,timing==="After"?"after":"timing"));
    footer.append(node("small",point.day),node("small",point.ok?fmt(point.ratio,3):"No image"));
    canvas.setAttribute("aria-hidden","true");
    button.append(title,canvas,footer);
    button.title="Open "+readings[Math.max(0,i-1)].campaign+" and "+readings[Math.max(1,i)].campaign+" above";
    button.addEventListener("click",()=>sitePair(i));
    return button;
  }));
  siteSupport(context);
  table("site-readings",["Campaign","At point","R G B NIR","1 m index","3 m date","3 m index",
    "30 m mean","Defined / 900","Flight day × positions in square"],
    readings.map(({campaign,point:p,center3m:f,square30m:q})=>[
      campaign,p.day,p.bands?.join(" / ")||"No image",fmt(p.ratio,4),f.day,fmt(f.ratio,4),
      fmt(q.meanRatio,4),fraction(q.defined,900),Object.entries(q.dates).map(([d,n])=>d+" × "+n).join(" · ")
    ]));
  paintSite();
  $("site-result").hidden=false;
  $("site-save").disabled=false;
  showSharedSite(record);
  const n=readings.filter(r=>r.point.ok).length,dated=readings.filter(r=>isoDay(r.point.day)).length;
  const mixed=readings.filter(r=>Object.keys(r.square30m.dates).length>1).length;
  text("site-message",fraction(n,8)+" valid images · "+dated+" unambiguous dates at the point · "+
    mixed+" squares with mixed date labels · Each frame shows campaign, timing, date and index.");
}
function resetSite() {
  ++siteTicket;
  $("site-shared").hidden=true;
  $("site-shared").replaceChildren();
  $("site").hidden=true;$("site-result").hidden=true;$("site-retry").hidden=true;
  $("site-save").disabled=true;
  $("site-message").setAttribute("role","status");
  for(const id of ["site-grid","site-readings","site-support","site-years","site-class","site-year-count",
    "site-runs","site-coordinates","site-message"]) $(id).replaceChildren();
  if(current) current.sheet=null;
}
function readSite(record) {
  resetSite();
  const ticket=siteTicket,study=record.flights,[u,v]=record.site;
  const active=()=>record===current && ticket===siteTicket;
  const context=siteContext(catalog,record),p=context.point;
  $("site").hidden=false;
  $("site-title").focus({preventScroll:true});
  $("site").scrollIntoView();
  text("site-coordinates","E "+fmt(p.eastingM,1)+" · N "+fmt(p.northingM,1)+
    " m · EPSG 5070 · Completed "+record.row.completed);
  text("site-message","Reading local images…");
  queue=queue.then(async()=>{
    const patches=[],readings=[];
    for(const info of study.series) {
      if(!active()) return;
      let frame=study.frames?.find(f=>f.info===info);
      if(!frame) {
        const encoded=await readScript(record.row,"aerialRecord",info.feed);
        if(!active()) return;
        frame=await flightFrame(encoded,record,info);
        if(!active()) return;
      }
      patches.push(sitePatch(frame,u,v));
      readings.push(siteReading(frame,u,v,record.row.completed));
      text("site-message","Read "+readings.length+" of 8 campaigns…");
    }
    record.sheet={patches,readings,context};
    showSite(record);
  }).catch(error=>{
    if(!active()) return;
    record.sheet=null;
    $("site-message").setAttribute("role","alert");
    text("site-message","Could not open the complete sequence. "+error.message+". Check the local files.");
    $("site-retry").hidden=false;
  });
}
function configureSite() {
  on("site-follow","click",()=>{
    if(!current?.flights?.frames || !photoMap.point) return;
    current.site=photoMap.point.map(Math.floor);
    current.overlap=null;
    linkRecord();readSite(current);
  });
  on("site-close","click",()=>{
    if(!current) return;
    current.site=null;current.overlap=null;
    resetSite();linkRecord();
    $("site-follow").focus();
  });
  on("site-retry","click",()=>{if(current?.site) readSite(current);});
  for(const id of ["site-band","site-size","site-marks"]) on(id,"change",paintSite);
  on("site-year","input",()=>chooseYear(Number($("site-year").value)));
  on("site-save","click",()=>{
    if(!current?.sheet) return;
    const {context,readings}=current.sheet;
    saveJSON("site-"+current.row.id+"-"+current.site.join("-")+".json",{
      format:"Timberland field atlas point",version:1,...sourcePins(catalog),...context,
      projection:{photo:"EPSG:5070",surveyAndLCMS:catalog.grid.crs},displayYear:Number($("year").value),
      sampling:"1 m pixel at the point and at the 3 m center. Window indices count east and south from zero.",
      bands:["red","green","blue","near infrared"],
      ratio:"(near infrared - red) / (near infrared + red). Undefined and masked values are null.",
      square30m:"Average of defined 1 m ratios over the full pixel. Dates cover all 900 positions.",
      timing:"Flight polygons at the point versus recorded completion. Dates do not identify the source tile.",
      readings
    });
  });
}

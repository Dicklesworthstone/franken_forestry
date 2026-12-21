// Orthographic projection of actual centimetre bins. Depth is resolved before shading.
const camera = {azimuth: 26, tilt: 27};
const highColors = ["#be8854","#efba62","#d9e968","#58cf94","#36b4ae","#85cdf0","#eef5ff"];
const heightsRGB = gradient(highColors);
const lasColors = ["#dddddd","#8fcef0","#d7a067","#bcdc54","#61d38d","#2caf9c"];
const orders = ["#aaa","#64d0c2","#ebbe58","#ed798c","#b29adf"];
const stripColors = ["#e8876e","#41d3bd","#d7e968","#90bef7","#ffbf61","#bd9ae6","#efa4ae","#b2dacb"];
const rgb = hex => [1,3,5].map(i => parseInt(hex.slice(i,i+2),16));
const lasRGB = lasColors.map(rgb), orderRGB = orders.map(rgb), stripsRGB = stripColors.map(rgb);
const labels = ["","Unclassified","Ground","Low vegetation","Medium vegetation","High vegetation"];
function filteredPoint(d,i,kind) {
  switch (kind) {
    case "first": return d.ret[i] === 1;
    case "multiple": return d.nret[i] > 1;
    case "vegetation": return d.cls[i] >= 3 && d.cls[i] <= 5;
    case "all": return true;
    default: return d.cls[i] === Number(kind);
  }
}
function pointPalette() {
  const {data:d,profile:p} = activePoints(current);
  const n = p.sampled, keep = $("filter").value, color = $("color").value;
  const mode = $("ordinate").value;
  const x = new Float64Array(n), y = new Float64Array(n), z = new Float32Array(n);
  const colors = new Array(n), order = [];
  const strips = new Map(Array.from(new Set(d.strip)).sort((a,b)=>a-b).map((s,i)=>[s,i%8]));
  let lo=Infinity, hi=-Infinity;
  for(let i=0; i<n; i++) {
    x[i] = (d.x_cm[i]+.5)/100;
    y[i] = (d.y_cm[i]+.5)/100;
    z[i] = mode === "z" ? d.z_cm[i]/100 : d.height_mm[i]/1000;
    if (color === "class") colors[i] = lasRGB[d.cls[i]];
    else if (color === "pulse") colors[i] = orderRGB[Math.min(4,d.ret[i])];
    else if (color === "strip") colors[i] = stripsRGB[strips.get(d.strip[i])];
    else colors[i] = heightsRGB[clamp(Math.round(255*d.height_mm[i]/36000),0,255)];
    if (filteredPoint(d,i,keep)) order.push(i);
    // Keep the same extent when filtering to ground or to an empty class.
    lo = Math.min(lo,z[i]); hi = Math.max(hi,z[i]);
  }
  if(current.second) {
    const other=current.useSecond?current.data:current.second.points.data;
    const values=mode==="z"?other.z_cm:other.height_mm;
    for(const v of values) {
      const h=Math.fround(v/(mode==="z"?100:1000));
      lo=Math.min(lo,h);hi=Math.max(hi,h);
    }
  }
  if (!Number.isFinite(lo)) { lo=0; hi=5; }
  const keys = {
    height: [0,6,12,18,24,30,36].map((h,i)=>[(i===6?"≥":"")+h+" m",highColors[i]]),
    class: labels.slice(1).map((label,i)=>[label,lasColors[i+1]]),
    pulse: ["First","Second","Third","Fourth or later"].map((s,i)=>[s,orders[i+1]]),
    strip: Array.from(strips).slice(0,8).map(([s,i])=>["Strip "+s,stripColors[i]])
  };
  const box = legend(keys[color]);
  if (color === "strip" && strips.size > 8)
    box.append(node("span",fmt(strips.size)+" strips · colors repeat"));
  $("point-key").replaceChildren(box);
  current.points = {x,y,z,lo,hi,colors,order,mode};
}
function drawCloud() {
  if (!current?.points) return;
  const {x,y,z,lo,hi,colors,mode} = current.points;
  const cut=$("cutaway").checked;
  const order=cut && current.slice ? current.slice.pts.map(p=>p.i) : current.points.order;
  const p=activePoints(current).profile;
  text("cloud-count",fmt(order.length)+(cut?" in strip":" matching filter")+" from "+fmt(p.sampled)+
    " sampled returns. Full profile "+fmt(p.eligible)+" returns with ground support.");
  const {g,w,h,scale} = frame("cloud","#0e2a2c");
  const yaw=camera.azimuth*Math.PI/180, tilt=camera.tilt*Math.PI/180;
  const ca=Math.cos(yaw),sa=Math.sin(yaw),ct=Math.cos(tilt),st=Math.sin(tilt);
  const vx=Number($("exaggeration").value), zoom=Number($("magnify").value)/100;
  text("zoom3",fmt(zoom,1)+"×");
  const line=cut?sectionLine():null;
  const xr=cut?(line.a[0]+line.b[0])/2:current.win.width*1.5;
  const yr=cut?(line.a[1]+line.b[1])/2:current.win.height*1.5;
  const mid=(lo+hi)/2;
  const across=cut?Math.abs(ca*line.ux-sa*line.uy):Math.abs(ca);
  const toward=cut?Math.abs(sa*line.ux+ca*line.uy):Math.abs(sa);
  const run=cut?line.length:2*xr, span=cut?line.width:2*yr;
  const wide=run*across+span*toward;
  const deep=run*toward+span*across;
  const size=zoom*Math.min((w-28)/wide,(h-46)/(deep*st+(hi-lo)*vx*ct));
  function project(px,py,pz) {
    return [w/2+size*(ca*px-sa*py),h/2+size*(st*(sa*px+ca*py)-ct*pz*vx)];
  }
  const bg=g.createLinearGradient(0,0,0,h);
  bg.addColorStop(0,"#102a30");bg.addColorStop(1,"#17403d");
  g.fillStyle=bg;g.fillRect(0,0,w,h);
  function path(points,color) {
    g.beginPath();
    for (let i=0;i<points.length;i++) {
      const [px,py] = project(points[i][0],points[i][1],lo-mid);
      if (i) g.lineTo(px,py); else g.moveTo(px,py);
    }
    g.strokeStyle=color;g.stroke();
  }
  const tick=[1,2,5,10,20,50,100,200,500,1000,2000].find(t=>size*t>=27) || 5000;
  // Fit a cutaway to its own footprint and anchor the grid along A–B.
  const base=(u,v)=>{
    const a=u-run/2,b=v-span/2;
    return cut?[a*line.ux+b*line.nx,a*line.uy+b*line.ny]:[a,b];
  };
  for(let j=0;j<run;j+=tick) path([base(j,0),base(j,span)],"#47737166");
  for(let j=0;j<span;j+=tick) path([base(0,j),base(run,j)],"#47737166");
  if(cut) {
    path([base(0,0),base(run,0),base(run,span),base(0,span),base(0,0)],"#9ebd96");
    g.textAlign="center";g.fillStyle="#ffdb94";
    for (const [label,u] of [["A",0],["B",run]]) {
      const [a,b]=project(...base(u,span/2),lo-mid);
      g.fillText(label,a,b+13);
    }
  } else {
    for(const ring of current.meta.rings) path(ring.map(([a,b])=>[a-xr,b-yr]),"#a5c6b066");
  }
  if (order.length) {
    const cw=g.canvas.width,ch=g.canvas.height;
    const image=g.getImageData(0,0,cw,ch);
    const depth=new Float32Array(cw*ch).fill(-Infinity),pixels=image.data;
    const extent=Math.max(0,Math.round(scale*(cut||zoom>=1.8 ? 1.55 : 1.15))-1);
    const unit=scale*size;
    // Each sample is drawn once as a bounded splat. Larger depth faces the viewer.
    for (let n=0;n<order.length;n++) {
      const i=order[n], a=x[i]-xr,b=y[i]-yr,c=(z[i]-mid)*vx,near=sa*a+ca*b;
      const u=Math.round(cw/2+unit*(ca*a-sa*b));
      const v=Math.round(ch/2+unit*(st*near-ct*c));
      if (u<0 || v<0 || u>=cw-extent || v>=ch-extent) continue;
      const dd=ct*near+st*c, col=colors[i];
      for (let dy=0;dy<=extent;dy++) for(let dx=0;dx<=extent;dx++) {
        const k=(v+dy)*cw+u+dx;
        if (dd<=depth[k]) continue;
        depth[k]=dd;
        pixels[4*k]=col[0];pixels[4*k+1]=col[1];pixels[4*k+2]=col[2];
      }
    }
    // Screen-space edge shading uses only observed neighbors. No gap filling.
    for (let i=cw+1;i<depth.length-cw-1;i++) {
      if (!Number.isFinite(depth[i])) continue;
      const gap=Math.max(0,depth[i+1]-depth[i],depth[i-1]-depth[i],
                         depth[i-cw]-depth[i],depth[i+cw]-depth[i]);
      const brightness=1-.38*Math.min(1,gap*unit/6);
      for (let k=0;k<3;k++) pixels[4*i+k]*=brightness;
    }
    g.putImageData(image,0,0);
  } else {
    g.fillStyle="#eef6e8";g.textAlign="center";g.fillText("No sampled returns in this filter",w/2,h/2);
  }
  g.fillStyle="#dbefdd";g.textAlign="left";
  g.fillText((mode==="z"?"Elevation":"Above ground")+" · "+vx+"× vertical",10,h-11);
  g.textAlign="right";g.fillText(tick+" m grid",w-10,h-11);
  g.textAlign="center";g.strokeStyle="#f8d88e";g.lineWidth=1.5;
  g.beginPath();g.moveTo(32,32);g.lineTo(32+17*sa,32-17*st*ca);g.stroke();
  g.fillStyle="#f8d88e";g.fillText("N",32+25*sa,36-25*st*ca);
}
function returnSummary() {
  const p=activePoints(current).profile;
  const names=["< −1","−1 to 2","2 to 5","5 to 10","10 to 15","15 to 20","20 to 25","25 to 30",
    "30 to 40","40 to 60","> 60"];
  table("bins",["Height (m)","All","First","Unclassified","Ground","Low veg.","Med. veg.","High veg."],
    names.map((s,i)=>{
      const classes=p.by_class.map(v=>v[i]);
      return [s,fmt(classes.reduce((a,b)=>a+b,0)),fmt(p.first[i]),...classes.map(v=>fmt(v))];
    }));
  text("profile-note",fmt(p.eligible)+" eligible returns before sampling. "+fmt(p.without_ground)+
    " lacked local ground support. The 2 m bin includes both limits. Higher bins include their upper limit. "+
    (p.occupied_cells?"The drawing sample represents "+fraction(p.covered_cells,p.occupied_cells)+" occupied 3 m cells. ":
      "No occupied cells in this survey. ")+
    "Empty strips can reflect sampling gaps. Several returns can come from one pulse.");
}

function updateOffset(center) {
  lineTools();
  const slider=$("offset");
  if ($("axis").value==="line") {
    const [min,max]=shiftLimits(current.line,3*current.win.width,3*current.win.height);
    slider.min=String(min);slider.max=String(max);
    slider.disabled=min===max;
    if(center) slider.value="0";
    return;
  }
  slider.disabled=false;
  slider.min="0";
  const {x,y,order} = current.points;
  const horizontal = $("axis").value === "x", target = horizontal ? y : x;
  const length = 3 * (horizontal ? current.win.height : current.win.width);
  $("offset").max = String(length);
  if (center) {
    const positions = order.map(i=>target[i]).sort((a,b)=>a-b);
    $("offset").value = String(Math.round(positions[Math.floor(positions.length/2)] ?? length/2));
  }
}
function pointInfo(i) {
  if (i == null) {
    text("point",activePoints(current).profile.eligible?
      "No displayed returns in this strip. Adjust the position, width or point filter.":
      "This work unit supplies no returns with ground support inside the footprint.");
    return;
  }
  const {win,points:p} = current,d=activePoints(current).data;
  const along = alongLine(sectionLine(),p.x[i],p.y[i]);
  text("point",fmt(along,2," m from A")+" · "+labels[d.cls[i]]+" · Return "+d.ret[i]+"/"+d.nret[i]+
    " · Strip "+d.strip[i]+" · "+fmt(d.height_mm[i]/1000,3," m above ground")+" · "+
    fmt(d.z_cm[i]/100,2," m elevation")+" · Albers E "+fmt(win.left+p.x[i],2)+" N "+fmt(win.top-p.y[i],2)+
    " · Clip ordinal "+fmt(d.ordinal[i]));
}
function drawSection() {
  if (!current?.points) return;
  const {x,y,z,lo,hi,colors,order,mode} = current.points;
  const axis=$("axis").value, off=Number($("offset").value);
  const line=sectionLine(), {length}=line;
  text("position",fmt(Math.abs(off))+" m "+(axis==="x"?"south":axis==="y"?"east":off<0?"left":off>0?"right":"shift"));
  $("line-readout").hidden=axis!=="line";
  if (axis==="line") {
    const coord=([x,y])=>"E "+fmt(current.win.left+x,2)+" N "+fmt(current.win.top-y,2);
    text("line-coordinates",fmt(line.bearing,2,"° clockwise from grid north")+" · Albers (m) · A "+
      coord(line.a)+" · B "+coord(line.b));
  }
  stripSupport(line);
  if (current.flights?.frames && $("photo-transect").checked) photoOverlay();
  const {g,w,h} = frame("profile","#f2f4ec");
  const x0=49, y0=22, widthPx=w-x0-18, heightPx=h-y0-28;
  const bot=Math.floor(lo/5)*5, top=Math.max(bot+5,Math.ceil(hi/5)*5);
  const xp=a=>x0+widthPx*a/length, yp=b=>y0+heightPx*(top-b)/(top-bot);
  g.strokeStyle="#d5e1d4";g.fillStyle="#436155";
  g.textAlign="left";
  g.fillText(mode==="z"?"Elevation (m)":"Above ground (m)",8,14);
  g.textAlign="right";
  const step=[1,2,5,10,20,50,100,200,500].find(t=>(top-bot)/t<=5)||1000;
  for (let j=Math.ceil(bot/step)*step;j<=top;j+=step) {
    g.beginPath();g.moveTo(x0,yp(j));g.lineTo(w-18,yp(j));g.stroke();
    g.fillText(fmt(j || 0),x0-7,yp(j)+3);
  }
  const divisions=widthPx<400?3:6;
  g.textAlign="center";
  for (let j=0;j<=divisions;j++) {
    const pos=j*length/divisions;
    g.beginPath();g.moveTo(xp(pos),y0);g.lineTo(xp(pos),y0+heightPx);g.stroke();
    const label=j===0?"A · 0":j===divisions?"B":fmt(pos,length<12?1:0," m");
    g.fillText(label,xp(pos),h-9);
  }
  const pts=[];
  for (const i of order) {
    if (!onStrip(line,x[i],y[i])) continue;
    const u=xp(alongLine(line,x[i],y[i])), v=yp(z[i]);
    g.fillStyle="rgb("+colors[i].map(n=>Math.floor(n*.66)).join(",")+")";
    g.fillRect(u-1,v-1,2,2);
    pts.push({i,u,v});
  }
  pts.sort((a,b)=>a.u-b.u || a.v-b.v);
  const cursor=Math.floor(pts.length/2);
  current.slice = {pts,cursor};
  if ($("cutaway").checked) drawCloud();
  pointInfo(pts[cursor]?.i);
  text("section-count",(order.length?fraction(pts.length,order.length):"0")+" displayed returns · A–B "+
    fmt(length,axis==="line"?2:0," m")+" · "+(axis==="x"?"west to east":axis==="y"?"north to south":"drawn direction")+
    (current.second?" · shared vertical scale":" · vertical axis fitted to range"));
  if (!pts.length) {
    g.fillStyle="#30493e";g.fillText("No sampled returns",x0+widthPx/2,h/2);
  }
}
function pointPick(index) {
  const slice=current?.slice;
  if (!slice?.pts.length) return;
  slice.cursor=clamp(index,0,slice.pts.length-1);
  const point=slice.pts[slice.cursor];
  pointInfo(point.i);
  const canvas=$("profile"),g=canvas.getContext("2d");
  if (!slice.image) slice.image=g.getImageData(0,0,canvas.width,canvas.height);
  g.putImageData(slice.image,0,0);
  g.strokeStyle="#702523";g.lineWidth=1.7;
  g.beginPath();g.arc(point.u,point.v,5,0,Math.PI*2);g.stroke();
}
function recenter() {
  if (!current) return;
  current.draft=null;
  updateOffset(true);drawMap();drawSection();linkRecord();
}
function resetCamera() {
  Object.assign(camera,{azimuth:26,tilt:27});
  $("magnify").value="100";
  $("exaggeration").value="2";
  drawCloud();
}
function configureSection() {
  for(const id of ["point-source","section-source"]) on(id,"change",()=>{
    if(!current?.second) return;
    current.useSecond=$(id).value==="second";
    pointSources();pointPalette();returnSummary();drawSection();
    if(!$("cutaway").checked) drawCloud();
    linkRecord();
  });
  for (const id of ["color","filter","ordinate"]) on(id,"change",()=>{
    if (current) {pointPalette();drawSection();if (!$("cutaway").checked) drawCloud();}
  });
  on("axis","change",recenter);
  on("offset","input",()=>{drawMap();drawSection();});
  on("offset","change",linkRecord);
  on("width","change",()=>{drawMap();drawSection();linkRecord();});
  on("center-section","click",recenter);
  on("reset-view","click",resetCamera);
  on("exaggeration","change",drawCloud);
  on("cutaway","change",()=>{
    $("face-strip").hidden=!$("cutaway").checked;
    drawCloud();
  });
  on("face-strip","click",()=>{
    if(!current) return;
    const {ux,uy}=sectionLine();
    camera.azimuth=-Math.atan2(uy,ux)*180/Math.PI;camera.tilt=12;
    $("magnify").value="100";drawCloud();
  });
  on("magnify","input",drawCloud);
  let drag=null, waiting=false;
  on("cloud","pointerdown",e=>{
    drag={start:xy(e),...camera};
    e.currentTarget.setPointerCapture(e.pointerId);
  });
  on("cloud","pointermove",e=>{
    if (!drag) return;
    const [x,y]=xy(e);
    camera.azimuth=drag.azimuth+(x-drag.start[0])*.6;
    camera.tilt=clamp(drag.tilt-(y-drag.start[1])*.4,2,89);
    if (!waiting) {
      waiting=true;
      requestAnimationFrame(()=>{waiting=false;drawCloud();});
    }
  });
  for (const kind of ["pointerup","pointercancel","lostpointercapture"]) on("cloud",kind,()=>{drag=null;});
  on("cloud","keydown",e=>{
    if (e.key==="ArrowLeft") camera.azimuth-=8;
    else if (e.key==="ArrowRight") camera.azimuth+=8;
    else if (e.key==="ArrowUp") camera.tilt=clamp(camera.tilt+5,2,89);
    else if (e.key==="ArrowDown") camera.tilt=clamp(camera.tilt-5,2,89);
    else return;
    e.preventDefault();
    drawCloud();
  });
  function nearest(e) {
    if (!current?.slice) return;
    const [x,y]=xy(e);
    let distance=Infinity, index=0;
    current.slice.pts.forEach((point,k)=>{
      const d=(point.u-x)**2+(point.v-y)**2;
      if (d<distance) {index=k;distance=d;}
    });
    pointPick(index);
  }
  on("profile","pointerdown",nearest);
  on("profile","pointermove",e=>{if(e.pointerType==="mouse") nearest(e);});
  on("profile","keydown",e=>{
    if (!current?.slice) return;
    const jumps={ArrowLeft:-1,ArrowRight:1,ArrowUp:20,ArrowDown:-20};
    if (Object.hasOwn(jumps,e.key)) {
      e.preventDefault();
      pointPick(current.slice.cursor+jumps[e.key]);
    }
  });
}

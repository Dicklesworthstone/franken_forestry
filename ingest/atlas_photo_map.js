// Render the visible window, even when a full four-band mosaic is 12 million
// pixels. Fit, zoom, pan and inspection always use the same metric origin.
const photoRamp=gradient(["#963732","#d2854d","#efe4bc","#4caa80","#073c34"]);
const differenceRamp=gradient(["#83283e","#d1673a","#f9f1d7","#6cbaaf","#125474"]);
const zoneColors=["","#ffcc47","#52d6fe"];
const photoMap={scale:1,x:0,y:0,point:null,raster:null,display:null};
function photoReset(record) {
  const {width,height}=record.win;
  Object.assign(photoMap,{scale:1,x:width*1.5,y:height*1.5,point:null,raster:null,display:null});
}
function datePalette(frames) {
  const dates=new Set(), details=[];
  for(const f of frames) f.frequencies.forEach((n,k)=>{
    if(n) dates.add(dateCode(f.days,k));
  });
  const ordered=Array.from(dates).sort(),colors=new Map();
  const ramp=gradient(["#463370","#475bb4","#298f9a","#ebbc5e","#b84837"]);
  ordered.filter(isoDay).forEach((d,i,all)=>colors.set(d,ramp[Math.round(i*255/Math.max(1,all.length-1))]));
  colors.set("No date polygon",[91,94,104]);colors.set("Undated",[186,178,160]);
  colors.set("Conflicting dates",[235,43,160]);
  for(const d of ordered) details.push([d,"rgb("+colors.get(d).join(",")+")"]);
  const swatches=frames.map(f=>Array.from(f.frequencies,(_,k)=>colors.get(dateCode(f.days,k))));
  return {details,swatches};
}
function photoLegend(mode,band,palette,zones) {
  const box=$("photo-key"), items=[];
  if(mode==="change") items.push(["≤ −0.5","#83283e"],["0","#f9f1d7"],["≥ +0.5","#125474"]);
  else if(band==="dates") items.push(...palette.details);
  else if(band==="ratio") items.push(["−1","#963732"],["0","#efe4bc"],["+1","#073c34"]);
  else if(band==="cir") items.push(["Near infrared → red","#b52339"],["Red → green","#337348"],["Green → blue","#31568d"]);
  else if(band==="nir") items.push(["0","#000000"],["255","#ffffff"]);
  if(zones) items.push(["Interior centers",zoneColors[1]],["Exterior centers",zoneColors[2]]);
  items.push(["Missing image or index","#96969a"]);
  box.replaceChildren(legend(items));
}
function photoPlanes(width,height,mode,image) {
  const m=photoMap, pair=mode==="pair";
  const span=width/(pair?2:1),scale=Math.min((span-18)/image.w,(height-44)/image.h)*m.scale;
  const split=mode==="swipe"?width*Number($("photo-split").value)/100:span;
  function plane(x0,x1,mid,which) {
    return {x0,x1,left:mid-m.x*scale,top:height/2-m.y*scale,scale,which};
  }
  return mode==="pair" || mode==="swipe"?
    [plane(0,split,span/2,0),plane(split,width,width-span/2,1)]:
    [plane(0,width,width/2,mode==="last"?1:0)];
}
function drawPhotoPixels(ctx,frames,planes,mode,band,palette,study) {
  const {w,h,size}=frames[0], zones=$("photo-zones").checked?study.zones:null;
  const method=$("photo-method").value, stride=w/3;
  const width=ctx.canvas.width, height=ctx.canvas.height;
  const dpi=ctx.getTransform().a;
  const image=ctx.createImageData(width,height), rgba=image.data;
  for (const p of planes) {
    const f=frames[p.which], other=frames[1];
    const left=Math.round(dpi*p.x0), right=Math.round(dpi*p.x1);
    const lut=palette.swatches[p.which];
    for (let j=0;j<height;j++) {
      const y=Math.floor(((j+.5)/dpi-p.top)/p.scale);
      if (y<0 || y>=h) continue;
      const offset=y*w, zoneY=Math.floor(y/3)*stride;
      for (let i=left;i<right;i++) {
        const x=Math.floor(((i+.5)/dpi-p.left)/p.scale);
        if (x<0 || x>=w) continue;
        const pos=4*(j*width+i), k=offset+x;
        const red=f.bands[k], nir=f.bands[k+3*size];
        let r,g,b;
        if (!isObserved(f.valid,k) || (mode==="change" && (!isObserved(other.valid,k) ||
          !(red+nir) || !(other.bands[k]+other.bands[k+3*size]))) ||
          (mode!=="change" && band==="ratio" && !(red+nir))) {
          r=g=b=((i+j)>>3)&1?149:114;
        } else if(mode==="change") {
          const diff=intensity(other.bands[k],other.bands[k+3*size])-intensity(red,nir);
          [r,g,b]=differenceRamp[clamp(Math.round((diff+.5)*255),0,255)];
        } else if(band==="dates") {
          [r,g,b]=lut[f.dates[k]];
        } else if(band==="ratio") {
          [r,g,b]=photoRamp[Math.round((intensity(red,nir)+1)*127.5)];
        } else if(band==="nir") r=g=b=nir;
        else if(band==="cir") { r=nir;g=red;b=f.bands[k+size]; }
        else { r=red;g=f.bands[k+size];b=f.bands[k+size*2]; }
        if(zones) {
          const group=photoGroup(zones[zoneY+Math.floor(x/3)],method);
          if(group===1) {r=r*.48+133;g=g*.48+106;b=b*.48+37;}
          if(group===2) {r=r*.48+43;g=g*.48+111;b=b*.48+132;}
        }
        rgba[pos]=r;rgba[pos+1]=g;rgba[pos+2]=b;rgba[pos+3]=255;
      }
    }
  }
  ctx.putImageData(image,0,0);
}
function photoOverlay() {
  const {display,point,raster}=photoMap;
  if(!display || !raster || !current) return;
  const {g,w,h,planes,mode}=display;
  g.fillStyle="#132825";g.fillRect(0,0,w,h);
  g.drawImage(raster,0,0,w,h);
  const frames=current.flights.frames;
  for (const p of planes) {
    g.save();
    g.beginPath();g.rect(p.x0,0,p.x1-p.x0,h);g.clip();
    if ($("photo-outline").checked) {
      g.beginPath();
      for(const ring of current.meta.rings) {
        ring.forEach(([x,y],i)=>g[i?"lineTo":"moveTo"](p.left+x*p.scale,p.top+y*p.scale));
        g.closePath();
      }
      g.strokeStyle="#0c211bc9";g.lineWidth=3;g.stroke();
      g.strokeStyle="#fff9d1";g.lineWidth=1.45;g.stroke();
    }
    if($("photo-transect").checked) drawLine(g,p.left,p.top,p.scale);
    if(point) {
      const x=p.left+p.scale*point[0],y=p.top+p.scale*point[1];
      g.beginPath();g.arc(x,y,6,0,Math.PI*2);
      for(const a of [-1,1]) {
        g.moveTo(x+8*a,y);g.lineTo(x+13*a,y);
        g.moveTo(x,y+8*a);g.lineTo(x,y+13*a);
      }
      g.strokeStyle="#061913";g.lineWidth=3.5;g.stroke();
      g.strokeStyle="white";g.lineWidth=1.5;g.stroke();
    }
    const label=mode==="change"?"Index · later minus earlier":frames[p.which].info.campaign+
      (p.which?" · Later":" · Earlier");
    g.font="bold 12px system-ui";g.fillStyle="#0b2824de";
    g.fillRect(p.x0+8,9,g.measureText(label).width+16,23);g.fillStyle="white";g.fillText(label,p.x0+16,25);
    g.restore();
  }
  if(planes.length===2) {
    const x=planes[0].x1;
    g.fillStyle="#fdfbf2";g.fillRect(x-1,0,2,h);
    if(mode==="swipe") {
      g.beginPath();g.arc(x,h/2,15,0,2*Math.PI);g.fill();
      g.fillStyle="#0b3932";g.font="bold 16px system-ui";g.fillText("↔",x-7,h/2+5);
    }
  }
  const k=planes[0].scale, dist=[1,2,5,10,20,50,100,200,500,1000,2000].filter(n=>n*k<w*.23).at(-1)||1;
  g.fillStyle="#09251fde";g.fillRect(8,h-38,Math.max(56,dist*k+16),30);
  g.font="11px system-ui";g.fillStyle="white";g.fillText(dist+" m",16,h-23);g.fillRect(16,h-18,dist*k,2);
  g.fillStyle="#09251fde";g.fillRect(w-48,h-38,40,30);
  g.fillStyle="white";g.fillText("N ↑",w-38,h-19);
}
function drawPhotos() {
  const study=current?.flights;
  if(!study?.frames || $("photo-scene").hidden) return;
  const {g,w,h,scale}=frame("photo-map","#132825");
  const m=photoMap,mode=$("photo-mode").value,band=$("photo-band").value;
  const planes=photoPlanes(w,h,mode,study.frames[0]),palette=datePalette(study.frames);
  m.display={g,w,h,planes,mode};
  m.raster??=document.createElement("canvas");
  m.raster.width=g.canvas.width;m.raster.height=g.canvas.height;
  const background=m.raster.getContext("2d");
  background.scale(scale,scale);
  drawPhotoPixels(background,study.frames,planes,mode,band,palette,study);
  photoLegend(mode,band,palette,$("photo-zones").checked);
  text("photo-scale",fmt(m.scale,1,"×")+" · 1 m export centers · nearest neighbor");
  photoOverlay();
}
function sampleStatus(study,sx,sy,group) {
  if(!group) return "This 3 m center is outside both zones for the selected comparison.";
  const test=chosenTest(study), [a,b]=study.frames;
  if(!test.before || !test.after) return "No comparison flights for this method.";
  if(a.info.feed!==test.before || b.info.feed!==test.after) return "The study uses a different pair of flights.";
  if(test.strata===null) return photoReasons[test.reason];
  const first=photoPixel(a,sx*3+1,sy*3+1), last=photoPixel(b,sx*3+1,sy*3+1);
  if(!Number.isFinite(first.ratio) || !Number.isFinite(last.ratio)) return "Missing index at the 3 m center.";
  if(!isoDay(first.day) || !isoDay(last.day)) return "Missing or conflicting flight date at the 3 m center.";
  const match=study.matches.find(s=>s.variant===test.variant && s.first===first.day && s.last===last.day);
  check(match,"Unregistered date pair");
  const verdict=match.weight===0?"Excluded · "+pairReasons[match.reason]:
    test.reason==="ok"?"Included · date-pair weight "+fmt(match.weight):"Matched · estimate withheld";
  return "3 m center · "+first.day+" → "+last.day+" · Change "+signedIndex(last.ratio-first.ratio)+" · "+verdict;
}
function photoProbe(x,y) {
  const study=current?.flights, m=photoMap;
  if (!study?.frames) return;
  const [a,b]=study.frames;
  const u=clamp(Math.floor(x),0,a.w-1),v=clamp(Math.floor(y),0,a.h-1);
  m.point=[u+.5,v+.5];
  const sx=Math.floor(u/3),sy=Math.floor(v/3),index=sy*current.win.width+sx;
  const z=study.zones[index],group=photoGroup(z,$("photo-method").value);
  const place=["Outside comparison zones","Interior","Exterior"][group];
  const fine=current.index[index];
  const label=fine<0?"No survey footprint center": "Survey P95 "+fmt(current.data.p95[fine],2," m");
  const differences=current.row.area.edits.filter(e=>e.cell===index)
    .map(e=>(e.layer==="footprint"?"Footprint":"15 m inset")+" · "+e.only+" only");
  text("photo-at","E "+fmt(current.win.left+u+.5,1)+" · N "+fmt(current.win.top-v-.5,1)+
    " m · EPSG 5070 · "+place+(z&2?" · Shared center":"")+" · "+[label,...differences].join(" · "));
  function read(f,id) {
    const s=photoPixel(f,u,v);
    const line=$(id);
    line.replaceChildren(node("strong",f.info.campaign+" · "+s.day),
      node("div",s.ok?"R G B NIR · "+s.bands.join(" / ")+" · Index "+fmt(s.ratio,4):"No valid image"));
    return s;
  }
  const earlier=read(a,"photo-first"),later=read(b,"photo-last");
  const change=later.ratio-earlier.ratio;
  const dx=sx*3+1-u,dy=v-sy*3-1;
  const offset=[dx?(dx>0?"1 m east":"1 m west"):"",dy?(dy>0?"1 m north":"1 m south"):""].filter(Boolean);
  const spot=offset.length?"Nearest 3 m center "+offset.join(", "):"At the 3 m sample center";
  text("photo-change","Index change here "+fmt(change,4)+" · "+spot);
  text("photo-membership",sampleStatus(study,sx,sy,group));
  photoOverlay();
}
function photoZoom(factor) {
  if (!current?.flights?.frames) return;
  const m=photoMap;
  m.scale=clamp(m.scale*factor,1,64);
  if(m.scale===1){m.x=current.win.width*1.5;m.y=current.win.height*1.5;}
  else if(m.point) [m.x,m.y]=m.point;
  drawPhotos();
}
function configurePhotoMap() {
  const canvas=$("photo-map"),m=photoMap;
  let grab=null, request=0;
  function schedule() {
    if(!request) request=requestAnimationFrame(()=>{request=0;drawPhotos();});
  }
  function swipe(x) {
    $("photo-split").value=String(clamp(Math.round(x/m.display.w*100),0,100));
    schedule();
  }
  on("photo-map","pointerdown",e=>{
    if(!current?.flights?.frames || !m.display) return;
    const [x,y]=xy(e),d=m.display;
    const part=d.planes.find(p=>x>=p.x0 && x<p.x1) || d.planes.at(-1);
    grab={x,y,u:m.x,v:m.y,part,record:current,drag:false,
      divider:d.mode==="swipe" && Math.abs(x-d.planes[0].x1)<22};
    canvas.setPointerCapture(e.pointerId);
  });
  on("photo-map","pointermove",e=>{
    if(!grab || grab.record!==current || !current?.flights?.frames || !m.display) return;
    const [x,y]=xy(e);
    if(grab.divider) {swipe(x);return;}
    grab.drag ||= Math.hypot(x-grab.x,y-grab.y)>4;
    if(!grab.drag) return;
    m.x=clamp(grab.u+(grab.x-x)/grab.part.scale,0,3*current.win.width);
    m.y=clamp(grab.v+(grab.y-y)/grab.part.scale,0,3*current.win.height);
    schedule();
  });
  on("photo-map","pointerup",e=>{
    if(grab?.record===current && current?.flights?.frames && m.display && !grab.drag && !grab.divider) {
      const [x,y]=xy(e),p=grab.part;
      const u=(x-p.left)/p.scale,v=(y-p.top)/p.scale;
      if(u>=0 && v>=0 && u<3*current.win.width && v<3*current.win.height) photoProbe(u,v);
    }
    grab=null;
  });
  on("photo-map","pointercancel",()=>{grab=null;});
  on("photo-map","keydown",e=>{
    if(!current?.flights?.frames || !m.point) return;
    const step=e.shiftKey?10:1;
    const [x,y]=m.point;
    if(e.key==="Enter") $("photo-section").click();
    else if(["+","=","-"].includes(e.key)) photoZoom(e.key==="-"?.625:1.6);
    else if(["ArrowRight","ArrowLeft","ArrowDown","ArrowUp"].includes(e.key)) {
      photoProbe(x+(e.key==="ArrowRight"?step:e.key==="ArrowLeft"?-step:0),
        y+(e.key==="ArrowDown"?step:e.key==="ArrowUp"?-step:0));
      const p=m.display.planes[0];
      if(Math.abs(m.point[0]-m.x)*p.scale>m.display.w*(m.display.mode==="pair"?.22:.46) ||
        Math.abs(m.point[1]-m.y)*p.scale>m.display.h*.45) {
        [m.x,m.y]=m.point;drawPhotos();
      }
    } else return;
    e.preventDefault();
  });
  on("photo-section","click",()=>{
    if(!current?.flights?.frames || !m.point) return;
    [stateMap.x,stateMap.y]=m.point;
    setMapCursor(...m.point,true);
    $("views").scrollIntoView();
    $("map").focus({preventScroll:true});
  });
  on("photo-split","input",schedule);
  on("photo-outline","change",photoOverlay);
  on("photo-zones","change",drawPhotos);
  for (const [id,k] of [["plus",1.6],["minus",.625],["fit",0]]) on("photo-"+id,"click",()=>photoZoom(k));
}

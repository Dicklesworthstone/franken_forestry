// All local distances use the LCMS Albers origin, with positive y toward the south.
const classLabels = ["Outside", "Wind", "Hurricane", "Snow or ice transition", "Desiccation",
  "Inundation", "Prescribed fire", "Wildfire", "Mechanical transformation", "Tree removal",
  "Defoliation", "Southern pine beetle", "Insect, disease or drought stress", "Other loss",
  "Successional growth", "Stable", "Masked"];
const supported = code => code >= 1 && code <= 15;
const noValue = "#b3b6b2";
const landPalette = ["#f5dfae","#c7da86","#6cbc87","#238976","#116454","#073931"];
const groundPalette = ["#165659","#459274","#d7d593","#b17f55","#715145"];
const classColor = code => !supported(code) ? noValue : ({
  9:"#b25227",7:"#8d2348",14:"#188469",15:"#c6d6bc"
})[code] || "#746b9f";
const stateMap = {scale: 1, x: 0, y: 0, pointer: null, selected: null};
function gradient(stops) {
  const colors = stops.map(s => [1,3,5].map(i => parseInt(s.slice(i,i+2),16)));
  return Array.from({length: 256}, (_, i) => {
    const u = i / 255 * (stops.length - 1);
    const j = Math.min(colors.length - 2, Math.floor(u));
    return colors[j].map((c, k) => Math.round(c + (colors[j+1][k]-c)*(u-j)));
  });
}
function layerSpec(layer, s) {
  const low = missing(s.ground_m_q5) ? 0 : Math.floor(s.ground_m_q5);
  const high = missing(s.ground_m_q95) ? 1 : Math.max(low+1, Math.ceil(s.ground_m_q95));
  const difference=["#254c86","#8fc6db","#fbf9e8","#df8455","#8f2a23"];
  const specs = {
    p95: [0, 35, "m", landPalette],
    secondHeight: [0, 35, "m", landPalette],
    deltaHeight: [-10, 10, "m", difference],
    deltaCover: [-50, 50, "pp", difference],
    deltaGround: [-1, 1, "m", difference],
    over2: [0, 100, "%", landPalette], over5: [0, 100, "%", landPalette],
    density: [0, 15, "/m²", ["#f5f0d5","#94d7c8","#4094ac","#204378"]],
    slope: [0, 25, "%", ["#f7efce","#eab568","#bd753c","#732755"]],
    terrain: [low, high, "m", groundPalette],dem: [low, high, "m", groundPalette],
    neighbors: [6, 48, "bins", ["#af5126","#f9cd85","#a5d3b5","#106453"]],
    radius: [0, 10, "m", ["#106453","#a5d3b5","#f9cd85","#af5126"]],
    difference: [-1, 1, "m", difference]
  };
  return specs[layer];
}
function fineValue(layer, d, i) {
  if (layer === "density") return d.first[i] / 9;
  if (layer === "dem") return d.dem[i];
  if (layer === "p95") return d.p95[i];
  const j = i * 5, ground = d.surface[j];
  if (!Number.isFinite(ground)) return NaN;
  if (layer === "terrain") return ground;
  if (layer === "neighbors") return d.surface[j+3];
  if (layer === "radius") return d.surface[j+4];
  if (layer === "difference") return ground - d.dem[i];
  if (layer === "slope") return Math.hypot(d.surface[j+1], d.surface[j+2])*100;
  if (layer === "over2" || layer === "over5") return 100 * d[layer][i] / d.first[i];
  return NaN;
}
const heightSupport=["Neither","First without ground","Ground without first","Both"];
function supportStatus(d,i) {
  return (Number.isFinite(d.surface[5*i])?2:0)+(d.first[i]>0?1:0);
}
function supportMap(g,box,core) {
  const {data:d,win,s}=current;
  const counts=[0,0,0,0], colors=[noValue,"#b15125","#4368a2","#106453"];
  const img=g.createImageData(win.width,win.height);
  const rgba=colors.map(hex=>[1,3,5].map(i=>parseInt(hex.slice(i,i+2),16)).concat(255));
  for(let i=0;i<d.cell.length;i++) {
    if (core && !d.core[i]) continue;
    const k=supportStatus(d,i);
    img.data.set(rgba[k],4*d.cell[i]);counts[k]++;
  }
  const prefix=core?"core_":"";
  check(counts[3]===s[prefix+"supported"] && counts[3]+counts[2]===s[prefix+"terrain"] &&
    counts.reduce((a,b)=>a+b)===s[prefix+"centers"],"Different ground or height support");
  g.putImageData(img,0,0);
  box.append(legend([3,2,1,0].map(i=>[heightSupport[i]+" · "+fmt(counts[i]),colors[i]])));
  text("map-help","A height needs a ground plane and a screened first return. A missing height can still have one of the two.");
}
const supportNotes={
  neighbors:"Number of occupied 1 m ground bins kept in the local fit. The fit uses 6 to 48 bins.",
  radius:"Distance to the farthest ground bin in the fit, up to 10 m. A longer reach can span gaps.",
  dem:"USGS elevation interpolated at 3 m centers. The original grid is coarser and can share survey sources.",
  difference:"Local ground minus USGS elevation. Positive values put the local surface higher. Colors stop at ±1 m."
};
function isCoarse() { return ["change", "shared", "groups"].includes($("layer").value); }
function homeMap() {
  const {win} = current;
  Object.assign(stateMap, {x:win.width*1.5, y:win.height*1.5, scale:1});
}
function raster() {
  const layer = $("layer").value;
  const {data:d, win, s, meta} = current;
  const fine = !isCoarse(), year = Number($("year").value);
  $("core").disabled=layer==="groups";
  const core = $("core").checked && !$("core").disabled;
  const side = fine ? 3 : 30, pad = fine ? 0 : 11;
  const cv = document.createElement("canvas");
  cv.width = win.width * 3 / side + 2*pad;
  cv.height = win.height * 3 / side + 2*pad;
  const g = cv.getContext("2d");
  const box = $("legend");
  box.replaceChildren();
  $("map-scrub").hidden = layer !== "change";
  const paired=Object.hasOwn(pairedLayers,layer);
  $("shade").disabled = !fine || paired || layer==="availability" || Object.hasOwn(supportNotes,layer);
  let visible = 0, observed = 0;
  if(layer==="availability") {
    supportMap(g,box,core);
  } else if(layer==="pairSupport" || layer==="pairTerrain") {
    coverageRaster(g,box,core,layer==="pairTerrain");
  } else if (fine) {
    const [low, high, unit, stops] = layerSpec(layer, s), lut = gradient(stops);
    const img = g.createImageData(cv.width, cv.height);
    for (let i = 0; i < d.cell.length; i++) {
      if (core && !d.core[i]) continue;
      const index = d.cell[i]*4;
      const value=paired?pairedValue(layer,d,i,current.second.data):fineValue(layer,d,i);
      visible++;
      const ok = Number.isFinite(value);
      let rgb = [179,182,178], light = 1;
      if (ok) {
        observed++;
        rgb = lut[clamp(Math.round((value-low)/(high-low)*255),0,255)];
        if (!$("shade").disabled && $("shade").checked && Number.isFinite(d.surface[5*i])) {
          // Northwest illumination in a south-positive raster frame.
          const x = d.surface[5*i+1], y = d.surface[5*i+2];
          light = clamp((1+0.85*(x+y))/Math.sqrt(1+x*x+y*y),.58,1.22);
        }
      }
      for (let k = 0; k < 3; k++) img.data[index+k] = Math.round(rgb[k]*light);
      img.data[index+3] = 255;
    }
    g.putImageData(img, 0, 0);
    const ramp = node("div", null, "ramp");
    const bar = node("i");
    bar.style.background = "linear-gradient(90deg," + stops.join(",") + ")";
    ramp.append(node("span",low + " " + unit), bar, node("span",high + " " + unit));
    box.append(ramp, legend([[fraction(observed,visible)+" cells", "#276350"], ["Missing",noValue]]));
    text("map-help",paired?(layer==="secondHeight"?"Second survey P95. ":"Second minus primary at common centers. ")+
      "Choose the 3D point set separately. The color scale clips extremes.":
      supportNotes[layer] || "Colors stop at the scale limits. Select a location to move the section. Drag to pan or use arrows and Enter.");
  } else if (layer==="groups") {
    comparisonRaster(g,box,pad);
  } else {
    for (let i = 0; i < d.native.length/2; i++) {
      const outside = i >= meta.ninside;
      if ((outside && layer === "shared") || (!outside && core && !d.interior[i])) continue;
      const code = d.annual[41*i + year-1985];
      if (!outside) {
        visible++;
        if (layer === "shared" || supported(code)) observed++;
      }
      g.globalAlpha = outside ? .46 : 1;
      g.fillStyle = layer === "shared" ? (d.multiplicity[i]>1 ? "#8e3572" : "#64a682") : classColor(code);
      g.fillRect(d.native[2*i]+pad,d.native[2*i+1]+pad,1,1);
    }
    box.append(legend(layer === "shared" ? [["One activity","#64a682"],["Shared","#8e3572"]] :
      [["Removal",classColor(9)],["Fire",classColor(7)],["Growth",classColor(14)],
        ["Stable",classColor(15)],["Other",classColor(1)],["Masked",noValue]]));
    text("map-help",layer === "shared" ? "Each pixel shows how many recorded footprints include its center. Select a pixel to read its history." :
      year + " · " + fraction(observed,visible) + " locations observed inside. Faded pixels are eligible neighbors over 90 m and within 300 m.");
  }
  current.raster = {cv, pad, side};
}
function drawMap() {
  if (!current) return;
  const {g,w,h} = frame("map","#edf0e8");
  const {win,meta,raster:{cv,pad,side}} = current;
  const m = stateMap;
  const reach = isCoarse() && $("layer").value === "change" ? 510 : 0;
  m.res = Math.min((w-24)/(win.width*3+reach),(h-24)/(win.height*3+reach))*m.scale;
  const scale = m.res, left = w/2-m.x*scale, top = h/2-m.y*scale;
  m.left = left; m.top = top;
  g.imageSmoothingEnabled = false;
  g.drawImage(cv,left-pad*side*scale,top-pad*side*scale,cv.width*side*scale,cv.height*side*scale);
  g.beginPath();
  for (const ring of meta.rings) {
    ring.forEach(([x,y],i) => g[i ? "lineTo" : "moveTo"](left+x*scale, top+y*scale));
    g.closePath();
  }
  g.lineWidth = 2.6; g.strokeStyle = "#ffffffc7"; g.stroke();
  g.lineWidth = 1; g.strokeStyle = "#173935"; g.stroke();
  if ($("slice-show").checked) drawLine(g,left,top,scale,true);
  g.textAlign = "left";
  if (m.pointer) {
    const [x,y] = m.pointer, a=left+scale*x,b=top+scale*y;
    g.strokeStyle="#202a25";g.lineWidth=2;g.beginPath();g.arc(a,b,5,0,Math.PI*2);g.stroke();
    g.strokeStyle="white";g.lineWidth=1.5;g.beginPath();g.arc(a,b,3.5,0,Math.PI*2);g.stroke();
  }
  const unit = [1,2,5,10,20,50,100,200,500,1000,2000,5000].filter(a => a*scale < .26*w).at(-1) || 1;
  g.fillStyle="#ffffffe0";g.fillRect(7,h-40,Math.max(52,unit*scale+14),34);
  g.fillStyle="#173935";g.fillText(unit+" m",13,h-22);
  g.fillRect(13,h-16,unit*scale,2);g.fillRect(13,h-19,1,6);g.fillRect(13+unit*scale,h-19,1,6);
  g.fillStyle="#183b34";g.fillText("N ↑",12,20);
}
function inspect(x, y) {
  const {win,index,native,data:d,meta} = current;
  stateMap.pointer = [x,y];
  const col = Math.floor(x/30)+win.col, row = Math.floor(y/30)+win.row;
  const id = row*catalog.grid.width+col;
  const cell = x>=0 && x<3*win.width && y>=0 && y<3*win.height ?
    index[Math.floor(y/3)*win.width + Math.floor(x/3)] : -1;
  const i = native.get(id), year = Number($("year").value);
  let line = "No 3 m center inside the footprint";
  if (cell >= 0) {
    const z = d.surface[5*cell], visible = d.core[cell] || $("core").disabled || !$("core").checked;
    const layer=$("layer").value,b=current.second?.data,paired=Object.hasOwn(pairedLayers,layer);
    const val = paired?pairedValue(layer,d,cell,b):fineValue(layer,d,cell);
    const unit = layerSpec(layer,current.s)?.[2];
    const label = $("layer").selectedOptions[0].textContent;
    line = (visible ? "" : "Excluded edge · ") + (layer==="availability"?heightSupport[supportStatus(d,cell)]+" · ":"")+
      (unit && !["p95","terrain","neighbors","radius"].includes(layer) ?
      label+" "+fmt(val,2," "+unit)+" · " : "") +
      (b?"Primary · ":"")+
      "Ground "+fmt(z,2," m")+" · P95 "+fmt(d.p95[cell],2," m")+" · "+fmt(d.first[cell])+" first returns";
    if(layer==="neighbors" || layer==="radius") line+=Number.isFinite(z)?
      " · "+fmt(d.surface[5*cell+3])+" bins within "+fmt(d.surface[5*cell+4],2," m"):" · No fitted plane";
    if(b) line+=" · Cover >5 m "+fmt(pairCover(d,cell),1,"%");
  }
  let annual = "No included 30 m center";
  if (i != null) {
    const yearsCut = years.filter((_,k) => d.annual[41*i+k] === 9);
    const zone = i>=meta.ninside ? "Near" : d.multiplicity[i]>1 ? d.multiplicity[i]+" activities" : "Inside";
    const code = d.annual[41*i+year-1985];
    annual = zone+" · "+id+" · "+year+" "+(classLabels[code]||"Masked")+
      (yearsCut.length ? " · Removal "+yearsCut.join(", ") : "");
  }
  $("cell").replaceChildren(node("div",line));
  if(current.second && cell>=0) {
    const b=current.second.data;
    $("cell").append(node("div","Second · Ground "+fmt(b.ground[cell],2," m")+" · P95 "+fmt(b.p95[cell],2," m")+
      " · "+fmt(b.first[cell])+" first returns · Cover >5 m "+fmt(pairCover(b,cell),1,"%")));
  }
  $("cell").append(node("div",annual));
  if ($("layer").value==="groups" && i<meta.ninside) {
    const flag=meta.structure.flags[d.screen[6*i+Number($("variant").value)]];
    $("cell").append(node("div","Comparison · "+groupKey[flag][0]));
  }
}
function setMapCursor(x,y,move) {
  if (!current) return;
  inspect(x,y);
  if (move) {
    stateMap.selected=[x,y];
    $("slice-show").checked = true;
    moveLine(x,y);
  }
  drawMap();
}
function updateMap(reset = false) {
  if (!current) return;
  if (reset) homeMap();
  raster();
  if (stateMap.pointer) inspect(...stateMap.pointer);
  drawMap();
}
function changeZoom(factor) {
  if (!current) return;
  stateMap.scale = clamp(stateMap.scale*factor,1,32);
  if (stateMap.scale === 1) homeMap();
  drawMap();
}
function configureMap() {
  const canvas = $("map"), m = stateMap;
  let start = null;
  canvas.addEventListener("pointerdown", e => {
    if (!current) return;
    const [x,y] = xy(e);
    start = {x,y,cx:m.x,cy:m.y,dragged:false};
    canvas.setPointerCapture(e.pointerId);
  });
  canvas.addEventListener("pointermove", e => {
    if (!current) return;
    const [x,y] = xy(e);
    if (start) {
      if (Math.hypot(x-start.x,y-start.y)>4) start.dragged = true;
      if (start.dragged) {
        m.x = clamp(start.cx-(x-start.x)/m.res, -300, current.win.width*3+300);
        m.y = clamp(start.cy-(y-start.y)/m.res, -300, current.win.height*3+300);
        drawMap();
      }
    } else if (e.pointerType === "mouse") setMapCursor((x-m.left)/m.res,(y-m.top)/m.res,false);
  });
  canvas.addEventListener("pointerup", e => {
    const [x,y] = xy(e);
    if (start && !start.dragged) setMapCursor((x-m.left)/m.res,(y-m.top)/m.res,true);
    start=null;
  });
  on("map","pointercancel",() => { start=null; });
  on("map","pointerleave",()=>{
    if(current && !start && m.selected) setMapCursor(...m.selected,false);
  });
  on("map","keydown", e => {
    if (!current) return;
    let [x,y] = m.pointer || [m.x,m.y];
    if(e.key==="Escape" && current.draft) {e.preventDefault();startLine();return;}
    const step = (isCoarse() ? 30 : 3)*(e.shiftKey?10:1);
    if (e.key === "ArrowLeft") x-=step;
    else if (e.key === "ArrowRight") x+=step;
    else if (e.key === "ArrowUp") y-=step;
    else if (e.key === "ArrowDown") y+=step;
    else if (e.key === "Enter") {e.preventDefault();setMapCursor(x,y,true);return;}
    else if (["+", "=", "-"].includes(e.key)) {e.preventDefault();changeZoom(e.key==="-" ? .7 : 1.45);return;}
    else return;
    e.preventDefault();
    const pad = isCoarse() ? 300 : 0;
    setMapCursor(clamp(x,-pad,3*current.win.width+pad-.1),clamp(y,-pad,3*current.win.height+pad-.1),false);
    m.selected=m.pointer;
  });
  for (const [name,factor] of [["plus",1.45],["minus",.7]]) on(name,"click",() => changeZoom(factor));
  on("fit","click",() => updateMap(true));
  on("layer","change",() => updateMap(true));
  on("pair-map","click",()=>{
    $("layer").value="pairSupport";$("core").checked=false;updateMap(true);
  });
  for (const id of ["core","shade"]) on(id,"change",() => updateMap());
  on("slice-show","change",()=>{
    if(current?.draft && !$("slice-show").checked) {current.draft=null;lineTools();}
    drawMap();
  });
}

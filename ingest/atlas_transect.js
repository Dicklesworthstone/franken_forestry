// Distances are in the displayed Albers grid. x increases east and y south.
// A cross-section is a finite rectangle with square ends at A and B.
function segment(a,b,width) {
  const dx=b[0]-a[0],dy=b[1]-a[1],length=Math.hypot(dx,dy);
  check(length>=1 && width>0 && Number.isFinite(length) && Number.isFinite(width),"Invalid survey line");
  const ux=dx/length,uy=dy/length;
  return {a,b,ux,uy,nx:-uy,ny:ux,length,width,bearing:(Math.atan2(dx,-dy)*180/Math.PI+360)%360};
}
function shiftLimits(line,w,h) {
  let min=-Infinity,max=Infinity;
  for (const [x,y] of [line.a,line.b]) {
    for (const [v,d,limit] of [[x,line.nx,w],[y,line.ny,h]]) {
      if(!d) continue;
      const u=-v/d,t=(limit-v)/d;
      min=Math.max(min,Math.min(u,t));
      max=Math.min(max,Math.max(u,t));
    }
  }
  return [Math.ceil(min),Math.floor(max)];
}
function sectionLine() {
  const w=current.win.width*3,h=current.win.height*3;
  const mode=$("axis").value,offset=Number($("offset").value),width=Number($("width").value);
  if(mode==="x") return segment([0,offset],[w,offset],width);
  if(mode==="y") return segment([offset,0],[offset,h],width);
  const line=current.line;
  const move=([x,y])=>[x+offset*line.nx,y+offset*line.ny];
  return {...line,a:move(line.a),b:move(line.b),width};
}
// Keep the original local endpoints and signed displacement separately.
// Serializing shifted endpoints at screen precision can change boundary hits.
function lineFragment() {
  if(!current?.line || $("axis").value!=="line") return "";
  const {a,b}=current.line;
  return "&line="+[...a,...b,$("width").value,$("offset").value].join(",");
}
function restoreLine(raw,win) {
  const valid="This link has an invalid survey strip. Select an activity to start again.";
  const values=raw.split(",");
  check(values.length===6 && values.every(n=>/^-?\d{1,7}(?:\.\d{1,2})?$/.test(n)),valid);
  const [x,y,u,v,width,offset]=values.map(Number), w=3*win.width,h=3*win.height;
  check(Math.min(x,y,u,v)>=0 && Math.max(x,u)<=w && Math.max(y,v)<=h &&
    Math.hypot(u-x,v-y)>=1 && Number.isInteger(offset) &&
    Array.from($("width").options,o=>Number(o.value)).includes(width),valid);
  const line=segment([x,y],[u,v],width);
  const [lo,hi]=shiftLimits(line,w,h);
  check(offset>=lo && offset<=hi,valid);
  return {line,offset};
}
function alongLine(line,x,y) {
  return (x-line.a[0])*line.ux+(y-line.a[1])*line.uy;
}
function onStrip(line,x,y) {
  const distance=alongLine(line,x,y);
  // Include boundary centers in both directions. The tolerance only
  // absorbs floating-point error at exactly coincident edges.
  return distance>=-1e-8 && distance<=line.length+1e-8 &&
    Math.abs((x-line.a[0])*line.nx+(y-line.a[1])*line.ny)<=line.width/2+1e-8;
}
function stripSupport(line) {
  const {data:d,win}=current;
  let centers=0;
  function gather(values) {
    let supported=0,height=0,first=0,high=0;
    return {
      add(i) {
        if (!Number.isFinite(values.p95[i])) return;
        supported++;height+=values.p95[i];first+=values.first[i];high+=values.over5[i];
      },
      describe() {
        if(!centers) return "No 3 m center inside this strip and activity.";
        return fraction(supported,centers)+" supported 3 m centers · Mean cell P95 "+
          fmt(height/supported,2," m")+" · First returns above 5 m "+fraction(high,first)+
          (first?" ("+pct(high,first)+")":"");
      }
    };
  }
  const primary=gather(d),second=current.second?gather(current.second.data):null;
  for (let i=0;i<d.cell.length;i++) {
    const col=d.cell[i]%win.width, row=Math.floor(d.cell[i]/win.width);
    if (!onStrip(line,col*3+1.5,row*3+1.5)) continue;
    centers++;
    primary.add(i);second?.add(i);
  }
  const a=(second?"Primary · ":"")+primary.describe(), b=second?"Second · "+second.describe():"";
  text("strip-cells",current.useSecond?b:a);
  $("other-strip").hidden=!second;
  text("other-strip",current.useSecond?a:b);
}
function drawLine(g,left,top,k,draft=false) {
  let {a,b,width}=sectionLine();
  const showDraft=draft && current.draft;
  if(showDraft) {
    if(!current.draft.length) return;
    a=current.draft[0];b=stateMap.pointer||a;
  }
  g.save();
  const x0=left+a[0]*k,y0=top+a[1]*k,x1=left+b[0]*k,y1=top+b[1]*k;
  const angle=Math.atan2(y1-y0,x1-x0);
  g.save();
  g.translate(x0,y0);g.rotate(angle);
  g.fillStyle="#f9cc5b59";g.fillRect(0,-width*k/2,Math.hypot(x1-x0,y1-y0),width*k);
  g.restore();
  g.beginPath();g.moveTo(x0,y0);g.lineTo(x1,y1);
  g.strokeStyle="#fffce1";g.lineWidth=2.8;g.stroke();
  g.strokeStyle="#932e23";g.lineWidth=1.5;g.setLineDash([5,3]);g.stroke();g.setLineDash([]);
  for(const [label,x,y] of [["A",x0,y0],["B",x1,y1]]) {
    if(label==="B" && showDraft && Math.hypot(x1-x0,y1-y0)<18) continue;
    g.fillStyle=showDraft?"#9a4724":"#873324";g.beginPath();g.arc(x,y,9,0,Math.PI*2);g.fill();
    g.fillStyle="white";g.textAlign="center";g.fillText(label,x,y+4);
  }
  g.restore();
}
function lineTools() {
  const custom=$("axis").value==="line", drafting=Boolean(current.draft);
  $("custom-line").disabled=!current.line;
  $("reverse-line").hidden=!custom;
  text("center-section",custom?"Reset shift":"Center on returns");
  text("draw-line",drafting?"Cancel drawing":"Draw A–B");
  $("draw-line").setAttribute("aria-pressed",String(drafting));
  $("line-tip").hidden=!drafting;
  if(drafting) {
    text("line-tip","Choose "+(current.draft.length?"B":"A")+" on the map. Click or use arrows and Enter. Shift moves ten cells. Escape cancels.");
  }
}
function startLine() {
  if(!current) return;
  current.draft=current.draft?null:[];
  $("slice-show").checked=true;
  lineTools();drawMap();
  if(current.draft) $("map").focus({preventScroll:true});
}
function drawEndpoint(x,y) {
  if(x<0 || y<0 || x>current.win.width*3 || y>current.win.height*3) {
    text("line-tip","Choose a location inside the survey window. Escape cancels.");
    return;
  }
  const pt=[x,y].map(n=>Math.round(n*100)/100);
  if(!current.draft.length) {
    current.draft.push(pt);lineTools();
  } else {
    const a=current.draft[0];
    if(Math.hypot(x-a[0],y-a[1])<1 || Math.hypot(pt[0]-a[0],pt[1]-a[1])<1) {
      text("line-tip","Place B at least one metre from A. Escape cancels.");
      return;
    }
    current.line=segment(a,pt,Number($("width").value));
    current.draft=null;$("custom-line").disabled=false;$("axis").value="line";
    recenter();
  }
}
function moveLine(x,y) {
  if(current.draft) {drawEndpoint(x,y);return;}
  const axis=$("axis").value;
  const at=axis==="x"?y:axis==="y"?x:
    (x-current.line.a[0])*current.line.nx+(y-current.line.a[1])*current.line.ny;
  $("offset").value=String(Math.round(at));
  drawSection();linkRecord();
}
function configureTransect() {
  on("draw-line","click",startLine);
  on("trace-map","click",()=>{if(!current?.draft) startLine();});
  on("reverse-line","click",()=>{
    if(!current?.line) return;
    const {a,b,width}=current.line,shift=-Number($("offset").value);
    current.line=segment(b,a,width);
    current.draft=null;
    updateOffset(false);$("offset").value=String(shift);
    drawMap();drawSection();linkRecord();
  });
  on("photo-transect","change",photoOverlay);
}

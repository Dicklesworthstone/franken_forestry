// An activity's vertical distance from the diagonal is its signed contrast.
// The two changes use the same date weights. Neither axis is weighted by acres.
function oppositeChange(row) {
  const f=row.flight;
  return Number.isFinite(f?.inside) && Number.isFinite(f.contrast) && f.inside*f.contrast<0;
}
function changeComponents(rows) {
  const supported=rows.filter(r=>Number.isFinite(r.flight?.contrast));
  const mean=key=>supported.length?supported.reduce((s,r)=>s+r.flight[key],0)/supported.length:null;
  return {total:rows.length,n:supported.length,inside:mean("inside"),outside:mean("outside"),
    contrast:mean("contrast"),opposite:supported.filter(oppositeChange).length};
}
function changeGeometry(rows) {
  const supported=rows.filter(r=>Number.isFinite(r.flight?.contrast));
  const size=Math.max(.1,Math.ceil(10*Math.max(0,...supported.flatMap(({flight:f})=>
    [Math.abs(f.inside),Math.abs(f.outside)])))/10);
  const scale=172/size;
  const points=supported.sort((a,b)=>a.flight.contrast-b.flight.contrast || a.id.localeCompare(b.id))
    .map(r=>({row:r,x:252+r.flight.outside*scale,y:200-r.flight.inside*scale}));
  return {points,size};
}
function closestChange(points,x,y) {
  let distance=Infinity,index=-1;
  for(const [i,p] of points.entries()) {
    const d=(x-p.x)**2+(y-p.y)**2;
    if(d<distance) {distance=d;index=i;}
  }
  return index;
}

let changeChart=null;
function paintChange() {
  const {points,size}=changeChart;
  const slider=$("change-which"),canvas=$("change-plot"),ctx=canvas.getContext("2d");
  const active=points[slider.valueAsNumber],row=active.row,f=row.flight;
  ctx.setTransform(2,0,0,2,0,0);
  ctx.fillStyle="#fffffc";ctx.fillRect(0,0,450,450);
  function line(x,y,u,v,color,w=1) {
    ctx.strokeStyle=color;ctx.lineWidth=w;
    ctx.beginPath();ctx.moveTo(x,y);ctx.lineTo(u,v);ctx.stroke();
  }
  ctx.fillStyle="#36574f";ctx.font="17px system-ui";
  for(let i=-2;i<=2;i++) {
    const x=252+86*i,y=200-86*i,shade=i?"#d7e1dc":"#83a59b";
    line(x,28,x,372,shade);line(80,y,424,y,shade);
    const label=fmt(i*size/2,2);
    ctx.textAlign="right";ctx.fillText(label,71,y+5);
    ctx.textAlign="center";ctx.fillText(label,x,398);
  }
  ctx.font="600 18px system-ui";ctx.fillText("Nearby change",252,432);
  ctx.save();ctx.translate(17,200);ctx.rotate(-Math.PI/2);ctx.fillText("Interior change",0,0);ctx.restore();
  ctx.setLineDash([7,5]);line(80,372,424,28,"#456457",2);ctx.setLineDash([]);
  for(const {row,x,y} of points) {
    ctx.beginPath();
    if(oppositeChange(row)) {
      ctx.fillStyle="#c86020cc";
      ctx.moveTo(x,y-4);ctx.lineTo(x+4,y);ctx.lineTo(x,y+4);ctx.lineTo(x-4,y);
    } else {
      ctx.fillStyle="#10645391";ctx.arc(x,y,3,0,2*Math.PI);
    }
    ctx.fill();
  }
  const {x,y}=active;
  line(x,y,x,200-(x-252),"#fffffc",5);line(x,y,x,200-(x-252),"#102d30",2);
  ctx.beginPath();
  if(oppositeChange(row)) {
    ctx.moveTo(x,y-9);ctx.lineTo(x+9,y);ctx.lineTo(x,y+9);ctx.lineTo(x-9,y);ctx.closePath();
  } else ctx.arc(x,y,7,0,2*Math.PI);
  ctx.lineWidth=3;
  ctx.fillStyle=oppositeChange(row)?"#da6c24":"#147c65";ctx.fill();
  ctx.strokeStyle="#fffffc";ctx.stroke();ctx.lineWidth=1.5;ctx.strokeStyle="#102d30";ctx.stroke();
  const label=fraction(slider.valueAsNumber+1,points.length)+" · "+row.id;
  text("change-key",label);
  text("change-who",row.activity+" · "+row.district+" · "+row.completed);
  slider.setAttribute("aria-valuetext",label+", interior "+signedIndex(f.inside)+
    ", nearby "+signedIndex(f.outside)+", contrast "+signedIndex(f.contrast));
  pairs("change-reading",[["Interior",signedIndex(f.inside)],["Nearby",signedIndex(f.outside)],
    ["Contrast",signedIndex(f.contrast)],["Date pairs",fmt(f.matched)],["Weight",fmt(f.weight)]]);
}
function updateChangePlot() {
  const panel=$("change-points"),slider=$("change-which");
  changeChart=null;
  panel.hidden=true;
  if($("outcome").value!=="event") return;
  const stats=changeComponents(matches);
  if(!stats.n) return;
  panel.hidden=false;
  text("change-means","Mean change inside "+signedIndex(stats.inside)+", nearby "+signedIndex(stats.outside)+
    ". Mean contrast "+signedIndex(stats.contrast)+".");
  text("change-count","Opposite signs in "+fraction(stats.opposite,stats.n));
  changeChart=changeGeometry(matches);
  const {points}=changeChart;
  slider.max=String(points.length-1);
  const chosen=points.findIndex(p=>p.row.id===selection);
  slider.value=String(chosen<0?Math.floor(points.length/2):chosen);
  paintChange();
}
function configureChangePlot() {
  on("change-which","input",()=>{if(changeChart) paintChange();});
  on("change-plot","click",e=>{
    if(!changeChart) return;
    const box=e.currentTarget.getBoundingClientRect();
    $("change-which").value=String(closestChange(changeChart.points,
      450*(e.clientX-box.left)/box.width,450*(e.clientY-box.top)/box.height));
    paintChange();
  });
  on("change-open","click",async()=>{
    if(!changeChart) return;
    const {id}=changeChart.points[$("change-which").valueAsNumber].row;
    $("selection-panel").close();closeFinder();
    await select(id);
    if(current?.row.id!==id) return;
    openPhotos();$("aerial-title").focus({preventScroll:true});$("aerial").scrollIntoView();
  });
}

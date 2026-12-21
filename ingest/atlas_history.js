// Fixed cell membership across years. Skip masked observations in both denominators.
function timeSeries() {
  const {meta, data:d} = current;
  const zone = $("zone").value, code = Number($("signal").value);
  const indices = [], near = [];
  for (let i=0;i<d.annual.length/41;i++) {
    if (i>=meta.ninside) near.push(i);
    else if (zone === "footprint" || (zone === "interior" ? d.interior[i] : d.multiplicity[i]===1))
      indices.push(i);
  }
  function measure(group,k) {
    let n=0, hit=0, repeat=0, paired=0, observedBefore=0;
    for (const i of group) {
      const t=i*41+k, c=d.annual[t];
      if (!supported(c)) continue;
      n++;
      if (k && supported(d.annual[t-1])) paired++;
      if (c !== code) continue;
      hit++;
      if (k && d.annual[t-1] === code) repeat++;
      for (let y=i*41;y<t;y++) if (d.annual[y]===code) {observedBefore++; break;}
    }
    return {n,hit,repeat,paired,observedBefore};
  }
  return years.map((year,k) => ({year, local:measure(indices,k), near:measure(near,k)}));
}
function drawHistory() {
  const {survey,event,second} = current;
  const s = Number(survey.start.slice(0,4)), e = Number(survey.end.slice(0,4));
  const other=second?.r;
  const s2=other && Number(other.second_start.slice(0,4)), e2=other && Number(other.second_end.slice(0,4));
  const completed = Number(event.completed.slice(0,4));
  const selected = Number($("year").value);
  const metric = classLabels[Number($("signal").value)];
  const chart = $("series"), ticks = $("ticks");
  const period=(a,b)=>a===b?String(a):a+"–"+b;
  const items = [[metric,"#106453"],["Nearby share","#b15a2e"],
    [(second?"Primary ":"Survey ")+period(s,e),"#537bb1"]];
  if(second) items.push(["Second "+period(s2,e2),"#77519a"]);
  items.push(["Completion "+completed,"#f1cdb6"]);
  if (current.timeline.some(t=>!t.local.n)) items.push(["No support",noValue]);
  $("history-legend").replaceChildren(legend(items));
  chart.replaceChildren();ticks.replaceChildren();
  for (const {year,local:a,near:b} of current.timeline) {
    const col=node("button");
    col.dataset.year=year;
    if (year>=s && year<=e) col.classList.add("survey");
    if (second && year>=s2 && year<=e2) col.classList.add("other-survey");
    if (year===completed) col.classList.add("complete");
    if (!a.n) col.classList.add("none");
    else {
      const bar=node("b");
      bar.style.height=(a.hit/a.n*100)+"%";
      col.append(bar);
    }
    if (b.n) {
      const line=node("i");
      line.style.bottom=100*b.hit/b.n+"%";
      col.append(line);
    }
    col.title=year+" · "+metric+" · "+fraction(a.hit,a.n)+" ("+pct(a.hit,a.n)+") · Nearby "+pct(b.hit,b.n)+
      (col.classList.contains("survey")?" · Primary survey "+survey.start+" to "+survey.end:"")+
      (col.classList.contains("other-survey")?" · Second survey "+other.second_start+" to "+other.second_end:"")+
      (year===completed?" · Completion "+event.completed:"");
    col.setAttribute("aria-label",col.title);
    col.setAttribute("aria-pressed",String(year===selected));
    col.tabIndex=year===selected?0:-1;
    col.addEventListener("click",()=>chooseYear(year));
    chart.append(col);
    if (year%5===0) {
      const tick=node("span",year,year%10===0?"minor":"");
      tick.style.gridColumn=year-1984;
      ticks.append(tick);
    }
  }
  table("annual",["Year",metric,"Share","Nearby","Share","Repeat vs prior year","Seen in any prior year"],
    current.timeline.map(({year,local:a,near:b},k)=>[year,fraction(a.hit,a.n),pct(a.hit,a.n),
      fraction(b.hit,b.n),pct(b.hit,b.n),k?fraction(a.repeat,a.paired):"—",
      k&&a.n?fmt(a.observedBefore):"—"]),selected-1985);
}
function chooseYear(year, focus=false) {
  if (!current) return;
  year=clamp(year,1985,2025);
  $("year").value=String(year);
  $("map-slider").value=String(year);
  text("map-date",year);
  $("earlier").disabled=year===1985;
  $("later").disabled=year===2025;
  const bars=$("series").children;
  const rows=$("annual").querySelectorAll("tbody tr");
  for (let i=0;i<bars.length;i++) {
    const chosen=year===years[i];
    bars[i].setAttribute("aria-pressed",String(chosen));
    bars[i].tabIndex=chosen?0:-1;
    rows[i].classList.toggle("mark",chosen);
  }
  if (focus) bars[year-1985].focus({preventScroll:true});
  const {local:a,near:b}=current.timeline[year-1985];
  const {history:h,meta,row}=current;
  const label=classLabels[Number($("signal").value)];
  const net=a.n && b.n ? fmt(100*(a.hit/a.n-b.hit/b.n),1," pp") : "—";
  metrics("annual-metrics",[
    [year+" · "+label,pct(a.hit,a.n),fraction(a.hit,a.n)],
    ["Nearby",pct(b.hit,b.n),fraction(b.hit,b.n)],
    ["Difference",net,"Percentage points"],
    ["Two years in a row",year===1985 ? "—" : pct(a.repeat,a.paired),
      year===1985 ? "No preceding map" : fraction(a.repeat,a.paired)+" paired"]
  ]);
  const notes=[];
  if (h.completion_in_series!=="True") notes.push("This activity ends in "+h.completed_year+
    ". The series stops in 2025. No completion-year measure is available.");
  if (!a.n) notes.push("No observed pixels in the chosen zone this year.");
  if (!b.n) notes.push("There are no supported comparison pixels this year.");
  if (a.n && year>1985 && a.hit) notes.push(fraction(a.observedBefore,a.hit)+
    " positive locations had this class in an earlier observed year.");
  notes.push(fraction(row.shared,meta.ninside)+" footprint locations also lie inside another activity.");
  notes.push("Nearby locations lie over 90 m and within 300 m, outside every recorded footprint. "+
    "This is a descriptive comparison. Annual classes alone cannot identify a second operation or its cause.");
  if (year===1985 || year===2025) notes.push("The first and last map years can overstate loss.");
  text("history-note",notes.join(" "));
  if (current.raster) {
    if ($("layer").value==="change") updateMap();
    else if (stateMap.pointer) inspect(...stateMap.pointer);
  }
  siteYear(year);
  linkRecord();
}
function configureHistory() {
  for (const y of years) option("year",String(y),String(y));
  on("year","change",()=>chooseYear(Number($("year").value)));
  on("map-slider","input",()=>chooseYear(Number($("map-slider").value)));
  on("series","keydown",e=>{
    if (!["ArrowLeft","ArrowRight","Home","End"].includes(e.key)) return;
    e.preventDefault();
    const y=Number($("year").value);
    chooseYear(e.key==="Home"?1985:e.key==="End"?2025:y+(e.key==="ArrowRight"?1:-1),true);
  });
  for (const [id,step] of [["earlier",-1],["later",1]]) on(id,"click",()=>chooseYear(Number($("year").value)+step));
  for (const id of ["zone","signal"]) on(id,"change",()=>{
    if (!current) return;
    current.timeline=timeSeries();drawHistory();chooseYear(Number($("year").value));
  });
  on("map-year","click",()=>{
    $("layer").value="change";
    updateMap(true);
    $("map").focus({preventScroll:true});
    $("views").scrollIntoView({block:"start"});
  });
}

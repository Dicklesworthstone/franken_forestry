// Ground is counted once per membership region. Observations and the
// distributions below always refer to recorded activities, not acres.
function selectedArea(rows,blocks) {
  const chosen=new Set(rows.map(r=>r.id));
  let distinct=0,repeated=0,assigned=0;
  for(const [area,members] of blocks) {
    let n=0;
    for(const id of members) if(chosen.has(id)) n++;
    if(n) distinct+=area;
    if(n>1) repeated+=area;
    assigned+=area*n;
  }
  const reported=rows.reduce((v,r)=>v+r.acres,0);
  const mapped=rows.reduce((v,r)=>v+r.area.mapped_ac,0);
  check(chosen.size===rows.length && Math.abs(mapped-assigned)<1e-6+mapped*1e-9,"Inconsistent selected ground");
  return {reported,mapped,distinct,repeated};
}

const outcomes={
  removal:["LCMS removal share","%",1,
    "Share of observed 30 m footprint centers classified as tree removal in the completion year. "+
    "A blank or an activity beyond 2025 cannot establish zero removal.",
    r=>r.observed?100*r.removal/r.observed:null],
  height:["Survey height"," m",2,
    "Median first-return P95 across supported 3 m centers in each activity. The survey can predate or follow the work.",
    r=>r.height],
  priorHeight:["P95 difference · before"," m",2,
    "Mean P95 in removal pixels minus other pixels. The entire survey precedes the completion year.",
    r=>r.survey_position==="before"?r.contrast[0]:null],
  laterHeight:["P95 difference · after"," m",2,
    "Mean P95 in removal pixels minus other pixels. The entire survey follows the completion year.",
    r=>r.survey_position==="after"?r.contrast[0]:null],
  priorCover:["Cover difference · before"," pp",2,
    "Share of first returns above 5 m in removal pixels minus other pixels, in percentage points. "+
    "Survey before the completion year.",
    r=>r.survey_position==="before"?r.contrast[1]:null],
  laterCover:["Cover difference · after"," pp",2,
    "Share of first returns above 5 m in removal pixels minus other pixels, in percentage points. "+
    "Survey after the completion year.",
    r=>r.survey_position==="after"?r.contrast[1]:null],
  event:["Aerial change across completion","",4,
    "Change in the digital image index inside minus change outside, matched on flight dates. "+
    "The main comparison uses a 15 m interior margin and excludes shared ground.",
    r=>r.flight?.contrast],
  prior:["Aerial change before completion","",4,
    "The same spatial comparison between the last two eligible campaigns before completion. Work may already have begun.",
    r=>r.flight?.prior],
  paired:["Aerial change across minus earlier","",4,
    "For each activity supported in both periods, subtract the earlier contrast from the one across completion. "+
    "Only those paired records enter the distribution.",
    r=>r.flight?.contrast!=null && r.flight.prior!=null?r.flight.contrast-r.flight.prior:null],
  shift:["Sensitivity to a 3 m image offset","",5,
    "Largest absolute change in the aerial contrast when the later lookup moves 3 m north, east, south or west. "+
    "Each activity uses one common set of dated centers for all positions.",
    r=>r.flight?.shift?.maximum],
  road:["In-state mapped road"," km",3,
    "One-way distance on the original state network, before rounding to metres. Both endpoint gaps are excluded.",
    r=>r.trips[0].reason==="ok"?r.trips[0].network_m/1000:null],
  gapShare:["In-state share in gaps","%",1,
    "The two straight gaps as a share of the in-state road distance plus the gaps. No road access is assumed.",
    r=>{const t=r.trips[0];return t.reason==="ok"?100*(t.origin_gap_m+t.mill_gap_m)/t.with_gaps_m:null;}],
  extra:["Extra distance to a substitute"," km",3,
    "Increase in mapped distance plus both straight gaps after removing the leading site and its neighbors. "+
    "Both choices use the same two-state ranking including gaps and must have a positive mapped segment.",
    r=>{const [,,a,b]=r.trips;return a.reason==="ok" && b.reason==="ok"?(b.with_gaps_m-a.with_gaps_m)/1000:null;}]
};

function rankedValue(sorted,q) {
  if(!sorted.length) return null;
  const pos=(sorted.length-1)*q,i=Math.floor(pos);
  return sorted[i]+(sorted[Math.ceil(pos)]-sorted[i])*(pos-i);
}
function activityStats(rows,measure) {
  const records=rows.map(r=>[measure(r),r.district]).filter(([x])=>Number.isFinite(x));
  records.sort(([x],[y])=>x-y);
  const n=records.length, districts=new Set(records.map(([,d])=>d));
  const result={total:rows.length,n,districts:districts.size};
  if(!n) return result;
  const mean=values=>values.reduce((v,[x])=>v+x,0)/values.length;
  const values=records.map(([x])=>x);
  const at=q=>rankedValue(values,q);
  const omitted=districts.size>1?Array.from(districts,d=>mean(records.filter(([,label])=>label!==d))):[];
  return {...result,low:at(.25),median:at(.5),high:at(.75),mean:mean(records),
    negative:records.filter(([x])=>x<0).length,zero:records.filter(([x])=>x===0).length,
    drop:omitted.length?[Math.min(...omitted),Math.max(...omitted)]:null};
}

function bySelectionGroup(rows,group,summary) {
  const grouped=new Map();
  for(const r of rows) {
    const name=group==="district"?r.district.replace(/ Ranger District$/,""):
      group==="year"?r.completed.slice(0,4):
      r.activity.startsWith("Stand Clearcut")?"Stand Clearcut":r.activity;
    if(!grouped.has(name)) grouped.set(name,[]);
    grouped.get(name).push(r);
  }
  const groups=Array.from(grouped,([label,members])=>({label,...summary(members)}));
  groups.sort((a,b)=>group==="year"?b.label.localeCompare(a.label):
    b.total-a.total || a.label.localeCompare(b.label));
  return [{label:"All selected",...summary(rows)},...groups];
}
function groupStats(rows,group,measure) {
  return bySelectionGroup(rows,group,members=>activityStats(members,measure));
}
function offsetGroups(rows,group) {
  return bySelectionGroup(rows,group,members=>{
    const common=members.filter(r=>Number.isFinite(r.flight?.shift?.maximum));
    const changes=common.map(r=>r.flight.shift.maximum).sort((a,b)=>a-b);
    return {total:members.length,main:members.filter(r=>Number.isFinite(r.flight?.contrast)).length,
      common:common.length,spansZero:common.filter(r=>r.flight.shift.spans).length,
      median:rankedValue(changes,.5),p95:rankedValue(changes,.95),max:changes.at(-1)??null};
  });
}

const flightRules={
  deep:"24 m interior instead of 15 m",
  far:"24–36 m exterior instead of 12–36 m",
  shared:"Include the shared interior",
  season:"Seasonal gap at most 60 days",
  prior:"Two earlier campaigns"
};
function ruleReading(row,rule) {
  const f=row.flight;
  if(!f) return {value:null,reason:"outside_selection"};
  return rule==="prior"?{value:f.prior,reason:f.prior_reason}:f.alternatives[rule];
}
function compareRules(rows,group,rule) {
  check(Object.hasOwn(flightRules,rule),"Unknown comparison rule");
  const paired=rows.map(row=>{
    const main=row.flight?.contrast,other=ruleReading(row,rule).value;
    const both=Number.isFinite(main) && Number.isFinite(other);
    return {activity:row.activity,district:row.district,completed:row.completed,
      main,other,base:both?main:null,alternative:both?other:null,delta:both?main-other:null};
  });
  return bySelectionGroup(paired,group,members=>{
    const count=key=>members.filter(r=>Number.isFinite(r[key])).length;
    const d=activityStats(members,r=>r.delta);
    const mean=key=>d.n?members.reduce((s,r)=>s+(r[key]??0),0)/d.n:null;
    return {total:d.total,main:count("main"),other:count("other"),both:d.n,
      mainMean:mean("base"),otherMean:mean("alternative"),
      difference:d.mean??null,medianDifference:d.median??null,omitDistrict:d.drop??null};
  });
}
function flightSummaryTable(id,columns,rows) {
  table(id,columns,rows);
  const container=$(id);
  for(const td of container.querySelectorAll("tbody td")) td.dataset.label=columns[td.cellIndex];
  container.scrollTop=0;
}
function drawOffsets() {
  const visible=$("outcome").value==="shift";
  $("offset-summary").hidden=!visible;
  if(!visible) return;
  const data=offsetGroups(matches,$("group-by").value),all=data[0];
  text("offset-result",all.common?fraction(all.spansZero,all.common)+
    " supported contrasts span zero. Largest change "+fmt(all.max,5)+".":"No common support for all five positions.");
  flightSummaryTable("offset-table",["Group","Main","Common","Span zero","Median","95th","Largest"],
    data.map(g=>[g.label,fmt(g.main),fmt(g.common),g.common?fmt(g.spansZero):"—",
      fmt(g.median,5),fmt(g.p95,5),fmt(g.max,5)]));
}
function drawRules() {
  const visible=$("outcome").value==="event";
  $("matched-rules").hidden=!visible;
  if(!visible) return;
  const data=compareRules(matches,$("group-by").value,$("other-rule").value),all=data[0];
  const value=n=>fmt(n,4);
  text("matched-result",all.both?"Both rules cover "+fraction(all.both,all.total)+" activities. "+
    "Main mean "+value(all.mainMean)+" · Alternative "+value(all.otherMean)+
    " · Main minus alternative "+value(all.difference):"No selected activity supports both rules.");
  const columns=["Group","Main","Alternative","Both","Main mean","Alt. mean","Difference"];
  flightSummaryTable("matched-table",columns,
    data.map(g=>[g.label,fmt(g.main),fmt(g.other),fmt(g.both),value(g.mainMean),value(g.otherMean),value(g.difference)]));
}
function drawSelection() {
  const metric=$("outcome").value,group=$("group-by").value;
  const [,units,digits,help,measure]=outcomes[metric];
  const format=x=>fmt(x,digits,units);
  const data=groupStats(matches,group,measure),eligible=data.filter(d=>d.n);
  const full=data[0];
  const {reported,mapped,distinct,repeated}=selectedArea(matches,catalog.blocks);
  const scope=choiceIDs.filter(id=>$(id).value).map(id=>$(id).selectedOptions[0].textContent);
  if($("query").value.trim()) scope.push("“"+$("query").value.trim()+"”");
  text("selection-scope",(catalog.sample || catalog.review?"Isolated test selection · ":"")+
    fraction(matches.length,catalog.rows.length)+" activities · "+
    (scope.length?scope.join(" · "):"All filters open"));
  metrics("land-summary",[
    ["Reported acres",fmt(reported,2),"Sum of record values"],
    ["Mapped acres",fmt(mapped,2),"Each record counted"],
    ["Distinct acres",fmt(distinct,2),"Each location once"],
    ["Repeated acres",fmt(repeated,2),pct(repeated,distinct)+" of distinct ground"]
  ]);
  text("outcome-help",help+" Each supported activity counts once. "+
    "Support is shown against all selected records in the group, including those outside the comparison period.");
  text("supported-summary",full.n?fraction(full.n,full.total)+" supported · "+
    fmt(full.districts)+(full.districts===1?" district":" districts"):"No support for this measure");
  drawRules();
  drawOffsets();
  updateChangePlot();
  const excluded=omissions(matches,metric);
  $("omissions").hidden=full.total===full.n;
  text("omission-count","Records without support ("+fmt(full.total-full.n)+")");
  table("omission-table",["First exclusion","Records"],excluded.map(([reason,n])=>[reason,fmt(n)]));
  const plot=$("selection-plot");
  plot.replaceChildren();
  const lo=Math.min(0,...eligible.map(g=>g.low)),hi=Math.max(0,...eligible.map(g=>g.high));
  const position=x=>(hi===lo?50:100*(x-lo)/(hi-lo))+"%";
  text("selection-range",eligible.length?"Scale "+format(lo)+" to "+format(hi)+
    ". Bar covers the middle half. Dot marks the median. Vertical line marks zero.":"");
  for(const g of data) {
    const row=node("div");
    const label=node("div",g.label);
    label.append(node("small",fraction(g.n,g.total)+" supported"));
    const track=node("div",null,"spread");
    track.setAttribute("aria-hidden","true");
    if(g.n) {
      const bar=node("i"),dot=node("b"),zero=node("span");
      zero.style.left=position(0);dot.style.left=position(g.median);
      bar.style.left=position(g.low);bar.style.right="calc(100% - "+position(g.high)+")";
      track.append(zero,bar,dot);
    }
    row.append(label,track,node("strong",g.n?format(g.median):"—"));
    plot.append(row);
  }
  table("selection-table",["Group","Support","Mean","25th","Median","75th","Negative","Zero","Districts","Omit one district"],
    data.map(g=>[g.label,fraction(g.n,g.total),format(g.mean),format(g.low),format(g.median),format(g.high),
      fmt(g.negative),fmt(g.zero),fmt(g.districts),g.drop?g.drop.map(format).join(" to "):"—"]));
}
function configureSelection() {
  configureChangePlot();
  for(const [key,label] of Object.entries(flightRules)) option("other-rule",label,key);
  on("other-rule","change",drawRules);
  for(const [key,[label]] of Object.entries(outcomes)) {
    if(["event","prior","paired","shift"].includes(key) && !catalog.aerial) continue;
    if(key==="shift" && !catalog.aerial.alignment) continue;
    option("outcome",label,key);
  }
  on("selection-open","click",()=>{
    if(!matches.length) return;
    drawSelection();
    $("selection-panel").showModal();
    $("selection-panel").scrollTop=0;
  });
  on("outcome","change",drawSelection);
  on("group-by","change",drawSelection);
  on("selection-close","click",()=>$("selection-panel").close());
}

const groupKey = {
  outside_series:["Outside the annual series","#bebaaa"],
  same_year:["Survey overlaps this period","#c9b89f"],
  partial_unit:["Partial survey footprint","#cea696"],
  edge:["Within 15 m of an edge","#ded9c9"],
  shared:["In another activity","#8c6387"],
  sparse:["Fewer than 80 supported cells","#b0bfbd"],
  missing_gap:["Unknown intervening year","#929997"],
  disturbed_gap:["Removal or fire in the gap","#706683"],
  missing_class:["Missing annual class","#807a76"],
  removal:["Tree removal","#bc4925"],
  other:["Other observed classes","#167266"]
};
const contrastMethods=["primary","all_centers","any_gap","full_unit","terrain","three_years"];
const contrastReasons={
  outside_series:"The required annual observations extend beyond 2025.",
  same_year:"The survey shares a calendar year with the comparison period.",
  partial_unit:"The selected survey footprint covers only part of this activity.",
  limited_pixels:"At least five eligible pixels are needed on each side.",
  limited_pairs:"Fewer than five pairs remain in common terrain groups."
};
const measures=[
  ["height_m","Mean cell P95","m","m"],["cover_pp","Cover over 5 m","%","pp"],
  ["terrain_m","Ground","m","m"],["slope_pp","Slope","%","pp"]
];
function validateContrast(meta,d,row) {
  const {variants,flags,bins}=meta.structure;
  check(flags.join("|")===Object.keys(groupKey).join("|") && variants.length===6 &&
    variants[0].reason===row.comparison && variants[0].survey_position===row.survey_position &&
    variants[0].difference_height_m===row.contrast[0] && variants[0].difference_cover_pp===row.contrast[1] &&
    meta.ninside===row.area.centers_30m,"Different comparison series");
  variants.forEach((test,j)=>{
    const radius=Number(contrastMethods[j]==="three_years"), year=Number(row.completed.slice(0,4));
    const phase=Number(meta.acquisition.end.slice(0,4))<year-radius?"before":
      Number(meta.acquisition.start.slice(0,4))>year+radius?"after":"overlap";
    check(test.activity_cn===row.id && test.method===contrastMethods[j] && test.centers===meta.ninside &&
      test.completed===row.completed && test.survey===row.survey && test.survey_position===phase &&
      test.start_year===year-radius && test.end_year===year+radius &&
      (test.reason==="ok" || Object.hasOwn(contrastReasons,test.reason)), "Wrong comparison");
    const tally=new Uint32Array(flags.length);
    for(let i=0;i<meta.ninside;i++) {
      const code=d.screen[6*i+j];
      check(code<flags.length,"Unknown comparison group");
      tally[code]++;
    }
    check(flags.every((f,i)=>test[f]===tally[i]),"Different comparison groups");
    if (test.method==="terrain") {
      check(bins.length===test.terrain_bins && bins.every(b=>b.activity_cn===row.id &&
        b.weight===Math.min(b.removal,b.other)) && bins.filter(b=>b.weight).length===test.common_bins &&
        ["removal","other","weight"].every(k=>bins.reduce((n,b)=>n+b[k],0)===
          test[k==="weight"?"lesser_count":k]),"Different terrain groups");
    } else check(test.lesser_count===Math.min(test.removal,test.other),"Wrong comparison weight");
    check((test.reason==="ok")===(test.lesser_count>=5),"Insufficient comparison support");
    for(const [key] of measures) {
      const delta=test["difference_"+key];
      check(test.reason==="ok" ? [delta,test["removal_"+key],test["other_"+key]].every(Number.isFinite) &&
        Math.abs(test["removal_"+key]-test["other_"+key]-delta)<1e-9 : delta===null, "Wrong contrast");
    }
  });
}
function comparisonRaster(g, box, pad) {
  const {data:d,meta}=current;
  const j=Number($("variant").value);
  const {variants,flags}=meta.structure;
  for(let i=0;i<meta.ninside;i++) {
    g.fillStyle=groupKey[flags[d.screen[6*i+j]]][1];
    g.fillRect(pad+d.native[2*i],pad+d.native[2*i+1],1,1);
  }
  const test=variants[j];
  box.append(legend(flags.filter(f=>test[f]).reverse().map(f=>[groupKey[f][0]+" · "+fmt(test[f]),groupKey[f][1]])));
  text("map-help",$("variant").selectedOptions[0].textContent+" · Select a 30 m pixel to see the reason for its group."+
       (j===4?" Colored groups show candidates before terrain matching.":""));
}
function showContrast() {
  const {structure:{variants,bins,flags},summary:s}=current.meta;
  const i=Number($("variant").value), test=variants[i], ok=test.reason==="ok";
  const before=test.survey_position==="before", matched=test.method==="terrain";
  const years=test.start_year===test.end_year?String(test.start_year):test.start_year+"–"+test.end_year;
  const note=$("comparison-note");
  const when=s.survey_start+" to "+s.survey_end;
  note.replaceChildren(node("strong","Survey "+when+" · LCMS "+years),
    node("p",ok?(before?"These measurements predate the satellite signal.":
      "The survey came later. Intervening growth and other work can affect the result.")+
      " Each difference compares the mean for removal pixels with the mean for other observed pixels in the same polygon. Negative values mean lower measurements in the removal group.":
      "No comparable difference. "+contrastReasons[test.reason]));
  const plot=$("contrast-plot");
  plot.replaceChildren();
  if (ok) {
    for (const [field,label,unit,deltaUnit] of measures) {
      const delta=test["difference_"+field];
      const item=node("div");
      item.append(node("span",label),node("strong",(delta>0?"+":"")+fmt(delta,2," "+deltaUnit)));
      for (const [key,textLabel] of [["removal","Removal"],["other","Other"]]) {
        const line=node("small");
        line.append(node("i",null,key),document.createTextNode(textLabel+" "+fmt(test[key+"_"+field],2,(unit==="%"?"":" ")+unit)));
        item.append(line);
      }
      plot.append(item);
    }
  }
  text("comparison-tally",fmt(test.removal)+" removal · "+fmt(test.other)+" other · "+
       fmt(test.centers-test.removal-test.other)+" excluded"+(matched?
        " · "+fmt(test.lesser_count)+" matched pairs across "+fmt(test.common_bins)+" bins":""));
  const condition=[
    "Exclude edge and shared cells. Require observed intervening years without removal or wildfire.",
    "Include edge and shared cells. Retain the gap check.",
    "Allow any intervening years, including unobserved years.",
    "Also require a full survey footprint.",
    "Group elevation by 5 m and slope by 5 percentage points. Weight each common bin by its smaller count.",
    "Require three observed years centered on completion, with the survey outside all three. Any removal qualifies."
  ][i];
  text("comparison-rule",condition+
    " Require at least 80 of 100 supported 3 m cells per 30 m center. Cover and slope differences are in percentage points (pp). A single survey cannot measure the effect of the work.");
  pairs("decision-counts",flags.map(f=>[groupKey[f][0],fmt(test[f])]));
  $("terrain-matches").hidden=!matched || !bins.length;
  if(matched && bins.length) table("terrain-matches",["Elevation ≥ m","Slope ≥ %","Removal","Other","Pair weight","P95 removal · m","P95 other · m"],
    bins.map(b=>[b.elevation_lower_m,b.slope_lower_pct,b.removal,b.other,b.weight,fmt(b.removal_height_m,2),fmt(b.other_height_m,2)]));
  else $("terrain-matches").replaceChildren();
}
function areaNumber(n) {return n>0 && n<.005?"<0.005 ac":fmt(n,2," ac");}
function showArea() {
  const {area:a,acres,completed}=current.row;
  const max=Math.max(a.planned_ac,acres,a.mapped_ac);
  const bars=$("area-bars");
  bars.replaceChildren();
  for (const [label,value,key] of [["Planned",a.planned_ac,"plan"],["Reported",acres,"report"],["Mapped",a.mapped_ac,"shape"]]) {
    const line=node("div"),outer=node("div"),mark=node("i",null,key);
    mark.style.width=100*value/max+"%";
    outer.append(mark);
    line.append(node("span",label),outer,node("strong",areaNumber(value)));
    bars.append(line);
  }
  const delta=a.mapped_ac-acres;
  const reason=areaNumber(Math.abs(delta))+(delta<0?" smaller":" larger");
  const gap=100*Math.abs(a.mapped_over_reported-1);
  text("area-result",delta===0?"The two areas agree.":"The mapped footprint is "+reason+
    " than reported ("+(gap<.01?"<0.01%":fmt(gap,2,"%"))+").");
  $("area-warning").hidden=gap<=10;
  text("area-warning","Check area · Mapped footprint "+reason+" than reported. Review source fields ↓");
  text("area-size",areaNumber(a.mapped_ac));
  $("overlap-bar").firstElementChild.style.width=clamp(100*a.exclusive_ac/a.mapped_ac,0,100)+"%";
  pairs("area-totals",[["Only this activity",areaNumber(a.exclusive_ac)],["In other records too",areaNumber(a.shared_ac)]]);
  text("overlap-note",a.links.length?"Shared with earlier records "+areaNumber(a.shared_earlier_ac)+
    ", same-day "+areaNumber(a.shared_same_day_ac)+", later "+areaNumber(a.shared_later_ac)+
    ". The same ground can be in more than one group.":"No positive overlap with another polygon in this study.");
  text("related","Reporting unit · "+fmt(a.unit_records)+" "+(a.unit_records===1?"record":"records")+" →");
  pairs("area-fields",[["FACTS activity code",a.activity_code],["Method",a.method||"Unspecified"],
    ["Planned",a.planned],["Completed",completed+" · FY "+a.fy_completed],
    ["Activity unit",a.activity_unit_cn],["FACTS ID",a.facts_id],["Layer / object",a.layer+" / "+a.objectid]]);
  pairs("area-grids",[["Parts / holes",fmt(a.parts)+" / "+fmt(a.holes)],
    ["1 m · "+fmt(a.centers_1m)+" centers",areaNumber(a.grid_1m_ac)],
    ["3 m images · "+fmt(a.centers_3m)+" centers",areaNumber(a.grid_3m_ac)],
    ["3 m survey · "+fmt(current.s.centers)+" centers",areaNumber(current.s.centers*9/4046.8564224)],
    ["30 m · "+fmt(a.centers_30m)+" centers",areaNumber(a.grid_30m_ac)],
    ["15 m inset · images",fmt(a.aerial_interior)+" centers"],
    ["15 m inset · survey",fmt(current.s.core_centers)+" centers"]]);
  const changes=$("grid-differences"),n=a.edits.length;
  changes.hidden=!n;
  changes.open=false;
  text("grid-title","Grid boundary differences · "+fmt(n));
  if(n) table("grid-changes",["Layer","Easting · m","Northing · m","Included only in","Source of difference"],
    a.edits.map(e=>[e.layer==="footprint"?"Footprint":"15 m inset",fmt(e.e,1),fmt(e.n,1),
      e.only==="survey"?"Survey":"Images",{arc:"Arc detail",projection:"Projection",interaction:"Both"}[e.factor]]));
  else $("grid-changes").replaceChildren();
  $("overlap-list").hidden=!a.links.length;
  text("overlap-title","Overlapping records · "+fmt(a.links.length));
  const list=$("overlap-links");
  list.replaceChildren();
  for (const [key,ac] of a.links) {
    const peer=byID.get(key);
    const line=node("div");
    if (peer) {
      const link=node("a",peer.completed+" · "+peer.activity+" · "+key);
      link.href="#id="+key;
      line.append(link);
    } else line.append(node("span","Outside test selection · "+key));
    line.append(node("strong",areaNumber(ac)));
    list.append(line);
  }
}
function configureComparison() {
  on("variant","change",()=>{
    if(!current) return;
    showContrast();
    if ($("layer").value==="groups") updateMap();
  });
  on("map-groups","click",()=>{
    $("layer").value="groups";$("core").checked=false;
    updateMap(true);$("views").scrollIntoView();
  });
  on("related","click",()=>{
    if (!current) return;
    for(const id of choiceIDs) $(id).value="";
    $("query").value="unit="+current.row.area.activity_unit_cn;
    filterList();
    if(getComputedStyle($("browse")).display!=="none" && !$("finder").classList.contains("open")) $("browse").click();
    $("query").focus();
    $("query").scrollIntoView({block:"nearest"});
  });
  on("overlap-links","click",e=>{
    if(e.target.closest("a")) $("main").scrollIntoView();
  });
}

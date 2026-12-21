// Public FIA estimates and layer availability describe a reporting area.
// No join to a treatment, private holding or inventory plot is involved.
const usMeasures={all_acres:"Timberland · ac",all_volume_ft3:"Stock · ft³",
  all_growth_ft3_yr:"Net growth · ft³/yr",all_removals_ft3_yr:"Removals · ft³/yr"};
const usGrids={treemap_type_pixels:"TreeMap type",treemap_height_pixels:"TreeMap height",
  treemap_volume_pixels:"TreeMap volume",ownership_pixels:"Modeled ownership",
  lcms_2023_pixels:"LCMS 2023",lcms_2024_pixels:"LCMS 2024",lcms_2025_pixels:"LCMS 2025"};
const usGroups={all:"All areas",both:"Both tests",layers:"Layers only",precision:"Precision only",neither:"Neither"};

function nationalArea(row,limit) {
  const number=k=>row[k]===""?null:Number(row[k]);
  const measures=Object.fromEntries(Object.keys(usMeasures).map(k=>{
    const estimate=number(k),sePct=number(k+"_se_pct"),plots=number(k+"_plots");
    const meets=Number.isFinite(estimate) && Number.isFinite(sePct) && sePct>=0 && sePct<=limit;
    return [k,{estimate,sePct,plots,meets}];
  }));
  const precision=Object.values(measures).every(m=>m.meets);
  const pixels=Object.fromEntries(Object.keys(usGrids).map(k=>[k,number(k)]));
  const lidar={hits:number("wesm_lidar_nodes"),nodes:number("wesm_nodes"),latestYear:number("wesm_latest_collection_year")};
  const road={km:number("in_state_network_km"),originGapKm:number("origin_gap_km"),millGapKm:number("mill_gap_km")};
  const layers=Object.values(pixels).every(n=>n>0) && lidar.hits>0 && road.km>0;
  const group=layers?(precision?"both":"layers"):(precision?"precision":"neither");
  return {fips:row.fia_fips,state:row.state,county:row.county,evaluation:row.evaluation,
    boundary2024:row.matches_2024_code==="True",measures,pixels,lidar,road,layers,precision,group};
}

function nationalSelection(rows,{limit,state,search,group}) {
  const term=search.trim().toLowerCase();
  const list=rows.filter(r=>(!state || r.state===state) && (r.county+" "+r.fia_fips).toLowerCase().includes(term))
    .map(r=>nationalArea(r,limit))
    .sort((a,b)=>b.measures.all_acres.estimate-a.measures.all_acres.estimate || a.fips.localeCompare(b.fips));
  const groups=Object.fromEntries(Object.keys(usGroups).map(k=>[k,{areas:0,estimatedAcres:0}]));
  const meeting=Object.fromEntries(Object.keys(usMeasures).map(k=>[k,0]));
  for(const r of list) {
    for(const key of ["all",r.group]) {
      groups[key].areas++;
      groups[key].estimatedAcres+=r.measures.all_acres.estimate;
    }
    for(const [key,measure] of Object.entries(r.measures)) if(measure.meets) meeting[key]++;
  }
  return {groups,meeting,records:group==="all"?list:list.filter(r=>r.group===group)};
}

function nationalReport(c,filters,result) {
  return {...sourcePins(c),nationalSources:c.national.pins,filters,
    coverage:"Positive counts on all seven grids, a 3DEP footprint hit and a positive in-state mapped road distance in the same reporting area.",
    precision:"All four FIA estimates have relative sampling errors no higher than the selected limit, in percent.",
    scope:"Groups and measure counts use state and search. Records also use the selected group. Null means unavailable.",
    limits:"Area totals cannot identify stands, plots, ownership, actual harvest, road access or commercial acceptance.",
    ...result};
}

function showNationalArea(row) {
  for(const b of $("us-list").children) {
    const active=b.dataset.fips===row.fips;
    b.setAttribute("aria-current",String(active));b.tabIndex=active?0:-1;
  }
  text("us-name",row.county+", "+row.state);
  text("us-code",row.fips+" · FIA evaluation "+row.evaluation+" · "+usGroups[row.group]);
  $("us-unmapped").hidden=row.boundary2024;
  const readings=Object.entries(row.measures).map(([k,m])=>[
    usMeasures[k],fmt(m.estimate),fmt(m.sePct,2,"%"),fmt(m.plots)]);
  table("us-measures",["Measure","Estimate","SE","Plots"],readings);
  const body=$("us-measures").querySelector("tbody");
  Object.values(row.measures).forEach((m,i)=>{
    const cell=body.rows[i].cells[2];
    if(!m.meets) {
      cell.className="over-limit";
      cell.append(node("small",m.sePct===null?"Missing":"Above"));
    }
  });
  const absent=Object.keys(row.pixels).filter(k=>!(row.pixels[k]>0)).map(k=>usGrids[k]);
  const {road,lidar}=row;
  text("us-grid",absent.length?"No pixels for "+absent.join(", "):"Pixels on all seven grids");
  text("us-lidar",lidar.nodes===null?"No footprint sample":
    fraction(lidar.hits,lidar.nodes)+" grid points in a footprint"+(lidar.latestYear?" · latest "+lidar.latestYear:""));
  text("us-road",road.km>0?fmt(road.km,2," km mapped")+" · gaps of "+
    fmt(road.originGapKm,2," km")+" and "+fmt(road.millGapKm,2," km"):"No positive in-state road route");
}

function configureNational() {
  const rows=catalog.national.rows;
  for(const state of [...new Set(rows.map(r=>r.state))].sort()) option("us-state",state,state);
  let current,filters,selected="",group="all";
  function refresh() {
    filters={state:$("us-state").value,search:$("us-search").value.trim(),limit:Number($("us-limit").value),group};
    current=nationalSelection(rows,filters);
    const {groups,meeting,records}=current;
    for(const button of $("us-groups").children) {
      const key=button.dataset.group,stats=groups[key];
      button.setAttribute("aria-pressed",String(group===key));
      button.replaceChildren(node("span",usGroups[key]),node("strong",fmt(stats.areas)),
        node("small",fmt(stats.estimatedAcres,0," ac")));
    }
    text("us-summary",fmt(groups.both.areas+groups.layers.areas)+" with all layers · "+
      fmt(groups.both.areas+groups.precision.areas)+" within the "+filters.limit+"% limit on all four measures");
    text("us-meeting","Within the limit by measure · "+Object.entries(meeting).map(([k,n])=>
      usMeasures[k].split(" · ")[0]+" "+fmt(n)).join(" · "));
    text("us-count",usGroups[group]+" · "+fmt(records.length)+" in descending acreage");
    $("us-list").replaceChildren(...records.map(r=>{
      const b=node("button");
      b.dataset.fips=r.fips;b.id="us-area-"+r.fips;
      b.append(node("strong",r.county+", "+r.state),node("small",r.fips+" · "+fmt(r.measures.all_acres.estimate,0," ac")));
      b.addEventListener("click",()=>{selected=r.fips;showNationalArea(r);});
      return b;
    }));
    $("us-detail").hidden=!records.length;
    $("us-empty").hidden=!!records.length;
    $("save-national").disabled=!records.length;
    if(records.length) {
      const row=records.find(r=>r.fips===selected)||records[0];
      selected=row.fips;
      showNationalArea(row);
      const list=$("us-list"),active=list.querySelector('[aria-current="true"]');
      list.scrollTop=active.offsetTop-list.firstChild.offsetTop;
    } else selected="";
  }
  on("us-open","click",()=>{
    $("us-panel").showModal();refresh();$("us-panel").scrollTop=0;
  });
  on("us-close","click",()=>$("us-panel").close());
  on("us-list","keydown",e=>{
    const b=e.target,list=$("us-list");
    const next={ArrowUp:b.previousElementSibling,ArrowDown:b.nextElementSibling,
      Home:list.firstElementChild,End:list.lastElementChild};
    if(!Object.hasOwn(next,e.key)) return;
    e.preventDefault();
    if(next[e.key]) {next[e.key].focus();next[e.key].click();}
  });
  on("us-state","change",refresh);on("us-limit","change",refresh);on("us-search","input",refresh);
  for(const b of $("us-groups").children) b.addEventListener("click",()=>{group=b.dataset.group;refresh();});
  on("us-reset","click",()=>{
    $("us-state").value="";$("us-search").value="";$("us-limit").value="20";
    group="all";selected="";refresh();
  });
  on("save-national","click",()=>{
    if(current?.records.length) saveJSON("us-coverage-"+group+"-"+filters.limit+".json",nationalReport(catalog,filters,current));
  });
}

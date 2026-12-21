// Rankings can count the two straight gaps. The price never does.
const tripNames=["In-state","Two-state","Count gaps","Substitute"];
const tripRules=[
  "Shortest mapped segment to an in-state candidate. The original screen keeps distances to the nearest metre.",
  "Shortest mapped segment after joining the two states at identical road vertices. The endpoints stay fixed.",
  "Rank the same routes by mapped distance plus both straight gaps. Actual access can differ.",
  "Repeat the gap ranking without the leading site, any candidate within 1 km or any using the same road vertex."
];
const tripReasons={
  coincident:"Both endpoints meet the same road vertex. There is no positive mapped length to price.",
  no_origin:"No road vertex within 25 km of the activity reference.",
  unreachable:"No eligible candidate is connected on these roads."
};
const moneyTrip=new Intl.NumberFormat("en-US",{style:"currency",currency:"USD"});
const tripKm=m=>missing(m)?"—":fmt(m/1000,3);
const longGap=t=>t.reason==="ok" && t.mill_gap_m+t.origin_gap_m>=t.network_m;
const changesSite=(a,b)=>a.reason==="ok" && b.reason==="ok" && a.registry_id!==b.registry_id;
const tripsForRecord=()=>catalog.trips.records[current.row.id];
function roadCost(networkKm,rate,payload) {
  const value=2*networkKm/1.609344*rate/payload;
  return networkKm>0 && rate>0 && payload>0 && Number.isFinite(value) && value>0?value:null;
}
function selectedRoute(index=$("trip").selectedIndex) {
  if(!current) return null;
  const t=tripsForRecord()[index];
  if(t.reason!=="ok") return null;
  if(!index) return current.meta.geo.route;
  return {registry_id:t.registry_id,network_km:t.network_m/1000,
    origin_gap_km:t.origin_gap_m/1000,mill_gap_km:t.mill_gap_m/1000,
    line:catalog.trips.lines[t.path],candidate:catalog.trips.sites[t.registry_id]};
}
function cost() {
  if(!current) return;
  const rate=$("rate").valueAsNumber,payload=$("tons").valueAsNumber;
  const i=$("trip").selectedIndex,choices=tripsForRecord(),active=selectedRoute();
  const prices=choices.map((t,j)=>{
    const km=selectedRoute(j)?.network_km;
    return active?roadCost(km,rate,payload):null;
  });
  const amount=p=>p===null?"—":p<.005?"< $0.01":moneyTrip.format(p);
  text("cost",!active?"":prices[i]===null?"Enter a positive rate and payload for a scenario.":
    amount(prices[i])+" per short ton · mapped round trip only");
  table("trip-table",["Ranking","Candidate","Road km","Origin gap km","Mill gap km","Sum km","Road USD / short ton"],
    choices.map((t,j)=>[tripNames[j],t.registry_id?t.registry_id+" · "+t.destination_state:"Unavailable",
      t.reason==="ok"?tripKm(t.network_m):t.reason==="coincident"?"Same vertex":"—",tripKm(t.origin_gap_m),
      tripKm(t.mill_gap_m),tripKm(t.with_gaps_m),amount(prices[j])]),i);
}
function displayTrip() {
  if(!current) return;
  const i=$("trip").selectedIndex,choices=tripsForRecord(),t=choices[i],r=selectedRoute(i);
  $("scenario").hidden=!r;
  $("trip-bar").hidden=!r;
  $("trip-warning").classList.toggle("gap",longGap(t)||!r);
  text("trip-winner",t.registry_id?"EPA "+t.registry_id+" · "+t.destination_state:"No destination");
  text("trip-rule",tripRules[i]+" "+fmt(t.available)+" candidates with a distance."+
    (i===3?" "+fmt(t.excluded)+" excluded from the substitute search.":""));
  drawRoute();cost();
  if(!r) {
    text("access","Cost remains unknown.");
    text("trip-warning",tripReasons[t.reason]);
    text("trip-key","");
    return;
  }
  const values=[t.origin_gap_m,t.network_m,t.mill_gap_m],gaps=values[0]+values[2];
  Array.from($("trip-bar").children).forEach((el,j)=>{el.style.flex=String(values[j]);});
  text("trip-key",["Origin gap","Mapped road","Mill gap"].map((label,j)=>
    label+" "+tripKm(values[j])+" km").join(" · "));
  text("trip-warning",longGap(t)?"The two gaps equal or exceed the mapped road. A road-only price omits most of this span.":
    "Unmapped gaps account for "+pct(gaps,t.with_gaps_m)+" of the three distances combined.");
  const data=[["Mapped segment",tripKm(t.network_m)+" km"],["Unresolved origin gap",tripKm(t.origin_gap_m)+" km"],
    ["Unresolved mill gap",tripKm(t.mill_gap_m)+" km"]];
  const prev=choices[i-1];
  if(prev?.reason==="ok") {
    const delta=t.with_gaps_m-prev.with_gaps_m;
    data.push(["Sum vs. "+tripNames[i-1],(delta>=.5?"+":"")+tripKm(Math.abs(delta)<.5?0:delta)+" km"]);
  }
  pairs("access",data);
}
function showAccess() {
  const list=tripsForRecord(),original=current.meta.geo.route;
  check(list.length===4 && (list[0].reason==="ok")===!!original,"Different trip coverage");
  if(original) check(original.registry_id===list[0].registry_id &&
    ["network","origin_gap","mill_gap"].every(k=>Math.abs(1000*original[k+"_km"]-list[0][k+"_m"])<.500001),
    "Different in-state trip");
  for(const t of list) {
    if(t.reason!=="ok") {
      check(Object.hasOwn(tripReasons,t.reason) && t.path===null,"Unrecognized trip omission");
      continue;
    }
    check(catalog.trips.lines[t.path]?.length>=2 && catalog.trips.sites[t.registry_id]?.length===2 &&
      t.network_m>0 && t.origin_gap_m>=0 && t.mill_gap_m>=0 &&
      Math.abs(t.network_m+t.origin_gap_m+t.mill_gap_m-t.with_gaps_m)<1e-6,"Incomplete mapped trip");
  }
  const t=list[0];
  $("route-warning").hidden=!longGap(t);
  text("route-warning",longGap(t)?"Check road gaps · "+tripKm(t.origin_gap_m+t.mill_gap_m)+
    " km unresolved vs. "+tripKm(t.network_m)+" km of road ↓":"");
  $("trip").value="state";$("rate").value="";$("tons").value="";
  displayTrip();
}
function saveTrips() {
  if(!current) return;
  const t=current.row,rate=$("rate").valueAsNumber,payload=$("tons").valueAsNumber;
  const enabled=selectedRoute() && roadCost(selectedRoute().network_km,rate,payload)!==null;
  saveJSON("trips-"+t.id+".json",{
    format:"Timberland field atlas trip comparison",version:1,...sourcePins(catalog),
    activity:{id:t.id,state:t.state,district:t.district,reference:current.meta.geo.origin,packetSHA256:t.sha256},
    selected:$("trip").value,coordinates:"Longitude, latitude. Simplified mapped segments only.",
    basis:"One way in metres. Gaps are straight lines. Candidate acceptance and access unverified.",
    pricing:enabled?{usdPerTruckMile:rate,payloadShortTons:payload,
      formula:"2 * pricedNetworkKm / 1.609344 * rate / payload. No price for either gap."}:null,
    choices:tripsForRecord().map((x,i)=>{
      const r=selectedRoute(i);
      return {...x,method:$("trip").options[i].value,rule:tripRules[i],
        candidate:x.registry_id?catalog.trips.sites[x.registry_id]:null,line:r?.line??null,
        pricedNetworkKm:enabled && r?r.network_km:null,
        mappedUSDPerShortTon:enabled && r?roadCost(r.network_km,rate,payload):null};
    })
  });
}

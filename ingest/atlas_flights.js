// The index contains 3 m comparison zones. Each of its eight frames is on
// a 1 m lattice with the same extent. Pixel centers in both grids coincide
// only at offsets (1, 1) modulo three. An image date is a seamline label.
const photoMethods=["primary","deep","far","shared","season","prior"];
const photoYears={LA:[2010,2013,2015,2017,2019,2021,2023,2025],
  TX:[2010,2012,2014,2016,2018,2020,2022,2024]};
const photoReasons={
  no_before:"No completely dated campaign precedes completion.",
  no_after:"No completely dated campaign follows completion.",
  no_prior:"Fewer than two campaigns precede completion.",
  overlap:"The earlier flight ranges overlap.",
  too_long:"The interval exceeds the study limit.",
  empty_zone:"There is no usable interior or exterior comparison zone.",
  no_dated_sample:"One zone lacks observations with both flight dates.",
  insufficient_weight:"The combined weight of eligible date pairs is below 500."
};
const pairReasons={ok:"Included",dates:"Outside dates",season:"Over 60 days apart in season",
  interior:"Under 100 interior",exterior:"Under 100 exterior"};
const isoDay=day=>typeof day==="string" && /^\d{4}-\d\d-\d\d$/.test(day) &&
  Number.isFinite(Date.parse(day)) && new Date(day).toISOString().slice(0,10)===day;
const isPin=s=>typeof s==="string" && /^[a-f0-9]{64}$/.test(s);
const intensity=(red,nir)=>red+nir ? (nir-red)/(red+nir) : NaN;
const dateCode=(days,k)=>k===0?"No date polygon":k===254?"Undated":k===255?"Conflicting dates":days[k-1];
const isObserved=(mask,i)=>(mask[i>>3] & (128>>(i&7)))!==0;
function photoGroup(code,method) {
  if (code & (method==="far"?32:16)) return 2;
  if (method!=="shared" && (code & 2)) return 0;
  return code & (method==="deep"?8:4) ? 1 : 0;
}
function checkPhotoTest(test,strata,counts,series,j) {
  const v=photoMethods[j],ok=test.reason==="ok";
  const endpoints=[test.before,test.after].map(f=>series.findIndex(row=>row.feed===f));
  check(test.variant===v && (ok || Object.hasOwn(photoReasons,test.reason)) &&
    [test.before,test.after].every((f,i)=>f===null || endpoints[i]>=0) &&
    (endpoints.includes(-1) || endpoints[0]<endpoints[1]) &&
    test.interior===counts[v==="deep"?"deep":v==="shared"?"inclusive":"core"] &&
    test.exterior===counts[v==="far"?"far":"near"],"Different date pair or comparison zone");
  const values=["first_in","last_in","first_out","last_out","change_in","change_out","contrast"];
  check(values.every(k=>ok?Number.isFinite(test[k]):test[k]===null),"Unsupported photo estimate");
  if (test.strata===null) {
    check(!ok && !strata.length && test.weight===null && test.matched===null,"Unexpected date strata");
    return;
  }
  let total=0, included=0, ni=0, no=0;
  const seen=new Set();
  for(const s of strata) {
    const pair=s.first+"/"+s.last;
    check(!seen.has(pair) && isoDay(s.first) && isoDay(s.last) && Object.hasOwn(pairReasons,s.reason) &&
      s.weight===(s.reason==="ok"?Math.min(s.interior,s.exterior):0) &&
      (s.reason!=="ok" || s.weight>=100),"Invalid date stratum");
    total+=s.weight; included+=Number(s.weight>0);
    ni+=s.interior; no+=s.exterior;
    seen.add(pair);
  }
  check(test.strata===strata.length && total===test.weight && test.matched===included &&
    ni===test.dated_in && ni<=test.measured_in && test.measured_in<=test.interior &&
    no===test.dated_out && no<=test.measured_out && test.measured_out<=test.exterior &&
    ok===(total>=500),"Different matched observations");
  if (ok) {
    const close=(x,y)=>Math.abs(x-y)<1e-10;
    for (const k of values.slice(0,4)) {
      const sum=strata.reduce((n,s)=>n+(s.weight?s[k]*s.weight:0),0);
      check(close(test[k],sum/total),"Different weighted photo mean");
    }
    check(close(test.last_in-test.first_in,test.change_in) && close(test.last_out-test.first_out,test.change_out) &&
      close(test.change_in-test.change_out,test.contrast),"Different image comparison");
  }
}
// The two published masks use different Albers datums and arc resolutions.
// Reconcile location, layer and direction, including offsets that cancel in the totals.
function reconcileGrids(zones,{row,win,index,data}) {
  const {edits,centers_3m,aerial_interior}=row.area;
  check(zones.length===win.width*win.height && zones.length===index.length,"Different grid windows");
  const expected=new Map();
  for(const e of edits) {
    const k=e.cell,bit=e.layer==="footprint"?1:4;
    check(Number.isInteger(k) && k>=0 && k<zones.length &&
      e.e===win.left+3*(k%win.width)+1.5 && e.n===win.top-3*Math.floor(k/win.width)-1.5 &&
      ["footprint","interior"].includes(e.layer) && ["aerial","survey"].includes(e.only) &&
      !(expected.get(k)&bit) && Boolean(zones[k]&bit)===(e.only==="aerial"),"Invalid boundary difference");
    expected.set(k,(expected.get(k)||0)|bit);
  }
  const freq=new Uint32Array(256);
  for(let k=0;k<zones.length;k++) {
    const z=zones[k],mask=index[k]<0?0:1+4*data.core[index[k]];
    check(((z&5)^mask)===(expected.get(k)||0),"Unrecorded difference between survey and image masks");
    freq[z]++;
  }
  const f=keys=>keys.reduce((n,k)=>n+freq[k],0);
  const counts={core:f([5,13]),inclusive:f([5,7,13,15]),deep:freq[13],near:f([16,48]),far:freq[48]};
  check(f([0,1,3,5,7,13,15,16,48])===zones.length && counts.inclusive===aerial_interior &&
    counts.inclusive+freq[1]+freq[3]===centers_3m,"Invalid aerial zone or denominator");
  return counts;
}
async function flightIndex(encoded,record) {
  const {row,win}=record;
  const obj=await envelope(encoded,row.flight.sha256);
  const {id,calendar,series,contrasts,matches}=obj.meta;
  check(obj.meta.version===1 && id===row.id && calendar===catalog.aerial.calendar &&
    series.length===8 && contrasts.length===6 && matches.every(s=>photoMethods.includes(s.variant)),
    "Different flight study or activity");
  const {zones}=unpackArrays(obj,{zones:["|u1",win.height,win.width]});
  const counts=reconcileGrids(zones,record);
  series.forEach((s,i)=>{
    const dates=row.flight.days[i], year=photoYears[row.state][i];
    check(s.activity_cn===id && s.feed===(i===7?"current":String(year)) && s.campaign===year &&
      isPin(s.packet_sha256) && isPin(s.file.sha256) && s.centers===row.area.centers_1m &&
      s.valid===s.dated+s.undated+s.conflicting+s.unmapped && s.valid<=s.centers && s.valid>=s.ratio_points &&
      (s.ratio_points?Number.isFinite(s.mean_ratio) && Math.abs(s.mean_ratio)<=1:s.mean_ratio===null) &&
      (!s.days || (dates[s.first] && dates[s.last] && s.first<=s.last)) &&
      Object.values(dates).reduce((x,y)=>x+y,0)===s.centers,"Wrong campaign or photo support");
  });
  contrasts.forEach((t,j)=>checkPhotoTest(t,matches.filter(s=>s.variant===t.variant),counts,series,j));
  check(contrasts[0].reason===row.flight.reason && contrasts[0].contrast===row.flight.contrast &&
    contrasts[0].change_in===row.flight.inside && contrasts[0].change_out===row.flight.outside &&
    contrasts[0].matched===row.flight.matched && contrasts[0].weight===row.flight.weight &&
    contrasts.at(-1).contrast===row.flight.prior && contrasts.at(-1).reason===row.flight.prior_reason,
    "Different primary aerial contrast");
  for(const t of contrasts.slice(1,-1)) {
    const other=row.flight.alternatives[t.variant];
    check(other.reason===t.reason && other.value===t.contrast,"Different aerial sensitivity result");
  }
  const d=row.flight.shift;
  if(catalog.aerial.alignment) {
    const w=contrasts[0].weight;
    check(d && (w===null?d.weight===null && d.reason===contrasts[0].reason:
      Number.isInteger(d.weight) && d.weight>=0 && d.weight<=w) &&
      (d.reason==="ok")===(d.weight>=500),"Different displacement support");
    if(d.reason==="ok") {
      check(d.values.length===5 && d.values.every(v=>Number.isFinite(v) && Math.abs(v)<4.00000000001) &&
        d.maximum===Math.max(...d.values.map(x=>Math.abs(x-d.values[0]))) &&
        d.spans===(Math.min(...d.values)<0 && Math.max(...d.values)>0),"Different displacement test");
    } else check(Object.hasOwn(photoReasons,d.reason) && d.values===null && d.maximum===null &&
      d.spans===null,"Unsupported displacement estimate");
  }
  return {series,contrasts,matches,zones};
}
async function flightFrame(encoded,record,info) {
  const {row,win}=record;
  const obj=await envelope(encoded,info.packet_sha256), meta=obj.meta;
  const {dates:days,feed}=meta, w=win.width*3, h=win.height*3, size=w*h;
  check(meta.version===1 && meta.id===row.id && feed===info.feed && meta.state===row.state &&
    meta.calendar===catalog.aerial.calendar && meta.calendar_item===feed+"/"+row.state &&
    ["width","height","left","top","col","row"].every(k=>meta.window[k]===win[k]) &&
    days.length<254 && days.every((d,i)=>isoDay(d) && (!i || days[i-1]<d)),"Different aerial acquisition or grid");
  const {delta:bands,valid,dates}=unpackArrays(obj,{
    delta:["|u1",4,h,w],valid:["|u1",Math.ceil(size/8)],dates:["|u1",h,w]
  });
  for(let k=size;k<8*valid.length;k++) check(!isObserved(valid,k),"Extra aerial mask bits");
  const frequencies=new Uint32Array(256);
  for(let k=0;k<size;k++) {
    check(dates[k]<=days.length || dates[k]>=254,"Unknown flight date code");
    frequencies[dates[k]]++;
  }
  // The byte difference predictor restarts at the left edge of every band row.
  for(let start=0;start<bands.length;start+=w) {
    for(let k=start+1;k<start+w;k++) bands[k]+=bands[k-1];
  }
  const frame={w,h,size,meta,info,days,valid,dates,bands,frequencies};
  checkOverlapPixels(catalog,record,frame);
  return frame;
}
function photoPixel(frame,x,y) {
  const {w,h,size,days,valid,dates,bands}=frame;
  if(x<0 || y<0 || x>=w || y>=h) return null;
  const i=Math.floor(y)*w+Math.floor(x);
  const raw=[bands[i],bands[i+size],bands[i+size*2],bands[i+size*3]];
  const ok=isObserved(valid,i);
  return {ok,day:dateCode(days,dates[i]),bands:ok?raw:null,ratio:ok?intensity(raw[0],raw[3]):NaN};
}

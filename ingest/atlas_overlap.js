// The two activities can have different origins. Both bookmarks point to
// the same 1 m center. A missing center never stands for zero disagreement.
const requestNames={
  same_request:"Identical requests",
  same_ids_other_window:"Same image list in different windows",
  different_ids:"Different ordered image lists"
};
function overlapSeries(c,id,peer) {
  return c.repeated?.pairs[[id,peer].sort().join("-")];
}
function overlapSide(item,id,peer) {
  const at=id<peer?item.a:item.b;
  const color=id<peer?item.left:item.right;
  const bands=color.match(/../g).map(s=>parseInt(s,16));
  const href="#id="+id+"&year="+item.day.slice(0,4)+"&at="+at.join(",")+
    "&peer="+peer+"&flight="+item.campaign;
  return {at,color,bands,href};
}
function restoreOverlap(c,record,peer,campaign) {
  const {row,site}=record;
  const item=overlapSeries(c,row.id,peer)?.find(r=>String(r.campaign)===campaign);
  check(site && item?.compared && row.area.links.some(([k])=>k===peer) &&
    overlapSide(item,row.id,peer).at.every((v,i)=>v===site[i]),"Unknown shared image point");
  return {peer,item};
}
function checkOverlapPixels(c,record,frame) {
  if(!c.repeated) return;
  const {row,win}=record;
  for(const [peer] of row.area.links) {
    const item=overlapSeries(c,row.id,peer)?.find(r=>r.campaign===frame.info.campaign);
    check(item,"Missing shared image campaign");
    if(!item.compared) continue;
    const {at:[u,v],bands}=overlapSide(item,row.id,peer);
    const p=photoPixel(frame,u,v);
    check(win.left+u+.5===item.east && win.top-v-.5===item.north && p?.ok && p.day===item.day &&
      p.bands.every((b,i)=>b===bands[i]),"Different color, location or date at shared point");
  }
}
function showOverlap() {
  const {row,overlap}=current;
  const links=catalog.repeated?row.area.links:[];
  $("same-ground").hidden=$("photo-overlap").hidden=!links.length;
  $("shared-peer").replaceChildren();
  $("shared-years").replaceChildren();
  $("shared-example").replaceChildren();
  if(!links.length) return;
  for(const [key,ac] of links) {
    const other=byID.get(key);
    option("shared-peer",other.completed+" · "+other.activity+" · "+key+" · "+fmt(ac,3," ac"),key);
  }
  if(overlap) $("shared-peer").value=overlap.peer;
  chooseOverlap(overlap?.item.campaign);
}
function chooseOverlap(campaign) {
  const peer=$("shared-peer").value, id=current.row.id;
  const items=overlapSeries(catalog,id,peer);
  const {positions,positions_3m}=items[0];
  text("shared-count",positions?fmt(positions)+" shared 1 m centers · "+fmt(positions_3m)+" nested 3 m centers":
    "These polygons overlap, but their intersection contains no 1 m centers. No pixels can be compared.");
  const buttons=$("shared-years");
  buttons.replaceChildren();
  $("shared-example").replaceChildren();
  $("shared-study").hidden=!positions;
  if(!positions) return;
  const chosen=items.find(r=>r.campaign===campaign) || items.at(-1);
  for(const item of items) {
    const button=node("button");
    button.value=String(item.campaign);
    button.append(node("strong",item.campaign),
      node("small",item.compared?fmt(item.changed)+" differ":"No support"),
      node("small",item.compared===positions?"Full count":fmt(positions-item.compared)+" excluded"));
    button.addEventListener("click",()=>showOverlapExample(id,peer,item));
    buttons.append(button);
  }
  showOverlapExample(id,peer,chosen);
}
function showOverlapExample(id,peer,item) {
  for(const button of $("shared-years").children)
    button.setAttribute("aria-pressed",String(button.value===String(item.campaign)));
  const {compared,changed,ratios,changed_ratios,compared_3m,changed_3m}=item;
  const different=(n,d)=>d?fraction(n,d)+" differ":"No comparable centers";
  const box=$("shared-example");
  box.replaceChildren(node("strong",item.campaign+" · "+different(changed,compared)+" at 1 m"),
    node("div","3 m centers · "+different(changed_3m,compared_3m)+"  ·  Image index · "+
      (ratios?different(changed_ratios,ratios):"No defined pairs")),
    node("div","Missing image on either side "+fmt(item.missing_either)+" · Unknown date "+
      fmt(item.unknown_day)+" · Different dates "+fmt(item.different_day)));
  if(!compared) return;
  box.append(node("p","Largest band difference "+fmt(item.peak)+" · Largest index difference "+fmt(item.index,5)),
    node("strong",item.day+" · E "+fmt(item.east,1)+" · N "+fmt(item.north,1)+" m · EPSG 5070"),
    node("div",requestNames[item.request]+" at this point"));
  const panels=node("div",null,"views");
  for(const key of [id,peer]) {
    const side=overlapSide(item,key,key===id?peer:id);
    const card=node("a"),sample=node("i");
    card.href=side.href;
    sample.style.backgroundColor="#"+side.color.slice(0,6);
    card.append(sample,node("strong",key),node("span","R G B NIR · "+side.bands.join(" / ")),
      node("span","Open this point in "+(key===id?"this record":"the other record")+" ↑"));
    panels.append(card);
  }
  box.append(panels);
}
function showSharedSite(record) {
  const box=$("site-shared");
  box.replaceChildren();
  box.hidden=!record.overlap;
  if(!record.overlap) return;
  const {peer,item}=record.overlap;
  const other=node("a","Open the same point in "+peer+" →");
  other.href=overlapSide(item,peer,record.row.id).href;
  box.append(node("strong","Shared point · "+item.campaign+" campaign · "+item.day+" · "+record.row.id),other);
  const k=record.sheet.readings.findIndex(r=>r.campaign===item.campaign);
  $("site-grid").children[k].setAttribute("aria-current","true");
  $("site-title").focus({preventScroll:true});
  $("site").scrollIntoView();
}
function configureOverlap() {
  on("shared-peer","change",()=>chooseOverlap());
  on("photo-overlap","click",()=>{
    $("same-ground").open=true;
    $("shared-peer").focus({preventScroll:true});
    $("same-ground").scrollIntoView();
  });
}

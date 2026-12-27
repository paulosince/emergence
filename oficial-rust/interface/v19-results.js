(() => {
const data = {"263": {"uints": 64399, "routes": 310197, "branches": 522210, "reference": 30975, "reuse": [99.22, 99.67, 99.2, 98.04]}, "790": {"uints": 53754, "routes": 247040, "branches": 421008, "reference": 13623, "reuse": [99.84, 99.91, 99.8, 98.86]}};
const words = {
  pt:{
    kicker:"V19 · Ouvido esquerdo",title:"Transdução representacional",
    intro:"Como as primeiras malhas se formaram a partir das incidências da V18, sem meta de disparos.",
    tabs:"Disposição espacial",dims:["Volumétrica encurtada","Volumétrica"],facts:"Resultados agregados",
    labels:["Uints constituídas","Upros constituídas","Ramos constituídos"],
    reads:"Que parte da primeira malha voltou a ser usada?",
    denom:n=>`Das ${n} Upros que participaram de integrações na primeira Gymnopédie (Alciatore), quantas voltaram a participar pelo menos uma vez em cada gravação?`,
    tracks:["Gymnopédie · Baiocchi","Gymnopédie · Kolodin","Gymnopédie · Coleman","Chaconne · Goldstein"],
    limitTitle:"O que isso não mostra",
    limit:"O reuso alto inclui a Chaconne, que é outra obra. Os resultados são agregados por gravação: não mostram a sequência das chegadas nem permitem reconstruir a malha 3D em reprodução.",
    protocol:"Quatro interpretações da Gymnopédie nº 1, depois Chaconne. Cerca de 15 min de áudio submetido ao experimento, com pausas de 60 s. Duas disposições volumétricas executadas separadamente."
  },
  en:{
    kicker:"V19 · Left ear",title:"Representational transduction",
    intro:"How the first meshes formed from V18 incidences, without a firing-rate target.",
    tabs:"Spatial arrangement",dims:["Shortened volumetric","Volumetric"],facts:"Aggregate results",
    labels:["Uints formed","Upros formed","Branches formed"],
    reads:"How much of the first mesh was used again?",
    denom:n=>`Of the ${n} Upros that participated in integrations during the first Gymnopédie (Alciatore), how many participated at least once in each recording?`,
    tracks:["Gymnopédie · Baiocchi","Gymnopédie · Kolodin","Gymnopédie · Coleman","Chaconne · Goldstein"],
    limitTitle:"What this does not show",
    limit:"Reuse was also high for Chaconne, a different piece. Results are aggregated by recording: they neither show the order of arrivals nor reconstruct the mesh in 3D playback.",
    protocol:"Four interpretations of Gymnopédie No. 1, followed by Chaconne. About 15 minutes of audio were used, with 60-second pauses. Two volumetric arrangements ran separately."
  },
};
const el = id => document.getElementById("r7-"+id);
const tabs = [...el("tabs").querySelectorAll("button")];
let selected = "263";
function render(){
  const en=document.documentElement.lang==="en";
  const v=words[en?"en":"pt"], d=data[selected];
  const fmt=new Intl.NumberFormat(en?"en-GB":"pt-BR");
  const pct=new Intl.NumberFormat(en?"en-GB":"pt-BR",{style:"percent",minimumFractionDigits:2,maximumFractionDigits:2});
  for(const k of ["kicker","title","intro","reads","limit","protocol"]) el(k).textContent=v[k];
  el("limit-title").textContent=v.limitTitle;
  el("tabs").setAttribute("aria-label",v.tabs);
  el("facts").setAttribute("aria-label",v.facts);
  el("denom").textContent=v.denom(fmt.format(d.reference));
  tabs.forEach((b,i)=>{b.textContent=v.dims[i];b.setAttribute("aria-pressed",String(b.dataset.r7===selected));});
  el("facts").replaceChildren(...[d.uints,d.routes,d.branches].map((n,i)=>{
    const item=document.createElement("div"), value=document.createElement("strong"), label=document.createElement("span");
    value.textContent=fmt.format(n);label.textContent=v.labels[i];item.append(value,label);return item;
  }));
  el("rows").replaceChildren(...d.reuse.map((val,i)=>{
    const row=document.createElement("div"), name=document.createElement("span"), score=document.createElement("strong"), bar=document.createElement("span"), fill=document.createElement("i");
    row.className="v19-row";bar.className="v19-bar";bar.setAttribute("aria-hidden","true");fill.style.width=`${val}%`;
    name.textContent=v.tracks[i];score.textContent=pct.format(val/100);bar.append(fill);row.append(name,score,bar);return row;
  }));
}
tabs.forEach(b=>b.addEventListener("click",()=>{selected=b.dataset.r7;render();}));
new MutationObserver(render).observe(document.documentElement,{attributes:true,attributeFilter:["lang"]});
render();
})();

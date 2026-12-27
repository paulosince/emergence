// Presentation adapter. The V18 iframe still drives the clock, sound and canvas.
const $ = selector => document.querySelector(selector);
const legacy = $("#v18"), replay = $("#v20-cena");
const v20On=()=>document.body.dataset.experiment==="v20";
const viewer=()=>v20On()?replay:legacy;
const footer = $("#v18-controls");
const regions=$("#sdom-regions-switch");
const sheet = $("#v18-sheet");
const sheetContent = $("#v18-sheet-content");
const tabs = [...footer.querySelectorAll("[data-panel]")];
const seek = $("#v18-seek"), play = $("#v18-play"), back = $("#v18-back"), forward = $("#v18-forward");
const transport = [seek, play, back, forward, ...tabs];
const times = [...footer.querySelectorAll(".track-times span")];
const copy = {
  pt:{stimuli:"Estímulos", config:"Ajustes", legend:"Legendas", done:"Concluir", title:"Controles da visualização", loading:"Carregando V18…", loadError:"Não consegui carregar esse estímulo.", play:"Reproduzir", pause:"Pausar", rewind:"Voltar 2 segundos", forward:"Avançar 2 segundos", progress:"Posição no tempo", choice:"Escolher estímulo", works:"Obras", tests:"Bateria de testes", condition:"Condição", ear:"Ouvido", speed:"Velocidade", zoom:"Zoom", bands:"Incidências individuais", sound:"Som", gest:"Use dois dedos para dar zoom, arraste para explorar ou toque duas vezes para ver tudo.", soundError:"O navegador não iniciou o áudio. Pause e toque em Reproduzir novamente."},
  en:{stimuli:"Stimuli", config:"Settings", legend:"Legend", done:"Done", title:"Visualization controls", loading:"Loading V18…", loadError:"Unable to load this stimulus.", play:"Play", pause:"Pause", rewind:"Back 2 seconds", forward:"Forward 2 seconds", progress:"Playback position", choice:"Choose a stimulus", works:"Music", tests:"Test battery", condition:"Condition", ear:"Ear", speed:"Speed", zoom:"Zoom", bands:"Individual incidences", sound:"Sound", gest:"Pinch to zoom, drag to explore, or double-tap to reset the view.", soundError:"The browser did not start audio. Pause and tap Play again."}
};
const labels=()=>copy[document.documentElement.lang==="en"?"en":"pt"];
const v18=()=>v20On()?replay.contentWindow?.emergenceReplay:legacy.contentWindow?.emergenceV18;
const inner=selector=>viewer().contentDocument?.querySelector(selector);
const innerAll=selector=>[...(viewer().contentDocument?.querySelectorAll(selector)||[])];
const format=t=>`${Math.floor(t/60)}:${String(Math.floor(t%60)).padStart(2,"0")}`;
let panel=null, opener=null, pending=false, frame=0, timer=0, scrubbing=false;
const set=(el,value)=>{if(el.textContent!==value)el.textContent=value;};
function paintRegions(s){
  const legenda=document.querySelector(".adam-regions");
  legenda.hidden=regions.hidden=!s?.atlasAvailable;
  legenda.textContent=document.documentElement.lang==="en"?"Show Sdom regions":"Exibir regiões do Sdom";
  regions.disabled=!s?.atlasAvailable;
  if(s?.atlasAvailable)regions.setAttribute("aria-checked",String(s.atlasRegions));
}
function paintZoom(value){
  if(!v20On())return;
  const lang=document.documentElement.lang==="en"?"en":"pt-BR";
  const label=lang==="en"?"Zoom level":"Nível de zoom";
  const el=$("#sdom-zoom");
  el.setAttribute("aria-label",label);
  const valid=Number.isFinite(value)&&value>0;
  const number=valid?new Intl.NumberFormat(lang,{maximumFractionDigits:value<10?2:value<100?1:0}).format(value):null;
  set(el,"Zoom · "+(number===null?"—":number+"×"));
}
window.addEventListener("emergence:camera",()=>paintZoom(v18()?.state().zoomLevel));
function paint(){
  const l=labels(), api=v18();
  if(!api){
    paintRegions(null);paintZoom(null);
    transport.forEach(el=>el.disabled=true);
    set($("#v18-title"),v20On()?(document.documentElement.lang==="en"?"Loading replay…":"Carregando o replay…"):l.loading);
    return;
  }
  const s=api.state(), ready=!(pending||s.loading);
  paintRegions(s);paintZoom(s.zoomLevel);
  transport.forEach(el=>{el.disabled=!ready || (!!s.readOnly && (!tabs.includes(el)||el.dataset.panel==="stimuli"));});
  if(+seek.max!==s.duration)seek.max=s.duration;
  if(s.growth||s.pilot)seek.step="0.0001";
  else seek.step="0.01";
  const t=s.duration-s.time<.005?s.duration:s.time;
  if(!scrubbing)seek.value=t;
  $(".track").style.setProperty("--played",`${100*t/s.duration}%`);
  set(times[0],format(t));
  set(times[1],"−"+format(Math.max(0,s.duration-t)));
  set($("#v18-title"),pending?(v20On()?"…":l.loading):s.title);
  $("#v18-title").title=s.credit;
  play.dataset.playing=String(s.playing);
  play.setAttribute("aria-label",s.playing?l.pause:l.play);
  if(s.playing&&!frame&&document.body.dataset.view==="main")frame=requestAnimationFrame(tick);
}
function tick(){frame=0;paint();}
function connect(){
  clearTimeout(timer);
  if(v18()){paint();return;}
  if(document.body.dataset.view==="main")timer=setTimeout(connect,180);
}
legacy.addEventListener("load",connect);replay.addEventListener("load",connect);
window.addEventListener("emergence:dataset",paint);
function syncLang(){
  const l=labels();
  footer.setAttribute("aria-label",l.title);
  const en=document.documentElement.lang==="en";
  regions.setAttribute("aria-label",en?"Show Sdom regions":"Exibir regiões do Sdom");
  regions.title=en?"Show or hide brain regions":"Exibir ou ocultar regiões cerebrais";
  for(const el of footer.querySelectorAll("[data-copy]"))set(el,l[el.dataset.copy]);
  seek.setAttribute("aria-label",l.progress);
  back.setAttribute("aria-label",l.rewind);
  forward.setAttribute("aria-label",l.forward);
  if(panel)renderPanel(panel);
  paint();
}
new MutationObserver(syncLang).observe(document.documentElement,{attributes:true,attributeFilter:["lang"]});
new MutationObserver(()=>{
  const on=document.body.dataset.view==="main" && document.body.dataset.experiment!=="v19";
  footer.inert=!on;
  if(on)connect();
  else {close(false); v18()?.pause(); cancelAnimationFrame(frame); clearTimeout(timer); frame=0; paint();}
}).observe(document.body,{attributes:true,attributeFilter:["data-view"]});
regions.addEventListener("click",()=>{const api=v18();if(!api?.setAtlasRegions)return;api.setAtlasRegions(!api.state().atlasRegions);paintRegions(api.state());});
play.addEventListener("click",()=>{v18()?.toggle();paint();});
back.addEventListener("click",()=>{const a=v18();if(a)a.seek(a.state().time-2);paint();});
forward.addEventListener("click",()=>{const a=v18();if(a)a.seek(a.state().time+2);paint();});
seek.addEventListener("pointerdown",()=>{scrubbing=true;});
for(const type of ["pointerup","pointercancel"])window.addEventListener(type,()=>{scrubbing=false;paint();});
seek.addEventListener("input",()=>{v18()?.seek(+seek.value);paint();});
function title(text){const el=document.createElement("h3");set(el,text);return el;}
function note(text){const el=document.createElement("p");set(el,text);return el;}
function namedSelect(text, select){
  const label=document.createElement("label"), span=document.createElement("span");
  set(span,text);label.append(span,select);return label;
}
function copySelect(native){
  const control=document.createElement("select");
  control.replaceChildren(...[...native.options].map(o=>new Option(o.textContent,o.value)));
  control.value=native.value;
  control.addEventListener("change",()=>{native.value=control.value;native.dispatchEvent(new Event("change"));paint();});
  return control;
}
function pills(name,native){
  if(!native.length)return null;
  const group=document.createElement("section");
  group.append(title(name));
  const row=document.createElement("div");row.className="v18-pills";
  const buttons=native.map(n=>{
    const b=document.createElement("button");b.type="button";b.disabled=n.disabled;set(b,document.documentElement.lang==="en"?(({ambos:"Both",esq:"Left",dir:"Right"}[n.dataset.ouvido])||
      ({"nucleo-e":"Left nucleus","nucleo-d":"Right nucleus"}[n.id])||n.textContent):n.textContent);
    const label=n.getAttribute("aria-label");if(label)b.setAttribute("aria-label",label);
    b.addEventListener("click",()=>{
      n.click();paint();
      for(const [i,src] of native.entries())if(src.hasAttribute("aria-pressed"))buttons[i].setAttribute("aria-pressed",src.getAttribute("aria-pressed"));
    });
    if(n.hasAttribute("aria-pressed"))b.setAttribute("aria-pressed",n.getAttribute("aria-pressed"));
    return b;
  });
  row.append(...buttons);group.append(row);return group;
}
function versionPicker(api){
  const en=document.documentElement.lang==="en", list=document.createElement("select");
  list.id="sdom-version";
  const current=api.version();
  list.append(new Option(en?"V20.5 · Count-triggered opening":"V20.5 · Abertura por contagem","v20.5"), new Option(en?"V20.4 · Upro growth":"V20.4 · Crescimento das Upros","v20.4"),
    new Option(en?"V20.3 · Auditory pilot":"V20.3 · Piloto auditivo","v20.3"),
    new Option(en?"V20.2 · Birth and coupling":"V20.2 · Nascimento e acoplamento","v20.2"),
    new Option(en?"V20.1 · Guidance competition":"V20.1 · Disputas de guiamento","v20.1"),
    new Option(en?"V20 · Anatomical atlas":"V20 · Atlas anatômico","v20"));
  if(!current){
    const legacy=new Option(en?"Current demo":"Demonstração atual","");
    legacy.disabled=true;list.append(legacy);
  }
  list.value=current;
  list.addEventListener("change",async()=>{
    if(pending){list.value=api.version();return;}
    pending=true;list.disabled=true;paint();
    const label=list.closest("label");
    label.nextElementSibling?.matches(".sdom-version-error")&&label.nextElementSibling.remove();
    try{
      await api.selectVersion(list.value);
      if(panel==="config"){renderPanel(panel);sheetContent.querySelector("#sdom-version")?.focus({preventScroll:true});}
    }catch{
      if(panel==="config"&&list.isConnected){
        list.value=api.version();
        const error=note(en?"Unable to open this version. The 3D benches require WebGL.":"Não foi possível abrir esta versão. As bancadas 3D precisam de WebGL.");
        error.className="sdom-version-error";error.setAttribute("role","status");label.after(error);
      }
    }finally{pending=false;list.disabled=false;paint();}
  });
  return namedSelect(en?"Version":"Versão",list);
}
function renderPanel(key){
  const l=labels(), api=v18();if(!api)return;
  set($("#v18-sheet-title"),l[key]);sheetContent.replaceChildren();
  if(key==="stimuli"){
    const list=document.createElement("select");
    for(const [i,selector] of ['[aria-label="Obra"] [data-obra]','[aria-label="Bateria de testes"] [data-obra]'].entries()){
      const group=document.createElement("optgroup");group.label=i?l.tests:l.works;
      const version=api.version?.(), prefix={"v20.1":"disputa-","v20.2":"nasce-","v20.3":"auditivo-"}[version];
      for(const b of innerAll(selector)){
        const id=b.dataset.obra;
        if(v20On()&&(prefix?!id.startsWith(prefix):/^(disputa|nasce|auditivo)-/.test(id)))continue;
        group.append(new Option(b.textContent,id));
      }
      list.append(group);
    }
    list.value=api.state().source;list.addEventListener("change",async()=>{
      pending=true;list.disabled=true;paint();
      try{await api.choose(list.value);if(panel==="stimuli"){renderPanel(panel);sheetContent.querySelector("select")?.focus();}}
      catch{if(panel==="stimuli"){list.value=api.state().source;sheetContent.append(note(labels().loadError));}}
      finally{pending=false;list.disabled=false;paint();}
    });
    sheetContent.append(namedSelect(l.choice,list),note(api.state().credit));
    const cond=inner("#condicao");
    if(cond&&!cond.disabled)sheetContent.append(namedSelect(l.condition,copySelect(cond)));
  }else if(key==="config"){
    if(v20On()&&api.selectVersion){
      sheetContent.append(versionPicker(api));
      const en=document.documentElement.lang==="en";
      const sec=document.createElement("section"),row=document.createElement("div");
      row.className="v18-pills";
      const openPreview=document.createElement("button");openPreview.type="button";
      openPreview.textContent=en?"Defasciculation preview":"Prévia de desfasciculação";
      row.append(openPreview);
      const ambiente=replay.contentWindow?.emergenceAmbiente;
      if(ambiente&&api.state().atlasAvailable){
        const verSala=document.createElement("button");verSala.type="button";
        verSala.textContent=en?"Room and Adam":"Sala e Adam";
        verSala.addEventListener("click",()=>{ambiente.irParaSala();paint();});
        const retrato=document.createElement("button"),modo=document.createElement("button");
        retrato.type=modo.type="button";retrato.textContent="Adam";
        retrato.onclick=()=>ambiente.retrato();
        modo.textContent=en?"Technical view":"Vista técnica";
        modo.setAttribute("aria-pressed",String(ambiente.estado().tecnico));
        modo.onclick=()=>{ambiente.alternar();modo.setAttribute("aria-pressed",String(ambiente.estado().tecnico));};
        const cerebro=document.createElement("button");
        cerebro.type="button";cerebro.textContent=en?"Brain":"Cérebro";
        cerebro.onclick=()=>{
          api.setAtlasRegions(true);paintRegions(api.state());
          ambiente.inspecionar();document.querySelector("#v18-close").click();
        };
        row.append(retrato,cerebro,verSala,modo);
      }
      sec.append(row);sheetContent.append(sec);
      if(["v20.4","v20.5"].includes(api.version())){
        const o=document.createElement("div");o.className="v18-pills";
        for(const [lado,label] of [[null,en?"Both ears":"Dois ouvidos"],[0,en?"Left":"Esquerdo"],[1,en?"Right":"Direito"]]){
          const b=document.createElement("button");b.type="button";b.textContent=label;b.onclick=()=>api.mostrarOuvido204(lado);o.append(b);
        }
        const vista=document.createElement("div");vista.className="v18-pills";
        for(const [dentro,txt] of [[false,en?"Organic bundle":"Feixe orgânico"],[true,en?"Inspect Upros":"Inspecionar Upros"]]){
          const b=document.createElement("button");b.type="button";b.textContent=txt;b.onclick=()=>api.mostrarTrilhas204(dentro);vista.append(b);
        }
        sec.append(o,vista);
        if(api.version()==="v20.5"){
          const alternar=document.createElement("button");alternar.type="button";
          alternar.textContent=en?"Count-triggered openings":"Abertura por contagem (teste)";
          const sync=()=>alternar.setAttribute("aria-pressed",String(!!api.estadoContagem205?.()?.ativa));
          sync();alternar.onclick=()=>{api.mostrarContagem205(!api.estadoContagem205?.()?.ativa);sync();};
          const cont=document.createElement("div");cont.className="v18-pills";
          cont.append(alternar);sec.append(cont);
        }
        sec.append(note(api.state().credit));
      }
      openPreview.onclick=async()=>{
        const back=opener;
        openPreview.disabled=true;
        try{
          const {abrirPreviaDesfasciculacao}=await import("../../bancada-v20/desfasciculacao-previa.js?v=3");
          api.pause?.();close(false);paint();
          await abrirPreviaDesfasciculacao({en,retorno:back});
        }catch{
          sec.append(note(en?"Unable to open the preview.":"A prévia não abriu. Tente novamente."));
        }finally{openPreview.disabled=false;}
      };
    }
    if(api.state().readOnly){
      const atlas=pills(l.zoom,innerAll("#tudo,#coclea,#tronco,#menos,#mais"));
      const nuclei=pills(document.documentElement.lang==="en"?"Inspect Ustrs":"Inspecionar Ustrs",
        innerAll("#nucleo-e,#nucleo-d").filter(button=>!button.disabled));
      if(nuclei)sheetContent.append(nuclei);
      if(atlas)sheetContent.append(atlas);
      sheetContent.append(note(document.documentElement.lang==="en"
        ?"Anatomical map, no simulation. *Cochlear nuclei and robotic hearing hardware are reference landmarks, not measured neonatal positions."
        :"Mapa anatômico, sem simulação. *Núcleos cocleares e componentes do robô são referências de posição, não estruturas medidas no atlas neonatal."));
      return;
    }
    if(api.layers?.()){
      const pt=document.documentElement.lang!=='en';
      const names={upro:'Upros',uint:'Uints',ustr:'Ustrs',microfone:pt?'Microfones':'Microphones',coclea:pt?'Cócleas':'Cochleae',cpro:pt?'Feixe de Cpros':'Cpro fascicle',cabos:pt?'Fios elétricos':'Electrical leads',sinais:pt?'ITS e glutamato':'ITS and glutamate'};
      const section=document.createElement('section'), row=document.createElement('div');
      row.className='v18-pills';section.append(title(pt?'Exibir na cena':'Show in scene'),row);
      for(const [id,shown] of Object.entries(api.layers())){
        const b=document.createElement('button');b.type='button';b.textContent=names[id];b.setAttribute('aria-pressed',String(shown));
        b.onclick=()=>{const on=!api.layers()?.[id];api.setLayer(id,on);b.setAttribute('aria-pressed',String(on));};row.append(b);
      }
      sheetContent.append(section);
      const paths=document.createElement('section'), options=document.createElement('div');options.className='v18-pills';
      paths.append(title(pt?'Ver Upros crescendo':'Inspect Upro growth'),options);
      for(const [side,phase,label] of [[0,'cpro',pt?'Cpro E · ¼×':'Left Cpro · ¼×'],[1,'cpro',pt?'Cpro D · ¼×':'Right Cpro · ¼×'],[0,'nucleo',pt?'Entrada no núcleo E':'Left nucleus entrance']]){
        const btn=document.createElement('button');btn.type='button';btn.textContent=label;
        btn.onclick=()=>{api.inspectUpro(side,phase);close(false);paint();};options.append(btn);
      }
      sheetContent.append(paths);
      const births=api.births?.()??[];
      if(births.length){
        const area=document.createElement('section'), r=document.createElement('div');r.className='v18-pills';area.append(title(pt?'Ver nascimento':'Inspect birth'),r);
        for(const {i,left} of births){const b=document.createElement('button');b.type='button';b.textContent=`Uint ${i+1} · ${left?(pt?'E':'L'):(pt?'D':'R')}`;
          b.onclick=()=>{api.inspectBirth(i);close(false);paint();};r.append(b);}
        sheetContent.append(area);
      }
    }
    const ear=pills(l.ear,innerAll("[data-ouvido]"));
    if(ear)sheetContent.append(ear);
    sheetContent.append(namedSelect(l.speed,copySelect(inner("#vel"))));
    const zoom=pills(l.zoom,innerAll(api.version?.()==="v20.3"?"#menos,#mais,#tudo,#coclea,#nucleo-e,#nucleo-d":api.state().transduction?"#menos,#mais,#tudo,#coclea,#tronco":"#menos,#mais,#tudo,#sala"));
    const bands=pills(l.bands,innerAll("#destaques button"));
    if(zoom)sheetContent.append(zoom);
    if(bands)sheetContent.append(bands);
    if(api.state().pilot||["v20.1","v20.2"].includes(api.version?.()))return;
    const audio=document.createElement("label"), checkbox=document.createElement("input");
    checkbox.type="checkbox";checkbox.checked=api.state().sound;
    checkbox.addEventListener("change",()=>{inner("#som").click();paint();});
    audio.className="sound-switch";audio.append(checkbox,document.createTextNode(l.sound));
    sheetContent.append(audio);
    if(api.state().audioError)sheetContent.append(note(l.soundError));
  }
}
function open(key,button){
  if(panel===key){close(true);return;}
  panel=key;opener=button;renderPanel(key);
  sheet.inert=false;sheet.setAttribute("aria-hidden","false");sheet.dataset.open="true";sheet.dataset.panel=key;
  for(const el of tabs)if(el.dataset.panel!=="legend")el.setAttribute("aria-expanded",String(el===button));
  $("#v18-close").focus({preventScroll:true});
}
function close(focus){
  if(!panel)return;
  if(focus)opener?.focus({preventScroll:true});
  panel=null;opener=null;sheet.inert=true;sheet.dataset.open="false";delete sheet.dataset.panel;sheet.setAttribute("aria-hidden","true");
  for(const el of tabs)if(el.dataset.panel!=="legend")el.setAttribute("aria-expanded","false");
}
for(const b of tabs)b.addEventListener("click",()=>{
  if(b.dataset.panel!=="legend"){open(b.dataset.panel,b);return;}
  $(".reopen").click();
  const key=$(v20On()?"#sdom-key":"#v18-key");
  key.focus({preventScroll:true});
  key.scrollIntoView({block:"nearest",behavior:matchMedia("(prefers-reduced-motion: reduce)").matches?"instant":"smooth"});
});
$("#v18-close").addEventListener("click",()=>close(true));
sheet.addEventListener("keydown",e=>{if(e.key==="Escape"){e.preventDefault();e.stopPropagation();close(true);}});
syncLang();
if(document.body.dataset.view==="main" && document.body.dataset.experiment!=="v19"){footer.inert=false;connect();}


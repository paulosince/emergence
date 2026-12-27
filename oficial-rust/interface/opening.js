"use strict";
const $=selector=>document.querySelector(selector);
const glass=$("#glass"), flag=$("#language-button"), langs=$("#languages"), viewer=$("#v18"), replay=$("#v20-cena");
const archive19=$("#v19-cena"), experiment=$("#experiment");
function syncV19(){archive19.contentWindow?.emergenceV19?.setVisible(experiment.value==="v19"&&document.body.dataset.view==="main");}
archive19.addEventListener("load",syncV19);
const chrome=$("#scene-chrome"), reopen=$(".reopen"), reduced=matchMedia("(prefers-reduced-motion: reduce)");
const copy={
  pt:{sceneSdomTitle:"V20 · Espaço do SDOM",tag:"Experimentos de implementação da arquitetura do programa CLEAR", open:"Abrir menu", menu:"Menu", heading:"Audição", intro:"Como o som se transforma em incidências no sistema.", choose:"Demonstração", v18:"V18 · Transdução sensorial", v19:"V19 · Transdução representacional", guide19:"Explore a cóclea em espiral e o trajeto das Cpros até a meia esfera na cena histórica da V19.", report19:"Resultados da rodada sem meta de disparos", what:"O que você vai ver",sdom:"Mapa do SDOM",sharedLegend:"Legenda da cena 3D",uintScale:"Unidade integradora · corpo de 20 µm",ustrScale:"Unidade estrutural · símbolo de 16,8 µm, não é seu território",uproScale:"Unidade propagadora · 2 µm de referência; espessura realçada no replay",sharedRuler:"20 µm · 1 cubo",sharedScaleNote:"Tamanhos dos símbolos na implementação. A incidência é um evento, não um corpo. A Utrd reúne microfone e cóclea; a Cpro reúne Upros de uma faixa. Nenhuma delas usa a escala celular acima.",cproGuide:"Os fios claros levam a resposta elétrica do microfone à cóclea. Na saída, a Cpro reúne as Upros de cada faixa. O feixe aparece como um volume contínuo. Na V20.3, só as saídas com Upros registradas se destacam, em azul-ciano; a forma e a luz são visuais.",ustrContacts:"Em zoom próximo, os prolongamentos mostram uma amostra dos contatos de território entre Ustrs. Raio de teste: 3 cubos (60 µm). Não são Upros nem sinais em trânsito.",guideSdom:"O atlas dá forma ao espaço da V20. O switch ao lado dos gestos mostra ou oculta as regiões cerebrais. Em Ajustes, Tronco e núcleos aproxima os marcos auditivos. Nenhuma rodada está em reprodução.", v20:"V20 · SDOM", guide20:"Diagnóstico de bancada com o Rondó, não uma V20 consolidada. A cena 3D é a mesma entre ensaios. Em Estímulos, você escolhe os dados que ela mostra.", key20:"Estrelas rosas: amostra das Ustrs desde o início e novas Ustrs conforme surgem. Roxo: Upros em crescimento e Uints recém-criadas. A luz verde na cóclea acompanha o áudio de referência. Após a janela registrada, a cena mantém o quadro do pico enquanto a música segue. A bancada começa com as Upros já na saída da cóclea. As novas Ustrs aparecem no ponto em que a PCRT as registrou; esta rodada não simulou a expansão desde a Ustr de origem.", room20:"Pinça aproxima o ponto entre os dedos. Arraste com dois dedos para deslocar; dê dois toques para centralizar. Em Ajustes, Visão geral volta ao enquadramento inicial e Sala e fontes afasta. As ondas acompanham o áudio de referência, não medem a acústica da bancada.", guide:"Acompanhe o som chegando à cóclea e as incidências que ele gera. Esta versão mostra a transdução, sem constituição de novas unidades.", howRead:"Como ler a cena", keySound:"Amarelo: som que chega ao microfone, separado por frequência.", keyEar:"Teclado: a cóclea, dividida em 64 faixas.", keyIncidence:"Verde: incidências excitatórias. Mais brilho indica maior magnitude.", guideGestures:"Faça uma pinça para aproximar, arraste para explorar e toque duas vezes para voltar à vista completa.", explore:"Deslize para explorar", lang:"Idioma: Brasileiro"},
  en:{sceneSdomTitle:"V20 · SDOM space",tag:"Experiments implementing the architecture of the CLEAR program", open:"Open menu", menu:"Menu", heading:"Hearing", intro:"How sound turns into incidences in the system.", choose:"Demonstration", v18:"V18 · Sensory transduction", v19:"V19 · Representational transduction", guide19:"Explore the spiral cochlea and Cpro paths to the hemisphere in the historical V19 scene.", report19:"Results without a firing-rate target", what:"What you’ll see",sdom:"SDOM map",sharedLegend:"3D scene legend",uintScale:"Integrating unit · 20 µm body",ustrScale:"Structural unit · 16.8 µm symbol, not its territory",uproScale:"Propagating unit · 2 µm reference; diameter enhanced in the replay",sharedRuler:"20 µm · 1 cube",sharedScaleNote:"Symbol sizes used by this implementation. An incidence is an event, not a body. A Utrd includes the microphone and cochlea; a Cpro groups Upros for one band. They are not shown on the cellular scale above.",cproGuide:"The pale wires carry the microphone’s electrical response to the cochlea. At the output, a Cpro groups Upros of one band. The fascicle is shown as one continuous volume. In V20.3, only exits with recorded Upros stand out, in cyan-blue; the shape and glow are illustrative.",ustrContacts:"At high zoom, extensions sample contacts between Ustr territories. Test radius: 3 cubes (60 µm). They are not Upros or signals in transit.",guideSdom:"The atlas defines the V20 space. The switch beside the gesture icons shows or hides the brain regions. In Settings, Brainstem and nuclei zooms to the auditory landmarks. No experiment is playing.", v20:"V20 · SDOM", guide20:"A load test with the Rondo, not a finalized V20. The 3D scene is shared. Use Stimuli to choose which data to show.", key20:"Pink stars: a sample of the initial Ustrs, plus newly formed Ustrs as they appear. Purple: growing Upros and newly formed Uints. Green in the cochlea follows the reference audio. The peak frame is held after the recorded window while the music continues. The bench starts with Upros already at the cochlear exit. New Ustrs appear where the PCRT recorded them; this run did not simulate their growth from a parent Ustr.", room20:"Pinch to zoom around your fingers. Drag with two fingers to pan; double-tap to center. In Settings, choose Overview to reset the camera or Room to zoom out. Waves follow the reference audio, not measured room acoustics.", guide:"Follow sound as it reaches the cochlea and generates incidences. This version shows transduction without forming new units.", howRead:"How to read the scene", keySound:"Yellow: sound reaching the microphone, split by frequency.", keyEar:"Keyboard: the cochlea, divided into 64 bands.", keyIncidence:"Green: excitatory incidences. Brighter means greater magnitude.", guideGestures:"Pinch to zoom, drag to explore, and double-tap to reset the view.", explore:"Slide to explore", lang:"Language: English"}
};
const storage={
  get(key){try{return localStorage.getItem(key);}catch{return null;}},
  set(key,value){try{localStorage.setItem(key,value);}catch{}}
};
let language=storage.get("emergence.language")==="en"?"en":"pt";
function render(){
  const text=copy[language];
  document.documentElement.lang=language==="pt"?"pt-BR":"en";
  for(const el of document.querySelectorAll("[data-i]"))el.textContent=text[el.dataset.i];
  for(const el of document.querySelectorAll("[data-aria]"))el.setAttribute("aria-label",text[el.dataset.aria]);
  flag.title=text.lang;flag.setAttribute("aria-label",text.lang);
  flag.querySelector(".br-flag").toggleAttribute("hidden",language==="en");
  flag.querySelector(".en-flag").toggleAttribute("hidden",language==="pt");
}
function toggleLanguage(open){langs.hidden=!open;flag.setAttribute("aria-expanded",String(open));}
flag.addEventListener("click",()=>toggleLanguage(langs.hidden));
langs.addEventListener("click",e=>{
  const option=e.target.closest("[data-lang]");
  if(!option)return;
  language=option.dataset.lang;
  storage.set("emergence.language",language);
  render();toggleLanguage(false);flag.focus();
});
document.addEventListener("pointerdown",e=>{if(!e.target.closest(".language"))toggleLanguage(false);});
function menuAccess(on){for(const el of [$(".language"),$(".scroll"),$("#glass footer")])el.inert=!on;}
const mayLeave=()=>["menu","return","reopen"].includes(glass.dataset.state);
function setProgress(p,axis="left"){
  const distance=p*glass.clientWidth*.32;
  glass.style.setProperty("--leave",String(p));
  glass.style.setProperty("--leave-x",`${axis==="up"?0:distance*(axis==="right"?1:-1)}px`);
  glass.style.setProperty("--leave-y",`${axis==="up"?-distance:0}px`);
}
function enterScene(axis="left"){
  if(!mayLeave())return;
  glass.classList.remove("dragging");
  glass.dataset.state="leaving";
  document.body.dataset.view="main";
  if(experiment.value==="v19"&&!archive19.hasAttribute("src"))archive19.src=archive19.dataset.src;
  syncV19();
  setProgress(1,axis);
  const finish=()=>{
    glass.dataset.state="closed";
    glass.inert=true;chrome.inert=false;chrome.setAttribute("aria-hidden","false");viewer.inert=experiment.value!=="v18";replay.inert=!usesSharedScene(experiment.value);archive19.inert=experiment.value!=="v19";
    reopen.focus({preventScroll:true});
  };
  if(reduced.matches)finish();else setTimeout(finish,460);
}
reopen.addEventListener("click",()=>{
  // Preserve the native play control and leave the archived V18 source untouched.
  const player=viewer.contentDocument?.getElementById("play");
  if(player?.textContent.includes("Pausar"))player.click();
  replay.contentWindow?.emergenceReplay?.pause();
  viewer.inert=true;replay.inert=true;archive19.inert=true;glass.inert=false;chrome.inert=true;chrome.setAttribute("aria-hidden","true");
  setProgress(0);
  glass.dataset.state="reopen";
  delete document.body.dataset.view;
  atualizarCenaSeParada();
  syncV19();
  flag.focus({preventScroll:true});
});
document.addEventListener("keydown",e=>{
  if(e.key!=="Escape")return;
  if(!langs.hidden){toggleLanguage(false);flag.focus();}
  else if(glass.dataset.state==="closed")reopen.click();
});
let drag=null, ignoreClickUntil=0;
const footer=$("#glass footer");
function beginDrag(id,x,y,target){
  if(!mayLeave()||drag||target.closest("select,.language"))return;
  drag={id,x,y,axis:null,handle:footer.contains(target)};
}
function advanceDrag(id,x,y,event){
  if(!drag||drag.id!==id)return;
  const dx=x-drag.x,dy=y-drag.y;
  if(!drag.axis&&Math.hypot(dx,dy)>=7){
    if(drag.handle&&-dy>Math.abs(dx))drag.axis="up";
    else if(Math.abs(dx)>Math.abs(dy)*(drag.handle ? .85 : 1.12))drag.axis=dx<0?"left":"right";
    else{drag.axis="scroll";return;}
    if(event.type==="pointermove")glass.setPointerCapture(event.pointerId);
    glass.classList.add("dragging");
    document.body.dataset.peek="true";
  }
  if(!drag.axis||drag.axis==="scroll")return;
  if(event.cancelable)event.preventDefault();
  const d=distanceFor(x,y);
  setProgress(Math.max(0,Math.min(d/(drag.handle?150:glass.clientWidth*.46),.97)),drag.axis);
}
function distanceFor(x,y){
  return drag.axis==="up"?drag.y-y:drag.axis==="right"?x-drag.x:drag.x-x;
}
function finishDrag(id,x,y,cancelled){
  if(!drag||id!==drag.id)return;
  const {axis,handle}=drag,distance=distanceFor(x,y);
  drag=null;
  if(!axis||axis==="scroll")return;
  ignoreClickUntil=performance.now()+320;
  glass.classList.remove("dragging");
  delete document.body.dataset.peek;
  if(!cancelled&&distance>=(handle?54:Math.min(92,glass.clientWidth*.24)))enterScene(axis);
  else setProgress(0,axis);
}
// The bottom handle owns the touch; elsewhere vertical scrolling stays native.
glass.addEventListener("touchstart",e=>{
  if(e.touches.length!==1){if(drag)finishDrag(drag.id,0,0,true);return;}
  const t=e.changedTouches[0];beginDrag(t.identifier,t.clientX,t.clientY,e.target);
},{passive:true});
glass.addEventListener("touchmove",e=>{
  const t=Array.from(e.changedTouches).find(x=>x.identifier===drag?.id);
  if(t)advanceDrag(t.identifier,t.clientX,t.clientY,e);
},{passive:false});
for(const type of ["touchend","touchcancel"])window.addEventListener(type,e=>{
  const t=Array.from(e.changedTouches).find(x=>x.identifier===drag?.id);
  if(t)finishDrag(t.identifier,t.clientX,t.clientY,type==="touchcancel");
},{passive:true});
glass.addEventListener("pointerdown",e=>{
  if(e.pointerType==="touch"||!e.isPrimary||e.button!==0)return;
  beginDrag(e.pointerId,e.clientX,e.clientY,e.target);
});
glass.addEventListener("pointermove",e=>{if(e.pointerType!=="touch")advanceDrag(e.pointerId,e.clientX,e.clientY,e);});
for(const type of ["pointerup","pointercancel","lostpointercapture"])window.addEventListener(type,e=>{
  if(e.pointerType!=="touch")finishDrag(e.pointerId,e.clientX,e.clientY,type!=="pointerup");
});
$(".swipe").addEventListener("click",e=>{if(e.detail===0||performance.now()>ignoreClickUntil)enterScene();});
const day = new Date();
const localDay = [day.getFullYear(),day.getMonth()+1,day.getDate()].join("-");
const replayRequested = () => new URLSearchParams(location.search).get("replay") === "1" || location.hash === "#abertura";
function playSplash() {
  if (["splash","assembling"].includes(glass.dataset.state)) return;
  if (glass.dataset.state === "closed") reopen.click();
  $(".scroll").scrollTop = 0;
  menuAccess(false);
  glass.dataset.state = "splash";
  const parts = [...glass.querySelector(".wordmark").children];
  setTimeout(() => {
    storage.set("emergence.splash-day", localDay);
    if (reduced.matches) {
      glass.dataset.state = "menu";
      menuAccess(true);
      return;
    }
    const start = parts.map(el => el.getBoundingClientRect());
    glass.dataset.state = "assembling";
    const end = parts.map(el => el.getBoundingClientRect());
    parts.forEach((el, i) => {
      const a = start[i], b = end[i];
      const from = `translate(${a.left - b.left}px,${a.top - b.top}px) scale(${b.width ? a.width/b.width : 1})`;
      el.animate([{transform:from},{transform:"none"}],{duration:1160,easing:"cubic-bezier(.40,.04,.23,1)"});
    });
    setTimeout(() => {glass.dataset.state = "menu";menuAccess(true);}, 4020);
  }, 1650);
}
function usesSharedScene(choice){return choice==="v20";}
async function syncSharedDataset(){
  const choice=experiment.value;
  if(!usesSharedScene(choice))return;
  const api=replay.contentWindow?.emergenceReplay;
  if(!api?.selectView)return;
  const restaurar=restaurarCena;restaurarCena=null;
  try{
    if(!api.state()?.atlasAvailable)await api.selectView(choice);
    if(restaurar&&api.version()===restaurar.versao){
      if(restaurar.source==="auditivo-sem-guia")await api.choose(restaurar.source);
      if(Number.isFinite(restaurar.time))api.seek(restaurar.time);
      api.setAtlasRegions(restaurar.atlasRegions);
    }
    dispatchEvent(new Event("emergence:dataset"));
  }catch(error){console.warn(error);}
}
function estadoDaNovaCena(i=0){
  if(replay.contentWindow?.emergenceReplay)return syncSharedDataset();
  if(i<75)setTimeout(()=>estadoDaNovaCena(i+1),200);
}
replay.addEventListener("load",()=>estadoDaNovaCena());
// Revalidate the visual source without changing the installed app URL.
const versaoVisualPadrao="v20.5";
const versaoExplicita=()=>/^v20(?:\.[12345])?$/.test(query.get("versao")??"")?query.get("versao"):null;
const fonteCanonica=new URL(replay.dataset.src,location.href);
const paginaCanonica=new URL("./",fonteCanonica);
paginaCanonica.pathname=paginaCanonica.pathname.replace(/bancada-v20\/$/,"");
let consultaCena=null,ultimaConsulta=0,restaurarCena=null;
function atualizarCenaSeParada(){
  if(!replay.hasAttribute("src")||document.body.dataset.view==="main")return;
  const atual=new URL(replay.src), nova=new URL(replay.dataset.src,location.href);
  if(atual.searchParams.get("v")===nova.searchParams.get("v"))return;
  const api=replay.contentWindow?.emergenceReplay;
  const e=api?.state?.(),versao=api?.version?.();
  if(!e||e.playing)return;
  restaurarCena={time:e.time,source:e.source,atlasRegions:e.atlasRegions,versao};
  if(atual.searchParams.has("versao"))atual.searchParams.set("versao",versao||versaoExplicita()||versaoVisualPadrao);
  atual.searchParams.set("v",nova.searchParams.get("v"));
  replay.src=atual.href;
}
function checarFonteDaCena(){
  if(consultaCena)return consultaCena;
  if(navigator.onLine===false||Date.now()-ultimaConsulta<2500){atualizarCenaSeParada();return Promise.resolve();}
  ultimaConsulta=Date.now();
  const url=new URL(paginaCanonica);
  url.searchParams.set("_cena",Date.now().toString(36));
  const ctrl=new AbortController(),timer=setTimeout(()=>ctrl.abort(),2200);
  consultaCena=fetch(url,{cache:"no-store",signal:ctrl.signal}).then(async result=>{
    if(!result.ok)return;
    const page=new DOMParser().parseFromString(await result.text(),"text/html");
    const value=page.querySelector("#v20-cena")?.getAttribute("data-src");
    if(!value)return;
    const fonte=new URL(value,paginaCanonica);
    const revision=fonte.searchParams.get("v");
    if(fonte.origin!==fonteCanonica.origin||fonte.pathname!==fonteCanonica.pathname||
       !revision||!/^[-A-Za-z0-9_.]{1,80}$/.test(revision))return;
    const safe=new URL(fonteCanonica);
    safe.searchParams.set("v",revision);
    replay.dataset.src=safe.href;
    atualizarCenaSeParada();
  }).catch(()=>{}).finally(()=>{clearTimeout(timer);consultaCena=null;});
  return consultaCena;
}
document.addEventListener("visibilitychange",()=>{if(!document.hidden)checarFonteDaCena();});
addEventListener("online",checarFonteDaCena);
setInterval(()=>{if(!document.hidden&&document.body.dataset.view==="main"&&usesSharedScene(experiment.value))checarFonteDaCena();},20000);
addEventListener("pageshow",event=>{if(event.persisted)checarFonteDaCena();});
function iniciarCenaCompartilhada(){
  if(!usesSharedScene(experiment.value)||replay.hasAttribute("src"))return;
    const src=new URL(replay.dataset.src,location.href);

    if(new URLSearchParams(location.search).get("crescimento")==="1")src.searchParams.set("crescimento","1");
    const exploracao=new URLSearchParams(location.search).get("exploracao");
    if(exploracao==="1"||exploracao==="colisao"||exploracao==="tateio"||exploracao==="historico")src.searchParams.set("exploracao",exploracao);
    if(new URLSearchParams(location.search).get("disputas")==="1")src.searchParams.set("disputas","1");
    const sala=new URLSearchParams(location.search).get("sala");
    if(sala==="1"||sala==="minuto")src.searchParams.set("sala",sala);
    if(new URLSearchParams(location.search).get("transducao")==="1")src.searchParams.set("transducao","1");
    if(new URLSearchParams(location.search).get("piloto")==="vm")src.searchParams.set("piloto","vm");
    const version=versaoExplicita();
    const explicitReplay=[...src.searchParams.keys()].some(key=>key!=="v");
    if(version||!explicitReplay)src.searchParams.set("versao",version??versaoVisualPadrao);
    replay.src=src; // Uma vez: trocar o conjunto de dados não recarrega a cena.
    replay.hidden=false;
}
function selectExperiment() {
  const choice=experiment.value, shared=usesSharedScene(choice);
  if(shared&&!replay.hasAttribute("src"))checarFonteDaCena().then(iniciarCenaCompartilhada);
  else if(shared)syncSharedDataset();
  document.body.dataset.experiment=shared?"v20":choice;
  $("#sdom-guide").hidden=choice!=="v20";
  $("#v18-guide").hidden=choice!=="v18";
  $("#r7-guide").hidden=choice!=="v19";
}
const query=new URLSearchParams(location.search);
function initialExperiment(select, requested) {
  const publicVersions=Array.from(select.options).filter(option=>
    !option.disabled&&!option.hidden&&/^v\d+$/.test(option.value));
  const explicit=requested==="sdom"?"v20":requested;
  if(publicVersions.some(option=>option.value===explicit))return explicit;
  const latest=publicVersions.reduce((best,option)=>
    !best||Number(option.value.slice(1))>Number(best.value.slice(1))?option:best,null);
  return latest?.value??select.value;
}
experiment.value=initialExperiment(experiment,query.get("experimento"));
experiment.addEventListener("change",selectExperiment);
selectExperiment();
render();
if (replayRequested() || storage.get("emergence.splash-day") !== localDay) {
  playSplash();
} else {
  storage.set("emergence.splash-day",localDay);
  glass.dataset.state = "return";
  menuAccess(true);
}

addEventListener("hashchange",() => { if (location.hash === "#abertura") playSplash(); });
addEventListener("pageshow",event => { if (event.persisted && replayRequested()) playSplash(); });

let cubeFrame = 0;
const cube = $("#gesture-cube path");
const points = Array.from({length:8},(_,i)=>[i&1?1:-1,i&2?1:-1,i&4?1:-1]);
function drawCube(t) {
  cubeFrame=0;
  const yaw = t / 720, pitch = .49 + .22 * Math.sin(t / 950);
  const sy = Math.sin(yaw), cy = Math.cos(yaw), sp = Math.sin(pitch), cp = Math.cos(pitch);
  const coords = points.map(([x,y,z]) => {
    const a=x*cy+z*sy, b=z*cy-x*sy, c=y*cp-b*sp, d=y*sp+b*cp;
    const k=7.4/(1+d*.08);
    return [16+a*k,16+c*k].map(x=>x.toFixed(2)).join(" ");
  });
  let path="";
  for (let i=0;i<8;i++) for (const bit of [1,2,4]) if ((i&bit)===0) path+="M"+coords[i]+"L"+coords[i|bit];
  cube.setAttribute("d",path);
  if (cubeIsVisible() && !reduced.matches) cubeFrame=requestAnimationFrame(drawCube);
}
const cubeIsVisible=()=>document.body.dataset.view==="main" && !replay.hidden && document.body.dataset.experiment==="v20";
function syncGestureCube(){
  if(cubeFrame)cancelAnimationFrame(cubeFrame);
  cubeFrame=0;
  if(cubeIsVisible()&&!reduced.matches)cubeFrame=requestAnimationFrame(drawCube);
}
new MutationObserver(syncGestureCube).observe(document.body,{attributes:true,attributeFilter:["data-view","data-experiment"]});
reduced.addEventListener?.("change",syncGestureCube);

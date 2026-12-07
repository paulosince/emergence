"use strict";
const $=selector=>document.querySelector(selector);
const glass=$("#glass"), flag=$("#language-button"), langs=$("#languages"), viewer=$("#v18");
const resultView=$("#v19-results"), experiment=$("#experiment");
const chrome=$("#scene-chrome"), reopen=$(".reopen"), reduced=matchMedia("(prefers-reduced-motion: reduce)");
const copy={
  pt:{tag:"Experimentos de implementação da arquitetura do programa CLEAR", open:"Abrir menu", menu:"Menu", heading:"Audição", intro:"Rondó alla turca, em bancada. V20 não consolidada.", choose:"Demonstração", v18:"V20 · Diagnóstico de alcance", v19:"Transdução representacional", guide19:"A malha se formou a partir de incidências do ouvido esquerdo. Explore o reuso entre quatro interpretações da Gymnopédie e uma obra diferente, a Chaconne. Os resultados são agregados por gravação, não uma reprodução 3D.", what:"O que você vai ver", guide:"O Rondó toca enquanto o replay mostra o que foi registrado no teste de carga. Depois da janela medida, veja o quadro congelado. Fonte, ondas, microfones, fios e cócleas vêm da cena 3D da V19. Em Ajustes, toque em Sala e fontes para afastar. A luz acompanha a faixa sonora de referência; não é medição acústica do teste. O ensaio registrou chegadas, mas não integrou nem disparou Uints.", howRead:"Como ler a cena", keySound:"Pontas claras e linhas finas mostram as Upros e os caminhos de crescimento gravados.", keyEar:"Estrelas são Ustrs. As Uints aparecem quando são constituídas.", keyIncidence:"Linhas mais fortes indicam ligações aceitas. O segmento final até o centro da Uint é esquemático.", guideGestures:"Faça uma pinça para aproximar, arraste para explorar e toque duas vezes para voltar à vista completa.", explore:"Deslize para explorar", lang:"Idioma: Brasileiro"},
  en:{tag:"Experiments implementing the architecture of the CLEAR program", open:"Open menu", menu:"Menu", heading:"Hearing", intro:"Rondó alla turca, bench test. V20 is not finalized.", choose:"Demonstration", v18:"V20 · Range diagnostic", v19:"Representational transduction", guide19:"The mesh formed from incidences from the left ear. Explore reuse across four interpretations of Gymnopédie and a distinct piece, Chaconne. Results are aggregated by recording rather than shown as 3D playback.", what:"What you’ll see", guide:"The Rondo plays while the view replays recorded load-test data. After the recorded window, the peak frame is held. The source, waves, microphones, wires and cochleae come from the V19 3D scene. In Settings, choose the room view. Lighting follows the reference track, not measured acoustics. The bench measured arrivals, not Uint integration or firing.", howRead:"How to read the scene", keySound:"Bright tips and thin lines show Upros and their recorded growth paths.", keyEar:"Stars are Ustrs. Uints appear as they form.", keyIncidence:"Brighter lines indicate accepted links. The final segment to the Uint center is schematic.", guideGestures:"Pinch to zoom, drag to explore, and double-tap to reset the view.", explore:"Slide to explore", lang:"Language: English"}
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
  setProgress(1,axis);
  const finish=()=>{
    glass.dataset.state="closed";
    glass.inert=true;chrome.inert=false;chrome.setAttribute("aria-hidden","false");viewer.inert=experiment.value!=="v18";resultView.inert=experiment.value!=="v19";
    reopen.focus({preventScroll:true});
  };
  if(reduced.matches)finish();else setTimeout(finish,460);
}
reopen.addEventListener("click",()=>{
  // Preserve the native play control and leave the archived V18 source untouched.
  const player=viewer.contentDocument?.getElementById("play");
  if(player?.textContent.includes("Pausar"))player.click();
  viewer.inert=true;resultView.inert=true;glass.inert=false;chrome.inert=true;chrome.setAttribute("aria-hidden","true");
  setProgress(0);
  glass.dataset.state="reopen";
  delete document.body.dataset.view;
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
function selectExperiment() {
  document.body.dataset.experiment=experiment.value;
  $("#v18-guide").hidden=experiment.value!=="v18";
  $("#r7-guide").hidden=experiment.value!=="v19";
}
experiment.value="v18";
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

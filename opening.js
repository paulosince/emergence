"use strict";
const $=selector=>document.querySelector(selector);
const glass=$("#glass"), flag=$("#language-button"), langs=$("#languages"), viewer=$("#v18");
const chrome=$("#scene-chrome"), reopen=$(".reopen"), reduced=matchMedia("(prefers-reduced-motion: reduce)");
const copy={
  pt:{tag:"Experimentos de implementação da arquitetura do programa CLEAR", open:"Abrir menu", menu:"Menu", heading:"Audição", intro:"Como o som se transforma em incidências no sistema.", choose:"Demonstração", v18:"Transdução de sinais sensoriais em incidências", what:"O que você vai ver", guide:"Acompanhe o som chegando à cóclea e as incidências que ele gera. Use os controles da visualização para tocar, pausar e mudar o estímulo.", explore:"Deslize para explorar", lang:"Idioma: Brasileiro"},
  en:{tag:"Experiments implementing the architecture of the CLEAR program", open:"Open menu", menu:"Menu", heading:"Hearing", intro:"How sound turns into incidences in the system.", choose:"Demonstration", v18:"Transduction of sensory signals into incidences", what:"What you’ll see", guide:"Follow sound as it reaches the cochlea and generates incidences. Use the visualization’s controls to play, pause, and change the stimulus.", explore:"Slide to explore", lang:"Language: English"}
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
function enterScene(){
  if(!["menu","return","reopen"].includes(glass.dataset.state))return;
  glass.dataset.state="closed";
  glass.inert=true;chrome.inert=false;chrome.setAttribute("aria-hidden","false");viewer.inert=false;
  document.body.dataset.view="main";
  reopen.focus({preventScroll:true});
}
reopen.addEventListener("click",()=>{
  // Preserve the native play control and leave the archived V18 source untouched.
  const player=viewer.contentDocument?.getElementById("play");
  if(player?.textContent.includes("Pausar"))player.click();
  viewer.inert=true;glass.inert=false;chrome.inert=true;chrome.setAttribute("aria-hidden","true");
  glass.dataset.state="reopen";
  delete document.body.dataset.view;
  flag.focus({preventScroll:true});
});
document.addEventListener("keydown",e=>{
  if(e.key!=="Escape")return;
  if(!langs.hidden){toggleLanguage(false);flag.focus();}
  else if(glass.dataset.state==="closed")reopen.click();
});
let touch;
$("#glass footer").addEventListener("pointerdown",e=>{touch=[e.clientX,e.clientY];e.target.setPointerCapture?.(e.pointerId);});
$("#glass footer").addEventListener("pointerup",e=>{if(touch&&Math.hypot(e.clientX-touch[0],e.clientY-touch[1])>24)enterScene();touch=null;});
$("#glass footer").addEventListener("pointercancel",()=>{touch=null;});
$(".swipe").addEventListener("click",enterScene);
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

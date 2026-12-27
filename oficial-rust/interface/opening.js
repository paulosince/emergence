"use strict";
const $=selector=>document.querySelector(selector);
const glass=$("#glass"), flag=$("#language-button"), langs=$("#languages"), replay=$("#v20-cena");

const chrome=$("#scene-chrome"), reopen=$(".reopen"), reduced=matchMedia("(prefers-reduced-motion: reduce)");
const copy={
  pt:{sceneSdomTitle:"Adam · Sdom",tag:"Programa CLEAR",open:"Abrir menu",heading:"Adam",intro:"Explore o robô, a sala e as regiões do Sdom. Ainda não há experimentos oficiais no motor Rust.",explore:"Deslize para explorar",lang:"Idioma: Brasileiro"},
  en:{sceneSdomTitle:"Adam · Sdom",tag:"CLEAR program",open:"Open menu",heading:"Adam",intro:"Explore the robot, the room and Sdom regions. No official experiments have run on the Rust engine yet.",explore:"Slide to explore",lang:"Language: English"}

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
    glass.inert=true;chrome.inert=false;chrome.setAttribute("aria-hidden","false");replay.inert=false;
    reopen.focus({preventScroll:true});
  };
  if(reduced.matches)finish();else setTimeout(finish,460);
}
reopen.addEventListener("click",()=>{

  replay.inert=true;glass.inert=false;chrome.inert=true;chrome.setAttribute("aria-hidden","true");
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

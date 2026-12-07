import {createScene} from "./adaptador-v19.js";
const dom = s => document.querySelector(s);
const get = async file => {
  const response=await fetch(new URL("./"+file,import.meta.url));
  if(!response.ok)throw new Error(response.status);
  if(file.endsWith(".gz"))return new Response(response.body.pipeThrough(new DecompressionStream("gzip"))).json();
  return response.json();
};
const DIAG="Mozart · Diagnóstico de alcance";
const conditions={[DIAG]:"replay-busca-mozart.json.gz"};
const labels=Object.keys(conditions), loadCache=new Map();
const placeholder=dom("canvas"), palco=placeholder.parentElement;
let webgl=true;
const scene=await createScene(placeholder).catch(error=>{
  webgl=false;console.warn("A cena 3D original precisa de WebGL",error);
  palco.replaceChildren();
  palco.insertAdjacentHTML("beforeend",'<img id="cena-estatica" src="./cena-original-referencia.webp" alt="Imagem de referência da cóclea na cena original da V19"><p id="aviso-gpu">Imagem de referência da V19. Este navegador não abriu WebGL; música e diagnóstico continuam disponíveis.</p>');
  dom("#sala").disabled=dom("#tudo").disabled=dom("#mais").disabled=dom("#menos").disabled=true;
  return {setModel(){},show(){},audio(){return Promise.resolve();},time(){},focus(){},zoom(){},canvas:palco};
});
const audio=new Audio();
audio.preload="metadata";
audio.hidden=true;document.body.append(audio);
let t=0, playing=false, key=labels[0], model, variant, previous=0, af=0, token=0, sound=true,audioError=false;
audio.addEventListener("loadedmetadata",()=>{if(model?.diagnostic&&Number.isFinite(audio.duration))model.duration=audio.duration;});
let probeFrame=null, probeLabel="", graphPhase=-1;
const diagnosticMusic=11.04;
const xyz=p=>p.map(x=>x*42), stride=4, fpt=new Intl.NumberFormat("pt-BR");
const asset=k=>new URL(k===DIAG?"carga-mozart.mp3":k.startsWith("Beethoven")?"beethoven.mp3":"mozart.mp3",import.meta.url).href;
function adapt(run, condition){
  const starts=run.quadros[0].flatMap((p,k)=>[...xyz(p),k]);
  const initial=run.ustr_iniciais.flatMap(xyz);
  const units=run.eventos.filter(e=>e.kind==="criou Uint");
  const branches=run.eventos.filter(e=>e.kind==="ligou Upro")
    .flatMap(e=>[...xyz(e.p),...xyz(units[e.destino].p),e.t/1000]);
  const frames=run.quadros.map(q=>q.map(xyz)), history=[];
  for(let i=stride;i<frames.length;i+=stride){
    for(let k=0;k<frames[i].length;k++){
      const prev=frames[i-stride][k], next=frames[i][k];
      if(prev.some((x,j)=>x!==next[j]))history.push(...prev,...next,i*.01);
    }
  }
  return {span:420,origins:starts,structural:initial,units:units.flatMap(e=>[...xyz(e.p),e.t/1000]),
    labels:[...starts.slice(0,3),...initial.slice(0,3),...(units[0]?xyz(units[0].p):[0,0,0])],
    branches,nerve:history,fires:[],events:units.map(e=>({kind:"unit",t:e.t/1000})),
    ustr:run.eventos.filter(e=>e.kind==="criou Ustr"),frames,duration:run.diagnostico?2*diagnosticMusic:(frames.length-1)*.01,
    second:run.segunda/1000,diagnostic:run.diagnostico};
}
function state(){
  const duration=model?.duration??1;
  const title=model?.diagnostic?"Mozart · "+(t>=diagnosticMusic?"Reapresentação":"Diagnóstico de alcance"):key+" · "+(model&&t>=model.second?"Reapresentação":"1ª apresentação");
  return {time:t,duration,playing,title,credit:!webgl?"WebGL indisponível: imagem de referência; números e áudio são do replay":model?.diagnostic?
    "Rondó com rubato · 20 ms de entrada na PCRT · depois, quadro real congelado":
    "Ensaio de bancada · 12 Upros · trilha de referência, não som binaural da sala",
    source:key,loading:!model,sound,audioPlaying:!audio.paused,audioError};
}
function diagnose(){
  const q=model.diagnostic;
  if(!q)return t;
  const phase=t>=diagnosticMusic?1:0;
  const base=phase*model.second*1000;
  const steps=q.passos.slice(Math.round(base/2),Math.round((base+model.second*1000)/2));
  const elapsed=(t-phase*diagnosticMusic)*1000-q.origem_ms;
  const freeze=elapsed>=model.second*1000;
  const row=elapsed<0?null:freeze?(phase?model.peakSecond:q.pico):steps[Math.min(steps.length-1,Math.max(0,Math.floor(elapsed/2+1e-9)))];
  if(graphPhase!==phase){
    graphPhase=phase;
    const max=Math.max(...steps.map(a=>a.candidatas),1);
    for(const [slug,field] of [["candidatas","candidatas"],["deteccoes","deteccoes"]]){
      const d=steps.map((a,i)=>(i?"L":"M")+(330*i/Math.max(1,steps.length-1)).toFixed(1)+","+(34-31*a[field]/max).toFixed(1)).join(" ");
      dom("#load-linha-"+slug).setAttribute("d",d);
    }
  }
  const graphX=Math.max(0,Math.min(330,330*((row?.ms??base)-base)/(model.second*1000-2)));
  for(const a of ["x1","x2"])dom("#load-ponteiro").setAttribute(a,graphX);
  const phaseName=phase?"Reapresentação":"1ª apresentação";
  const label=elapsed<0?phaseName+" · antes da janela do teste":freeze?phaseName+" · pico congelado":phaseName+" · busca registrada";
  if(row!==probeFrame||label!==probeLabel){
    probeFrame=row;probeLabel=label;
    model.probe=row?.amostra.flatMap(p=>[...xyz(p.slice(0,3)),p[3]])??[];
    dom("#load-estado").textContent=label;
    dom("#load-candidatas").textContent=row?fpt.format(row.candidatas)+" pontas examinadas no total":"Aguardando a entrada das incidências.";
    dom("#load-ativas").textContent=row?fpt.format(row.deteccoes)+" detectaram glutamato":"";
    dom("#load-nota").textContent=freeze?
      "A música continua, mas a cena fica no quadro gravado. Pontos: âmbar só examinadas, verde detectaram.":
      "Entrada: 20 ms do Rondó, a partir de "+q.origem_ms+" ms. Pontos são uma amostra; números são totais.";
  }
  return row?row.ms/1000:base/1000;
}
function show(){
  if(!model)return;
  const sim=diagnose();
  const f=Math.max(0,Math.min(model.frames.length-1,Math.floor((sim+1e-9)*100)));
  model.tips=model.frames[f].flat();
  model.structural=variant.ustr_iniciais.flatMap(xyz).concat(model.ustr.filter(e=>e.t/1000<=sim).flatMap(e=>xyz(e.p)));
  scene.time(sim,t);
}
function pause(){playing=false;cancelAnimationFrame(af);af=0;audio.pause();dom("#play").textContent="Tocar";}
function seek(seconds){
  if(model&&Number.isFinite(seconds)){
    t=Math.max(0,Math.min(model.duration,seconds));previous=performance.now();
    if(audio.readyState)audio.currentTime=Math.min(t,audio.duration);
    show();
  }
}
function speed(){return +dom("#vel").value;}
function launchAudio(){
  audioError=false;
  if(!sound||!playing)return;
  audio.playbackRate=speed();
  if(audio.readyState)audio.currentTime=Math.min(t,audio.duration);
  audio.play().catch(e=>{if(playing&&sound&&e.name!=="AbortError")audioError=true;});
}
function tick(now){
  if(!playing)return;
  const audible=sound&&!audio.paused&&Number.isFinite(audio.currentTime);
  t=Math.min(model.duration,audible?audio.currentTime:t+(now-previous)/1000*speed()); previous=now;
  show();if(t>=model.duration)pause();else af=requestAnimationFrame(tick);
}
function toggle(){
  if(!model)return;if(playing){pause();return;}
  if(t>=model.duration)seek(0);
  playing=true;previous=performance.now();dom("#play").textContent="Pausar";
  launchAudio();af=requestAnimationFrame(tick);
}
async function choose(next){
  if(!Object.hasOwn(conditions,next))return;
  const n=++token;pause();
  if(!loadCache.has(next))loadCache.set(next,get(conditions[next]).catch(e=>{loadCache.delete(next);throw e;}));
  const run=await loadCache.get(next);
  if(n!==token)return;
  variant=run;model=adapt(run,next);key=next;t=0;audio.src=asset(next);audioError=false;
  probeFrame=undefined;probeLabel="";graphPhase=-1;dom("#load-probe").hidden=!model.diagnostic;
  if(model.diagnostic){
    const tail=model.diagnostic.passos.filter(r=>r.ms>=model.second*1000);
    model.peakSecond=tail.reduce((best,r)=>r.candidatas>best.candidatas||(r.candidatas===best.candidatas&&r.deteccoes>best.deteccoes)?r:best);
  }
  scene.setModel(model);scene.show(true);show();
  scene.audio(next===DIAG?"carga-mozart":next.startsWith("Beethoven")?"beethoven":"mozart").catch(console.error);
  window.dispatchEvent(new Event("emergence-v18-ready"));
}
for(const label of labels){
  const b=document.createElement("button");b.type="button";b.textContent=label;b.dataset.obra=label;
  b.onclick=()=>choose(label);dom("#obras").append(b);
}
dom("#som").onclick=()=>{sound=!sound;if(sound)launchAudio();else audio.pause();};
dom("#vel").onchange=()=>{audio.playbackRate=speed();};
dom("#play").onclick=toggle;
scene.canvas.addEventListener("dblclick",()=>scene.focus("geral"));
dom("#tudo").onclick=()=>scene.focus("geral");dom("#sala").onclick=()=>scene.focus("sala");
dom("#menos").onclick=()=>scene.zoom(1.6);dom("#mais").onclick=()=>scene.zoom(.625);
document.addEventListener("visibilitychange",()=>{if(document.hidden)pause();});
await choose(DIAG);
window.emergenceV18=Object.freeze({state,choose,seek,toggle,pause});

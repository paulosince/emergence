import {modoV20} from "../../bancada-v20/modo-v20.js";
import {loadCochlearReference} from "../../bancada-v20/geometria-coclear.js";
import {mapaSdom2D} from "../../bancada-v20/mapa-sdom-2d.js?v=pele-continua1";
import {obrasV18,lerTransducaoV18} from "../../bancada-v20/transducao-v18.js?v=2";
const dom = s => document.querySelector(s);
const get = async file => {
  const response=await fetch(new URL("./"+file,document.baseURI));
  if(!response.ok)throw new Error(response.status);
  if(file.endsWith(".gz"))return new Response(response.body.pipeThrough(new DecompressionStream("gzip"))).json();
  return response.json();
};
const registry=await get("ensaios.json?v=19");
const ensaios=new Map(registry.ensaios.map(e=>[e.id,e]));
if(ensaios.size!==registry.ensaios.length||!ensaios.has(registry.inicial))throw new Error("Manifesto de ensaios inválido");
const loadCache=new Map(), v18Cache=new Map();
let atlasRegions=true;
const placeholder=dom("canvas"), palco=placeholder.parentElement;
let webgl=true, projected=false;
const scene=await import("../../bancada-v20/adaptador-v19.js?v=coclea19").then(({createScene})=>createScene(placeholder)).catch(error=>{
  webgl=false;console.warn("O renderizador 3D não abriu; usando projeção de referência.",error);
  palco.replaceChildren();
  palco.insertAdjacentHTML("beforeend",'<img id="cena-estatica" src="./cena-original-referencia.webp" alt="Imagem de referência da cóclea na cena original da V19"><canvas class="atlas-projecao" hidden></canvas><p id="aviso-gpu"></p>');
  const picture=dom("#cena-estatica"), notice=dom("#aviso-gpu");
  const projection=mapaSdom2D(palco,dom(".atlas-projecao"));
  projected=!!projection;
  let map=false,trans=null;
  function configure(on){
    map=on;
    dom("#sala").disabled=true;
    for(const p of ["#tronco","#tudo","#mais","#menos"])dom(p).disabled=!(map&&projection);
    picture.hidden=map;
    notice.dataset.atlas=String(map);
    notice.textContent=map?(projection?"Projeção 2D do SDOM · use o switch ao lado dos gestos.":"Este navegador não abriu o mapa 3D nem a projeção 2D."):
      "Imagem de referência da V19. O 3D não abriu; música e diagnóstico continuam disponíveis.";
  }
  configure(false);
  return {setModel(){configure(false);projection?.show(false);},
    setAtlasRegions(on){if(map)projection?.setRegions(on);},
    async setAtlas(data){if(projection)projection.setData(data,await loadCochlearReference());configure(true);},
    show(on){projection?.show(on&&map);},audio(){return Promise.resolve();},
    setTransduction(d){trans=d;},
    time(t){if(trans&&map)projection?.luzV18(trans.green,t>0&&t<trans.dur?Math.min(trans.NF-1,Math.floor(t/trans.FR)):-1,trans.CAN,trans.NF);},
    focus(k){if(map)projection?.focus(k);window.dispatchEvent(new Event("emergence:camera"));},
    zoom(f){if(map)projection?.zoom(f);window.dispatchEvent(new Event("emergence:camera"));},
    zoomLevel(){return map?projection?.zoomLevel():null;},canvas:palco};
});
const audio=new Audio();
audio.preload="metadata";
audio.hidden=true;document.body.append(audio);
let t=0, playing=false, key=registry.inicial, model, previous=0, af=0, token=0, sound=true,audioError=false;
audio.addEventListener("loadedmetadata",()=>{if(model?.diagnostic&&Number.isFinite(audio.duration))model.duration=audio.duration;});
let diagnosticMusic=0;
const {collisionRequested,tactileRequested,correctedRequested,explorationRequested,
  pilotRequested,minutoRequested,salaRequested,growthRequested,onlyTransduction}=modoV20(new URLSearchParams(location.search));
async function signalParts(trace,base){
  if(!Number.isInteger(trace.release_parts)||trace.release_parts<1||trace.release_parts>16)throw Error("Registro incompleto");
  const parts=await Promise.all(Array.from({length:trace.release_parts},async (_,i)=>{
    const response=await fetch(new URL(`${base}-sinais-${i}.bin.gz`,document.baseURI));
    if(!response.ok)throw Error("Sinais não disponíveis");
    const bytes=await new Response(response.body.pipeThrough(new DecompressionStream("gzip"))).arrayBuffer();
    if(bytes.byteLength%40)throw Error("Registro truncado");
    const v=new DataView(bytes), rows=[];
    for(let t=0;t<bytes.byteLength;t+=40)rows.push(Array.from({length:5},(_,j)=>v.getFloat64(t+8*j,true)));
    return rows;
  }));
  const rows=parts.flat();
  if(rows.length!==trace.release_count)throw Error("Contagem de sinais inválida");
  return rows;
}
async function carregarSalaMinuto(){
  const trace=await get("sala-minuto.json.gz");
  trace.releases=await signalParts(trace,"sala-minuto");
  return trace;
}
const AUDITIVO={
  "auditivo-com-guia":"Mozart · Com guiamento local",
  "auditivo-sem-guia":"Mozart · Controle sem guiamento das Ustrs"
};
let auditivo;
const layers203={upro:true,uint:true,ustr:true,microfone:true,coclea:true,cpro:true,cabos:true,sinais:true};
function syncLayers(on){for(const [id,show] of Object.entries(layers203))scene.setLayer?.(id,on?show:true);}
function prepararAuditivo(){
  return auditivo??=(async()=>{
    const data=await get("v203r1-auditivo.json.gz");
    if(data.schema!=="emergence.v20.3.v1"||!Object.keys(AUDITIVO).every(k=>data.cases[k]?.meta?.room_audio_sha==="44ffb7671784ac6286ac0dddbece3e49594565dd4f379c1765bae1c78541f7a6"))
      throw Error("Registro auditivo inválido");
    const som=await get("v203-som-real.json.gz");
    if(som.room_audio_sha!==data.cases["auditivo-com-guia"].meta.room_audio_sha||som.audio_s!==data.cases["auditivo-com-guia"].audio_s)
      throw Error("Áudio e transdução não correspondem");
    const pulseResponse=await fetch(new URL("./v203-pulsos-cpro.bin.gz",document.baseURI));
    if(!pulseResponse.ok)throw Error("Incidências indisponíveis");
    const buf=await new Response(pulseResponse.body.pipeThrough(new DecompressionStream("gzip"))).arrayBuffer();
    const raw=new DataView(buf),len=raw.getUint32(0,true),pulses=JSON.parse(new TextDecoder().decode(buf.slice(4,4+len)));
    let offset=4+len;pulses.byOrigin={};
    for(const [key,n] of pulses.origins){
      if(!Number.isInteger(n)||n<1||offset+12*n>buf.byteLength)throw Error("Incidências truncadas");
      const rows=pulses.byOrigin[key]=new Float64Array(2*n);
      for(let j=0;j<n;j++,offset+=12){rows[2*j]=raw.getFloat64(offset,true);rows[2*j+1]=raw.getFloat32(offset+8,true);}
    }
    if(offset!==buf.byteLength)throw Error("Registros de propagação incompatíveis");
    if(pulses.room_audio_sha!==som.room_audio_sha)throw Error("Traço das incidências não corresponde ao áudio");
    data.common=await signalParts(data,"v203r1");
    data.som=som;data.pulses=pulses;
    data.borda=await fetch(new URL("./v203-transducao-todas.json.gz",document.baseURI),{cache:"no-store"}).then(r=>r.ok?new Response(r.body.pipeThrough(new DecompressionStream("gzip"))).json():null).catch(()=>null);
    if(data.borda&&(data.borda.room_audio_sha!==som.room_audio_sha||!data.borda.visual_only))data.borda=null;
    for(const [id,name] of Object.entries(AUDITIVO)){
      const b=document.createElement("button");
      b.type="button";b.textContent=name;b.dataset.obra=id;
      b.onclick=()=>choose(id).catch(console.warn);dom("#obras").append(b);
    }
    return data;
  })().catch(e=>{auditivo=null;throw e;});
}
function timeSala(m,s){
  if(s<m.audioEnd)return s;
  if(s<m.lateAt)return m.audioEnd+(s-m.audioEnd)*180;
  let elapsed=s-m.lateAt;
  for(const {start,len,extra} of m.birthPacing??[]){
    const where=(start-m.probeAt)*25;
    if(elapsed<where)break;
    if(elapsed<where+len*25+extra)return start+len*(elapsed-where)/(len*25+extra);
    elapsed-=extra;
  }
  return m.probeAt+elapsed/25;
}
async function chooseAuditivo(id,n){
  const data=await prepararAuditivo();
  if(n!==token)return;
  const run=data.cases[id],trace={...run,releases:data.common.concat(run.releases),pulsosCpro:data.pulses};
  await scene.setGrowth(trace);
  if(n!==token)return;
  const audioEnd=run.audio_s,probeAt=run.auditoria.phase_start_ms/1000,lateAt=audioEnd+(probeAt-audioEnd)/180;
  // Lengthen only the replay clock at each recorded birth; the same mapping
  // drives motion, fields, the event counter and seek. Audio ends before it.
  const birthPacing=[];
  for(const e of run.criacao){
    const start=e.quadros[0][0]/1000,end=e.quadros.at(-1)[0]/1000;
    const prev=birthPacing.at(-1),len=end-start;
    if(!Number.isFinite(start)||!(len>0)||start<probeAt)throw Error("Nascimento fora do relógio");
    if(prev&&prev.start+prev.len>start)prev.len=Math.max(prev.len,end-prev.start);
    else birthPacing.push({start,len,extra:2.4});
  }
  model={growth:true,sala:true,auditivo:id,bordaCompleta:!!data.borda,trace:run,audioEnd,probeAt,lateAt,birthPacing,
    duration:lateAt+25*(run.duration_ms/1000-probeAt)+birthPacing.reduce((sum,x)=>sum+x.extra,0)};
  t=0;audioError=false;audio.src=new URL("sala-minuto.mp3",document.baseURI).href;
  dom("#sala").disabled=true;
  const dataGreen=data.borda??run,NF=data.som.CAN.length/2,FR=1/data.som.green_fps;
  if(!Number.isInteger(NF)||!data.som.som.every(rows=>rows.length===NF*64))throw Error("Espectro binaural incompleto");
  const green=dataGreen.green.map(frames=>{
    const packed=new Float32Array(NF*64);
    frames.slice(0,NF).forEach((values,i)=>dataGreen.green_bands.forEach((band,k)=>{packed[i*64+band]=values[k];}));
    return packed;
  });
  scene.setTransduction({NF,FR,dur:audioEnd,green,CAN:Uint8Array.from(data.som.CAN),
    som:data.som.som.map(rows=>Uint8Array.from(rows)),v203Glow:true});
  for(const b of dom("#obras").querySelectorAll("[data-obra]"))b.setAttribute("aria-pressed",String(b.dataset.obra===id));
  syncLayers(true);show();
}
const pilotLabels={
  sintetico:["Piloto VM · Carga sintética","Glutamato reposicionado só para medir custo; âmbar: sensor detectou. Sem crescimento ou conexão."],
  original:["Piloto VM · Depósitos originais","Glutamato do registro original de Mozart, longe das Ustrs. Nenhum sensor detectou."],
};
let pilotData, pilotError=false;
const params=new URLSearchParams(location.search);
const disputesRequested=params.get("disputas")==="1";
let disputeData;
async function prepareDisputes(){
  if(!disputeData){
    const {validarDisputas}=await import("../../bancada-v20/disputas-atlas.js?v=1");
    disputeData=validarDisputas(await get("disputas-atlas-1.json"));
    for(const c of disputeData.cases){
      const b=document.createElement("button");b.type="button";b.textContent=c.name;b.dataset.obra=c.id;
      b.onclick=()=>choose(c.id).catch(console.warn);dom("#obras").append(b);
    }
  }
  return disputeData;
}
async function chooseDispute(id,n){
  const data=await prepareDisputes();
  const trace=data.cases.find(c=>c.id===id);
  if(n!==token||!trace)return;
  if(!webgl)throw Error("A bancada requer WebGL");
  await scene.setDispute(trace);
  if(n!==token)return;
  const {duracaoDisputa}=await import("../../bancada-v20/disputas-atlas.js?v=1");
  model={dispute:trace,duration:duracaoDisputa,growth:true};t=0;
  for(const b of dom("#obras").querySelectorAll("[data-obra]"))b.setAttribute("aria-pressed",String(b.dataset.obra===id));
  audio.removeAttribute("src");audio.load();show();
}
let birthData;
async function prepareNascimento(){
  if(!birthData){
    const {validarNascimento}=await import("../../bancada-v20/nascimento-atlas.js?v=8");
    birthData=validarNascimento(await get("v202-nascimento.json?v=4"));
    for(const c of birthData.cases){
      const b=document.createElement("button");b.type="button";b.textContent=c.name;b.dataset.obra=c.id;
      b.onclick=()=>choose(c.id).catch(console.warn);dom("#obras").append(b);
    }
  }
  return birthData;
}
async function chooseNascimento(id,n){
  const data=await prepareNascimento();
  const trace=data.cases.find(c=>c.id===id);
  if(n!==token||!trace)return;
  await scene.setNascimento(data,trace);
  if(n!==token)return;
  const {passoNascimento,NASCIMENTO_TEMPO_EXTRA}=await import("../../bancada-v20/nascimento-atlas.js?v=8");
  if(n!==token)return;
  model={nascimento:trace,duration:data.duration+NASCIMENTO_TEMPO_EXTRA,passo:t=>passoNascimento(data,t),growth:true};t=0;
  for(const b of dom("#obras").querySelectorAll("[data-obra]"))b.setAttribute("aria-pressed",String(b.dataset.obra===id));
  audio.removeAttribute("src");audio.load();show();
}
let growthError=false,transError=false;
const xyz=p=>p.map(x=>x*42), stride=4;
const asset=k=>new URL(ensaios.get(k).audio,document.baseURI).href;
function adapt(run){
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
  return {span:420,origins:starts,structural:initial,newStructural:[],units:units.flatMap(e=>[...xyz(e.p),e.t/1000]),
    labels:[...starts.slice(0,3),...initial.slice(0,3),...(units[0]?xyz(units[0].p):[0,0,0])],
    branches,nerve:history,fires:[],events:units.map(e=>({kind:"unit",t:e.t/1000})),
    ustr:run.eventos.filter(e=>e.kind==="criou Ustr"),frames,duration:run.diagnostico?2*diagnosticMusic:(frames.length-1)*.01,
    second:run.segunda/1000,diagnostic:run.diagnostico};
}
window.addEventListener("emergence:camera",()=>{if(window.parent!==window)window.parent.dispatchEvent(new Event("emergence:camera"));});
let registro204, regioesAntes204, camada205;
async function carregar204(adaptar=false){
  const {carregarCrescimento,criarCamadaUpros}=await import("../../bancada-v20/crescimento-v204.mjs?v=4");
  registro204??=carregarCrescimento(new URL("./v204-resultado/manifesto.json",document.baseURI))
     .catch(e=>{registro204=null;throw e;});
  if(!adaptar)return {registro:await registro204,criar:criarCamadaUpros};
  const render=(await import("../../bancada-v20/crescimento-contagem-v205.mjs?v=coclea19")).criarCamadaUpros;
  return {registro:await registro204,criar:(...args)=>(camada205=render(...args))};
}
function state(){
  if(model?.integral){
    const a=model.integral.lados.map(x=>x.auditoria),f=new Intl.NumberFormat("pt-BR");
    return {time:t,duration:model.duration,playing,title:model.versao==="v20.5"?"V20.5 · Abertura por contagem":"V20.4 · Crescimento das Upros",
      credit:`${model.versao==="v20.5"?"V20.5 · Cóclea compartilhada da V19. ":""}Nascidas: ${f.format(a[0].nascidas)} E / ${f.format(a[1].nascidas)} D. Na saída: ${f.format(a[0].saidas)} E / ${f.format(a[1].saidas)} D. Sala: robô a 0,6 m e 1,4 m das caixas. Pele visual do feixe e trajetos auditados até a boca das Cpros, sem áudio.`,
      source:model.versao,loading:false,sound:false,audioPlaying:false,audioError:false,
      atlasRegions,atlasAvailable:true,growth:true,zoomLevel:scene.zoomLevel()};
  }
  const info=ensaios.get(key);
  if(model?.nascimento){
    const trace=model.nascimento, tick=model.passo(t);
    const events=trace.events.filter(e=>e.tick<=tick+1e-8);
    const count=kind=>events.filter(e=>e.kind===kind).length;
    const phase=count("nascimento")?"Uint criada":"Sem Uint";
    return {time:t,duration:model.duration,playing,source:trace.id,title:"V20.2 · "+trace.name,
      credit:"Bancada local, sem áudio · "+phase+" · "+count("contato")+" contato(s), "+
        count("aceite")+" aceite(s), "+count("recusa")+" recusa(s).",
      loading:false,sound:false,audioPlaying:false,audioError:false,atlasRegions,atlasAvailable:true,growth:true,zoomLevel:scene.zoomLevel()};
  }
  if(model?.dispute)return {time:t,duration:model.duration,playing,source:model.dispute.id,
    title:"Bancada · "+model.dispute.name,
    credit:"Quatro Upros · focos introduzidos · marcas douradas: contato, não ligação · sem filopódios.",
    loading:false,sound:false,audioPlaying:false,audioError:false,atlasRegions,atlasAvailable:true,growth:true,zoomLevel:scene.zoomLevel()};
  if(model?.pilot)return {time:t,duration:model.duration,playing,source:model.pilot,
    title:pilotLabels[model.pilot][0],credit:pilotLabels[model.pilot][1],loading:false,sound:false,
    audioPlaying:false,audioError:false,atlasRegions,atlasAvailable:true,pilot:true,zoomLevel:scene.zoomLevel()};
  if(model?.transduction)return {time:t,duration:model.duration,playing,
    title:obrasV18[model.transduction].titulo,credit:"Incidências da V18 agregadas por faixa · "+obrasV18[model.transduction].credito,
    source:model.transduction,loading:false,sound,audioPlaying:!audio.paused,audioError,atlasRegions,atlasAvailable:webgl||projected,
    transduction:true,zoomLevel:scene.zoomLevel()};
  if(model?.exploration)return {time:t,duration:model.duration,playing,
    title:model.corrected?"Bancada local · geometria com colisão":model.tactile?"Bancada local · tateio tridimensional":model.collision?"Bancada local · exclusão de volume":"Bancada local · exploração em passos",credit:model.corrected?"Trajetórias recalculadas · camada passiva da Uint · filopódios das Upros ilustrativos · sem áudio · conexão não avaliada":model.tactile?"Exploração em passos curtos · camada passiva da Uint · cores distinguem Upros · sem áudio nem teste de aceite":model.collision?"Três testes: soma, cruzamento perpendicular e encontro de frente · cores distinguem Upros, não conexões · sem áudio nem teste de aceite":"Entradas sintéticas, sem áudio · roxo: Upro e Uint · verde: glutamato · âmbar: ITS · névoa ilustrativa de liberações discretas · sem conexão neste teste",
    source:key,loading:false,sound:false,audioPlaying:false,audioError:false,atlasRegions,atlasAvailable:false,growth:true,zoomLevel:scene.zoomLevel()};
  if(model?.auditivo){
    const m=model, ms=timeSala(m,t)*1000, local=ms-m.probeAt*1000;
    const born=m.trace.units.filter(x=>x[0]<=ms).length;
    const paths=m.trace.paths.filter(x=>x.points[0][0]<=ms).length;
    const num=k=>m.trace.eventos_locais.filter(x=>x[0]<=local&&x[1]===k).length;
    const arrived=m.trace.chegadas_uint.filter(x=>x[0]<=local).length;
    return {time:t,duration:m.duration,playing,title:"V20.3 · "+AUDITIVO[m.auditivo],
      credit:`${paths} Upros · ${born} Uints · ${num("contato")} contatos · ${num("aceite")} aceites · ${arrived} chegadas à Uint. `+
        (t<m.audioEnd?(m.bordaCompleta?"Verde: transdução completa. Crescimento: seis pontos por cóclea.":"Uma apresentação; crescimento de seis pontos por cóclea."):t<m.lateAt?"Silêncio externo; espera acelerada.":"Rajadas espontâneas instrumentais após o som."),
      source:m.auditivo,loading:false,sound,audioPlaying:!audio.paused,audioError,
      atlasRegions,atlasAvailable:true,growth:true,zoomLevel:scene.zoomLevel()};
  }
  if(model?.growth)return {time:t,duration:model.duration,playing,
    title:model.sala?"Mozart · Sala simulada · mais perto à esquerda":"Mozart · Crescimento das Upros",
    credit:model.sala?(t<model.audioEnd?(minutoRequested?"Piloto · 1 min, fade no fim · verde: faixas amostradas":"Piloto · apresentação única · verde: incidências na cóclea"):
      t<model.lateAt?"Silêncio externo · a espera está acelerada":"Rajadas instrumentais · glutamato verde · ITS âmbar · não mede conexão"):
      "Controle instrumental da PCRT · azul: Upro · verde: concentração de glutamato",
    source:key,loading:false,sound,audioPlaying:!audio.paused,audioError,atlasRegions,atlasAvailable:true,growth:true,zoomLevel:scene.zoomLevel()};
  if(info?.tipo==="atlas")return {time:0,duration:1,playing:false,title:pilotError?"Replay do piloto indisponível":growthError?"Registro de crescimento indisponível neste navegador":transError?"Não foi possível carregar a transdução":info.titulo,credit:info.credito,
    zoomLevel:scene.zoomLevel(),source:key,loading:false,sound:false,audioPlaying:false,audioError:false,readOnly:true,atlasRegions,atlasAvailable:webgl||projected};
  const duration=model?.duration??1;
  const title=ensaios.get(key).titulo+(model&&(t>=(model.diagnostic?diagnosticMusic:model.second))?" · Reapresentação":"");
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
  return row?row.ms/1000:base/1000;
}
function show(){
  if(!model)return;
  if(model.exploration){scene.time(t/model.slow,t);return;}
  if(model.sala){
    const sim=timeSala(model,t);
    scene.time(sim,t);return;
  }
  if(model.growth||model.transduction||model.pilot){scene.time(t,t);return;}
  const sim=diagnose();
  const f=Math.max(0,Math.min(model.frames.length-1,Math.floor((sim+1e-9)*100)));
  model.tips=model.frames[f].flat();
  model.newStructural=model.ustr.filter(e=>e.t/1000<=sim).flatMap(e=>xyz(e.p));
  scene.time(sim,t);
}
function pause(){playing=false;cancelAnimationFrame(af);af=0;audio.pause();dom("#play").textContent="Tocar";}
function alinharAudio(){
  if(!Number.isFinite(t))return;
  const tempo=Number.isFinite(audio.duration)?Math.min(t,audio.duration):t;
  try{audio.currentTime=tempo;}catch{}
}
function seek(seconds){
  if(model&&Number.isFinite(seconds)){
    t=Math.max(0,Math.min(model.duration,seconds));previous=performance.now();
    alinharAudio();
    if(model.sala&&playing){if(t>=model.audioEnd)audio.pause();else launchAudio();}
    show();
  }
}
function speed(){return +dom("#vel").value;}
function syncRate(){
  if(model?.growth&&speed()<.25){audio.pause();return false;}
  try{audio.playbackRate=speed();return true;}catch{audio.pause();return false;}
}
function launchAudio(){
  audioError=false;
  if(model?.integral||model?.pilot||model?.dispute||model?.nascimento||model?.exploration||(model?.sala&&t>=model.audioEnd)||!sound||!playing||!syncRate())return;
  alinharAudio();
  audio.play().catch(e=>{if(playing&&sound&&e.name!=="AbortError")audioError=true;});
}
function tick(now){
  if(!playing)return;
  const audible=sound&&!audio.paused&&!audio.seeking&&audio.readyState>=2&&Number.isFinite(audio.currentTime)&&(!model.sala||t<model.audioEnd);
  if(model.sala&&t>=model.audioEnd&&!audio.paused)audio.pause();
  t=Math.min(model.duration,audible?audio.currentTime:t+(now-previous)/1000*speed()); previous=now;
  show();if(t>=model.duration)pause();else af=requestAnimationFrame(tick);
}
function toggle(){
  if(!model)return;if(playing){pause();return;}
  if(t>=model.duration)seek(0);
  playing=true;previous=performance.now();dom("#play").textContent="Pausar";
  launchAudio();af=requestAnimationFrame(tick);
}
async function chooseV18(id,n){
  if(!v18Cache.has(id))v18Cache.set(id,lerTransducaoV18(id).catch(e=>{v18Cache.delete(id);throw e;}));
  const result=await v18Cache.get(id);
  if(n!==token)return;
  t=0;audioError=false;transError=false;
  scene.setTransduction(result);
  model={transduction:id,duration:result.dur};
  audio.src=result.url;
  for(const node of dom("#obras").querySelectorAll("[data-obra]"))
    node.setAttribute("aria-pressed",String(node.dataset.obra===id));
  show();
}
async function choosePilot(id,n){
  pilotData??=await get("piloto-vm.json.gz");
  if(pilotData.schema!=="emergence.piloto-vm.v1"||!pilotData.cases[id])throw Error("Piloto inválido");
  if(n!==token)return;
  const trace=pilotData.cases[id];
  await scene.setPilot(trace);
  if(n!==token)return;
  t=0;model={pilot:id,duration:trace.duration_ms/1000};
  for(const node of dom("#obras").querySelectorAll("[data-obra]"))
    node.setAttribute("aria-pressed",String(node.dataset.obra===id));
  show();
}
async function choose(next,version){
  if(model?.auditivo&&Object.hasOwn(AUDITIVO,next)){const n=++token;pause();return chooseAuditivo(next,n);}
  if(model?.nascimento&&birthData?.cases.some(c=>c.id===next)){const n=++token;pause();return chooseNascimento(next,n);}
  if(model?.dispute&&disputeData?.cases.some(c=>c.id===next)){const n=++token;pause();return chooseDispute(next,n);}
  if(pilotRequested&&Object.hasOwn(pilotLabels,next)&&model?.pilot){const n=++token;pause();return choosePilot(next,n);}
  if(!growthRequested&&Object.hasOwn(obrasV18,next)&&ensaios.get(key)?.tipo==="atlas"&&model?.transduction){
    const n=++token;pause();return chooseV18(next,n);
  }
  dom("#cena-erro").hidden=true;
  const info=ensaios.get(next);if(!info)return;
  const n=++token;pause();
  if(!loadCache.has(next))loadCache.set(next,get(info.dados).catch(e=>{loadCache.delete(next);throw e;}));
  let run;
  try{run=await loadCache.get(next);}catch(error){
    if(n===token)dom("#cena-erro").hidden=false;
    throw error;
  }
  if(n!==token)return;
  diagnosticMusic=info.segundosPorApresentacao??0;
  if(info.tipo==="atlas"){
    model=null;key=next;t=0;audioError=false;
    try{await scene.setAtlas(run);}catch(error){if(n===token)dom("#cena-erro").hidden=false;throw error;}
    if(n!==token)return;
    if(version!=="v20.4"&&version!=="v20.5"&&regioesAntes204!==undefined){atlasRegions=regioesAntes204;regioesAntes204=undefined;}
    scene.setCocleaCompartilhada?.(version);
    scene.setAtlasRegions(atlasRegions);syncLayers(false);scene.show(true);
    if(version==="v20.4"||version==="v20.5"){
      const {registro,criar}=await carregar204(version==="v20.5");if(n!==token)return;
      scene.setIntegral(registro,criar);
      scene.setAtlasRegions(atlasRegions);
      model={versao:version,integral:registro.manifesto,growth:true,duration:Math.max(60.1,registro.ultimo)};
      audio.removeAttribute("src");audio.load();t=version==='v20.5'?0:model.duration;show();
    }else if(version==="v20"){
      dom("#coclea").disabled=!webgl||!scene.focusCochlea;
      dom("#sala").disabled=true;
      audio.removeAttribute("src");audio.load();
    }else if(version==="v20.3"){
      dom("#coclea").disabled=false;
      await chooseAuditivo("auditivo-com-guia",n);
    }else if(version==="v20.2"){
      dom("#coclea").disabled=false;
      dom("#sala").disabled=true;
      await chooseNascimento("nasce-base",n);
    }else if(version==="v20.1"){
      dom("#coclea").disabled=false;
      dom("#sala").disabled=false;
      await chooseDispute("disputa-iguais",n);
    }else if(disputesRequested){
      try{
        if(!webgl)throw Error("A bancada requer WebGL");
        await chooseDispute("disputa-iguais",n);
      }catch(err){growthError=true;console.warn(err);}
    }else if(explorationRequested){
      try{
        if(!webgl)throw Error("WebGL indisponível");
        const trace=await get(tactileRequested?"colisao-tateio.json?v=1":collisionRequested?"colisao-local.json?v=1":correctedRequested?"exploracao-local-colisao.json?v=1":"exploracao-local.json?v=1");
        if(n!==token)return;
        if(trace.world!=="local-fixture")throw Error("Referencial da bancada inválido");
        await scene.setGrowth(trace);
        if(n!==token)return;
        const slow=500;
        model={growth:true,exploration:true,collision:collisionRequested,tactile:tactileRequested,corrected:correctedRequested,slow,duration:trace.duration_ms/1000*slow};
        audio.removeAttribute("src");audio.load();
        dom("#sala").disabled=true;dom("#coclea").disabled=true;show();
      }catch(err){growthError=true;console.warn(err);}
    }else if(pilotRequested){
      try{
        if(!webgl)throw Error("WebGL indisponível");
        await choosePilot("sintetico",n);
        if(n!==token)return;
        for(const [value,label] of [[".1","0,1×"],[".02","0,02×"]])
          if(![...dom("#vel").options].some(o=>o.value===value))dom("#vel").append(new Option(label,value));
        dom("#vel").value=".02";
        dom("#sala").disabled=true;
      }catch(err){pilotError=true;console.warn(err);}
    }else if(growthRequested){
      try{
        if(!webgl)throw Error("WebGL indisponível");
        const trace=minutoRequested?await carregarSalaMinuto():await get(salaRequested?"sala-mozart.json.gz":"crescimento-mozart.json.gz");
        if(n!==token)return;
        await scene.setGrowth(trace);
        if(n!==token)return;
        if(salaRequested){
          const audioEnd=trace.audio_s, probeAt=3000, lateAt=audioEnd+(probeAt-audioEnd)/180;
          model={growth:true,sala:true,audioEnd,probeAt,lateAt,duration:lateAt+25*(trace.duration_ms/1000-probeAt)};
          audio.src=new URL(minutoRequested?"sala-minuto.mp3":"sala-mozart.mp3",document.baseURI).href;
          const NF=trace.green[0].length;
          scene.setTransduction({NF,FR:1/trace.green_fps,dur:audioEnd,
            green:trace.green.map(frames=>{
              if(!trace.green_bands)return Float32Array.from(frames.flat());
              const packed=new Float32Array(NF*64);
              frames.forEach((values,i)=>trace.green_bands.forEach((b,k)=>{packed[i*64+b]=values[k];}));
              return packed;
            }), CAN:new Uint8Array(NF*2),
            som:[new Uint8Array(NF*64),new Uint8Array(NF*64)]});
        }else{
          model={growth:true,duration:trace.duration_ms/1000};
          audio.src=new URL("crescimento-mozart.wav",document.baseURI).href;
        }
        for(const [value,label] of [[".1","0,1×"],[".02","0,02×"]])
          if(![...dom("#vel").options].some(o=>o.value===value))dom("#vel").append(new Option(label,value));
        dom("#sala").disabled=true;if(!salaRequested)scene.inspectGrowth(trace.focus_mm);show();
      }catch(err){growthError=true;console.warn(err);}
    }else{
      if(!webgl||!scene.focusCochlea)dom("#coclea").disabled=true;
      dom("#sala").disabled=true;
      // The atlas alone is the initial state; no audio or growth record is loaded.
      if(onlyTransduction){
        try{await chooseV18("bach",n);}catch(err){if(n===token)transError=true;console.warn(err);}
      }
    }
    window.dispatchEvent(new Event("emergence-v18-ready"));
    return;
  }
  const notice=dom("#aviso-gpu");
  if(notice)notice.textContent="Imagem de referência da V19. Este navegador não abriu WebGL; música e diagnóstico continuam disponíveis.";
  model=adapt(run);key=next;t=0;audio.src=asset(next);audioError=false;
  if(model.diagnostic){
    const tail=model.diagnostic.passos.filter(r=>r.ms>=model.second*1000);
    model.peakSecond=tail.reduce((best,r)=>r.candidatas>best.candidatas||(r.candidatas===best.candidatas&&r.deteccoes>best.deteccoes)?r:best);
  }
  scene.setModel(model);scene.show(true);show();
  scene.audio(info.nivel).catch(console.error);
  window.dispatchEvent(new Event("emergence-v18-ready"));
}
for(const e of ensaios.values()){
  if(e.tipo==="atlas")continue;
  const b=document.createElement("button");b.type="button";b.textContent=e.titulo;b.dataset.obra=e.id;
  b.onclick=()=>choose(e.id);dom("#obras").append(b);
}
if(pilotRequested)for(const [id,[title]] of Object.entries(pilotLabels)){
  const b=document.createElement("button");b.type="button";b.textContent=title;b.dataset.obra=id;
  b.onclick=()=>choose(id).catch(console.warn);dom("#obras").append(b);
}
if(onlyTransduction&&!disputesRequested)for(const [id,info] of Object.entries(obrasV18)){
  const b=document.createElement("button");b.type="button";b.textContent=info.titulo;b.dataset.obra=id;
  b.onclick=()=>choose(id).catch(console.warn);dom("#obras").append(b);
}
dom("#coclea").onclick=()=>scene.focusCochlea?.();
for(const [id,side] of [["#nucleo-e",0],["#nucleo-d",1]]){
  const button=dom(id);
  button.disabled=!webgl||!scene.focusNucleus;
  button.onclick=()=>scene.focusNucleus?.(side);
}
dom("#som").onclick=()=>{sound=!sound;if(sound)launchAudio();else audio.pause();};
dom("#vel").onchange=()=>{if(model?.growth&&playing){previous=performance.now();launchAudio();}else syncRate();};
dom("#play").onclick=toggle;
if(webgl){
  // Use one path for mouse and touch; a pinch or drag cannot count as a tap.
  const down=new Map();let last=null;
  scene.canvas.addEventListener("pointerdown",e=>{
    if(e.pointerType==="mouse"&&e.button!==0)return;
    down.set(e.pointerId,{x:e.clientX,y:e.clientY,t:performance.now(),moved:false});
    if(down.size>1){last=null;for(const p of down.values())p.moved=true;}
  });
  scene.canvas.addEventListener("pointermove",e=>{
    const p=down.get(e.pointerId);
    if(p&&Math.hypot(e.clientX-p.x,e.clientY-p.y)>7){p.moved=true;last=null;}
  });
  scene.canvas.addEventListener("pointercancel",e=>{down.delete(e.pointerId);last=null;});
  scene.canvas.addEventListener("pointerup",e=>{
    const p=down.get(e.pointerId);down.delete(e.pointerId);
    const now=performance.now();
    if(!p||p.moved||now-p.t>310)return;
    if(last&&now-last.t<=330&&Math.hypot(e.clientX-last.x,e.clientY-last.y)<=24){
      last=null;scene.centerAt(e.clientX,e.clientY);
    }else last={t:now,x:e.clientX,y:e.clientY};
  });
}
dom("#tronco").onclick=()=>scene.focus("tronco");
dom("#tudo").onclick=()=>scene.focus("geral");dom("#sala").onclick=()=>scene.focus("sala");
dom("#menos").onclick=()=>scene.zoom(1.6);dom("#mais").onclick=()=>scene.zoom(.625);
document.addEventListener("visibilitychange",()=>{if(document.hidden)pause();});
const initialView=params.get("mapa")==="sdom"?"sdom-mapa":registry.inicial;
let requestedVersion=params.get("versao");
// Respect explicit historical links. A cached shell may still inject an
// old implicit default; the canonical launch follows the restored baseline.
try{
  if(["v20.3","v20.4"].includes(requestedVersion)&&window.parent!==window&&window.parent.location.origin===location.origin&&
    !new URLSearchParams(window.parent.location.search).has("versao"))requestedVersion="v20.5";
}catch{}

const initialVersion=["v20","v20.1","v20.2","v20.3","v20.4","v20.5"].includes(requestedVersion)?requestedVersion:undefined;
try{
  await choose(initialView,webgl?initialVersion:initialVersion&&"v20");
}catch(err){
  console.warn(err);
  if(initialVersion&&initialVersion!=="v20")await choose(initialView,"v20").catch(console.warn);
}
window.emergenceReplay=Object.freeze({state,choose,seek,toggle,pause,
  layers(){return model?.auditivo?{...layers203}:null;},
  setLayer(id,on){if(!model?.auditivo||!Object.hasOwn(layers203,id))return;layers203[id]=Boolean(on);scene.setLayer(id,on);show();},
  births(){return model?.auditivo?model.trace.criacao.map((e,i)=>({i,left:e.destino[0]<0})):[];},
  inspectUpro(side,phase){
    const m=model;if(!m?.auditivo||![0,1].includes(side)||!['cpro','nucleo'].includes(phase))return;
    const path=m.trace.paths.find(p=>p.side===side);if(!path)return;
    const points=path.points,local=phase==='nucleo';
    const first=points[0][0],corridor=points.find(row=>row[0]>3000);
    const last=points.at(-1);
    const near=points.find(row=>row[0]>m.audioEnd*1000&&Math.hypot(...row.slice(1).map((x,i)=>x-last[i+1]))<=.060);
    const start=local ? (near?.[0]??m.probeAt*1000) : first;
    const end=local ? m.probeAt*1000 : (corridor?points[points.indexOf(corridor)-1][0]:first+2500);
    let lo=0,hi=m.duration;
    for(let n=0;n<38;n++){const mid=(lo+hi)/2;if(timeSala(m,mid)*1e3<start)lo=mid;else hi=mid;}
    pause();
    dom('#vel').value=local?'1':'0.25';
    if(!dom('#vel').value)dom('#vel').value=local?'1':'.25';
    layers203.upro=true;layers203.sinais=true;syncLayers(true);
    atlasRegions=false;scene.setAtlasRegions(false);
    seek(Math.max(0,hi-.16));scene.followUpro?.(points,start,end,local);toggle();
  },
  inspectBirth(i){
    const m=model;if(!m?.auditivo||!Number.isInteger(i)||!m.trace.criacao[i])return;
    const e=m.trace.criacao[i],target=e.quadros[0][0]/1000;
    let a=m.lateAt,b=m.duration;
    for(let n=0;n<36;n++){const mid=(a+b)/2;if(timeSala(m,mid)<target)a=mid;else b=mid;}
    pause();seek(Math.max(m.lateAt,b-.30));
    layers203.uint=true;scene.setLayer('uint',true);
    scene.inspectGrowth(e.ustr.map((x,j)=>(x+e.destino[j])/2),true);
    toggle();
  },
  async selectView(mode){
    const want=mode==="sdom"?"sdom-mapa":registry.inicial;
    if(key!==want || (!model&&key!=="sdom-mapa"))await choose(want);
    else token++;
  },
  mostrarContagem205(on){if(model?.versao==="v20.5"&&camada205){camada205.ativarContagem(on);scene.modoIntegral(false);}},
  statusCoclea(){return scene.statusCoclea?.();},
  estadoContagem205(){return model?.versao==="v20.5"?camada205?.estadoContagem():null;},
  mostrarTrilhas204(interno){if(model?.integral)scene.modoIntegral(interno);},
  mostrarOuvido204(lado){if(model?.integral&&[0,1,null].includes(lado))scene.mostrarOuvidoIntegral(lado);},
  version(){return model?.integral?model.versao:model?.auditivo?"v20.3":model?.nascimento?"v20.2":model?.dispute?"v20.1":model?"":"v20";},
  async selectVersion(version){
    if(!["v20","v20.1","v20.2","v20.3","v20.4","v20.5"].includes(version))throw Error("Versão indisponível");
    if(version!=="v20"){
      if(!webgl)throw Error("A bancada requer WebGL");
      await (["v20.4","v20.5"].includes(version)?carregar204(version==="v20.5"):version==="v20.3"?prepararAuditivo():version==="v20.2"?prepareNascimento():prepareDisputes());
    }
    growthError=false;pilotError=false;transError=false;
    await choose("sdom-mapa",version);
  },
  setAtlasRegions(on){
    if(ensaios.get(key)?.tipo!=="atlas"||(!webgl&&!projected))return;
    atlasRegions=Boolean(on);scene.setAtlasRegions(atlasRegions);
  }});


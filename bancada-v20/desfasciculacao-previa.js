import {exemploDesfasciculacao,pontoCubico} from "./desfasciculacao-previa-modelo.mjs?v=1";
import {luzDaMembrana,suave} from "./feixe-organico.js?v=escalonado2";
const cdn="https://cdn.jsdelivr.net/npm/three@0.160.0/build/three.module.js";
let ativa=null;
const el=(tag,text)=>Object.assign(document.createElement(tag),text?{textContent:text}:{});
const botao=text=>Object.assign(el("button",text),{type:"button"});
const lim=(x,a,b)=>Math.max(a,Math.min(b,x));

function mesh(T,canos,corpo,inicio){
  const v=[],i=[],juntas=[],tmp=new T.Vector3(),t=new T.Vector3(),u=new T.Vector3(),w=new T.Vector3();
  function tubo(pts,radius,sides,fechar,folha){
    const base=v.length/3;
    for(let k=0;k<pts.length;k++){
      const p=pts[k];
      t.fromArray(pts[Math.min(k+1,pts.length-1)]).sub(tmp.fromArray(pts[Math.max(0,k-1)])).normalize();
      u.set(0,1,0).addScaledVector(t,-t.y).normalize();w.crossVectors(t,u);
      const f=k/(pts.length-1),r=radius(f);
      const junta=Math.max(1-suave(.035,.30,f),folha?0:suave(.54,.9,f));
      for(let j=0;j<sides;j++){
        const a=2*Math.PI*j/sides,c=Math.cos(a),s=Math.sin(a);
        v.push(p[0]+r*(c*u.x+s*w.x),p[1]+r*(c*u.y+s*w.y),p[2]+r*(c*u.z+s*w.z));
        juntas.push(junta);
        if(k){
          const prev=base+(k-1)*sides+j,q=base+(k-1)*sides+(j+1)%sides;
          i.push(prev,q,prev+sides,q,q+sides,prev+sides);
        }
      }
    }
    if(fechar){
      const pole=v.length/3,last=base+(pts.length-1)*sides;v.push(...pts.at(-1));juntas.push(folha?0:1);
      for(let j=0;j<sides;j++)i.push(last+j,last+(j+1)%sides,pole);
    }
  }
  if(inicio){
    const pts=Array.from({length:37},(_,i)=>[-2.84+3.34*i/36,0,.07*Math.sin(i/9)]);
    tubo(pts,t=>corpo*(.44+.74*Math.sin(Math.PI*t*.86))*(1-.98*suave(.52,1,t)),32,true);
  }
  for(const c of canos){
    const steps=c.folha?12:21;
    const pts=Array.from({length:steps+1},(_,i)=>pontoCubico(c.controles,i/steps));
    if(!c.folha){
      const last=pts.at(-1);
      const along=last.map((v,k)=>v-pts.at(-2)[k]),norm=Math.hypot(...along);
      // O volume comum entra na abertura e afina sob os filhos, sem
      // deixar a face circular de um cilindro onde os filhos nascem.
      for(let j=1;j<=5;j++)pts.push(last.map((v,k)=>v+along[k]*.225*j/(5*norm)));
    }
    const f=c.folha?1:steps/(steps+5);
    tubo(pts,t=>{
      const flare=(1-Math.min(1,t/f))**2.6;
      const r=c.ponta+(c.base-c.ponta)*flare;
      return r*(1-.983*suave(c.folha?.82:f-.30,1,t));
    },c.folha?7:13,true,c.folha);
  }
  const g=new T.BufferGeometry();g.setAttribute("position",new T.Float32BufferAttribute(v,3));
  g.setAttribute("aJunta",new T.Float32BufferAttribute(juntas,1));g.setIndex(i);g.computeVertexNormals();return g;
}

function modoGrafico(stage){
  const ns="http://www.w3.org/2000/svg", svg=document.createElementNS(ns,"svg");
  svg.setAttribute("aria-hidden","true");svg.setAttribute("viewBox","0 0 800 390");
  stage.append(svg);
  const node=(n,atts)=>{const e=document.createElementNS(ns,n);for(const [k,v] of Object.entries(atts))e.setAttribute(k,v);return e;};
  function paint(model,nivel){
    const proj=([x,y,z])=>[57+(x+2.84)*54,195-y*56-z*11];
    const cords=[...model.canos.filter(x=>x.stage<=nivel)].sort((a,b)=>a.controles.at(-1)[2]-b.controles.at(-1)[2]);
    const bulb=node("path",{d:"M56 181 C103 168 138 140 187 150 C229 160 242 230 198 244 C146 248 115 208 56 207 Z",fill:"#32617b"});
    const g=node("g",{fill:"none","stroke-linecap":"round"});
    for(const c of cords){
      const line=c.controles.map(proj);
      if(c.folha){
        const [a,b,d,e]=line;
        g.append(node("path",{d:`M${a[0]},${a[1]} C${b[0]},${b[1]} ${d[0]},${d[1]} ${e[0]},${e[1]}`,
          stroke:"#70b2c9","stroke-width":model.dentro?1.15:3.1,opacity:.76}));
        continue;
      }
      for(let k=0;k<14;k++){
        const t=k/14,u=(k+1)/14, a=pontoCubico(line,t),b=pontoCubico(line,u);
        if(!Number.isFinite(a[0]))continue;
        const width=Math.max(.52,98*(c.ponta+(c.base-c.ponta)*(1-t)**2.6));
        g.append(node("path",{d:`M${a[0]},${a[1]} L${b[0]},${b[1]}`,
          stroke:c.folha?"#70b2c9":"#4d8ba6","stroke-width":width,opacity:c.folha?.66:.94}));
      }
    }
    svg.replaceChildren(bulb,g);
  }
  return {paint,dispose:()=>svg.remove()};
}

function modo3d(T,stage){
  const scene=new T.Scene(),camera=new T.OrthographicCamera(-6,6,4,-4,.1,140);
  const renderer=new T.WebGLRenderer({antialias:true,alpha:true,powerPreference:"low-power"});
  renderer.setPixelRatio(Math.min(devicePixelRatio,1.65));
  renderer.setClearColor(0x061018,0);
  const m=new T.ShaderMaterial({
    vertexShader:`attribute float aJunta;varying float junta;varying vec3 n,v;void main(){junta=aJunta;vec4 p=modelViewMatrix*vec4(position,1.);n=normalMatrix*normal;v=-p.xyz;gl_Position=projectionMatrix*p;}`,
    fragmentShader:`varying float junta;varying vec3 n,v;${luzDaMembrana}
      void main(){vec4 s=membrana(n,v);gl_FragColor=vec4(mix(s.rgb*1.24,vec3(.095,.328,.451),.15+.55*junta)+vec3(.007,.020,.027),1.);}`
  });
  stage.append(renderer.domElement);
  let yaw=.31,pitch=.15,zoom=1,zero=null,previous=null,model=null,grupos=[],f=0;
  const canvas=renderer.domElement,map=new Map();
  const fit=()=>{
    f=0;
    const wi=stage.clientWidth,he=stage.clientHeight;
    if(!wi||!he)return;
    const aspect=wi/he, span=14.1/zoom,altura=Math.max(3.25,span/(2*aspect));
    const largura=altura*aspect;
    camera.left=-largura;camera.right=largura;camera.top=altura;camera.bottom=-altura;
    camera.updateProjectionMatrix();
    camera.position.set(3.32+25*Math.sin(yaw)*Math.cos(pitch),25*Math.sin(pitch),25*Math.cos(yaw)*Math.cos(pitch));
    camera.lookAt(3.32,0,0);renderer.setSize(wi,he,false);renderer.render(scene,camera);
  };
  const schedule=()=>{if(!f)f=requestAnimationFrame(fit);};
  const size=new ResizeObserver(schedule);size.observe(stage);
  function medidas(){
    const a=[...map.values()];
    return a.length===2?Math.hypot(a[0].x-a[1].x,a[0].y-a[1].y):null;
  }
  const par=e=>({x:e.clientX,y:e.clientY});
  canvas.addEventListener("pointerdown",e=>{canvas.setPointerCapture(e.pointerId);map.set(e.pointerId,par(e));previous=par(e);zero=medidas();});
  canvas.addEventListener("pointermove",e=>{
    if(!map.has(e.pointerId))return;
    const pt=par(e);map.set(e.pointerId,pt);const dist=medidas();
    if(map.size>1){if(dist&&zero)zoom=lim(zoom*dist/zero,.70,3.2);zero=dist;}
    else if(previous){yaw=lim(yaw-(pt.x-previous.x)*.007,-1.25,1.25);pitch=lim(pitch+(pt.y-previous.y)*.006,-1.1,1.1);}
    previous=pt;schedule();
  });
  for(const n of ["pointerup","pointercancel","lostpointercapture"])canvas.addEventListener(n,e=>{
    map.delete(e.pointerId);previous=[...map.values()][0]??null;zero=medidas();
  });
  canvas.addEventListener("wheel",e=>{e.preventDefault();zoom=lim(zoom*Math.exp(-e.deltaY*.002),.70,3.2);schedule();},{passive:false});
  const reset=()=>{yaw=.31;pitch=.15;zoom=1;schedule();};
  const clear=()=>{for(const o of grupos){o.geometry.dispose();scene.remove(o);}grupos=[];};
  const paint=(next,nivel)=>{
    if(model!==next){
      model=next;clear();
      for(let j=0;j<=model.maximo;j++){
        const g=mesh(T,model.canos.filter(c=>c.stage===j),model.corpo,j===0);
        const shape=new T.Mesh(g,m);scene.add(shape);grupos.push(shape);
      }
      reset();
    }
    grupos.forEach((g,i)=>g.visible=i<=nivel);schedule();
  };
  return {paint,reset,dispose(){
    cancelAnimationFrame(f);size.disconnect();clear();m.dispose();renderer.dispose();canvas.remove();
  }};
}

export async function abrirPreviaDesfasciculacao({en=false,retorno}={}){
  if(ativa?.isConnected){ativa.focus();return;}
  const t=(pt,eng)=>en?eng:pt;
  const d=el("dialog");d.className="df-previa";d.setAttribute("aria-labelledby","df-titulo");ativa=d;
  const cab=el("header"),txt=el("div"),h=el("h2",t("Desfasciculação","Defasciculation"));h.id="df-titulo";
  const meta=el("p",t("Prévia de forma · sem dados do experimento","Shape preview · no experiment data"));
  const fechar=botao(t("Concluir","Done"));txt.append(h,meta);cab.append(txt,fechar);
  const modos=el("div");modos.className="df-modos";
  const cpros=botao(t("Feixe · até 64 Cpros","Bundle · up to 64 Cpros"));
  const upro=botao(t("Uma Cpro · até 445 Upros","One Cpro · up to 445 Upros"));
  modos.append(cpros,upro);
  const stage=el("div");stage.className="df-cena";stage.setAttribute("role","img");
  stage.setAttribute("aria-label",t("Ilustração da desfasciculação","Defasciculation illustration"));
  const rod=el("div"),rotulo=el("label"),faixa=Object.assign(el("input"),{type:"range",min:0,step:1});
  const caption=el("span");rotulo.append(caption,faixa);rod.className="df-rod";
  const reset=botao(t("Recentrar","Reset view"));reset.hidden=true;rod.append(rotulo,reset);
  const status=el("p");status.className="df-status";status.setAttribute("aria-live","polite");
  d.append(cab,modos,stage,rod,status);document.body.append(d);
  let view=modoGrafico(stage),model=null,closed=false;
  function render(){
    const n=Number(faixa.value);
    const qtd=n?model.contagens[n]:1;
    caption.textContent=t(`Nível ${n} de ${model.maximo} · ${qtd} ${qtd===1?"saída":"saídas"}`,
      `Level ${n} of ${model.maximo} · ${qtd} ${qtd===1?"outlet":"outlets"}`);
    const seq=model.dentro?"4 → 20 → 100 → 500":"4 → 16 → 64";
    const formato=model.dentro?t("445 pontas no exemplo (capacidade de uma faixa).","445 example tips (capacity of one band)."):t("64 faixas no exemplo.","64 example bands.");
    status.textContent=t(`Tetos cumulativos: ${seq}. ${formato} Sem escala anatômica.`,`Cumulative ceilings: ${seq}. ${formato} Not anatomically scaled.`);
    view.paint(model,n);
  }
  function change(m){
    model=exemploDesfasciculacao(m);
    cpros.setAttribute("aria-pressed",String(m==="cpros"));upro.setAttribute("aria-pressed",String(m==="upros"));
    faixa.max=model.maximo;faixa.value=model.maximo;render();
  }
  faixa.oninput=render;cpros.onclick=()=>change("cpros");upro.onclick=()=>change("upros");reset.onclick=()=>view.reset?.();
  fechar.onclick=()=>d.close();
  d.addEventListener("close",()=>{closed=true;view.dispose();d.remove();ativa=null;retorno?.focus();},{once:true});
  d.showModal();change("cpros");fechar.focus();
  try{
    const T=await import(cdn);
    if(closed)return;
    const gpu=modo3d(T,stage);
    view.dispose();view=gpu;reset.hidden=false;render();
  }catch{
    stage.dataset.fallback="true";
  }
}

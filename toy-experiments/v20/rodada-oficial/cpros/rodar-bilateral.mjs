import {Pontos} from './pontos.mjs';
import {Checkpoint} from './checkpoint.mjs';
import {Grade} from './grade.mjs';
import {createHash} from 'node:crypto';
import {pipeline} from 'node:stream/promises';
import {Readable} from 'node:stream';
import {createGzip} from 'node:zlib';
import fs from 'node:fs';
const add=(a,b)=>a.map((x,i)=>x+b[i]), sub=(a,b)=>a.map((x,i)=>x-b[i]), mul=(a,k)=>a.map(x=>x*k);
const dot=(a,b)=>a.reduce((s,x,i)=>s+x*b[i],0), clamp=t=>Math.max(0,Math.min(t,1));
const d2=a=>dot(a,a);
export function segdist(a,b,c,d){
  const vx=b[0]-a[0],vy=b[1]-a[1],vz=b[2]-a[2];
  const wx=d[0]-c[0],wy=d[1]-c[1],wz=d[2]-c[2];
  const rx=a[0]-c[0],ry=a[1]-c[1],rz=a[2]-c[2];
  const A=vx*vx+vy*vy+vz*vz,B=vx*wx+vy*wy+vz*wz,C=wx*wx+wy*wy+wz*wz;
  const D=vx*rx+vy*ry+vz*rz,E=wx*rx+wy*ry+wz*rz;
  const f=(s,t)=>(rx+s*vx-t*wx)**2+(ry+s*vy-t*wy)**2+(rz+s*vz-t*wz)**2;
  let best=Math.min(f(0,clamp(C?E/C:0)),f(1,clamp(C?(E+B)/C:0)),
    f(clamp(A?-D/A:0),0),f(clamp(A?(B-D)/A:0),1));
  const det=A*C-B*B;
  if(det>1e-12){
    const s=(B*E-C*D)/det,t=(A*E-B*D)/det;
    if(s>=0&&s<=1&&t>=0&&t<=1)best=Math.min(best,f(s,t));
  }
  return best;
}
export function* etapasCpro(cases,{diameter=2,step=10,hold=20,limit=14,checkpoint=null,salvarCada=6_000,maxPassos=Infinity}={}){
  const ear=cases[0].ear,dir=ear===0?1:-1,q=cases[0].axis_mm[0],speed=20000;
  const transform=p=>p.map((x,i)=>(x-q[i])*1000*(i===0?dir:1));
  const mouth=35-diameter/2;
  const rows=[];
  for(const c of cases){
    if(c.ear!==ear)throw Error("Uma orelha por domínio");
    const axis=c.axis_mm.map(transform);
    if(!c.origins.length)continue; // faixa silenciosa fica na auditoria, não constitui Upro
    const x1=axis.at(limit)[0];
    const center=x=>{
      if(x<=axis[0][0])return axis[0].slice(1);
      let lo=0,hi=axis.length-1;
      while(hi-lo>1){const mid=(hi+lo)>>1;if(x>=axis[mid][0])lo=mid;else hi=mid;}
      const a=axis[lo],b=axis[hi],f=clamp((x-a[0])/(b[0]-a[0]));
      return [a[1]+(b[1]-a[1])*f,a[2]+(b[2]-a[2])*f];
    };
    if(axis.some((p,i)=>i&&p[0]<=axis[i-1][0]))throw Error("Eixo não monotônico");
    const group=c.origins.map(([id,b,...p])=>({id,b,p:transform(p),band:c.band,center,x1,sectionXs:axis.map(q=>q[0])}));
    const x0=Math.max(...group.map(r=>r.p[0]));
    if(x0>=x1)throw Error("Origem além do horizonte");
    const shell=Math.max(...group.map(r=>Math.hypot(...sub(r.p.slice(1),center(r.p[0])))))+diameter;
    const radius=x=>shell+(mouth-shell)*clamp((x-x0)/(axis[14][0]-x0));
    for(const r of group){r.radius=radius;r.index=rows.length;rows.push(r);}
  }
  const cell=8,grid=new Grade(),store=new Pontos();
  let denied=0, crossDenied=0;
  function* cells(a,b,pad){
    const lo=a.map((x,i)=>Math.floor((Math.min(x,b[i])-pad)/cell));
    const hi=a.map((x,i)=>Math.floor((Math.max(x,b[i])+pad)/cell));
    if(lo.some(x=>x< -65536)||hi.some(x=>x>=65536))throw Error("Fora da grade");
    for(let x=lo[0];x<=hi[0];x++)for(let y=lo[1];y<=hi[1];y++)for(let z=lo[2];z<=hi[2];z++)yield x*17179869184+y*131072+z;
  }
  const cat=(a,b,pad)=>{
    const seen=new Set();
    for(const k of cells(a,b,pad))grid.coletar(k,seen);
    return seen;
  };
  const c=[0,0,0],d=[0,0,0];
  function nearBox(a,b,c,d,pad){
    for(let i=0;i<3;i++)if(Math.min(a[i],b[i])>Math.max(c[i],d[i])+pad||Math.min(c[i],d[i])>Math.max(a[i],b[i])+pad)return false;
    return true;
  }
  const safe=(a,b,u)=>{
    for(const idx of cat(a,b,diameter)){
      const v=store.owner(idx);
      if(v===u.index)continue;
      store.xyz(store.prev(idx),c);store.xyz(idx,d);
      if(nearBox(a,b,c,d,diameter)&&segdist(a,b,c,d)<diameter*diameter){
        if(rows[v].band!==u.band)crossDenied++;
        return false;
      }
    }
    return true;
  };
  function localizar(a,b,idx){
    for(const k of cells(a,b,0))grid.adicionar(k,idx);
  }
  function insert(a,b,u,t){
    const idx=store.add(b,t,u.index,u.last);
    localizar(a,b,idx);
    u.last=idx;
  }
  const heap=[];
  const less=(a,b)=>a.t<b.t || a.t===b.t && (a.u.p[1]<b.u.p[1] || a.u.p[1]===b.u.p[1]&&a.u.p[2]<b.u.p[2]);
  function push(e){let i=heap.length;heap.push(e);while(i){let j=(i-1)>>1;if(!less(e,heap[j]))break;heap[i]=heap[j];i=j;}heap[i]=e;}
  function pop(){const e=heap[0],tail=heap.pop();if(heap.length){let i=0;while(i*2+1<heap.length){let j=i*2+1;if(j+1<heap.length&&less(heap[j+1],heap[j]))j++;if(!less(heap[j],tail))break;heap[i]=heap[j];i=j;}heap[i]=tail;}return e;}
  const salvo=checkpoint?.state;
  if(salvo){
    if(rows.length!==salvo.rows.length)throw Error("Origens incompatíveis com o checkpoint");
    checkpoint.restaurar(store,(a,b,i,id)=>{if(!rows[id])throw Error("Origem inexistente");localizar(a,b,i);});
    denied=salvo.denied;crossDenied=salvo.crossDenied;
    for(let i=0;i<rows.length;i++){
      const u=rows[i],r=salvo.rows[i];
      u.last=r[0];u.refusals=r[1];
      if(u.last>=0){
        if(u.last>=store.size||store.owner(u.last)!==i)throw Error("Último evento divergente");
        u.p=store.xyz(u.last,[0,0,0]);
      }
      if(r[2]!==null)u.passou=r[2];
      if(r[3])u.nascimento_bloqueado=true;
    }
    for(const [t,id] of salvo.heap){
      if(!Number.isFinite(t)||!rows[id])throw Error("Fila do checkpoint inválida");
      heap.push({t,u:rows[id]});
    }
  }else for(const u of rows){u.last=-1;u.refusals=0;push({t:u.b,u});}
  let ultima=Date.now(),trabalhados=0;
  function salvar(auditoria=null){
    if(!checkpoint)return;
    checkpoint.gravar(store,{denied,crossDenied,rows:rows.map(u=>[u.last,u.refusals,u.passou??null,!!u.nascimento_bloqueado]),
      heap:heap.map(({t,u})=>[t,u.index]),auditoria});
    ultima=Date.now();
    if(Number.isFinite(maxPassos))return;
    console.error(JSON.stringify({checkpoint:ear,segmentos:store.size,eventosPendentes:heap.length,auditoria:auditoria?.i??null}));
  }
  const look=[ [0,0], ...Array.from({length:12},(_,i)=>2*Math.PI*i/12).flatMap(a=>[.4,1,1.7,2.3].map(r=>[r*Math.cos(a),r*Math.sin(a)])) ];
  // A posição futura não é conhecida. Só a orientação do corredor, seu
  // contorno no próximo passo e interações com os segmentos já ocupados.
  // O comprimento pode avançar até step por atualização; nenhum salto por bloqueio.
  const dt=step/speed;
  while(heap.length){
    if(trabalhados++>=maxPassos){salvar();return null;}
    if(checkpoint&&(trabalhados%2048===0||Number.isFinite(maxPassos))&&Date.now()-ultima>=salvarCada)salvar();
    yield heap[0].t;
    const {t,u}=pop();
    if(u.last<0){
      if(!safe(u.p,u.p,u)){u.nascimento_bloqueado=true;continue;}
      insert(u.p,u.p,u,t);push({t:t+dt,u});continue;
    }
    const p=u.p,{center,radius,x1}=u, r0=radius(p[0]);
    let next;
    for(const dx of [step*.65,step*.38,step*.15]){
      const x=Math.min(x1,p[0]+dx), f=radius(x)/r0, c0=center(p[0]), c1=center(x);
      const y=c1[0]+(p[1]-c0[0])*f,z=c1[1]+(p[2]-c0[1])*f;
      for(const [dy,dz] of look){
        const cand=[x,y+dy,z+dz];
        if(Math.hypot(cand[1]-c1[0],cand[2]-c1[1])>radius(x)+1e-10 || d2(sub(p,cand))>step*step || u.sectionXs.some(k=>{
          if(k<=p[0]||k>=cand[0])return false;
          const f=(k-p[0])/(cand[0]-p[0]),c=center(k);
          return Math.hypot(p[1]+(cand[1]-p[1])*f-c[0],p[2]+(cand[2]-p[2])*f-c[1])>radius(k)+1e-10;
        }) || !safe(p,cand,u))continue;
        next=cand;break;
      }
      if(next)break;
    }
    if(!next){denied++;if(++u.refusals<hold)push({t:t+dt,u});continue;}
    u.refusals=0;
    insert(p,next,u,t);u.p=next;
    if(next[0]===x1){u.passou=t;continue;}
    push({t:t+dt,u});
  }
  yield Infinity;
  // Auditoria retrospectiva dos segmentos, sem a ordem de chegada do simulador.
  const audit=salvo?.auditoria;
  let min=audit?.min??Infinity,conflicts=audit?.conflicts??0,crossConflicts=audit?.crossConflicts??0,maxStep=audit?.maxStep??0;
  const a=[0,0,0],b=[0,0,0],broad=diameter+.1;
  const auditarAte=i=>salvar({i,min:Number.isFinite(min)?min:null,conflicts,crossConflicts,maxStep});
  if(checkpoint&&!audit)auditarAte(0);
  for(let i=audit?.i??0;i<store.size;i++){
    if(trabalhados++>=maxPassos){auditarAte(i);return null;}
    if(checkpoint&&i%2048===0&&Date.now()-ultima>=salvarCada)auditarAte(i);
    store.xyz(store.prev(i),a);store.xyz(i,b);
    maxStep=Math.max(maxStep,Math.sqrt(d2(sub(a,b))));
    const u=store.owner(i);
    for(const j of cat(a,b,broad)){
      if(j>=i||store.owner(j)===u)continue;
      store.xyz(store.prev(j),c);store.xyz(j,d);
      if(!nearBox(a,b,c,d,broad))continue;
      const val=segdist(a,b,c,d);min=Math.min(min,val);
      if(val<(diameter-1e-8)**2){conflicts++;if(rows[u].band!==rows[store.owner(j)].band)crossConflicts++;}
    }
  }
  auditarAte(store.size);
  const bands=cases.map(c=>{
     const b=rows.filter(u=>u.band===c.band),passed=b.filter(u=>u.passou!==undefined);
     return {band:c.band,origens:b.length,nascidas:b.filter(u=>u.last>=0).length,
       cruzaram:passed.length,primeira_passagem_s:passed.length?Math.min(...passed.map(u=>u.passou)):null};
  });
  return {ear,step,limit:limit===-1?"boca da Cpro":"seção intermediária "+limit,bands,
    menor_distancia_auditada_um:Number.isFinite(min)?Math.sqrt(min):null,
    pares_com_penetracao:conflicts,pares_interfaixa_com_penetracao:crossConflicts,
    propostas_rejeitadas_por_outra_faixa:crossDenied,max_passo_um:maxStep,passos_negados:denied,
    pontos_registrados:store.size,reference_mm:q,ear_x_direction:dir,
    rows:rows.map(({id,b,band,passou,nascimento_bloqueado,last})=>({id,b,band,passou,nascimento_bloqueado,last})),store};
}

export function sincronizar(fontes){
  if(fontes.length!==2)throw Error("Duas cócleas obrigatórias");
  const eventos=[0,0]; let ultimo=-Infinity, primeiro=Infinity, instantesCompartilhados=0;
  const e=fontes.map(f=>f.next());
  while(e.some(a=>a.value!==Infinity)){
    if(e.some(a=>a.done||typeof a.value!=="number"||Number.isNaN(a.value)))throw Error("Fila bilateral incompleta");
    const t=Math.min(e[0].value,e[1].value);
    if(!Number.isFinite(t)||t<ultimo)throw Error("Relógio bilateral fora de ordem");
    primeiro=Math.min(primeiro,t); ultimo=t;
    const ambos=e.every(a=>a.value===t);
    if(ambos)instantesCompartilhados++;
    // As duas cócleas são atendidas neste instante antes de permitir avançar.
    for(let lado=0;lado<2;lado++)while(e[lado].value===t){
      eventos[lado]++;e[lado]=fontes[lado].next();
      if(e[lado].done||e[lado].value<t)throw Error("Ouvido recuou no relógio");
    }
  }
  return {eventos,primeiro:Number.isFinite(primeiro)?primeiro:null,
          ultimo:Number.isFinite(ultimo)?ultimo:null,instantesCompartilhados};
}
export function provarCorredores(c){
  const limites=c.map(l=>{
    const xs=l.flatMap(a=>[a.axis_mm.at(-1)[0],...a.origins.map(o=>o[2])]);
    if(!xs.length||!xs.every(Number.isFinite))throw Error("Corredor sem referencial");
    return [Math.min(...xs),Math.max(...xs)];
  });
  const folga=Math.max(limites[0][0]-limites[1][1],limites[1][0]-limites[0][1]);
  // Dentro da Cpro cada segmento é monotônico em X, entre a origem e a boca.
  // A distância em X por si só tem de excluir penetração de unidades de 2 µm.
  if(!(folga>.002))throw Error("Corredores podem se tocar: exige índice espacial comum");
  return {limites_x_mm:limites,folga_x_mm:folga};
}
if(process.argv[1]?.endsWith('/rodar-bilateral.mjs')){
  const [input,dir]=process.argv.slice(2);
  const raw=JSON.parse(fs.readFileSync(input));
  if(raw.schema!=="emergence.v20.cpros-todas.v1"||raw.cases.length!==128||
     raw.cases.some((a,i)=>a.ear!==Math.floor(i/64)||a.band!==i%64))throw Error("Manifesto bilateral incompleto");
  const casos=[raw.cases.slice(0,64),raw.cases.slice(64)];
  const separacao=provarCorredores(casos);
  const fontes=casos.map(c=>etapasCpro(c,{step:20,limit:-1}));
  const clock=sincronizar(fontes);
  console.log(JSON.stringify({crescimento_concluido:true,clock,separacao}));
  const proveniencia={alistamento_sha256:raw.alistamento_sha256,atlas_sha256:raw.atlas_sha256,
    mic_sha256:raw.mic_sha256,run:"v20.4-crescimento-cpro",clock,separacao};
  for(const [lado,f] of fontes.entries()){
    const resultado=f.next();
    if(!resultado.done||!resultado.value)throw Error("Auditoria não finalizada");
    const {rows,store,...metrics}=resultado.value;
    if(metrics.pares_com_penetracao||rows.length!==casos[lado].reduce((n,c)=>n+c.origins.length,0))
      throw Error("Auditoria espacial falhou");
    const raiz=dir+(lado===0?"/esquerda":"/direita");
    fs.writeFileSync(raiz+".json",JSON.stringify({metrics,rows,proveniencia}));
    await pipeline(Readable.from(store.binary()),createGzip({level:3}),fs.createWriteStream(raiz+".upro.gz"));
    console.log(JSON.stringify(metrics));
  }
}
